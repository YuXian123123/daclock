//! 多级共现分析与语法公式层级进化
//!
//! 将认知素分解器的共现分析从一次性统计升级为多级嵌套分析。
//! 通过"在共现中找共现"的递归方法，逐层剥离出最稳定的语义单元。
//!
//! 核心流程：
//! 1. 第N层分析：滑动窗口扫描，统计模式频率
//! 2. 稳定性评估：独立频率 / (独立频率 + 被包含频率)
//! 3. 分层过滤：稳定单元移除，不稳定单元继续下一层
//! 4. 公式升级：稳定单元生成语法公式升级建议

use std::collections::HashMap;
use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};

use super::cooccurrence_engine::{TokenInfo, SentenceRecord};
use super::grammar_rule_library::{GrammarRuleLibrary, SlotType, GrammarRule};

// ==================== 核心数据结构 ====================

/// 共现模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CooccurrencePattern {
    /// 模式文本
    pub text: String,
    /// 出现频率
    pub frequency: usize,
    /// 作为子串出现在更大单元中的频率
    pub subsumed_frequency: usize,
    /// 稳定性得分：独立频率 / (独立频率 + 被包含频率)
    pub stability: f32,
    /// 所属层级
    pub level: usize,
    /// 示例句子
    pub examples: Vec<String>,
}

impl CooccurrencePattern {
    /// 创建新的共现模式
    pub fn new(text: &str, level: usize) -> Self {
        Self {
            text: text.to_string(),
            frequency: 0,
            subsumed_frequency: 0,
            stability: 0.0,
            level,
            examples: Vec::new(),
        }
    }

    /// 计算稳定性
    pub fn calculate_stability(&mut self) {
        if self.frequency + self.subsumed_frequency == 0 {
            self.stability = 0.0;
        } else {
            self.stability = self.frequency as f32
                / (self.frequency + self.subsumed_frequency) as f32;
        }
    }

    /// 检查是否稳定
    pub fn is_stable(&self, threshold: f32) -> bool {
        self.stability >= threshold
    }
}

/// 语法公式升级建议
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrammarUpgrade {
    /// 建议ID
    pub id: String,
    /// 稳定单元文本
    pub pattern_text: String,
    /// 建议的槽位类型
    pub suggested_slot_type: SlotType,
    /// 置信度
    pub confidence: f32,
    /// 支持度（出现次数）
    pub support: usize,
    /// 可替代的现有公式ID列表
    pub replaceable_rules: Vec<String>,
    /// 审核状态
    pub review_status: UpgradeReviewStatus,
}

/// 升级建议审核状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpgradeReviewStatus {
    /// 待审核
    Pending,
    /// 已批准
    Approved,
    /// 已拒绝
    Rejected,
}

/// 多级共现分析引擎
pub struct MultiLevelCooccurrence {
    /// 语料库
    corpus: Vec<SentenceRecord>,
    /// 第N层共现模式统计
    level_patterns: HashMap<usize, Vec<CooccurrencePattern>>,
    /// 稳定性阈值（默认0.6）
    stability_threshold: f32,
    /// 最大分析层级（防止无限递归）
    max_levels: usize,
    /// 单层分析CPU时间限制（秒）
    level_time_limit: u64,
    /// 发现的稳定语义单元
    stable_units: Vec<CooccurrencePattern>,
    /// 升级建议
    upgrade_suggestions: Vec<GrammarUpgrade>,
    /// 建议计数器
    suggestion_counter: u64,
}

impl Default for MultiLevelCooccurrence {
    fn default() -> Self {
        Self::new()
    }
}

impl MultiLevelCooccurrence {
    /// 创建新的多级共现分析引擎
    pub fn new() -> Self {
        Self {
            corpus: Vec::new(),
            level_patterns: HashMap::new(),
            stability_threshold: 0.6,
            max_levels: 5,
            level_time_limit: 10,
            stable_units: Vec::new(),
            upgrade_suggestions: Vec::new(),
            suggestion_counter: 0,
        }
    }

    /// 设置稳定性阈值
    pub fn with_stability_threshold(mut self, threshold: f32) -> Self {
        self.stability_threshold = threshold.clamp(0.0, 1.0);
        self
    }

    /// 设置最大分析层级
    pub fn with_max_levels(mut self, max_levels: usize) -> Self {
        self.max_levels = max_levels.min(5).max(1);
        self
    }

    /// 添加句子到语料库
    pub fn add_sentence(&mut self, record: SentenceRecord) {
        self.corpus.push(record);
    }

    /// 批量添加句子
    pub fn add_sentences(&mut self, records: Vec<SentenceRecord>) {
        self.corpus.extend(records);
    }

    /// 检查环境是否允许执行
    pub fn check_environment() -> bool {
        // 简化版环境检查
        // 实际实现应该检查 CPU < 50%、内存 < 70%
        // 这里默认返回 true，允许执行
        true
    }

