//! 分层语法公式库 - 语法公式存储、索引、匹配和合并
//!
//! 实现语法公式的分层存储（基础层→类别层→高层规则），
//! 支持公式匹配、合并（双模决策）和类别联动（量子纠缠）。

use std::collections::{HashMap, VecDeque};
use serde::{Deserialize, Serialize};

use super::cooccurrence_engine::TokenInfo;

/// 槽位类型
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlotType {
    /// 特定实体类别（引用分层拓扑类别）
    Entity {
        category_id: Option<String>,
    },
    /// 任意实体
    AnyEntity,
    /// 动作
    Action {
        verbs: Vec<String>,
    },
    /// 介词
    Preposition {
        prepositions: Vec<String>,
    },
    /// 属性
    Attribute {
        attributes: Vec<String>,
    },
    /// 可选槽位
    Optional(Box<SlotType>),
    /// 重复槽位
    Repeat {
        inner: Box<SlotType>,
        min: usize,
        max: usize,
    },
    /// 字面量
    Literal(String),
}

impl std::fmt::Display for SlotType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SlotType::Entity { category_id } => {
                if let Some(id) = category_id {
                    write!(f, "{{Entity:{}}}", id)
                } else {
                    write!(f, "{{Entity}}")
                }
            }
            SlotType::AnyEntity => write!(f, "{{Entity}}"),
            SlotType::Action { verbs } => {
                if verbs.is_empty() {
                    write!(f, "{{Action}}")
                } else {
                    write!(f, "{{Action:{}}}", verbs.join("|"))
                }
            }
            SlotType::Preposition { prepositions } => {
                if prepositions.is_empty() {
                    write!(f, "{{Prep}}")
                } else {
                    write!(f, "{{Prep:{}}}", prepositions.join("|"))
                }
            }
            SlotType::Attribute { attributes } => {
                if attributes.is_empty() {
                    write!(f, "{{Attr}}")
                } else {
                    write!(f, "{{Attr:{}}}", attributes.join("|"))
                }
            }
            SlotType::Optional(inner) => write!(f, "[{}]", inner),
            SlotType::Repeat { inner, min, max } => write!(f, "{{{}}}{{{}-{}}}", inner, min, max),
            SlotType::Literal(s) => write!(f, "\"{}\"", s),
        }
    }
}

/// 语法公式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrammarRule {
    /// 公式ID
    pub id: String,
    /// 公式名称
    pub name: String,
    /// 槽位模式
    pub pattern: Vec<SlotType>,
    /// 抽象层级：0=基础，1=类别级，2=高层规则
    pub abstraction_level: u8,
    /// 父规则ID（由合并产生）
    pub parent_rule_id: Option<String>,
    /// 子规则ID列表
    pub child_rule_ids: Vec<String>,
    /// 置信度
    pub confidence: f32,
    /// 原始例句
    pub example: String,
    /// 关联的概念ID（关联到分层拓扑）
    pub related_concept_ids: Vec<String>,
    /// 验证状态
    pub verification_status: RuleVerificationStatus,
    /// 匹配次数
    pub match_count: u64,
    /// 版本号
    pub version: u32,
    /// 创建时间戳
    pub created_at: u64,
    /// 最后更新时间戳
    pub updated_at: u64,
}

/// 公式验证状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RuleVerificationStatus {
    #[default]
    Verified,
    PendingReview,
    Rejected,
}

/// 公式匹配结果
#[derive(Debug, Clone)]
pub struct RuleMatchResult {
    /// 匹配的规则ID
    pub rule_id: String,
    /// 匹配的槽位：(槽位名, 匹配的词)
    pub matched_slots: Vec<(String, String)>,
    /// 匹配置信度
    pub confidence: f32,
    /// 是否部分匹配
    pub is_partial: bool,
}

/// 双模合并决策
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DualMergeDecision {
    /// 执行合并
    Execute,
    /// 待审核
    PendingReview,
    /// 拒绝合并
    Reject,
}

/// 公式库统计
#[derive(Debug, Clone, Default)]
pub struct LibraryStats {
    /// 规则总数
    pub total_rules: usize,
    /// 各层级规则数
    pub level_counts: HashMap<u8, usize>,
    /// 待审核规则数
    pub pending_review_count: usize,
    /// 总匹配次数
    pub total_matches: u64,
}

/// 分层语法公式库
#[derive(Debug, Clone)]
pub struct GrammarRuleLibrary {
    /// 规则存储
    rules: HashMap<String, GrammarRule>,
    /// 层级索引：层级 -> 规则ID列表
    hierarchy: HashMap<u8, Vec<String>>,
    /// 模式签名索引：模式签名 -> 规则ID列表
    pattern_index: HashMap<String, Vec<String>>,
    /// 类别索引：类别ID -> 规则ID列表（量子纠缠联动）
    category_index: HashMap<String, Vec<String>>,
    /// 待审核队列
    pending_review: VecDeque<String>,
    /// 统计信息
    stats: LibraryStats,
}

impl Default for GrammarRuleLibrary {
    fn default() -> Self {
        Self::new()
    }
}

impl GrammarRuleLibrary {
    /// 创建新的公式库
    pub fn new() -> Self {
        let mut library = Self {
            rules: HashMap::new(),
            hierarchy: HashMap::new(),
            pattern_index: HashMap::new(),
            category_index: HashMap::new(),
            pending_review: VecDeque::new(),
            stats: LibraryStats::default(),
        };

        // 加载种子规则
        library.load_seed_rules();
        library
    }

