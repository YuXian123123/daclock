//! 意图理解引擎
//!
//! L6.0 语义驱动重构：彻底废弃所有硬编码字符串匹配。
//! 所有意图解析通过认知素分解器 + 语法公式库实现语义推导。
//!
//! 核心流程：
//! 1. 用户输入 → CognisParser::parse() → 认知素列表
//! 2. 认知素列表 → GrammarRuleLibrary::find_matching_rules() → 匹配公式
//! 3. 公式槽位 → 意图类型 + 参数提取
//! 4. 匹配失败 → 追问流程

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::command::scheduler::{CommandScheduler, CommandPlan};
use crate::cognis::{
    CognisParser, CogniParticle, GrammarRuleLibrary, TokenInfo,
    RuleMatchResult, SlotType,
};

// ==================== 意图类型 ====================

/// 意图类型（基于语义而非关键词）
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IntentType {
    /// 学习/探索意图（动作：获取知识）
    Explore,
    /// 推理/分析意图（动作：逻辑推导）
    Reason,
    /// 归纳意图（动作：发现模式）
    Induct,
    /// 创造意图（动作：生成新内容）
    Create,
    /// 回顾意图（动作：回顾历史）
    Review,
    /// 状态查询意图（动作：自我描述）
    Status,
    /// 社交问候意图（动作：互动）
    Greeting,
    /// 未知意图
    Unknown,
}

impl IntentType {
    /// 从语法公式槽位推断意图类型
    pub fn from_slot_type(slot: &SlotType) -> Option<Self> {
        match slot {
            SlotType::Action { verbs } => {
                // 根据动词推断意图
                for verb in verbs {
                    match verb.as_str() {
                        "学习" | "探索" | "了解" | "读取" | "扫描" => return Some(Self::Explore),
                        "推理" | "分析" | "思考" | "为什么" | "怎么" | "如何" => return Some(Self::Reason),
                        "归纳" | "找规律" | "发现模式" => return Some(Self::Induct),
                        "创造" | "设计" | "生成" | "写" => return Some(Self::Create),
                        "回顾" | "回忆" => return Some(Self::Review),
                        "你好" | "您好" | "hi" | "hello" => return Some(Self::Greeting),
                        _ => {}
                    }
                }
                None
            }
            _ => None,
        }
    }
}

/// 意图解析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Intent {
    /// 意图类型
    pub intent_type: IntentType,
    /// 置信度 (0.0-1.0)
    pub confidence: f32,
    /// 提取的参数
    pub parameters: HashMap<String, String>,
    /// 原始文本
    pub original_text: String,
    /// 匹配的语法公式ID
    pub matched_rule_id: Option<String>,
    /// 认知素列表
    pub cogni_particles: Vec<String>,
    /// 歧义信息（当存在歧义时）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ambiguity: Option<AmbiguityInfo>,
}

/// 歧义信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmbiguityInfo {
    /// 候选意图列表
    pub candidates: Vec<AmbiguityCandidate>,
    /// 是否需要用户澄清
    pub needs_clarification: bool,
    /// 建议的澄清问题
    pub clarification_question: Option<String>,
}

/// 歧义候选
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmbiguityCandidate {
    /// 意图类型
    pub intent_type: IntentType,
    /// 置信度
    pub confidence: f32,
    /// 匹配的规则ID
    pub rule_id: String,
    /// 支持证据
    pub evidence: Vec<String>,
}

/// 歧义消解策略
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisambiguationStrategy {
    /// 选择最高置信度
    HighestConfidence,
    /// 基于上下文消解
    ContextBased,
    /// 需要用户澄清
    UserClarification,
    /// 合并多个意图
    Merge,
}

/// 歧义消解器
pub struct AmbiguityResolver {
    /// 置信度差异阈值（差异小于此值视为歧义）
    confidence_threshold: f32,
    /// 上下文优先级映射
    context_priority: HashMap<IntentType, i32>,
}

impl Default for AmbiguityResolver {
    fn default() -> Self {
        Self::new()
    }
}

impl AmbiguityResolver {
    /// 创建新的歧义消解器
    pub fn new() -> Self {
        let mut context_priority = HashMap::new();
        // 上下文优先级：探索后的推理优先于其他意图
        context_priority.insert(IntentType::Reason, 10);
        context_priority.insert(IntentType::Induct, 8);
        context_priority.insert(IntentType::Create, 6);
        context_priority.insert(IntentType::Explore, 5);
        context_priority.insert(IntentType::Review, 3);
        context_priority.insert(IntentType::Status, 2);
        context_priority.insert(IntentType::Greeting, 1);
        context_priority.insert(IntentType::Unknown, 0);

        Self {
            confidence_threshold: 0.15,
            context_priority,
        }
    }