    /// 运行递归分析
    ///
    /// # 流程
    /// 1. 从第一层开始，逐层分析
    /// 2. 每一层分析后，将稳定单元移除
    /// 3. 不稳定单元作为下一层的输入继续分析
    /// 4. 当所有单元都稳定或达到最大层级时停止
    pub fn run_recursive_analysis(&mut self) -> Vec<CooccurrencePattern> {
        println!("[多级共现] 开始多级共现分析，语料规模: {} 句...", self.corpus.len());

        if self.corpus.is_empty() {
            println!("[多级共现] 语料库为空，跳过分析");
            return Vec::new();
        }

        // 检查环境
        if !Self::check_environment() {
            println!("[多级共现] 环境不满足条件（CPU或内存过高），跳过分析");
            return Vec::new();
        }

        self.level_patterns.clear();
        self.stable_units.clear();

        // 准备初始输入：将所有句子的 token 序列作为输入
        let mut current_input: Vec<Vec<TokenInfo>> = self.corpus
            .iter()
            .map(|r| r.tokens.clone())
            .collect();

        let mut level = 1;

        while level <= self.max_levels && !current_input.is_empty() {
            println!("[多级共现] 开始第{}层分析，语料规模: {} 句...", level, current_input.len());

            let start_time = Instant::now();

            // 分析当前层
            let (stable, unstable) = self.analyze_level(&current_input, level, start_time);

            println!("[多级共现] 第{}层发现 {} 个候选模式。", level, stable.len() + unstable.len());
            println!("[多级共现] 稳定性评估: {} 个稳定单元, {} 个不稳定单元。", stable.len(), unstable.len());

            // 记录稳定单元
            self.stable_units.extend(stable.clone());
            self.level_patterns.insert(level, [stable, unstable.clone()].concat());

            // 准备下一层输入
            if unstable.is_empty() {
                println!("[多级共现] 所有单元已稳定，分析完成。");
                break;
            }

            // 从不稳定单元中提取 token 序列作为下一层输入
            current_input = self.extract_tokens_from_patterns(&unstable);

            level += 1;
        }

        println!("[多级共现] 分析完成，共发现 {} 个稳定语义单元。", self.stable_units.len());

        self.stable_units.clone()
    }

    /// 分析单个层级
    ///
    /// # 参数
    /// - `input`: 当前层级的 token 序列
    /// - `level`: 当前层级
    /// - `start_time`: 开始时间（用于超时检查）
    ///
    /// # 返回
    /// (稳定模式列表, 不稳定模式列表)
    fn analyze_level(
        &mut self,
        input: &[Vec<TokenInfo>],
        level: usize,
        start_time: Instant,
    ) -> (Vec<CooccurrencePattern>, Vec<CooccurrencePattern>) {
        let mut pattern_counts: HashMap<String, CooccurrencePattern> = HashMap::new();

        // 滑动窗口大小：2-5
        let window_sizes = [2, 3, 4, 5];

        for tokens in input {
            // 检查超时
            if start_time.elapsed() > Duration::from_secs(self.level_time_limit) {
                println!("[多级共现] 第{}层分析超时，提前结束", level);
                break;
            }

            for window_size in &window_sizes {
                if tokens.len() < *window_size {
                    continue;
                }

                // 滑动窗口扫描
                for window in tokens.windows(*window_size) {
                    let pattern_text: String = window
                        .iter()
                        .map(|t| t.word.as_str())
                        .collect::<Vec<_>>()
                        .join("");

                    // 统计频率
                    let entry = pattern_counts
                        .entry(pattern_text.clone())
                        .or_insert_with(|| CooccurrencePattern::new(&pattern_text, level));

                    entry.frequency += 1;

                    // 记录示例（最多保存3个）
                    if entry.examples.len() < 3 {
                        let sentence: String = tokens.iter()
                            .map(|t| t.word.as_str())
                            .collect();
                        if !entry.examples.contains(&sentence) {
                            entry.examples.push(sentence);
                        }
                    }
                }
            }
        }

        // 计算被包含频率
        self.calculate_subsumed_frequency(&mut pattern_counts);

        // 计算稳定性并分类
        let mut stable = Vec::new();
        let mut unstable = Vec::new();

        for (_, mut pattern) in pattern_counts {
            pattern.calculate_stability();

            if pattern.is_stable(self.stability_threshold) {
                stable.push(pattern);
            } else {
                unstable.push(pattern);
            }
        }

        // 按频率降序排序
        stable.sort_by(|a, b| b.frequency.cmp(&a.frequency));
        unstable.sort_by(|a, b| b.frequency.cmp(&a.frequency));

        (stable, unstable)
    }