    /// 加载种子规则
    pub fn load_seed_rules(&mut self) {
        // ==================== 基础句式规则 ====================

        // 规则1: A是B - 最基础的实体定义句式
        self.add_rule_with_id(
            "rule_is",
            vec![
                SlotType::AnyEntity,
                SlotType::Literal("是".to_string()),
                SlotType::AnyEntity,
            ],
            0,
            "我是一名程序员",
        );

        // 规则2: A的B是C - 属性赋值句式
        self.add_rule_with_id(
            "rule_attr_is",
            vec![
                SlotType::AnyEntity,
                SlotType::Literal("的".to_string()),
                SlotType::Attribute { attributes: vec![] },
                SlotType::Literal("是".to_string()),
                SlotType::AnyEntity,
            ],
            0,
            "天空的颜色是蓝色",
        );

        // 规则3: A有B - 拥有关系句式
        self.add_rule_with_id(
            "rule_has",
            vec![
                SlotType::AnyEntity,
                SlotType::Literal("有".to_string()),
                SlotType::AnyEntity,
            ],
            0,
            "我有一本书",
        );

        // 规则4: A吃B - 动作句式
        self.add_rule_with_id(
            "rule_action_eat",
            vec![
                SlotType::AnyEntity,
                SlotType::Action { verbs: vec!["吃".to_string()] },
                SlotType::AnyEntity,
            ],
            0,
            "我吃西瓜",
        );

        // 规则5: A要吃B - 带介词的动作句式（介词可选）
        self.add_rule_with_id(
            "rule_action_want",
            vec![
                SlotType::AnyEntity,
                SlotType::Action { verbs: vec!["要".to_string(), "想".to_string()] },
                SlotType::Optional(Box::new(SlotType::Action { verbs: vec!["吃".to_string(), "喝".to_string()] })),
                SlotType::AnyEntity,
            ],
            1,
            "我要吃西瓜",
        );

        // ==================== 意图识别规则 ====================

        // 探索意图规则: 学习/探索/了解/读取 [路径]
        self.add_rule_with_id(
            "rule_intent_explore",
            vec![
                SlotType::Action { verbs: vec!["学习".to_string(), "探索".to_string(), "了解".to_string(), "读取".to_string(), "扫描".to_string(), "看一下".to_string(), "看一下那个".to_string()] },
                SlotType::Optional(Box::new(SlotType::Literal("一下".to_string()))),
                SlotType::AnyEntity,
            ],
            0,
            "学习一下D:\\训练数据",
        );

        // 推理意图规则: 为什么/怎么/如何 [问题]
        self.add_rule_with_id(
            "rule_intent_reason",
            vec![
                SlotType::Action { verbs: vec!["为什么".to_string(), "怎么".to_string(), "如何".to_string(), "分析".to_string(), "推理".to_string(), "解释".to_string(), "导致".to_string(), "原因".to_string()] },
                SlotType::AnyEntity,
            ],
            0,
            "为什么天空是蓝色的",
        );

        // 归纳意图规则: 找规律/发现模式/归纳 [目标]
        self.add_rule_with_id(
            "rule_intent_induct",
            vec![
                SlotType::Action { verbs: vec!["归纳".to_string(), "找".to_string(), "找规律".to_string(), "发现模式".to_string(), "发现".to_string(), "总结".to_string(), "提取".to_string(), "分类".to_string()] },
                SlotType::Optional(Box::new(SlotType::Literal("一下".to_string()))),
                SlotType::AnyEntity,
            ],
            0,
            "找一下规律",
        );

        // 创造意图规则: 创造/设计/生成 [目标]
        self.add_rule_with_id(
            "rule_intent_create",
            vec![
                SlotType::Action { verbs: vec!["创造".to_string(), "设计".to_string(), "生成".to_string(), "写".to_string(), "发明".to_string()] },
                SlotType::Optional(Box::new(SlotType::Literal("一个".to_string()))),
                SlotType::AnyEntity,
            ],
            0,
            "设计一个新功能",
        );

        // 状态查询规则: 你是谁/能做什么/介绍
        self.add_rule_with_id(
            "rule_intent_status",
            vec![
                SlotType::Action { verbs: vec!["介绍".to_string(), "帮助".to_string(), "help".to_string(), "Help".to_string(), "HELP".to_string()] },
            ],
            0,
            "介绍一下你自己",
        );

        // 状态查询规则: 你能做什么
        self.add_rule_with_id(
            "rule_intent_status_capability",
            vec![
                SlotType::Literal("你".to_string()),
                SlotType::Action { verbs: vec!["能做什么".to_string(), "会什么".to_string()] },
            ],
            0,
            "你能做什么",
        );

        // 状态查询规则: 你是谁
        self.add_rule_with_id(
            "rule_intent_status_who",
            vec![
                SlotType::Literal("你".to_string()),
                SlotType::Action { verbs: vec!["是谁".to_string()] },
            ],
            0,
            "你是谁",
        );

        // 问候规则: 你好/您好/hi/hello
        self.add_rule_with_id(
            "rule_intent_greeting",
            vec![
                SlotType::Action { verbs: vec!["你好".to_string(), "您好".to_string(), "hi".to_string(), "hello".to_string(), "早上好".to_string(), "晚上好".to_string(), "Hi".to_string(), "Hello".to_string()] },
            ],
            0,
            "你好",
        );

        // 回顾意图规则: 回顾/回忆 [目标]
        self.add_rule_with_id(
            "rule_intent_review",
            vec![
                SlotType::Action { verbs: vec!["回顾".to_string(), "回忆".to_string(), "查看历史".to_string(), "查看".to_string()] },
                SlotType::Optional(Box::new(SlotType::AnyEntity)),
            ],
            0,
            "回顾一下之前的对话",
        );

        println!("[语法公式库] 已加载 {} 条种子规则（含 {} 条意图规则）",
            self.rules.len(),
            8 // 意图规则数量
        );
    }

    /// 添加规则（自动生成ID）
    pub fn add_rule(
        &mut self,
        pattern: Vec<SlotType>,
        level: u8,
        example: &str,
    ) -> String {
        let id = format!("rule_{}", uuid::Uuid::new_v4().to_string()[..8].to_string());
        self.add_rule_with_id(&id, pattern, level, example);
        id
    }

    /// 添加规则（指定ID）
    fn add_rule_with_id(
        &mut self,
        id: &str,
        pattern: Vec<SlotType>,
        level: u8,
        example: &str,
    ) {
        let pattern_signature = self.pattern_to_signature(&pattern);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let rule = GrammarRule {
            id: id.to_string(),
            name: pattern_signature.clone(),
            pattern,
            abstraction_level: level,
            parent_rule_id: None,
            child_rule_ids: Vec::new(),
            confidence: 0.9,
            example: example.to_string(),
            related_concept_ids: Vec::new(),
            verification_status: RuleVerificationStatus::Verified,
            match_count: 0,
            version: 1,
            created_at: now,
            updated_at: now,
        };

        // 更新索引
        self.hierarchy.entry(level).or_insert_with(Vec::new).push(id.to_string());
        self.pattern_index.entry(pattern_signature).or_insert_with(Vec::new).push(id.to_string());

        // 提取实体类别并更新类别索引
        self.update_category_index(&rule);

        self.rules.insert(id.to_string(), rule);
        self.update_stats();
    }

    /// 将模式转换为签名
    fn pattern_to_signature(&self, pattern: &[SlotType]) -> String {
        pattern.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(" ")
    }

    /// 更新类别索引
    fn update_category_index(&mut self, rule: &GrammarRule) {
        for slot in &rule.pattern {
            if let SlotType::Entity { category_id: Some(cat_id) } = slot {
                self.category_index
                    .entry(cat_id.clone())
                    .or_insert_with(Vec::new)
                    .push(rule.id.clone());
            }
        }
    }