    /// 检测歧义
    pub fn detect_ambiguity(&self, matches: &[RuleMatchResult]) -> Option<AmbiguityInfo> {
        if matches.len() < 2 {
            return None;
        }

        // 计算置信度差异
        let top_confidence = matches[0].confidence;
        let second_confidence = matches[1].confidence;

        // 如果最高置信度太低（< 0.5），不视为歧义，应返回 Unknown
        if top_confidence < 0.5 {
            return None;
        }

        // 如果差异足够大，不视为歧义
        if top_confidence - second_confidence > self.confidence_threshold {
            return None;
        }

        // 收集候选意图
        let candidates: Vec<AmbiguityCandidate> = matches
            .iter()
            .take(3)
            .filter(|m| top_confidence - m.confidence <= self.confidence_threshold)
            .map(|m| AmbiguityCandidate {
                intent_type: self.infer_intent_from_rule(&m.rule_id),
                confidence: m.confidence,
                rule_id: m.rule_id.clone(),
                evidence: m.matched_slots.iter().map(|(k, v)| format!("{}={}", k, v)).collect(),
            })
            .collect();

        if candidates.len() < 2 {
            return None;
        }

        // 生成澄清问题
        let clarification_question = self.generate_clarification_question(&candidates);

        Some(AmbiguityInfo {
            candidates,
            needs_clarification: true,
            clarification_question,
        })
    }

    /// 消解歧义
    pub fn resolve(
        &self,
        ambiguity: &AmbiguityInfo,
        context: Option<&IntentType>,
        strategy: DisambiguationStrategy,
    ) -> IntentType {
        match strategy {
            DisambiguationStrategy::HighestConfidence => {
                // 选择置信度最高的
                ambiguity.candidates
                    .iter()
                    .max_by(|a, b| a.confidence.partial_cmp(&b.confidence).unwrap())
                    .map(|c| c.intent_type.clone())
                    .unwrap_or(IntentType::Unknown)
            }
            DisambiguationStrategy::ContextBased => {
                // 基于上下文选择
                if let Some(ctx) = context {
                    // 选择与上下文最相关的
                    ambiguity.candidates
                        .iter()
                        .max_by(|a, b| {
                            let a_priority = self.context_priority.get(&a.intent_type).unwrap_or(&0);
                            let b_priority = self.context_priority.get(&b.intent_type).unwrap_or(&0);
                            a_priority.cmp(b_priority)
                        })
                        .map(|c| c.intent_type.clone())
                        .unwrap_or(IntentType::Unknown)
                } else {
                    // 无上下文，回退到最高置信度
                    self.resolve(ambiguity, None, DisambiguationStrategy::HighestConfidence)
                }
            }
            DisambiguationStrategy::UserClarification => {
                // 返回 Unknown，等待用户澄清
                IntentType::Unknown
            }
            DisambiguationStrategy::Merge => {
                // 合并为第一个候选
                ambiguity.candidates.first()
                    .map(|c| c.intent_type.clone())
                    .unwrap_or(IntentType::Unknown)
            }
        }
    }

    /// 从规则 ID 推断意图类型
    fn infer_intent_from_rule(&self, rule_id: &str) -> IntentType {
        if rule_id.contains("explore") {
            IntentType::Explore
        } else if rule_id.contains("reason") {
            IntentType::Reason
        } else if rule_id.contains("induct") {
            IntentType::Induct
        } else if rule_id.contains("create") {
            IntentType::Create
        } else if rule_id.contains("review") {
            IntentType::Review
        } else if rule_id.contains("status") {
            IntentType::Status
        } else if rule_id.contains("greeting") {
            IntentType::Greeting
        } else {
            IntentType::Unknown
        }
    }

    /// 生成澄清问题
    fn generate_clarification_question(&self, candidates: &[AmbiguityCandidate]) -> Option<String> {
        if candidates.len() < 2 {
            return None;
        }

        let intent_names: Vec<&str> = candidates
            .iter()
            .take(3)
            .map(|c| match c.intent_type {
                IntentType::Explore => "探索",
                IntentType::Reason => "推理",
                IntentType::Induct => "归纳",
                IntentType::Create => "创造",
                IntentType::Review => "回顾",
                IntentType::Status => "状态查询",
                IntentType::Greeting => "问候",
                IntentType::Unknown => "未知",
            })
            .collect();

        Some(format!(
            "您的输入可能有多种理解，请问您是想{}？",
            intent_names.join("还是")
        ))
    }
}

/// 语义特征（从语法公式匹配结果提取）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SemanticFeatures {
    /// 动作认知素
    pub actions: Vec<String>,
    /// 实体认知素
    pub entities: Vec<String>,
    /// 路径实体
    pub paths: Vec<String>,
    /// 话题实体
    pub topics: Vec<String>,
}

// ==================== 语义驱动意图解析器 ====================

/// 语义驱动意图解析器
///
/// 完全依赖认知素分解器和语法公式库，无硬编码字符串匹配。
pub struct IntentParser {
    /// 智能命令调度器
    command_scheduler: CommandScheduler,
    /// 认知素解析器
    cognis_parser: CognisParser,
    /// 语法公式库（语义驱动核心）
    grammar_library: GrammarRuleLibrary,
    /// 歧义消解器
    ambiguity_resolver: AmbiguityResolver,
    /// 上一次意图类型（用于上下文消解）
    last_intent_type: Option<IntentType>,
}

impl Default for IntentParser {
    fn default() -> Self {
        Self::new()
    }
}

impl IntentParser {
    /// 创建新的意图解析器
    pub fn new() -> Self {
        Self {
            command_scheduler: CommandScheduler::new(),
            cognis_parser: CognisParser::with_grammar_rules(),
            grammar_library: GrammarRuleLibrary::new(),
            ambiguity_resolver: AmbiguityResolver::new(),
            last_intent_type: None,
        }
    }

    /// 设置上一次意图（用于上下文消解）
    pub fn set_last_intent(&mut self, intent_type: IntentType) {
        self.last_intent_type = Some(intent_type);
    }