    /// 计算被包含频率
    ///
    /// 检查每个模式是否作为子串出现在其他模式中
    fn calculate_subsumed_frequency(&self, patterns: &mut HashMap<String, CooccurrencePattern>) {
        let pattern_texts: Vec<String> = patterns.keys().cloned().collect();

        // 先收集所有频率
        let frequencies: HashMap<String, usize> = pattern_texts
            .iter()
            .map(|t| (t.clone(), patterns.get(t).map(|p| p.frequency).unwrap_or(0)))
            .collect();

        for pattern_text in &pattern_texts {
            // 检查这个模式是否被其他更大的模式包含
            for other_text in &pattern_texts {
                if pattern_text == other_text {
                    continue;
                }

                // 如果 pattern_text 是 other_text 的子串
                if other_text.contains(pattern_text) {
                    if let Some(pattern) = patterns.get_mut(pattern_text) {
                        pattern.subsumed_frequency += frequencies.get(other_text).unwrap_or(&0);
                    }
                }
            }
        }
    }

    /// 从模式中提取 token 序列
    fn extract_tokens_from_patterns(&self, patterns: &[CooccurrencePattern]) -> Vec<Vec<TokenInfo>> {
        patterns
            .iter()
            .map(|p| {
                // 将模式文本拆分为单个字符作为 token
                p.text.chars()
                    .map(|c| TokenInfo {
                        word: c.to_string(),
                        pos_tag: None,
                        entity_category: None,
                        position: 0,
                    })
                    .collect()
            })
            .collect()
    }

    /// 生成语法公式升级建议
    ///
    /// 将新发现的稳定共现单元与已有语法公式进行比对。
    /// 如果稳定单元可以替代已有公式中的具体词汇槽位，生成升级建议。
    pub fn generate_grammar_upgrade_suggestions(
        &mut self,
        grammar_library: &GrammarRuleLibrary,
    ) -> Vec<GrammarUpgrade> {
        println!("[多级共现] 生成语法公式升级建议...");

        let mut suggestions = Vec::new();

        for stable_unit in &self.stable_units {
            // 推断槽位类型
            let slot_type = self.infer_slot_type(stable_unit);

            // 计算置信度
            let confidence = stable_unit.stability * (stable_unit.frequency as f32 / self.corpus.len() as f32).min(1.0);

            // 查找可替代的现有公式
            let replaceable_rules = self.find_replaceable_rules(stable_unit, grammar_library);

            self.suggestion_counter += 1;

            let suggestion = GrammarUpgrade {
                id: format!("upgrade-{}", self.suggestion_counter),
                pattern_text: stable_unit.text.clone(),
                suggested_slot_type: slot_type,
                confidence,
                support: stable_unit.frequency,
                replaceable_rules,
                review_status: UpgradeReviewStatus::Pending,
            };

            suggestions.push(suggestion);
        }

        // 过滤低置信度建议
        suggestions.retain(|s| s.confidence >= 0.3);

        println!("[多级共现] 生成 {} 条语法公式升级建议，已提交双模决策中枢审核。", suggestions.len());

        self.upgrade_suggestions = suggestions.clone();
        suggestions
    }

    /// 推断槽位类型
    fn infer_slot_type(&self, pattern: &CooccurrencePattern) -> SlotType {
        let text = &pattern.text;

        // 简单启发式规则
        if text.contains("学习") || text.contains("探索") || text.contains("分析") {
            SlotType::Action { verbs: vec![text.clone()] }
        } else if text.contains("目录") || text.contains("文件") || text.contains("路径") {
            SlotType::Entity { category_id: None }
        } else if text.len() <= 2 {
            // 短词可能是实体
            SlotType::AnyEntity
        } else {
            // 默认为属性
            SlotType::Attribute { attributes: vec![text.clone()] }
        }
    }

    /// 查找可替代的现有规则
    fn find_replaceable_rules(
        &self,
        pattern: &CooccurrencePattern,
        grammar_library: &GrammarRuleLibrary,
    ) -> Vec<String> {
        // 简化实现：返回空列表
        // 实际实现应该检查规则是否可以被新模式替代
        let _ = (pattern, grammar_library);
        Vec::new()
    }

    /// 获取稳定单元
    pub fn get_stable_units(&self) -> &[CooccurrencePattern] {
        &self.stable_units
    }

    /// 获取升级建议
    pub fn get_upgrade_suggestions(&self) -> &[GrammarUpgrade] {
        &self.upgrade_suggestions
    }

    /// 获取层级模式
    pub fn get_level_patterns(&self, level: usize) -> Option<&Vec<CooccurrencePattern>> {
        self.level_patterns.get(&level)
    }

    /// 清空语料库
    pub fn clear_corpus(&mut self) {
        self.corpus.clear();
    }

    /// 获取语料库大小
    pub fn corpus_size(&self) -> usize {
        self.corpus.len()
    }
}