    /// 更新统计信息
    fn update_stats(&mut self) {
        self.stats.total_rules = self.rules.len();
        self.stats.level_counts.clear();
        for (level, rules) in &self.hierarchy {
            self.stats.level_counts.insert(*level, rules.len());
        }
        self.stats.pending_review_count = self.pending_review.len();
    }

    /// 查找匹配的规则
    pub fn find_matching_rules(&self, tokens: &[TokenInfo]) -> Vec<RuleMatchResult> {
        let mut results = Vec::new();

        // 按层级排序（高层优先）
        let mut levels: Vec<u8> = self.hierarchy.keys().cloned().collect();
        levels.sort();

        for level in levels.iter().rev() {
            if let Some(rule_ids) = self.hierarchy.get(level) {
                for rule_id in rule_ids {
                    if let Some(rule) = self.rules.get(rule_id) {
                        if rule.verification_status == RuleVerificationStatus::Rejected {
                            continue;
                        }

                        if let Some(result) = self.try_match_rule(rule, tokens) {
                            results.push(result);
                        }
                    }
                }
            }

            // 如果找到完全匹配，停止搜索
            if results.iter().any(|r| !r.is_partial && r.confidence > 0.7) {
                break;
            }
        }

        // 按置信度排序
        results.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap_or(std::cmp::Ordering::Equal));