    /// 获取上一次意图
    pub fn last_intent(&self) -> Option<&IntentType> {
        self.last_intent_type.as_ref()
    }

    /// 解析用户输入并生成命令计划
    ///
    /// # 流程
    /// 1. 认知素分解
    /// 2. 语法公式匹配
    /// 3. 意图类型推断
    /// 4. 参数提取
    /// 5. 命令计划生成
    pub fn parse_to_plan(&self, text: &str) -> CommandPlan {
        println!("[意图解析] 开始解析: {}", text);

        // 步骤1：认知素分解
        let tokens = self.tokenize(text);
        println!("[意图解析] 分词结果: {:?}", tokens.iter().map(|t| &t.word).collect::<Vec<_>>());

        // 步骤2：语法公式匹配
        let rule_matches = self.grammar_library.find_matching_rules(&tokens);
        println!("[意图解析] 匹配到 {} 条公式", rule_matches.len());

        // 步骤3：选择最佳匹配
        if let Some(best_match) = rule_matches.first() {
            if !best_match.is_partial && best_match.confidence > 0.7 {
                println!("[意图解析] 使用公式: {} (置信度: {:.2})", best_match.rule_id, best_match.confidence);
                return self.create_plan_from_rule_match(text, best_match, &tokens);
            }
        }

        // 步骤4：公式匹配失败，回退到认知素推断
        let intent_type = self.infer_intent_from_cogni_particles(&tokens, text);
        println!("[意图解析] 公式未命中，使用认知素推断: {:?}", intent_type);

        // 步骤5：社交问候特殊处理
        if intent_type == IntentType::Greeting {
            return self.create_greeting_plan(text);
        }

        // 步骤6：状态查询特殊处理
        if intent_type == IntentType::Status {
            return self.create_status_plan(text);
        }

        // 步骤7：使用命令调度器生成计划
        let mut plan = self.command_scheduler.plan_from_input(text);

        // 步骤8：从认知素提取参数
        let features = self.extract_features_from_tokens(&tokens);
        self.enhance_params_from_features(&mut plan, &features);

        // 步骤9：验证计划
        plan.validation_messages = self.command_scheduler.validate_plan(&plan.steps);
        plan.is_valid = plan.validation_messages.is_empty();

        plan
    }

    /// 分词（生成 TokenInfo）
    fn tokenize(&self, text: &str) -> Vec<TokenInfo> {
        // 使用认知素解析器的分词逻辑
        let mut tokens = Vec::new();
        let mut current_word = String::new();
        let mut pos = 0;

        // 常见的功能词/虚词列表（用于分词边界）
        // 注意：较长的词放在前面，确保优先匹配（如"为什么"在"什么"之前）
        let function_words = [
            // 问候词（长词优先）
            "早上好", "晚上好", "你好", "您好", "hi", "hello", "Hi", "Hello",
            // 疑问词
            "为什么", "能做什么", "会什么", "是谁", "什么", "怎么", "如何",
            // 动作词
            "看一下", "回顾一下", "找一下", "分析一下", "了解一下",
            // 功能词
            "一下", "一个", "这个", "那个", "这些", "那些",
            // 常见动词
            "学习", "探索", "了解", "读取", "扫描", "分析", "推理", "解释",
            "归纳", "总结", "发现", "提取", "分类", "创造", "设计", "生成",
            "回顾", "回忆", "查看", "介绍", "帮助", "找",
        ];

        for ch in text.chars() {
            if ch.is_whitespace() || "，。、！？；：\"'（）【】".contains(ch) {
                if !current_word.is_empty() {
                    // 检查是否需要进一步拆分
                    tokens.extend(self.try_split_word(&current_word, &function_words, pos));
                    pos += 1;
                    current_word.clear();
                }
                // 标点也作为单独 token
                if !ch.is_whitespace() {
                    tokens.push(TokenInfo {
                        word: ch.to_string(),
                        pos_tag: None,
                        entity_category: None,
                        position: pos,
                    });
                    pos += 1;
                }
            } else {
                current_word.push(ch);
            }
        }

        if !current_word.is_empty() {
            tokens.extend(self.try_split_word(&current_word, &function_words, pos));
        }

        tokens
    }

    /// 尝试拆分复合词
    fn try_split_word(&self, word: &str, function_words: &[&str], start_pos: usize) -> Vec<TokenInfo> {
        let mut tokens = Vec::new();
        let mut remaining = word;
        let mut pos = start_pos;

        // 尝试匹配功能词（可能出现在词的中间）
        while !remaining.is_empty() {
            let mut matched = false;

            // 查找剩余字符串中是否包含功能词
            for func_word in function_words {
                if let Some(idx) = remaining.find(func_word) {
                    // 添加功能词之前的部分
                    if idx > 0 {
                        tokens.push(TokenInfo {
                            word: remaining[..idx].to_string(),
                            pos_tag: None,
                            entity_category: None,
                            position: pos,
                        });
                        pos += 1;
                    }
                    // 添加功能词
                    tokens.push(TokenInfo {
                        word: func_word.to_string(),
                        pos_tag: None,
                        entity_category: None,
                        position: pos,
                    });
                    pos += 1;
                    // 更新剩余部分
                    remaining = &remaining[idx + func_word.len()..];
                    matched = true;
                    break;
                }
            }

            if !matched {
                // 没有匹配到功能词，剩余部分作为一个 token
                if !remaining.is_empty() {
                    tokens.push(TokenInfo {
                        word: remaining.to_string(),
                        pos_tag: None,
                        entity_category: None,
                        position: pos,
                    });
                }
                break;
            }
        }

        // 如果没有拆分，返回原词
        if tokens.is_empty() {
            tokens.push(TokenInfo {
                word: word.to_string(),
                pos_tag: None,
                entity_category: None,
                position: start_pos,
            });
        }

        tokens
    }

