//! 语法进化模块
//!
//! 实现语法公式的自动发现和进化：
//! 1. 从所知层提取句子语料
//! 2. 执行共现分析发现候选公式
//! 3. 通过双模决策审核
//! 4. 自动追加到种子文件
//!
//! ## 触发条件
//! - 探索完成后自动触发
//! - 可通过配置参数控制频率

use crate::cognis::{CooccurrenceEngine, GrammarRuleLibrary, SlotType, TokenInfo, CandidatePattern};
use crate::probe::parser_generator::FactStore;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

/// 语法进化配置
#[derive(Debug, Clone)]
pub struct SyntaxEvolutionConfig {
    /// 是否启用语法进化
    pub enabled: bool,
    /// 最小频率阈值
    pub min_frequency: usize,
    /// 最大处理候选数
    pub max_candidates: usize,
    /// 新增认知素阈值（达到此数量才触发）
    pub particle_threshold: usize,
    /// 滑动窗口大小范围
    pub window_sizes: Vec<usize>,
}

impl Default for SyntaxEvolutionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            min_frequency: 3,
            max_candidates: 20,
            particle_threshold: 30,
            window_sizes: vec![2, 3, 4, 5],
        }
    }
}

/// 语法进化结果
#[derive(Debug, Clone, Default)]
pub struct SyntaxEvolutionResult {
    /// 语料句子数
    pub sentence_count: usize,
    /// 候选公式数
    pub candidate_count: usize,
    /// 通过审核数
    pub approved_count: usize,
    /// 未通过数
    pub rejected_count: usize,
    /// 最终规则总数
    pub total_rules: usize,
}

impl SyntaxEvolutionResult {
    /// 是否有新增规则
    pub fn has_new_rules(&self) -> bool {
        self.approved_count > 0
    }

    /// 生成简短日志
    pub fn brief_log(&self) -> String {
        format!(
            "[语法进化] 探索后自动分析完成：发现 {} 个候选，通过 {} 个，已追加到种子文件",
            self.candidate_count, self.approved_count
        )
    }
}

/// 执行语法进化
///
/// 从所知层提取句子，执行共现分析，双模决策审核，保存到种子文件
pub fn execute_syntax_evolution(
    knowledge: &Arc<RwLock<FactStore>>,
    config: &SyntaxEvolutionConfig,
) -> SyntaxEvolutionResult {
    if !config.enabled {
        return SyntaxEvolutionResult::default();
    }

    println!();
    println!("========================================");
    println!("[语法进化] 启动自动分析");
    println!("========================================");
    println!();

    // 创建共现分析引擎
    let mut engine = CooccurrenceEngine::with_config(config.min_frequency, config.window_sizes.clone());

    // 从所知层提取句子
    let sentence_count = extract_sentences_from_knowledge(knowledge, &mut engine);

    if sentence_count == 0 {
        println!("[语法进化] 所知层无可用语料，跳过分析");
        return SyntaxEvolutionResult::default();
    }

    println!("[语法进化] 已添加 {} 个句子到语料库", sentence_count);
    println!();

    // 执行共现分析
    let candidates = engine.analyze_incremental();
    println!("[语法进化] 发现 {} 个候选语法公式", candidates.len());

    // 加载现有语法公式库
    let mut grammar_library = GrammarRuleLibrary::new();
    println!("[语法进化] 当前语法公式库: {} 条规则", grammar_library.rule_count());

    // 审核并添加候选公式
    let result = process_candidates(&candidates, &mut grammar_library, config);

    // 输出统计
    println!();
    println!("========================================");
    println!("[语法进化] 分析完成");
    println!("========================================");
    println!("  - 语料句子数: {}", sentence_count);
    println!("  - 候选公式数: {}", result.candidate_count);
    println!("  - 通过审核: {}", result.approved_count);
    println!("  - 未通过: {}", result.rejected_count);
    println!("  - 总规则数: {}", result.total_rules);
    println!("========================================");
    println!();

    // 保存到种子文件
    if result.has_new_rules() {
        save_grammar_library(&grammar_library);
    }

    result
}