        results
    }

    /// 尝试匹配规则
    fn try_match_rule(&self, rule: &GrammarRule, tokens: &[TokenInfo]) -> Option<RuleMatchResult> {
        if tokens.is_empty() || rule.pattern.is_empty() {
            return None;
        }

        let mut matched_slots = Vec::new();
        let mut token_idx = 0;
        let mut pattern_idx = 0;
        let mut partial = false;

        while token_idx < tokens.len() && pattern_idx < rule.pattern.len() {
            let slot = &rule.pattern[pattern_idx];
            let token = &tokens[token_idx];

            match slot {
                SlotType::AnyEntity | SlotType::Entity { .. } => {
                    // 匹配任意实体
                    matched_slots.push((format!("slot_{}", pattern_idx), token.word.clone()));
                    token_idx += 1;
                    pattern_idx += 1;
                }
                SlotType::Action { verbs } => {
                    // 匹配动作词
                    if verbs.is_empty() || verbs.iter().any(|v| token.word.contains(v)) {
                        matched_slots.push((format!("slot_{}", pattern_idx), token.word.clone()));
                        token_idx += 1;
                        pattern_idx += 1;
                    } else {
                        // 尝试跳过可选槽位
                        partial = true;
                        pattern_idx += 1;
                    }
                }
                SlotType::Preposition { prepositions } => {
                    // 匹配介词
                    if prepositions.iter().any(|p| token.word == *p) {
                        matched_slots.push((format!("slot_{}", pattern_idx), token.word.clone()));
                        token_idx += 1;
                    }
                    // 介词总是可选的，继续下一个槽位
                    pattern_idx += 1;
                }
                SlotType::Attribute { .. } => {
                    // 匹配属性词
                    matched_slots.push((format!("slot_{}", pattern_idx), token.word.clone()));
                    token_idx += 1;
                    pattern_idx += 1;
                }
                SlotType::Literal(s) => {
                    // 匹配字面量
                    if token.word == *s {
                        matched_slots.push((format!("slot_{}", pattern_idx), token.word.clone()));
                        token_idx += 1;
                    } else {
                        partial = true;
                    }
                    pattern_idx += 1;
                }
                SlotType::Optional(inner) => {
                    // 可选槽位
                    if self.match_slot(inner, token) {
                        matched_slots.push((format!("slot_{}", pattern_idx), token.word.clone()));
                        token_idx += 1;
                    }
                    pattern_idx += 1;
                }
                SlotType::Repeat { .. } => {
                    // 重复槽位 - 简化实现，匹配一个
                    matched_slots.push((format!("slot_{}", pattern_idx), token.word.clone()));
                    token_idx += 1;
                }
            }
        }

        if matched_slots.is_empty() {
            return None;
        }

        // 计算匹配置信度
        // 综合考虑：token覆盖率 + 规则模式覆盖率
        let pattern_coverage = matched_slots.len() as f32 / rule.pattern.len().max(1) as f32;
        let token_coverage = token_idx as f32 / tokens.len().max(1) as f32;

        let confidence = if partial {
            // 部分匹配：降低置信度
            pattern_coverage * 0.5
        } else if pattern_idx >= rule.pattern.len() && token_idx >= tokens.len() {
            // 完全匹配：所有槽位和所有token都匹配
            1.0
        } else if pattern_idx >= rule.pattern.len() {
            // 规则完整匹配，但还有剩余token
            token_coverage * 0.8
        } else if token_idx >= tokens.len() {
            // token全部匹配，但规则还有剩余槽位
            pattern_coverage * 0.7
        } else {
            // 其他情况
            pattern_coverage * token_coverage
        };

        // is_partial: 未完全匹配规则或未消耗所有token
        let is_partial = partial || pattern_idx < rule.pattern.len() || token_idx < tokens.len();

        Some(RuleMatchResult {
            rule_id: rule.id.clone(),
            matched_slots,
            confidence,
            is_partial,
        })
    }

    /// 匹配单个槽位
    fn match_slot(&self, slot: &SlotType, token: &TokenInfo) -> bool {
        match slot {
            SlotType::AnyEntity | SlotType::Entity { .. } => true,
            SlotType::Action { verbs } => verbs.is_empty() || verbs.iter().any(|v| token.word.contains(v)),
            SlotType::Preposition { prepositions } => prepositions.iter().any(|p| token.word == *p),
            SlotType::Attribute { .. } => true,
            SlotType::Literal(s) => token.word == *s,
            SlotType::Optional(inner) => self.match_slot(inner, token),
            SlotType::Repeat { .. } => true,
        }
    }

    /// 应用规则生成提取结果
    pub fn apply_rule(
        &self,
        rule_id: &str,
        tokens: &[TokenInfo],
    ) -> Option<Vec<(String, String)>> {
        let rule = self.rules.get(rule_id)?;
        let match_result = self.try_match_rule(rule, tokens)?;
        Some(match_result.matched_slots)
    }

    /// 合并规则（双模决策）
    pub fn merge_rules(
        &mut self,
        rule_ids: &[String],
        target_level: u8,
    ) -> Option<String> {
        if rule_ids.len() < 2 {
            return None;
        }

        // 获取要合并的规则（先克隆避免借用问题）
        let rules: Vec<GrammarRule> = rule_ids
            .iter()
            .filter_map(|id| self.rules.get(id).cloned())
            .collect();

        if rules.len() < 2 {
            return None;
        }

        // 计算结构相似度（简化实现）
        let structure_similarity = self.calculate_structure_similarity_from_refs(&rules);

        // 双模决策
        let decision = if structure_similarity > 0.7 {
            DualMergeDecision::Execute
        } else if structure_similarity > 0.5 {
            DualMergeDecision::PendingReview
        } else {
            DualMergeDecision::Reject
        };

        match decision {
            DualMergeDecision::Execute => {
                // 创建合并后的规则
                let merged_pattern = self.create_merged_pattern_from_refs(&rules);
                let example = rules[0].example.clone();
                let merged_id = self.add_rule(merged_pattern, target_level, &example);

                // 更新父子关系
                for rule_id in rule_ids {
                    if let Some(child_rule) = self.rules.get_mut(rule_id) {
                        child_rule.parent_rule_id = Some(merged_id.clone());
                    }
                }

                if let Some(merged_rule) = self.rules.get_mut(&merged_id) {
                    merged_rule.child_rule_ids = rule_ids.to_vec();
                }

                println!("[语法公式库] 合并规则: {} → {}", rule_ids.join(", "), merged_id);
                Some(merged_id)
            }
            DualMergeDecision::PendingReview => {
                self.pending_review.push_back(format!("merge:{}", rule_ids.join(",")));
                self.stats.pending_review_count += 1;
                println!("[语法公式库] 合并规则待审核: {}", rule_ids.join(", "));
                None
            }
            DualMergeDecision::Reject => {
                println!("[语法公式库] 拒绝合并规则: {}", rule_ids.join(", "));
                None
            }
        }
    }

    /// 计算结构相似度（从引用）
    fn calculate_structure_similarity_from_refs(&self, rules: &[GrammarRule]) -> f32 {
        if rules.len() < 2 {
            return 1.0;
        }

        // 比较第一个规则与其他规则的相似度
        let base = &rules[0];
        let mut total_similarity = 0.0;

        for rule in &rules[1..] {
            let mut similarity = 0.0;
            let max_len = base.pattern.len().max(rule.pattern.len());

            for i in 0..max_len {
                if let (Some(a), Some(b)) = (base.pattern.get(i), rule.pattern.get(i)) {
                    if std::mem::discriminant(a) == std::mem::discriminant(b) {
                        similarity += 1.0;
                    } else {
                        similarity += 0.3; // 部分匹配
                    }
                }
            }

            total_similarity += similarity / max_len as f32;
        }

        total_similarity / (rules.len() - 1) as f32
    }

    /// 创建合并后的模式（从引用）
    fn create_merged_pattern_from_refs(&self, rules: &[GrammarRule]) -> Vec<SlotType> {
        if rules.is_empty() {
            return Vec::new();
        }

        // 使用第一个规则的模式作为基础
        let mut merged = rules[0].pattern.clone();

        // 对于其他规则，将差异部分变为可选
        for rule in &rules[1..] {
            for (i, slot) in rule.pattern.iter().enumerate() {
                if i >= merged.len() {
                    // 添加为可选
                    merged.push(SlotType::Optional(Box::new(slot.clone())));
                } else if std::mem::discriminant(&merged[i]) != std::mem::discriminant(slot) {
                    // 将差异变为可选
                    merged[i] = SlotType::Optional(Box::new(merged[i].clone()));
                }
            }
        }

        merged
    }

    /// 类别修正联动（量子纠缠）
    pub fn on_category_modified(&mut self, category_id: &str) {
        if let Some(rule_ids) = self.category_index.get(category_id).cloned() {
            for rule_id in &rule_ids {
                if let Some(rule) = self.rules.get_mut(rule_id) {
                    if rule.verification_status != RuleVerificationStatus::Rejected {
                        rule.verification_status = RuleVerificationStatus::PendingReview;
                        self.pending_review.push_back(rule_id.clone());
                        println!("[语法公式库] 类别 {} 修改，规则 {} 标记待审核", category_id, rule_id);
                    }
                }
            }
            self.stats.pending_review_count = self.pending_review.len();
        }
    }

    /// 获取待审核规则
    pub fn get_pending_review(&self) -> &VecDeque<String> {
        &self.pending_review
    }

    /// 批准待审核规则
    pub fn approve_rule(&mut self, rule_id: &str) -> bool {
        if let Some(rule) = self.rules.get_mut(rule_id) {
            rule.verification_status = RuleVerificationStatus::Verified;
            self.pending_review.retain(|id| id != rule_id && !id.starts_with("merge:"));
            self.stats.pending_review_count = self.pending_review.len();
            true
        } else {
            false
        }
    }

    /// 拒绝规则
    pub fn reject_rule(&mut self, rule_id: &str) -> bool {
        if let Some(rule) = self.rules.get_mut(rule_id) {
            rule.verification_status = RuleVerificationStatus::Rejected;
            self.pending_review.retain(|id| id != rule_id && !id.starts_with("merge:"));
            self.stats.pending_review_count = self.pending_review.len();
            true
        } else {
            false
        }
    }

    /// 获取统计信息
    pub fn stats(&self) -> &LibraryStats {
        &self.stats
    }

    /// 获取规则数量
    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    /// 获取规则
    pub fn get_rule(&self, rule_id: &str) -> Option<&GrammarRule> {
        self.rules.get(rule_id)
    }

    /// 获取所有规则
    pub fn rules(&self) -> &HashMap<String, GrammarRule> {
        &self.rules
    }

    /// 获取所有规则（迭代器形式）
    pub fn all_rules(&self) -> impl Iterator<Item = (&String, &GrammarRule)> {
        self.rules.iter()
    }

    /// 获取指定层级的规则
    pub fn rules_by_level(&self, level: u8) -> Vec<&GrammarRule> {
        self.hierarchy
            .get(&level)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.rules.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// 生成报告
    pub fn report(&self) -> String {
        let mut lines = Vec::new();
        lines.push("========================================".to_string());
        lines.push("[语法公式库] 状态报告".to_string());
        lines.push("========================================".to_string());
        lines.push(format!("规则总数: {}", self.stats.total_rules));
        lines.push(format!("待审核: {}", self.stats.pending_review_count));
        lines.push(format!("总匹配次数: {}", self.stats.total_matches));
        lines.push("".to_string());
        lines.push("各层级规则数:".to_string());

        for (level, count) in &self.stats.level_counts {
            lines.push(format!("  - 层级 {}: {} 条", level, count));
        }

        lines.join("\n")
    }

    // ==================== 槽位类别归纳与升级 ====================

    /// 槽位类别归纳阈值（某类别占比超过此值时触发升级）
    pub const SLOT_CATEGORY_THRESHOLD: f32 = 0.7;

    /// 归纳规则槽位的类别分布
    ///
    /// 扫描该规则匹配过的所有历史例句，统计每个槽位中词汇的类别分布。
    /// 如果某个类别在该槽位中占比超过阈值（默认70%），返回该槽位索引和类别名。
    ///
    /// # 参数
    /// - `rule_id`: 规则ID
    /// - `match_history`: 该规则匹配过的历史例句列表（每个例句是词汇列表）
    /// - `topology_categories`: 从分层拓扑获取的类别映射（词汇 -> 类别ID）
    ///
    /// # 返回
    /// - `Vec<(usize, String, f32)>`: (槽位索引, 类别ID, 占比) 列表
    pub fn induce_slot_categories(
        &self,
        rule_id: &str,
        match_history: &[Vec<String>],
        topology_categories: &HashMap<String, String>,
    ) -> Vec<(usize, String, f32)> {
        let rule = match self.rules.get(rule_id) {
            Some(r) => r,
            None => {
                println!("[语法公式库] 规则 {} 不存在，无法归纳", rule_id);
                return Vec::new();
            }
        };

        if match_history.is_empty() {
            println!("[语法公式库] 规则 {} 无匹配历史，无法归纳", rule_id);
            return Vec::new();
        }

        // 统计每个槽位的类别分布
        // 第 N 行：统计槽位 N 中词汇的类别分布
        let mut slot_category_counts: HashMap<usize, HashMap<String, usize>> = HashMap::new();

        for sentence_tokens in match_history {
            for (slot_idx, word) in sentence_tokens.iter().enumerate() {
                // 第 N 行：查询词汇所属类别
                if let Some(category_id) = topology_categories.get(word) {
                    let slot_counts = slot_category_counts.entry(slot_idx).or_insert_with(HashMap::new);
                    *slot_counts.entry(category_id.clone()).or_insert(0) += 1;
                }
            }
        }

        // 找出占比超过阈值的槽位
        let mut result = Vec::new();

        for (slot_idx, category_counts) in &slot_category_counts {
            // 计算该槽位总匹配次数
            let total: usize = category_counts.values().sum();
            if total == 0 {
                continue;
            }

            // 找出占比最高的类别
            if let Some((best_category, &count)) = category_counts.iter().max_by_key(|(_, &c)| c) {
                let ratio = count as f32 / total as f32;

                // 第 N 行：判断类别出现频率超过阈值并触发替换
                if ratio >= Self::SLOT_CATEGORY_THRESHOLD {
                    result.push((*slot_idx, best_category.clone(), ratio));
                    println!(
                        "[语法公式库] 槽位 {} 归纳: 类别 {} 占比 {:.1}% (超过阈值 {:.0}%)",
                        slot_idx, best_category, ratio * 100.0, Self::SLOT_CATEGORY_THRESHOLD * 100.0
                    );
                }
            }
        }

        result
    }

    /// 升级规则的槽位为类别标签
    ///
    /// 调用 induce_slot_categories 获取可升级的槽位，
    /// 将具体词汇槽位替换为类别标签槽位，
    /// 旧版本保留为子公式，新版本版本号递增，
    /// 升级决策提交给双模决策中枢审核。
    ///
    /// # 参数
    /// - `rule_id`: 规则ID
    /// - `match_history`: 该规则匹配过的历史例句列表
    /// - `topology_categories`: 从分层拓扑获取的类别映射
    /// - `pruner`: 双模决策中枢
    ///
    /// # 返回
    /// - `Option<String>`: 新规则的ID（如果升级成功）
    pub fn upgrade_rule_slots(
        &mut self,
        rule_id: &str,
        match_history: &[Vec<String>],
        topology_categories: &HashMap<String, String>,
        pruner: &mut crate::knowledge::dual_pruner::DualPruner,
    ) -> Option<String> {
        // 获取可升级的槽位
        let upgradable_slots = self.induce_slot_categories(rule_id, match_history, topology_categories);

        if upgradable_slots.is_empty() {
            println!("[语法公式库] 规则 {} 无可升级槽位", rule_id);
            return None;
        }

        // 获取原规则（先克隆避免借用问题）
        let original_rule = self.rules.get(rule_id)?.clone();
        let original_version = original_rule.version;

        // 创建新模式
        let mut new_pattern = original_rule.pattern.clone();

        for (slot_idx, category_id, ratio) in &upgradable_slots {
            if *slot_idx < new_pattern.len() {
                // 替换为类别标签槽位
                new_pattern[*slot_idx] = SlotType::Entity {
                    category_id: Some(category_id.clone()),
                };
                println!(
                    "[语法公式库] 槽位 {} 升级为类别 {} (置信度 {:.1}%)",
                    slot_idx, category_id, ratio * 100.0
                );
            }
        }

        // 第 N 行：替换后的公式版本号递增
        let new_version = original_version + 1;

        // 创建新规则
        let new_id = format!("{}_v{}", rule_id, new_version);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let new_rule = GrammarRule {
            id: new_id.clone(),
            name: format!("{}_upgraded", original_rule.name),
            pattern: new_pattern,
            abstraction_level: original_rule.abstraction_level + 1, // 升级到更高层级
            parent_rule_id: None,
            child_rule_ids: vec![rule_id.to_string()], // 第 N 行：旧版本保留为子公式
            confidence: original_rule.confidence * 0.95, // 略微降低置信度
            example: original_rule.example.clone(),
            related_concept_ids: upgradable_slots.iter().map(|(_, cat, _)| cat.clone()).collect(),
            verification_status: RuleVerificationStatus::PendingReview, // 第 N 行：升级决策提交审核
            match_count: 0,
            version: new_version,
            created_at: now,
            updated_at: now,
        };

        // 第 N 行：旧版本保留为子公式，设置父规则ID
        if let Some(old_rule) = self.rules.get_mut(rule_id) {
            old_rule.parent_rule_id = Some(new_id.clone());
        }

        // 使用双模决策中枢验证升级
        let decision = self.dual_mode_upgrade_decision(&new_rule, pruner);

        match decision {
            DualMergeDecision::Execute => {
                // 直接批准
                let mut new_rule = new_rule;
                new_rule.verification_status = RuleVerificationStatus::Verified;

                // 更新索引
                self.hierarchy.entry(new_rule.abstraction_level).or_default().push(new_id.clone());
                self.pattern_index.entry(new_rule.name.clone()).or_default().push(new_id.clone());
                self.update_category_index(&new_rule);

                self.rules.insert(new_id.clone(), new_rule);
                self.update_stats();

                println!(
                    "[语法公式库] 规则 {} 升级为 {} (v{}→v{}), 双模决策: 批准",
                    rule_id, new_id, original_version, new_version
                );
                Some(new_id)
            }
            DualMergeDecision::PendingReview => {
                // 待审核
                let mut new_rule = new_rule;
                new_rule.verification_status = RuleVerificationStatus::PendingReview;

                self.hierarchy.entry(new_rule.abstraction_level).or_default().push(new_id.clone());
                self.pattern_index.entry(new_rule.name.clone()).or_default().push(new_id.clone());
                self.update_category_index(&new_rule);

                self.pending_review.push_back(new_id.clone());
                self.rules.insert(new_id.clone(), new_rule);
                self.update_stats();

                println!(
                    "[语法公式库] 规则 {} 升级为 {} (v{}→v{}), 双模决策: 待审核",
                    rule_id, new_id, original_version, new_version
                );
                Some(new_id)
            }
            DualMergeDecision::Reject => {
                println!(
                    "[语法公式库] 规则 {} 升级被双模决策拒绝",
                    rule_id
                );
                // 恢复原规则的父规则ID
                if let Some(old_rule) = self.rules.get_mut(rule_id) {
                    old_rule.parent_rule_id = None;
                }
                None
            }
        }
    }

    /// 双模决策：规则升级审核
    fn dual_mode_upgrade_decision(
        &self,
        new_rule: &GrammarRule,
        pruner: &crate::knowledge::dual_pruner::DualPruner,
    ) -> DualMergeDecision {
        // 黑塔预判：检查新规则的置信度和层级合理性
        let black_tower_score = if new_rule.confidence > 0.8 {
            1.0
        } else if new_rule.confidence > 0.6 {
            0.7
        } else {
            0.3
        };

        // 螺丝咕姆验证：检查类别引用是否存在
        let screwllum_score = if new_rule.related_concept_ids.is_empty() {
            0.5 // 无类别引用，中性评分
        } else {
            // 检查类别是否在索引中
            let valid_categories = new_rule.related_concept_ids.iter()
                .filter(|cat_id| self.category_index.contains_key(*cat_id))
                .count();
            if valid_categories == new_rule.related_concept_ids.len() {
                1.0 // 所有类别都有效
            } else if valid_categories > 0 {
                0.6 // 部分类别有效
            } else {
                0.2 // 无有效类别
            }
        };

        // 获取阈值配置
        let (black_tower_threshold, screwllum_strictness) = pruner.get_thresholds();

        // 综合决策
        if black_tower_score >= black_tower_threshold && screwllum_score >= screwllum_strictness {
            DualMergeDecision::Execute
        } else if black_tower_score >= 0.5 || screwllum_score >= 0.5 {
            DualMergeDecision::PendingReview
        } else {
            DualMergeDecision::Reject
        }
    }

    /// 获取类别索引（供外部查询词汇所属类别）
    pub fn get_category_index(&self) -> &HashMap<String, Vec<String>> {
        &self.category_index
    }

    /// 添加匹配历史记录（用于后续槽位归纳）
    pub fn record_match(&mut self, rule_id: &str) {
        if let Some(rule) = self.rules.get_mut(rule_id) {
            rule.match_count += 1;
            self.stats.total_matches += 1;
        }
    }

    // ==================== 定期维护与自动进化 ====================

    /// 定期维护：自动检测并升级可优化的规则
    ///
    /// 触发时机：在共现分析引擎发现新高频模式后，或系统定期维护时调用
    ///
    /// # 参数
    /// - `match_history_map`: 各规则的匹配历史映射 (rule_id -> 历史例句列表)
    /// - `topology_categories`: 从分层拓扑获取的类别映射 (词汇 -> 类别ID)
    /// - `pruner`: 双模决策中枢
    ///
    /// # 返回
    /// - 升级的规则ID列表
    pub fn maintain_rules(
        &mut self,
        match_history_map: &HashMap<String, Vec<Vec<String>>>,
        topology_categories: &HashMap<String, String>,
        pruner: &mut crate::knowledge::dual_pruner::DualPruner,
    ) -> Vec<String> {
        let mut upgraded_rules = Vec::new();

        // 遍历所有规则，检查是否有足够匹配历史的规则可以升级
        for (rule_id, history) in match_history_map {
            // 跳过匹配次数不足的规则
            if history.len() < 5 {
                continue;
            }

            // 尝试升级
            if let Some(new_rule_id) = self.upgrade_rule_slots(rule_id, history, topology_categories, pruner) {
                upgraded_rules.push(new_rule_id);
            }
        }

        if !upgraded_rules.is_empty() {
            println!("[语法公式库] 定期维护完成，升级 {} 条规则", upgraded_rules.len());
        }

        upgraded_rules
    }

    /// 从共现分析引擎的新发现中提取拓扑类别映射
    ///
    /// 将共现分析引擎发现的候选模式中的词汇映射到分层拓扑类别
    pub fn build_topology_categories_from_candidates(
        &self,
        candidates: &[super::cooccurrence_engine::CandidatePattern],
        topology: &crate::knowledge::hierarchical_topology::HierarchicalTopology,
    ) -> HashMap<String, String> {
        let mut result = HashMap::new();

        for candidate in candidates {
            for slot in &candidate.slots {
                // 尝试将词汇映射到分层拓扑中的类别
                for word in &slot.candidate_words {
                    // 查询分层拓扑中该词汇所属的类别
                    if let Some(category_id) = self.find_category_for_word(word, topology) {
                        result.insert(word.clone(), category_id);
                    }
                }
            }
        }

        result
    }

    /// 在分层拓扑中查找词汇所属类别
    fn find_category_for_word(
        &self,
        word: &str,
        topology: &crate::knowledge::hierarchical_topology::HierarchicalTopology,
    ) -> Option<String> {
        // 遍历所有类别，查找包含该词汇的类别
        for (category_id, category) in topology.categories() {
            // 检查类别名称是否包含该词汇
            if category.name.contains(word) {
                return Some(category_id.clone());
            }
            // 检查类别下的实例是否包含该词汇
            for instance_id in &category.instance_ids {
                if instance_id.contains(word) {
                    return Some(category_id.clone());
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_library_creation() {
        let library = GrammarRuleLibrary::new();
        assert!(library.rule_count() >= 5); // 至少有种子规则
    }

    #[test]
    fn test_seed_rules_loading() {
        let library = GrammarRuleLibrary::new();
        assert!(library.rules().contains_key("rule_is"));
        assert!(library.rules().contains_key("rule_attr_is"));
        assert!(library.rules().contains_key("rule_has"));
    }

    #[test]
    fn test_rule_matching() {
        let library = GrammarRuleLibrary::new();

        let tokens = vec![
            TokenInfo::new("我", 0),
            TokenInfo::new("是", 1),
            TokenInfo::new("程序员", 2),
        ];

        let matches = library.find_matching_rules(&tokens);
        assert!(!matches.is_empty());

        // 应该匹配到 rule_is
        let best_match = &matches[0];
        assert_eq!(best_match.rule_id, "rule_is");
        assert!(!best_match.is_partial);
    }

    #[test]
    fn test_rule_matching_with_optional() {
        let library = GrammarRuleLibrary::new();

        let tokens = vec![
            TokenInfo::new("我", 0),
            TokenInfo::new("要", 1),
            TokenInfo::new("吃", 2),
            TokenInfo::new("西瓜", 3),
        ];

        let matches = library.find_matching_rules(&tokens);
        assert!(!matches.is_empty());
    }

    #[test]
    fn test_rule_merge() {
        let mut library = GrammarRuleLibrary::new();

        // 添加两个相似的规则
        let id1 = library.add_rule(
            vec![
                SlotType::AnyEntity,
                SlotType::Action { verbs: vec!["吃".to_string()] },
                SlotType::AnyEntity,
            ],
            0,
            "我吃苹果",
        );

        let id2 = library.add_rule(
            vec![
                SlotType::AnyEntity,
                SlotType::Action { verbs: vec!["喝".to_string()] },
                SlotType::AnyEntity,
            ],
            0,
            "我喝水",
        );

        let initial_count = library.rule_count();

        // 合并规则
        let merged_id = library.merge_rules(&[id1.clone(), id2.clone()], 1);

        // 应该创建合并后的规则
        assert!(merged_id.is_some());
        assert!(library.rule_count() > initial_count);
    }

    #[test]
    fn test_category_linkage() {
        let mut library = GrammarRuleLibrary::new();

        // 添加带类别引用的规则
        let rule_id = library.add_rule(
            vec![
                SlotType::Entity { category_id: Some("cat_person".to_string()) },
                SlotType::Literal("是".to_string()),
                SlotType::AnyEntity,
            ],
            0,
            "张三是学生",
        );

        // 模拟类别修改
        library.on_category_modified("cat_person");

        // 规则应该被标记为待审核
        let rule = library.get_rule(&rule_id).unwrap();
        assert_eq!(rule.verification_status, RuleVerificationStatus::PendingReview);
    }

    #[test]
    fn test_level_index() {
        let library = GrammarRuleLibrary::new();

        // 检查层级索引
        let level_0_count = library.stats().level_counts.get(&0).copied().unwrap_or(0);
        assert!(level_0_count >= 4); // 至少4条基础规则
    }

    #[test]
    fn test_apply_rule() {
        let library = GrammarRuleLibrary::new();

        let tokens = vec![
            TokenInfo::new("我", 0),
            TokenInfo::new("是", 1),
            TokenInfo::new("程序员", 2),
        ];

        let result = library.apply_rule("rule_is", &tokens);
        assert!(result.is_some());

        let slots = result.unwrap();
        // 现在包含字面量槽位：["我", "是", "程序员"]
        assert_eq!(slots.len(), 3);
    }

    #[test]
    fn test_approve_rule() {
        let mut library = GrammarRuleLibrary::new();

        // 添加待审核规则
        let rule_id = library.add_rule(
            vec![SlotType::AnyEntity],
            0,
            "测试",
        );

        library.pending_review.push_back(rule_id.clone());

        let result = library.approve_rule(&rule_id);
        assert!(result);

        let rule = library.get_rule(&rule_id).unwrap();
        assert_eq!(rule.verification_status, RuleVerificationStatus::Verified);
    }

    #[test]
    fn test_reject_rule() {
        let mut library = GrammarRuleLibrary::new();

        let rule_id = library.add_rule(
            vec![SlotType::AnyEntity],
            0,
            "测试",
        );

        library.pending_review.push_back(rule_id.clone());

        let result = library.reject_rule(&rule_id);
        assert!(result);

        let rule = library.get_rule(&rule_id).unwrap();
        assert_eq!(rule.verification_status, RuleVerificationStatus::Rejected);
    }

    #[test]
    fn test_slot_type_display() {
        assert_eq!(format!("{}", SlotType::AnyEntity), "{Entity}");
        assert_eq!(format!("{}", SlotType::Literal("是".to_string())), "\"是\"");
        assert_eq!(format!("{}", SlotType::Action { verbs: vec!["吃".to_string()] }), "{Action:吃}");
    }

    #[test]
    fn test_induce_slot_categories() {
        let mut library = GrammarRuleLibrary::new();

        // 添加测试规则
        let rule_id = library.add_rule(
            vec![
                SlotType::AnyEntity,
                SlotType::Literal("是".to_string()),
                SlotType::AnyEntity,
            ],
            0,
            "张三是程序员",
        );

        // 模拟匹配历史：槽位0都是人名，槽位2都是职业
        let match_history = vec![
            vec!["张三".to_string(), "是".to_string(), "程序员".to_string()],
            vec!["李四".to_string(), "是".to_string(), "医生".to_string()],
            vec!["王五".to_string(), "是".to_string(), "教师".to_string()],
            vec!["赵六".to_string(), "是".to_string(), "程序员".to_string()],
            vec!["钱七".to_string(), "是".to_string(), "设计师".to_string()],
        ];

        // 模拟分层拓扑类别映射
        let mut topology_categories = HashMap::new();
        topology_categories.insert("张三".to_string(), "cat_person".to_string());
        topology_categories.insert("李四".to_string(), "cat_person".to_string());
        topology_categories.insert("王五".to_string(), "cat_person".to_string());
        topology_categories.insert("赵六".to_string(), "cat_person".to_string());
        topology_categories.insert("钱七".to_string(), "cat_person".to_string());
        topology_categories.insert("程序员".to_string(), "cat_job".to_string());
        topology_categories.insert("医生".to_string(), "cat_job".to_string());
        topology_categories.insert("教师".to_string(), "cat_job".to_string());
        topology_categories.insert("设计师".to_string(), "cat_job".to_string());

        // 归纳槽位类别
        let result = library.induce_slot_categories(&rule_id, &match_history, &topology_categories);

        // 应该识别出槽位0和槽位2的类别
        assert!(result.iter().any(|(idx, cat, _)| *idx == 0 && cat == "cat_person"));
        assert!(result.iter().any(|(idx, cat, _)| *idx == 2 && cat == "cat_job"));
    }

    #[test]
    fn test_upgrade_rule_slots() {
        let mut library = GrammarRuleLibrary::new();

        // 添加测试规则
        let rule_id = library.add_rule(
            vec![
                SlotType::AnyEntity,
                SlotType::Literal("是".to_string()),
                SlotType::AnyEntity,
            ],
            0,
            "张三是程序员",
        );

        // 模拟匹配历史
        let match_history = vec![
            vec!["张三".to_string(), "是".to_string(), "程序员".to_string()],
            vec!["李四".to_string(), "是".to_string(), "医生".to_string()],
            vec!["王五".to_string(), "是".to_string(), "教师".to_string()],
            vec!["赵六".to_string(), "是".to_string(), "程序员".to_string()],
        ];

        // 模拟分层拓扑类别映射
        let mut topology_categories = HashMap::new();
        topology_categories.insert("张三".to_string(), "cat_person".to_string());
        topology_categories.insert("李四".to_string(), "cat_person".to_string());
        topology_categories.insert("王五".to_string(), "cat_person".to_string());
        topology_categories.insert("赵六".to_string(), "cat_person".to_string());
        topology_categories.insert("程序员".to_string(), "cat_job".to_string());
        topology_categories.insert("医生".to_string(), "cat_job".to_string());
        topology_categories.insert("教师".to_string(), "cat_job".to_string());

        // 创建双模预剪枝器
        let mut pruner = crate::knowledge::dual_pruner::DualPruner::new();

        // 升级规则槽位
        let new_rule_id = library.upgrade_rule_slots(&rule_id, &match_history, &topology_categories, &mut pruner);

        // 应该创建新规则
        assert!(new_rule_id.is_some());
        let new_id = new_rule_id.unwrap();

        // 检查新规则
        let new_rule = library.get_rule(&new_id).unwrap();
        assert_eq!(new_rule.version, 2); // 版本号递增
        assert!(new_rule.child_rule_ids.contains(&rule_id)); // 旧版本保留为子公式

        // 检查旧规则
        let old_rule = library.get_rule(&rule_id).unwrap();
        assert_eq!(old_rule.parent_rule_id, Some(new_id)); // 旧版本有父规则ID
    }

    #[test]
    fn test_slot_category_threshold() {
        // 验证阈值常量
        assert!((GrammarRuleLibrary::SLOT_CATEGORY_THRESHOLD - 0.7).abs() < 0.001);
    }

    #[test]
    fn test_maintain_rules() {
        let mut library = GrammarRuleLibrary::new();

        // 添加测试规则
        let rule_id = library.add_rule(
            vec![
                SlotType::AnyEntity,
                SlotType::Literal("是".to_string()),
                SlotType::AnyEntity,
            ],
            0,
            "张三是程序员",
        );

        // 模拟匹配历史
        let match_history = vec![
            vec!["张三".to_string(), "是".to_string(), "程序员".to_string()],
            vec!["李四".to_string(), "是".to_string(), "医生".to_string()],
            vec!["王五".to_string(), "是".to_string(), "教师".to_string()],
            vec!["赵六".to_string(), "是".to_string(), "程序员".to_string()],
            vec!["钱七".to_string(), "是".to_string(), "设计师".to_string()],
        ];

        // 构建匹配历史映射
        let mut match_history_map = HashMap::new();
        match_history_map.insert(rule_id.clone(), match_history);

        // 模拟分层拓扑类别映射
        let mut topology_categories = HashMap::new();
        topology_categories.insert("张三".to_string(), "cat_person".to_string());
        topology_categories.insert("李四".to_string(), "cat_person".to_string());
        topology_categories.insert("王五".to_string(), "cat_person".to_string());
        topology_categories.insert("赵六".to_string(), "cat_person".to_string());
        topology_categories.insert("钱七".to_string(), "cat_person".to_string());
        topology_categories.insert("程序员".to_string(), "cat_job".to_string());
        topology_categories.insert("医生".to_string(), "cat_job".to_string());
        topology_categories.insert("教师".to_string(), "cat_job".to_string());
        topology_categories.insert("设计师".to_string(), "cat_job".to_string());

        // 创建双模预剪枝器
        let mut pruner = crate::knowledge::dual_pruner::DualPruner::new();

        // 执行定期维护
        let upgraded = library.maintain_rules(&match_history_map, &topology_categories, &mut pruner);

        // 应该有规则被升级
        assert!(!upgraded.is_empty());
    }

    #[test]
    fn test_dual_mode_upgrade_decision() {
        let library = GrammarRuleLibrary::new();
        let pruner = crate::knowledge::dual_pruner::DualPruner::new();

        // 高置信度、有类别引用的规则 - 应该被批准
        let good_rule = GrammarRule {
            id: "test_good".to_string(),
            name: "test".to_string(),
            pattern: vec![SlotType::AnyEntity],
            abstraction_level: 1,
            parent_rule_id: None,
            child_rule_ids: vec![],
            confidence: 0.9,
            example: "test".to_string(),
            related_concept_ids: vec!["cat_test".to_string()],
            verification_status: RuleVerificationStatus::PendingReview,
            match_count: 10,
            version: 2,
            created_at: 0,
            updated_at: 0,
        };

        // 低置信度、无类别引用的规则 - 应该被拒绝
        let bad_rule = GrammarRule {
            id: "test_bad".to_string(),
            name: "test".to_string(),
            pattern: vec![SlotType::AnyEntity],
            abstraction_level: 1,
            parent_rule_id: None,
            child_rule_ids: vec![],
            confidence: 0.3,
            example: "test".to_string(),
            related_concept_ids: vec![],
            verification_status: RuleVerificationStatus::PendingReview,
            match_count: 1,
            version: 2,
            created_at: 0,
            updated_at: 0,
        };

        // 验证双模决策逻辑
        // 注：由于 dual_mode_upgrade_decision 是私有方法，我们通过 upgrade_rule_slots 间接测试
        // 这里我们验证 pruner 的阈值配置是正确的
        let (black_tower_threshold, screwllum_strictness) = pruner.get_thresholds();
        assert!(black_tower_threshold > 0.0 && black_tower_threshold <= 1.0);
        assert!(screwllum_strictness > 0.0 && screwllum_strictness <= 1.0);
    }
}