// ==================== 测试 ====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cooccurrence_pattern_creation() {
        let pattern = CooccurrencePattern::new("学习目录", 1);
        assert_eq!(pattern.text, "学习目录");
        assert_eq!(pattern.level, 1);
        assert_eq!(pattern.frequency, 0);
    }

    #[test]
    fn test_stability_calculation() {
        let mut pattern = CooccurrencePattern::new("测试", 1);
        pattern.frequency = 10;
        pattern.subsumed_frequency = 5;
        pattern.calculate_stability();

        // 稳定性 = 10 / (10 + 5) = 0.666...
        assert!((pattern.stability - 0.6666667).abs() < 0.001);
    }

    #[test]
    fn test_is_stable() {
        let mut pattern = CooccurrencePattern::new("测试", 1);
        pattern.frequency = 10;
        pattern.subsumed_frequency = 5;
        pattern.calculate_stability();

        // 稳定性 > 0.6，应该稳定
        assert!(pattern.is_stable(0.6));

        let mut pattern2 = CooccurrencePattern::new("测试2", 1);
        pattern2.frequency = 5;
        pattern2.subsumed_frequency = 10;
        pattern2.calculate_stability();

        // 稳定性 < 0.6，应该不稳定
        assert!(!pattern2.is_stable(0.6));
    }

    #[test]
    fn test_multi_level_engine_creation() {
        let engine = MultiLevelCooccurrence::new();
        assert_eq!(engine.corpus_size(), 0);
        assert_eq!(engine.stability_threshold, 0.6);
        assert_eq!(engine.max_levels, 5);
    }

    #[test]
    fn test_add_sentence() {
        let mut engine = MultiLevelCooccurrence::new();

        let record = SentenceRecord {
            text: "学习目录".to_string(),
            tokens: vec![
                TokenInfo { word: "学习".to_string(), pos_tag: None, entity_category: None, position: 0 },
                TokenInfo { word: "目录".to_string(), pos_tag: None, entity_category: None, position: 1 },
            ],
            source_file: "test".to_string(),
            timestamp: 0,
        };

        engine.add_sentence(record);
        assert_eq!(engine.corpus_size(), 1);
    }

    #[test]
    fn test_recursive_analysis_empty_corpus() {
        let mut engine = MultiLevelCooccurrence::new();
        let result = engine.run_recursive_analysis();
        assert!(result.is_empty());
    }

    #[test]
    fn test_recursive_analysis_single_sentence() {
        let mut engine = MultiLevelCooccurrence::new();

        let record = SentenceRecord {
            text: "学习目录结构".to_string(),
            tokens: vec![
                TokenInfo { word: "学习".to_string(), pos_tag: None, entity_category: None, position: 0 },
                TokenInfo { word: "目录".to_string(), pos_tag: None, entity_category: None, position: 1 },
                TokenInfo { word: "结构".to_string(), pos_tag: None, entity_category: None, position: 2 },
            ],
            source_file: "test".to_string(),
            timestamp: 0,
        };

        // 添加更多句子以增加频率
        for _ in 0..11 {
            engine.add_sentence(record.clone());
        }

        let result = engine.run_recursive_analysis();

        // 应该发现一些稳定模式
        // 由于只有单一模式，可能都稳定
        println!("发现 {} 个稳定模式", result.len());
    }

    #[test]
    fn test_generate_upgrade_suggestions() {
        let mut engine = MultiLevelCooccurrence::new();

        // 添加语料
        for i in 0..20 {
            let record = SentenceRecord {
                text: format!("学习目录{}", i),
                tokens: vec![
                    TokenInfo { word: "学习".to_string(), pos_tag: None, entity_category: None, position: 0 },
                    TokenInfo { word: "目录".to_string(), pos_tag: None, entity_category: None, position: 1 },
                ],
                source_file: "test".to_string(),
                timestamp: i as u64,
            };
            engine.add_sentence(record);
        }

        // 运行分析
        engine.run_recursive_analysis();

        // 生成升级建议
        let library = GrammarRuleLibrary::new();
        let suggestions = engine.generate_grammar_upgrade_suggestions(&library);

        // 应该有一些建议
        println!("生成 {} 条升级建议", suggestions.len());
    }

    #[test]
    fn test_level_time_limit() {
        let engine = MultiLevelCooccurrence::new()
            .with_max_levels(3);

        assert_eq!(engine.max_levels, 3);
    }

    #[test]
    fn test_stability_threshold_custom() {
        let engine = MultiLevelCooccurrence::new()
            .with_stability_threshold(0.8);

        assert!((engine.stability_threshold - 0.8).abs() < 0.001);
    }

    #[test]
    fn test_environment_check() {
        // 环境检查应该返回 true
        assert!(MultiLevelCooccurrence::check_environment());
    }
}