/// 从所知层提取句子
fn extract_sentences_from_knowledge(
    knowledge: &Arc<RwLock<FactStore>>,
    engine: &mut CooccurrenceEngine,
) -> usize {
    let kb = knowledge.read().unwrap();
    let mut sentence_count = 0;

    for (fact_id, content) in kb.facts() {
        // 按句子分割
        for sentence in content.split(|c: char| c == '。' || c == '！' || c == '？' || c == '\n') {
            let trimmed = sentence.trim();
            if trimmed.len() < 3 || trimmed.len() > 200 {
                continue;
            }

            // 简单分词
            let tokens = tokenize_chinese(trimmed);
            if tokens.len() < 2 {
                continue;
            }

            engine.add_sentence(trimmed, tokens, fact_id);
            sentence_count += 1;
        }
    }

    sentence_count
}

/// 处理候选公式
fn process_candidates(
    candidates: &[CandidatePattern],
    grammar_library: &mut GrammarRuleLibrary,
    config: &SyntaxEvolutionConfig,
) -> SyntaxEvolutionResult {
    let mut result = SyntaxEvolutionResult {
        candidate_count: candidates.len(),
        ..Default::default()
    };

    println!();
    println!("[语法进化] 开始双模决策审核...");
    println!();

    for candidate in candidates.iter().take(config.max_candidates) {
        println!("[候选公式] {}", candidate.template);
        println!("  - 支持度: {}", candidate.support_count);
        println!("  - 置信度: {:.2}", candidate.confidence);

        // 双模决策审核
        let approved = evaluate_candidate(candidate, config.min_frequency);

        if approved {
            // 检查是否与现有规则重叠
            let pattern = convert_candidate_to_pattern(candidate);
            let pattern_sig: String = pattern.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(" ");

            let is_duplicate = grammar_library.all_rules().any(|(_, rule)| {
                let rule_sig = rule.pattern.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(" ");
                rule_sig == pattern_sig
            });

            if is_duplicate {
                println!("  ⚠ 与现有规则重叠，跳过添加");
                result.rejected_count += 1;
            } else {
                let example = candidate.example_sentences.first().cloned().unwrap_or_default();
                let rule_id = grammar_library.add_rule(pattern, 1, &example);
                println!("  ✓ 已添加到语法公式库: {}", rule_id);
                result.approved_count += 1;
            }
        } else {
            println!("  ✗ 未通过审核");
            result.rejected_count += 1;
        }
        println!();
    }

    result.total_rules = grammar_library.rule_count();
    result
}

/// 双模决策评估
fn evaluate_candidate(candidate: &CandidatePattern, min_frequency: usize) -> bool {
    // 基础条件：置信度和支持度
    if candidate.confidence <= 0.5 || candidate.support_count < min_frequency {
        return false;
    }

    // [BLACK_TOWER] 黑塔审核：覆盖范围和突破性
    // 黑塔关注创新性和覆盖面
    let black_tower_approve = candidate.support_count >= 3;

    // [SCREWLLUM] 螺丝咕姆审核：精确性和逻辑完备性
    // 螺丝咕姆关注安全性和准确性
    let screwllum_approve = candidate.confidence > 0.3 && !candidate.template.contains("未知");

    println!(
        "  - 黑塔审核: {} | 螺丝咕姆审核: {}",
        if black_tower_approve { "通过" } else { "拒绝" },
        if screwllum_approve { "通过" } else { "拒绝" }
    );

    black_tower_approve && screwllum_approve
}

/// 保存语法公式库到种子文件
fn save_grammar_library(grammar_library: &GrammarRuleLibrary) {
    let syntax_file = PathBuf::from("seeds/language/syntax_patterns.ltog");
    if let Some(parent) = syntax_file.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    let content = format_grammar_library_content(grammar_library);
    match std::fs::write(&syntax_file, content) {
        Ok(_) => println!("[语法进化] 已保存到 {}", syntax_file.display()),
        Err(e) => eprintln!("[语法进化] 保存失败: {}", e),
    }
}