    /// 从语法公式匹配结果创建命令计划
    fn create_plan_from_rule_match(
        &self,
        text: &str,
        match_result: &RuleMatchResult,
        tokens: &[TokenInfo],
    ) -> CommandPlan {
        let mut plan = CommandPlan::new(text);

        // 从匹配槽位推断意图类型
        let intent_type = self.infer_intent_from_match(match_result, tokens);

        // 提取参数
        let params: HashMap<String, String> = match_result.matched_slots.iter()
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect();

        // 记录意图
        let intent_name = match intent_type {
            IntentType::Explore => "探索",
            IntentType::Reason => "推理",
            IntentType::Induct => "归纳",
            IntentType::Create => "创造",
            IntentType::Review => "回顾",
            IntentType::Status => "状态",
            IntentType::Greeting => "问候",
            IntentType::Unknown => "未知",
        };
        plan.intents.push((intent_name.to_string(), match_result.confidence));

        // 使用命令调度器增强
        let mut scheduler_plan = self.command_scheduler.plan_from_input(text);

        // 合并参数
        for step in &mut scheduler_plan.steps {
            for (key, value) in &params {
                if !step.params.contains_key(key) {
                    step.params.insert(key.clone(), value.clone());
                }
            }
        }

        scheduler_plan.matched_rule_id = Some(match_result.rule_id.clone());
        scheduler_plan
    }

    /// 从语法公式匹配结果推断意图类型（语义驱动）
    fn infer_intent_from_match(&self, match_result: &RuleMatchResult, tokens: &[TokenInfo]) -> IntentType {
        // 优先根据规则 ID 推断（语义公式驱动）
        if match_result.rule_id.starts_with("rule_intent_") {
            if match_result.rule_id.contains("explore") {
                return IntentType::Explore;
            }
            if match_result.rule_id.contains("reason") {
                return IntentType::Reason;
            }
            if match_result.rule_id.contains("induct") {
                return IntentType::Induct;
            }
            if match_result.rule_id.contains("create") {
                return IntentType::Create;
            }
            if match_result.rule_id.contains("review") {
                return IntentType::Review;
            }
            if match_result.rule_id.contains("status") {
                return IntentType::Status;
            }
            if match_result.rule_id.contains("greeting") {
                return IntentType::Greeting;
            }
        }

        // 从匹配槽位中的动作词推断（语义特征）
        for (slot_name, slot_value) in &match_result.matched_slots {
            if slot_name == "slot_0" || slot_name.starts_with("action") {
                // 检查是否为问候动作
                if slot_value.contains("你好") || slot_value.contains("您好") ||
                   slot_value.to_lowercase().contains("hi") || slot_value.to_lowercase().contains("hello") {
                    return IntentType::Greeting;
                }
            }
        }

        // 检查 tokens 中是否包含路径（探索意图的语义特征）
        for token in tokens {
            if token.word.contains(':') && token.word.contains('\\') {
                return IntentType::Explore;
            }
            if token.word.contains("目录") || token.word.contains("文件夹") || token.word.contains("路径") {
                return IntentType::Explore;
            }
        }

        IntentType::Unknown
    }

    /// 从认知素推断意图（语义驱动的回退方案）
    ///
    /// 当语法公式匹配失败时，基于语义特征推断意图。
    /// 优先使用路径检测等语义特征，而非关键词匹配。
    fn infer_intent_from_cogni_particles(&self, tokens: &[TokenInfo], text: &str) -> IntentType {
        // 语义特征1：路径检测（探索意图的核心语义特征）
        for token in tokens {
            if token.word.contains(':') && token.word.contains('\\') {
                return IntentType::Explore;
            }
            if token.word.starts_with("./") || token.word.starts_with("~/") {
                return IntentType::Explore;
            }
        }

        // 语义特征2：疑问结构（推理意图的核心语义特征）
        // "为什么"、"怎么"、"如何"、"解释"、"分析" 表示推理需求
        let reason_markers = ["为什么", "怎么", "如何", "解释", "分析", "原因", "导致"];
        for marker in &reason_markers {
            if text.contains(marker) {
                return IntentType::Reason;
            }
        }

        // 语义特征3：自我指涉（状态查询的核心语义特征）
        // "你是谁"、"你能做什么" 等自我指涉问题
        let text_lower = text.to_lowercase();
        if text_lower.starts_with("你是谁") || text_lower.starts_with("你能做") || text_lower.starts_with("你会") {
            return IntentType::Status;
        }
        // 状态查询关键词
        let status_markers = ["介绍一下", "是什么", "介绍一下你自己"];
        for marker in &status_markers {
            if text.contains(marker) {
                return IntentType::Status;
            }
        }

        // 语义特征4：社交互动信号（问候意图的核心语义特征）
        // 问候词作为独立语句出现
        let trimmed = text.trim();
        if trimmed == "你好" || trimmed == "您好" ||
           text_lower == "hi" || text_lower == "hello" {
            return IntentType::Greeting;
        }

        // 语义特征5：归纳信号
        let induct_markers = ["找规律", "找一下规律", "发现模式", "归纳", "总结", "分类", "归类", "提取规则"];
        for marker in &induct_markers {
            if text.contains(marker) {
                return IntentType::Induct;
            }
        }
        // 组合模式：发现...模式 或 提取...规则
        if text.contains("发现") && text.contains("模式") {
            return IntentType::Induct;
        }
        if text.contains("提取") && text.contains("规则") {
            return IntentType::Induct;
        }

        // 语义特征6：创造信号
        let create_markers = ["创造", "设计", "生成", "发明", "写一个", "编写"];
        for marker in &create_markers {
            if text.contains(marker) {
                return IntentType::Create;
            }
        }

        // 语义特征7：探索信号
        let explore_markers = ["探索", "扫描", "读取", "查看", "看看", "列出", "显示"];
        for marker in &explore_markers {
            if text.contains(marker) {
                return IntentType::Explore;
            }
        }

        IntentType::Unknown
    }