/// 简单中文分词
fn tokenize_chinese(text: &str) -> Vec<TokenInfo> {
    // 从种子文件加载分隔符
    let delimiters = crate::seeds::get_delimiters();

    let mut tokens = Vec::new();
    let mut current_token = String::new();

    for ch in text.chars() {
        let ch_str = ch.to_string();

        if delimiters.contains(&ch_str) {
            if !current_token.is_empty() {
                tokens.push(TokenInfo::new(&current_token, tokens.len()));
                current_token.clear();
            }
            // 标点符号跳过，虚词作为单独token
            let punctuation = ["，", "。", "、", "！", "？", "；", "：", "「", "」", "（", "）", "\"", "'"];
            if !punctuation.contains(&ch_str.as_str()) {
                tokens.push(TokenInfo::new(&ch_str, tokens.len()));
            }
        } else if ch.is_whitespace() {
            if !current_token.is_empty() {
                tokens.push(TokenInfo::new(&current_token, tokens.len()));
                current_token.clear();
            }
        } else {
            current_token.push(ch);
        }
    }

    if !current_token.is_empty() {
        tokens.push(TokenInfo::new(&current_token, tokens.len()));
    }

    tokens
}

/// 将候选公式转换为语法公式模式
fn convert_candidate_to_pattern(candidate: &CandidatePattern) -> Vec<SlotType> {
    let template = &candidate.template;
    let mut pattern = Vec::new();

    for part in template.split(' ') {
        if part.starts_with("{Entity") {
            pattern.push(SlotType::AnyEntity);
        } else if part.starts_with("{Action") {
            pattern.push(SlotType::Action { verbs: vec![] });
        } else if part.starts_with("{Attribute") {
            pattern.push(SlotType::Attribute { attributes: vec![] });
        } else if part.starts_with("{Preposition") {
            pattern.push(SlotType::Preposition { prepositions: vec![] });
        } else if part.starts_with("\"") && part.ends_with("\"") {
            let literal = part[1..part.len()-1].to_string();
            pattern.push(SlotType::Literal(literal));
        } else if part.starts_with("{") && part.ends_with("}") {
            pattern.push(SlotType::AnyEntity);
        }
    }

    pattern
}

/// 格式化语法公式库内容
fn format_grammar_library_content(library: &GrammarRuleLibrary) -> String {
    let mut content = String::new();
    content.push_str("# 语法公式库 - 自动发现\n");
    content.push_str("# 生成时间: ");
    content.push_str(&chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string());
    content.push_str("\n\n");

    for (id, rule) in library.all_rules() {
        content.push_str(&format!("## {}\n", id));
        content.push_str(&format!("名称: {}\n", rule.name));
        content.push_str(&format!(
            "模式: {}\n",
            rule.pattern.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(" ")
        ));
        content.push_str(&format!("层级: {}\n", rule.abstraction_level));
        content.push_str(&format!("置信度: {:.2}\n", rule.confidence));
        content.push_str(&format!("例句: {}\n", rule.example));
        content.push_str(&format!("匹配次数: {}\n", rule.match_count));
        content.push_str("\n");
    }

    content
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = SyntaxEvolutionConfig::default();
        assert!(config.enabled);
        assert_eq!(config.min_frequency, 3);
        assert_eq!(config.max_candidates, 20);
        assert_eq!(config.particle_threshold, 30);
    }

    #[test]
    fn test_result_brief_log() {
        let result = SyntaxEvolutionResult {
            sentence_count: 100,
            candidate_count: 10,
            approved_count: 3,
            rejected_count: 7,
            total_rules: 15,
        };

        let log = result.brief_log();
        assert!(log.contains("发现 10 个候选"));
        assert!(log.contains("通过 3 个"));
    }

    #[test]
    fn test_has_new_rules() {
        let mut result = SyntaxEvolutionResult::default();
        assert!(!result.has_new_rules());

        result.approved_count = 1;
        assert!(result.has_new_rules());
    }

    #[test]
    fn test_tokenize_chinese() {
        let tokens = tokenize_chinese("我吃苹果");
        assert!(!tokens.is_empty());
    }
}