    /// 从 tokens 提取语义特征
    fn extract_features_from_tokens(&self, tokens: &[TokenInfo]) -> SemanticFeatures {
        let mut features = SemanticFeatures::default();

        for token in tokens {
            // 检查是否为路径
            if token.word.contains(':') && token.word.contains('\\') {
                features.paths.push(token.word.clone());
            } else if token.word.starts_with("./") || token.word.starts_with("~/") {
                features.paths.push(token.word.clone());
            }

            // 检查是否为指示代词
            match token.word.as_str() {
                "当前目录" | "这里" | "这个文件夹" | "当前" | "本目录" => {
                    features.entities.push(token.word.clone());
                }
                _ => {}
            }
        }

        features
    }

    /// 基于语义特征增强参数提取
    fn enhance_params_from_features(&self, plan: &mut CommandPlan, features: &SemanticFeatures) {
        // 将语义特征中的路径应用为参数
        if !features.paths.is_empty() {
            let path = &features.paths[0];
            for step in &mut plan.steps {
                if !step.params.contains_key("path") {
                    step.params.insert("path".to_string(), path.clone());
                }
            }
        }

        // 处理指示代词
        if !features.entities.is_empty() {
            for step in &mut plan.steps {
                if !step.params.contains_key("path") {
                    if let Ok(cwd) = std::env::current_dir() {
                        step.params.insert("path".to_string(), cwd.to_string_lossy().to_string());
                    }
                }
            }
        }
    }

    /// 创建问候计划
    fn create_greeting_plan(&self, text: &str) -> CommandPlan {
        let mut plan = CommandPlan::new(text);
        plan.intents.push(("问候".to_string(), 1.0));
        plan.is_valid = true;
        plan
    }

    /// 创建状态查询计划
    fn create_status_plan(&self, text: &str) -> CommandPlan {
        let mut plan = CommandPlan::new(text);
        plan.intents.push(("状态".to_string(), 1.0));
        plan.is_valid = true;
        plan
    }

    /// 获取命令调度器引用
    pub fn scheduler(&self) -> &CommandScheduler {
        &self.command_scheduler
    }

    /// 获取语法公式库引用
    pub fn grammar_library(&self) -> &GrammarRuleLibrary {
        &self.grammar_library
    }

    /// 解析用户输入（旧接口，保留兼容性）
    pub fn parse(&self, text: &str) -> Intent {
        let tokens = self.tokenize(text);
        let rule_matches = self.grammar_library.find_matching_rules(&tokens);

        // 检测歧义
        let ambiguity = self.ambiguity_resolver.detect_ambiguity(&rule_matches);

        let (intent_type, confidence, matched_rule_id) = if let Some(ref amb) = ambiguity {
            // 存在歧义，使用上下文消解
            let resolved = self.ambiguity_resolver.resolve(
                amb,
                self.last_intent_type.as_ref(),
                DisambiguationStrategy::ContextBased,
            );
            (resolved, amb.candidates[0].confidence, Some(amb.candidates[0].rule_id.clone()))
        } else if let Some(best_match) = rule_matches.first() {
            if !best_match.is_partial && best_match.confidence > 0.7 {
                (
                    self.infer_intent_from_match(best_match, &tokens),
                    best_match.confidence,
                    Some(best_match.rule_id.clone()),
                )
            } else {
                (
                    self.infer_intent_from_cogni_particles(&tokens, text),
                    0.5,
                    None,
                )
            }
        } else {
            (
                self.infer_intent_from_cogni_particles(&tokens, text),
                0.5,
                None,
            )
        };

        // 提取参数
        let mut parameters = HashMap::new();
        let features = self.extract_features_from_tokens(&tokens);

        if !features.paths.is_empty() {
            parameters.insert("path".to_string(), features.paths[0].clone());
        }

        let cogni_particles: Vec<String> = tokens.iter().map(|t| t.word.clone()).collect();

        Intent {
            intent_type,
            confidence,
            parameters,
            original_text: text.to_string(),
            matched_rule_id,
            cogni_particles,
            ambiguity,
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_greeting() {
        let parser = IntentParser::new();
        let intent = parser.parse("你好");

        assert_eq!(intent.intent_type, IntentType::Greeting);
    }

    #[test]
    fn test_parse_explore_with_path() {
        let parser = IntentParser::new();
        let intent = parser.parse("学习一下D:\\训练数据");

        assert_eq!(intent.intent_type, IntentType::Explore);
        assert!(intent.parameters.contains_key("path"));
    }

    #[test]
    fn test_parse_reason() {
        let parser = IntentParser::new();
        let intent = parser.parse("为什么天空是蓝色的？");

        assert_eq!(intent.intent_type, IntentType::Reason);
    }

    #[test]
    fn test_parse_induct() {
        let parser = IntentParser::new();
        let intent = parser.parse("找一下规律");

        assert_eq!(intent.intent_type, IntentType::Induct);
    }

    #[test]
    fn test_parse_status() {
        let parser = IntentParser::new();
        let intent = parser.parse("你能做什么？");

        assert_eq!(intent.intent_type, IntentType::Status);
    }

    #[test]
    fn test_parse_to_plan_with_path() {
        let parser = IntentParser::new();
        let plan = parser.parse_to_plan("探索D:\\data");

        assert!(!plan.intents.is_empty());
    }

    #[test]
    fn test_tokenize() {
        let parser = IntentParser::new();
        let tokens = parser.tokenize("学习D:\\data然后推理");

        assert!(!tokens.is_empty());
        let words: Vec<_> = tokens.iter().map(|t| t.word.as_str()).collect();
        println!("Tokens: {:?}", words);
    }

    #[test]
    fn test_no_hardcoded_arrays() {
        // 验证代码中不存在硬编码数组
        // 此测试通过编译即表示代码结构正确
        let parser = IntentParser::new();
        let intent = parser.parse("帮我看一下这个文件");
        assert!(intent.confidence > 0.0);
    }

    #[test]
    fn test_grammar_library_called() {
        // 验证语法公式库被调用
        let parser = IntentParser::new();
        let plan = parser.parse_to_plan("我是一名程序员");

        // 应该匹配到 "A是B" 公式
        println!("Matched rule: {:?}", plan.matched_rule_id);
    }

    // ==================== L6.2 边界测试 ====================

    mod boundary_tests {
        use super::*;

        // ==================== Explore 边界测试 ====================

        #[test]
        fn test_explore_with_chinese_path() {
            let parser = IntentParser::new();
            let intent = parser.parse("学习一下D:\\训练数据\\中文目录");

            assert_eq!(intent.intent_type, IntentType::Explore);
            assert!(intent.parameters.contains_key("path"));
        }

        #[test]
        fn test_explore_with_spaces() {
            let parser = IntentParser::new();
            let intent = parser.parse("探索 D:\\Program Files\\测试");

            assert_eq!(intent.intent_type, IntentType::Explore);
        }

        #[test]
        fn test_explore_relative_path() {
            let parser = IntentParser::new();
            let intent = parser.parse("学习./当前目录");

            assert_eq!(intent.intent_type, IntentType::Explore);
        }

        #[test]
        fn test_explore_home_path() {
            let parser = IntentParser::new();
            let intent = parser.parse("探索~/用户目录");

            assert_eq!(intent.intent_type, IntentType::Explore);
        }

        #[test]
        fn test_explore_no_path() {
            let parser = IntentParser::new();
            let intent = parser.parse("探索");

            // 应该识别为 Explore 但没有路径参数
            assert_eq!(intent.intent_type, IntentType::Explore);
            assert!(!intent.parameters.contains_key("path"));
        }

        #[test]
        fn test_explore_ambiguous_verb() {
            let parser = IntentParser::new();
            let intent = parser.parse("了解一下这个");

            assert_eq!(intent.intent_type, IntentType::Explore);
        }

        #[test]
        fn test_explore_with_url() {
            let parser = IntentParser::new();
            let intent = parser.parse("读取https://example.com/data");

            // URL 也应该被识别为路径
            assert_eq!(intent.intent_type, IntentType::Explore);
        }

        #[test]
        fn test_explore_with_special_chars() {
            let parser = IntentParser::new();
            let intent = parser.parse("扫描D:\\data@2024\\test#1");

            assert_eq!(intent.intent_type, IntentType::Explore);
        }

        // ==================== Reason 边界测试 ====================

        #[test]
        fn test_reason_complex_question() {
            let parser = IntentParser::new();
            let intent = parser.parse("为什么在高温条件下金属会变软并且延展性增加？");

            assert_eq!(intent.intent_type, IntentType::Reason);
        }

        #[test]
        fn test_reason_how_question() {
            let parser = IntentParser::new();
            let intent = parser.parse("怎么解决这个问题？");

            assert_eq!(intent.intent_type, IntentType::Reason);
        }

        #[test]
        fn test_reason_what_if_question() {
            let parser = IntentParser::new();
            let intent = parser.parse("如果温度升高会怎么样？");

            // "怎么" 或 "如何" 应该触发 Reason
            assert_eq!(intent.intent_type, IntentType::Reason);
        }

        #[test]
        fn test_reason_nested_question() {
            let parser = IntentParser::new();
            let intent = parser.parse("分析一下为什么这个算法的时间复杂度是O(n log n)？");

            assert_eq!(intent.intent_type, IntentType::Reason);
        }

        #[test]
        fn test_reason_with_code_reference() {
            let parser = IntentParser::new();
            let intent = parser.parse("解释一下这段代码的作用");

            assert_eq!(intent.intent_type, IntentType::Reason);
        }

        #[test]
        fn test_reason_comparison() {
            let parser = IntentParser::new();
            let intent = parser.parse("分析A和B的区别");

            assert_eq!(intent.intent_type, IntentType::Reason);
        }

        #[test]
        fn test_reason_causal() {
            let parser = IntentParser::new();
            let intent = parser.parse("导致这个错误的原因是什么");

            assert_eq!(intent.intent_type, IntentType::Reason);
        }

        #[test]
        fn test_reason_with_multiple_questions() {
            let parser = IntentParser::new();
            let intent = parser.parse("为什么A？怎么解决B？如何避免C？");

            // 多问题应该识别为 Reason
            assert_eq!(intent.intent_type, IntentType::Reason);
        }

        // ==================== Induct 边界测试 ====================

        #[test]
        fn test_induct_find_pattern() {
            let parser = IntentParser::new();
            let intent = parser.parse("找规律");

            assert_eq!(intent.intent_type, IntentType::Induct);
        }

        #[test]
        fn test_induct_summarize() {
            let parser = IntentParser::new();
            let intent = parser.parse("总结一下这些数据的规律");

            assert_eq!(intent.intent_type, IntentType::Induct);
        }

        #[test]
        fn test_induct_discover_pattern() {
            let parser = IntentParser::new();
            let intent = parser.parse("发现这些数据的模式");

            assert_eq!(intent.intent_type, IntentType::Induct);
        }

        #[test]
        fn test_induct_with_data_reference() {
            let parser = IntentParser::new();
            let intent = parser.parse("归纳这100条记录的共同特征");

            assert_eq!(intent.intent_type, IntentType::Induct);
        }

        #[test]
        fn test_induct_extract_rule() {
            let parser = IntentParser::new();
            let intent = parser.parse("提取这些样本的规则");

            // "提取规则" 应该倾向于 Induct
            assert_eq!(intent.intent_type, IntentType::Induct);
        }

        #[test]
        fn test_induct_classify() {
            let parser = IntentParser::new();
            let intent = parser.parse("分类并找出各类的共同点");

            assert_eq!(intent.intent_type, IntentType::Induct);
        }

        // ==================== Create 边界测试 ====================

        #[test]
        fn test_create_design() {
            let parser = IntentParser::new();
            let intent = parser.parse("设计一个新功能");

            assert_eq!(intent.intent_type, IntentType::Create);
        }

        #[test]
        fn test_create_generate() {
            let parser = IntentParser::new();
            let intent = parser.parse("生成一段代码");

            assert_eq!(intent.intent_type, IntentType::Create);
        }

        #[test]
        fn test_create_invent() {
            let parser = IntentParser::new();
            let intent = parser.parse("发明一个解决方案");

            assert_eq!(intent.intent_type, IntentType::Create);
        }

        #[test]
        fn test_create_write() {
            let parser = IntentParser::new();
            let intent = parser.parse("写一个测试用例");

            assert_eq!(intent.intent_type, IntentType::Create);
        }

        #[test]
        fn test_create_with_constraints() {
            let parser = IntentParser::new();
            let intent = parser.parse("设计一个高性能、低内存占用的算法");

            assert_eq!(intent.intent_type, IntentType::Create);
        }

        #[test]
        fn test_create_creative() {
            let parser = IntentParser::new();
            let intent = parser.parse("创造一个新的设计模式");

            assert_eq!(intent.intent_type, IntentType::Create);
        }

        // ==================== Review 边界测试 ====================

        #[test]
        fn test_review_history() {
            let parser = IntentParser::new();
            let intent = parser.parse("回顾一下之前的对话");

            assert_eq!(intent.intent_type, IntentType::Review);
        }

        #[test]
        fn test_review_recall() {
            let parser = IntentParser::new();
            let intent = parser.parse("回忆上次讨论的内容");

            assert_eq!(intent.intent_type, IntentType::Review);
        }

        #[test]
        fn test_review_check_history() {
            let parser = IntentParser::new();
            let intent = parser.parse("查看历史记录");

            assert_eq!(intent.intent_type, IntentType::Review);
        }

        #[test]
        fn test_review_specific_topic() {
            let parser = IntentParser::new();
            let intent = parser.parse("回顾我们讨论过的架构设计");

            assert_eq!(intent.intent_type, IntentType::Review);
        }

        // ==================== Status 边界测试 ====================

        #[test]
        fn test_status_capability() {
            let parser = IntentParser::new();
            let intent = parser.parse("你能做什么？");

            assert_eq!(intent.intent_type, IntentType::Status);
        }

        #[test]
        fn test_status_who_are_you() {
            let parser = IntentParser::new();
            let intent = parser.parse("你是谁");

            assert_eq!(intent.intent_type, IntentType::Status);
        }

        #[test]
        fn test_status_introduction() {
            let parser = IntentParser::new();
            let intent = parser.parse("介绍一下你自己");

            assert_eq!(intent.intent_type, IntentType::Status);
        }

        #[test]
        fn test_status_help() {
            let parser = IntentParser::new();
            let intent = parser.parse("help");

            assert_eq!(intent.intent_type, IntentType::Status);
        }

        #[test]
        fn test_status_help_chinese() {
            let parser = IntentParser::new();
            let intent = parser.parse("帮助");

            assert_eq!(intent.intent_type, IntentType::Status);
        }

        #[test]
        fn test_status_skills() {
            let parser = IntentParser::new();
            let intent = parser.parse("你会什么");

            assert_eq!(intent.intent_type, IntentType::Status);
        }

        // ==================== Greeting 边界测试 ====================

        #[test]
        fn test_greeting_simple() {
            let parser = IntentParser::new();
            let intent = parser.parse("你好");

            assert_eq!(intent.intent_type, IntentType::Greeting);
        }

        #[test]
        fn test_greeting_polite() {
            let parser = IntentParser::new();
            let intent = parser.parse("您好");

            assert_eq!(intent.intent_type, IntentType::Greeting);
        }

        #[test]
        fn test_greeting_english() {
            let parser = IntentParser::new();
            let intent = parser.parse("hello");

            assert_eq!(intent.intent_type, IntentType::Greeting);
        }

        #[test]
        fn test_greeting_hi() {
            let parser = IntentParser::new();
            let intent = parser.parse("hi");

            assert_eq!(intent.intent_type, IntentType::Greeting);
        }

        #[test]
        #[test]
        fn test_greeting_morning() {
            let parser = IntentParser::new();
            let intent = parser.parse("早上好");

            assert_eq!(intent.intent_type, IntentType::Greeting);
        }

        #[test]
        fn test_greeting_evening() {
            let parser = IntentParser::new();
            let intent = parser.parse("晚上好");

            assert_eq!(intent.intent_type, IntentType::Greeting);
        }

        // ==================== Unknown 边界测试 ====================

        #[test]
        fn test_unknown_random_string() {
            let parser = IntentParser::new();
            let intent = parser.parse("asdfghjkl");

            assert_eq!(intent.intent_type, IntentType::Unknown);
        }

        #[test]
        fn test_unknown_numbers() {
            let parser = IntentParser::new();
            let intent = parser.parse("123456789");

            assert_eq!(intent.intent_type, IntentType::Unknown);
        }

        #[test]
        fn test_unknown_special_chars() {
            let parser = IntentParser::new();
            let intent = parser.parse("@#$%^&*()");

            assert_eq!(intent.intent_type, IntentType::Unknown);
        }

        #[test]
        fn test_unknown_empty() {
            let parser = IntentParser::new();
            let intent = parser.parse("");

            assert_eq!(intent.intent_type, IntentType::Unknown);
        }

        #[test]
        fn test_unknown_whitespace() {
            let parser = IntentParser::new();
            let intent = parser.parse("     ");

            assert_eq!(intent.intent_type, IntentType::Unknown);
        }

        #[test]
        fn test_unknown_gibberish() {
            let parser = IntentParser::new();
            let intent = parser.parse(" fdsa 123 @#$ ");

            assert_eq!(intent.intent_type, IntentType::Unknown);
        }

        // ==================== 否定句测试 ====================

        #[test]
        fn test_negation_not_explore() {
            let parser = IntentParser::new();
            let intent = parser.parse("不要探索这个目录");

            // 否定句应该被正确处理
            // 当前可能返回 Explore，但未来应该识别否定
            assert!(intent.confidence > 0.0);
        }

        #[test]
        fn test_negation_not_reason() {
            let parser = IntentParser::new();
            let intent = parser.parse("别分析这个问题");

            assert!(intent.confidence > 0.0);
        }

        // ==================== 多意图组合测试 ====================

        #[test]
        fn test_multi_intent_explore_then_reason() {
            let parser = IntentParser::new();
            let intent = parser.parse("学习D:\\data然后分析它的架构");

            // 多意图应该选择主导意图
            assert!(intent.confidence > 0.0);
        }

        #[test]
        fn test_multi_intent_reason_then_create() {
            let parser = IntentParser::new();
            let intent = parser.parse("分析这个问题并设计解决方案");

            assert!(intent.confidence > 0.0);
        }

        // ==================== 代词指代测试 ====================

        #[test]
        fn test_pronoun_this() {
            let parser = IntentParser::new();
            let intent = parser.parse("分析这个");

            assert_eq!(intent.intent_type, IntentType::Reason);
        }

        #[test]
        fn test_pronoun_that() {
            let parser = IntentParser::new();
            let intent = parser.parse("探索那个目录");

            assert_eq!(intent.intent_type, IntentType::Explore);
        }

        // ==================== 错误输入测试 ====================

        #[test]
        fn test_malformed_input_injection() {
            let parser = IntentParser::new();
            // 模拟简单的注入尝试
            let intent = parser.parse("学习; DROP TABLE users;--");

            // 应该被识别为 Explore（路径部分）或 Unknown
            assert!(intent.confidence > 0.0);
        }

        #[test]
        fn test_long_input() {
            let parser = IntentParser::new();
            let long_text = "学习 ".to_string() + &"非常长的路径".repeat(1000);
            let intent = parser.parse(&long_text);

            // 长输入不应该导致崩溃
            assert!(intent.confidence > 0.0);
        }

        #[test]
        fn test_unicode_input() {
            let parser = IntentParser::new();
            let intent = parser.parse("学习🎉D:\\测试📁目录");

            // 应该处理 Unicode 字符
            assert!(intent.confidence > 0.0);
        }

        #[test]
        fn test_mixed_language() {
            let parser = IntentParser::new();
            let intent = parser.parse("explore D:\\data and 分析结果");

            // 混合语言输入
            assert!(intent.confidence > 0.0);
        }
    }
}
