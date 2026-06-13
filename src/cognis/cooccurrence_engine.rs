//! 共现分析引擎 - 通过语料库共现分析自动发现语法公式
//!
//! 从已探索的文本语料中统计词汇序列模式，自动发现候选语法公式。
//! 使用滑动窗口扫描句子，提取高频模式作为公式候选。
//! 支持语言学标签自动归纳。

use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

// ==================== 配置常量 ====================

/// 默认滑动窗口大小范围
pub const DEFAULT_WINDOW_SIZES: &[usize] = &[2, 3, 4, 5];

/// 默认最小频率阈值
pub const DEFAULT_MIN_FREQUENCY: usize = 3;

/// 槽位类型标注阈值（当某类词占比超过此值时自动标注）
pub const SLOT_TYPE_THRESHOLD: f32 = 0.5;

/// 系词特征词列表（回退用，优先从种子文件加载）
#[deprecated(since = "0.3.0", note = "请使用 crate::seeds::get_linguistic_labels() 从种子文件加载")]
pub const COPULA_WORDS: &[&str] = &["是", "为", "系", "等于", "叫做"];

/// 存在动词特征词列表（回退用）
#[deprecated(since = "0.3.0", note = "请使用 crate::seeds::get_linguistic_labels() 从种子文件加载")]
pub const EXISTENTIAL_WORDS: &[&str] = &["有", "存在", "无", "没有"];

/// 处所标记词列表（回退用）
#[deprecated(since = "0.3.0", note = "请使用 crate::seeds::get_linguistic_labels() 从种子文件加载")]
pub const LOCATIVE_WORDS: &[&str] = &["在", "于", "从", "到", "向", "往"];

/// 否定词列表（回退用）
#[deprecated(since = "0.3.0", note = "请使用 crate::seeds::get_linguistic_labels() 从种子文件加载")]
pub const NEGATION_WORDS: &[&str] = &["不", "没", "无", "非", "未"];

/// 疑问词列表（回退用）
#[deprecated(since = "0.3.0", note = "请使用 crate::seeds::get_linguistic_labels() 从种子文件加载")]
pub const QUESTION_WORDS: &[&str] = &["吗", "呢", "谁", "什么", "哪", "怎么", "如何", "为何"];

/// 语料记录
#[derive(Debug, Clone)]
pub struct SentenceRecord {
    /// 句子文本
    pub text: String,
    /// 分词结果
    pub tokens: Vec<TokenInfo>,
    /// 来源文件
    pub source_file: String,
    /// 记录时间戳
    pub timestamp: u64,
}

/// Token信息
#[derive(Debug, Clone)]
pub struct TokenInfo {
    /// 词
    pub word: String,
    /// 词性标注（由认知素分解器推断）
    pub pos_tag: Option<String>,
    /// 实体类别（来自分层拓扑）
    pub entity_category: Option<String>,
    /// 位置索引
    pub position: usize,
}

impl TokenInfo {
    /// 创建新的Token信息
    pub fn new(word: &str, position: usize) -> Self {
        Self {
            word: word.to_string(),
            pos_tag: None,
            entity_category: None,
            position,
        }
    }

    /// 创建带词性的Token信息
    pub fn with_pos(word: &str, position: usize, pos_tag: &str) -> Self {
        Self {
            word: word.to_string(),
            pos_tag: Some(pos_tag.to_string()),
            entity_category: None,
            position,
        }
    }

    /// 创建带实体类别的Token信息
    pub fn with_category(word: &str, position: usize, category: &str) -> Self {
        Self {
            word: word.to_string(),
            pos_tag: None,
            entity_category: Some(category.to_string()),
            position,
        }
    }
}

/// 共现统计条目
#[derive(Debug, Clone)]
pub struct CooccurrenceEntry {
    /// 模式签名（如 "Entity是Entity"）
    pub pattern_signature: String,
    /// 出现次数
    pub count: usize,
    /// 例句列表
    pub examples: Vec<String>,
    /// 位置分布
    pub positions: Vec<(usize, usize)>,
}

/// 候选语法公式
#[derive(Debug, Clone)]
pub struct CandidatePattern {
    /// 公式ID
    pub id: String,
    /// 模板（如 "{Entity}是{Entity}"）
    pub template: String,
    /// 槽位定义列表
    pub slots: Vec<SlotDefinition>,
    /// 支持度（出现次数）
    pub support_count: usize,
    /// 置信度
    pub confidence: f32,
    /// 例句列表
    pub example_sentences: Vec<String>,
    /// 发现时间戳
    pub discovered_at: u64,
}

/// 槽位定义
#[derive(Debug, Clone)]
pub struct SlotDefinition {
    /// 槽位名称
    pub name: String,
    /// 位置范围 (start, end)
    pub position: (usize, usize),
    /// 候选词集合
    pub candidate_words: HashSet<String>,
    /// 推断的类型
    pub inferred_type: InferredSlotType,
    /// 类型置信度
    pub confidence: f32,
    /// 语言学标签（自动归纳）
    pub linguistic_label: Option<String>,
    /// 类型分布统计
    pub type_distribution: HashMap<InferredSlotType, usize>,
}

/// 推断的槽位类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InferredSlotType {
    /// 实体
    Entity,
    /// 动作
    Action,
    /// 属性
    Attribute,
    /// 介词
    Preposition,
    /// 系词（是、为等）
    Copula,
    /// 存在动词（有、存在等）
    Existential,
    /// 处所标记（在、于等）
    Locative,
    /// 否定词（不、没等）
    Negation,
    /// 疑问词（吗、什么等）
    Question,
    /// 未知类型
    Unknown,
}

impl std::fmt::Display for InferredSlotType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InferredSlotType::Entity => write!(f, "Entity"),
            InferredSlotType::Action => write!(f, "Action"),
            InferredSlotType::Attribute => write!(f, "Attribute"),
            InferredSlotType::Preposition => write!(f, "Preposition"),
            InferredSlotType::Copula => write!(f, "Copula"),
            InferredSlotType::Existential => write!(f, "Existential"),
            InferredSlotType::Locative => write!(f, "Locative"),
            InferredSlotType::Negation => write!(f, "Negation"),
            InferredSlotType::Question => write!(f, "Question"),
            InferredSlotType::Unknown => write!(f, "Unknown"),
        }
    }
}

/// 共现分析统计
#[derive(Debug, Clone, Default)]
pub struct CooccurrenceStats {
    /// 语料总句数
    pub total_sentences: usize,
    /// 总Token数
    pub total_tokens: usize,
    /// 模式总数
    pub pattern_count: usize,
    /// 候选公式数
    pub candidate_count: usize,
    /// 最近分析索引
    pub last_analyzed_index: usize,
}

/// 共现分析引擎
#[derive(Debug)]
pub struct CooccurrenceEngine {
    /// 语料库
    corpus: Vec<SentenceRecord>,
    /// 模式统计：模式签名 -> 统计条目
    pattern_counts: HashMap<String, CooccurrenceEntry>,
    /// 候选语法公式列表
    candidate_patterns: Vec<CandidatePattern>,
    /// 上次分析到的语料索引
    last_analyzed_index: usize,
    /// 最小频率阈值
    min_frequency: usize,
    /// 滑动窗口大小列表
    window_sizes: Vec<usize>,
    /// 停用词集合
    stopwords: HashSet<String>,
    /// 统计信息
    stats: CooccurrenceStats,
}

impl Default for CooccurrenceEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl CooccurrenceEngine {
    /// 创建新的共现分析引擎
    pub fn new() -> Self {
        Self {
            corpus: Vec::new(),
            pattern_counts: HashMap::new(),
            candidate_patterns: Vec::new(),
            last_analyzed_index: 0,
            min_frequency: 3,
            window_sizes: vec![2, 3, 4, 5],
            stopwords: Self::default_stopwords(),
            stats: CooccurrenceStats::default(),
        }
    }

    /// 使用自定义配置创建引擎
    pub fn with_config(min_frequency: usize, window_sizes: Vec<usize>) -> Self {
        Self {
            corpus: Vec::new(),
            pattern_counts: HashMap::new(),
            candidate_patterns: Vec::new(),
            last_analyzed_index: 0,
            min_frequency,
            window_sizes,
            stopwords: Self::default_stopwords(),
            stats: CooccurrenceStats::default(),
        }
    }

    /// 默认停用词
    fn default_stopwords() -> HashSet<String> {
        let mut set = HashSet::new();
        // 中文停用词
        for word in &["的", "了", "是", "在", "我", "有", "和", "就", "不", "人", "都", "一", "一个", "上", "也", "很", "到", "说", "要", "去", "你", "会", "着", "没有", "看", "好", "自己", "这"] {
            set.insert(word.to_string());
        }
        set
    }

    /// 添加句子到语料库
    pub fn add_sentence(
        &mut self,
        sentence: &str,
        tokens: Vec<TokenInfo>,
        source: &str,
    ) {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let record = SentenceRecord {
            text: sentence.to_string(),
            tokens,
            source_file: source.to_string(),
            timestamp,
        };

        self.corpus.push(record);
        self.stats.total_sentences += 1;
    }

    /// 增量共现分析
    ///
    /// 对新增语料进行增量分析，返回新发现的候选语法公式
    pub fn analyze_incremental(&mut self) -> Vec<CandidatePattern> {
        let mut new_candidates = Vec::new();
        let start_index = self.last_analyzed_index;

        // 分析新增的句子
        for i in start_index..self.corpus.len() {
            let record = &self.corpus[i];
            self.stats.total_tokens += record.tokens.len();

            // 提取模式
            let patterns = self.extract_patterns(&record.tokens);

            // 更新模式统计
            for pattern in patterns {
                let entry = self.pattern_counts.entry(pattern.clone()).or_insert_with(|| {
                    CooccurrenceEntry {
                        pattern_signature: pattern.clone(),
                        count: 0,
                        examples: Vec::new(),
                        positions: Vec::new(),
                    }
                });

                entry.count += 1;
                if entry.examples.len() < 5 {
                    entry.examples.push(record.text.clone());
                }
            }
        }

        self.last_analyzed_index = self.corpus.len();
        self.stats.last_analyzed_index = self.last_analyzed_index;
        self.stats.pattern_count = self.pattern_counts.len();

        // 生成候选公式
        new_candidates = self.generate_candidates();

        // 添加到候选列表
        self.candidate_patterns.extend(new_candidates.clone());
        self.stats.candidate_count = self.candidate_patterns.len();

        new_candidates
    }

    /// 从句子中提取模式
    fn extract_patterns(&self, tokens: &[TokenInfo]) -> Vec<String> {
        let mut patterns = Vec::new();

        // 使用不同窗口大小提取模式
        for &window_size in &self.window_sizes {
            if tokens.len() < window_size {
                continue;
            }

            for i in 0..=tokens.len() - window_size {
                let window = &tokens[i..i + window_size];

                // 生成模式签名
                let pattern: Vec<String> = window
                    .iter()
                    .map(|t| {
                        // 如果有实体类别，使用类别；否则使用推断的类型
                        if let Some(ref cat) = t.entity_category {
                            format!("{{Entity:{}}}", cat)
                        } else if self.stopwords.contains(&t.word) {
                            // 停用词直接使用原词
                            format!("\"{}\"", t.word)
                        } else {
                            // 推断类型
                            let tpe = self.infer_token_type(&t.word);
                            format!("{{{}}}", tpe)
                        }
                    })
                    .collect();

                let pattern_str = pattern.join(" ");
                patterns.push(pattern_str);
            }
        }

        patterns
    }

    /// 推断单个token的类型（使用语言学标签）
    fn infer_token_type(&self, word: &str) -> InferredSlotType {
        // 从种子文件加载语言学标签
        let labels = crate::seeds::get_linguistic_labels();

        // 优先检查语言学标签
        if let Some(copula_words) = labels.get("系动词") {
            if copula_words.iter().any(|w| w == word) {
                return InferredSlotType::Copula;
            }
        }
        if let Some(existential_words) = labels.get("存在动词") {
            if existential_words.iter().any(|w| w == word) {
                return InferredSlotType::Existential;
            }
        }
        if let Some(locative_words) = labels.get("方位词") {
            if locative_words.iter().any(|w| w == word) {
                return InferredSlotType::Locative;
            }
        }
        if let Some(negation_words) = labels.get("否定词") {
            if negation_words.iter().any(|w| w == word) {
                return InferredSlotType::Negation;
            }
        }
        if let Some(question_words) = labels.get("疑问词") {
            if question_words.iter().any(|w| w == word) {
                return InferredSlotType::Question;
            }
        }

        // 从动词词库加载 - 精确匹配
        let verbs = crate::seeds::get_verbs();
        if let Some(action_verbs) = verbs.get("常见动作动词") {
            if action_verbs.iter().any(|v| v == word) {
                return InferredSlotType::Action;
            }
        }

        // 从实体过滤词加载属性值指示词 - 精确匹配
        let filters = crate::seeds::get_entity_filters();
        if let Some(attr_indicators) = filters.get("属性值指示词") {
            if attr_indicators.iter().any(|a| a == word) {
                return InferredSlotType::Attribute;
            }
        }

        // 介词特征（回退） - 排除已被方位词分类的词
        // 注意："在"、"从"、"到"、"向" 已经在方位词中，这里只处理纯介词
        let preposition_indicators = ["对", "和", "跟", "把", "被", "给", "为", "因"];
        if preposition_indicators.iter().any(|&p| word == p) {
            return InferredSlotType::Preposition;
        }

        InferredSlotType::Entity
    }

    /// 生成候选语法公式
    fn generate_candidates(&self) -> Vec<CandidatePattern> {
        let mut candidates = Vec::new();
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        for (pattern, entry) in &self.pattern_counts {
            // 只考虑频率超过阈值的模式
            if entry.count < self.min_frequency {
                continue;
            }

            // 检查是否已经是候选
            if self.candidate_patterns.iter().any(|c| c.template == *pattern) {
                continue;
            }

            // 解析模式生成槽位定义
            let slots = self.parse_pattern_to_slots(pattern);
            if slots.is_empty() {
                continue;
            }

            let confidence = self.calculate_confidence(entry.count, &slots);

            let candidate = CandidatePattern {
                id: format!("pattern_{}", uuid::Uuid::new_v4().to_string()[..8].to_string()),
                template: pattern.clone(),
                slots,
                support_count: entry.count,
                confidence,
                example_sentences: entry.examples.clone(),
                discovered_at: timestamp,
            };

            candidates.push(candidate);
        }

        // 按置信度排序
        candidates.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap_or(std::cmp::Ordering::Equal));

        candidates
    }

    /// 解析模式字符串为槽位定义
    fn parse_pattern_to_slots(&self, pattern: &str) -> Vec<SlotDefinition> {
        let mut slots = Vec::new();
        let parts: Vec<&str> = pattern.split(' ').collect();

        for (i, part) in parts.iter().enumerate() {
            // 解析槽位类型
            let (slot_type, is_slot) = if part.starts_with('{') && part.ends_with('}') {
                let inner = &part[1..part.len()-1];
                let tpe = if inner.starts_with("Entity:") {
                    InferredSlotType::Entity
                } else if inner == "Entity" {
                    InferredSlotType::Entity
                } else if inner == "Action" {
                    InferredSlotType::Action
                } else if inner == "Attribute" {
                    InferredSlotType::Attribute
                } else if inner == "Preposition" {
                    InferredSlotType::Preposition
                } else if inner == "Copula" {
                    InferredSlotType::Copula
                } else if inner == "Existential" {
                    InferredSlotType::Existential
                } else if inner == "Locative" {
                    InferredSlotType::Locative
                } else if inner == "Negation" {
                    InferredSlotType::Negation
                } else if inner == "Question" {
                    InferredSlotType::Question
                } else {
                    InferredSlotType::Unknown
                };
                (tpe, true)
            } else if part.starts_with('"') && part.ends_with('"') {
                // 字面量，跳过
                (InferredSlotType::Unknown, false)
            } else {
                (InferredSlotType::Unknown, false)
            };

            if is_slot {
                // 根据类型自动生成语言学标签
                let linguistic_label = Self::get_linguistic_label(slot_type);

                slots.push(SlotDefinition {
                    name: format!("slot_{}", i),
                    position: (i, i + 1),
                    candidate_words: HashSet::new(),
                    inferred_type: slot_type,
                    confidence: 0.8,
                    linguistic_label,
                    type_distribution: HashMap::new(),
                });
            }
        }

        slots
    }

    /// 根据槽位类型获取语言学标签
    fn get_linguistic_label(slot_type: InferredSlotType) -> Option<String> {
        match slot_type {
            InferredSlotType::Copula => Some("系词".to_string()),
            InferredSlotType::Existential => Some("存在动词".to_string()),
            InferredSlotType::Locative => Some("处所标记".to_string()),
            InferredSlotType::Negation => Some("否定词".to_string()),
            InferredSlotType::Question => Some("疑问词".to_string()),
            InferredSlotType::Action => Some("动作".to_string()),
            InferredSlotType::Attribute => Some("属性".to_string()),
            InferredSlotType::Preposition => Some("介词".to_string()),
            InferredSlotType::Entity => Some("实体".to_string()),
            InferredSlotType::Unknown => None,
        }
    }

    /// 计算候选公式的置信度
    fn calculate_confidence(&self, support_count: usize, slots: &[SlotDefinition]) -> f32 {
        // 基础置信度来自支持度
        let support_factor = (support_count as f32 / 10.0).min(1.0);

        // 槽位数量因子（槽位越多，置信度越高，但有上限）
        let slot_factor = (slots.len() as f32 / 5.0).min(1.0);

        // 类型一致性因子
        let type_consistency = slots.iter()
            .filter(|s| s.inferred_type != InferredSlotType::Unknown)
            .count() as f32 / slots.len().max(1) as f32;

        // 综合置信度
        (support_factor * 0.4 + slot_factor * 0.3 + type_consistency * 0.3).min(1.0)
    }

    /// 获取语料库大小
    pub fn corpus_size(&self) -> usize {
        self.corpus.len()
    }

    /// 获取模式数量
    pub fn pattern_count(&self) -> usize {
        self.pattern_counts.len()
    }

    /// 获取候选公式数量
    pub fn candidate_count(&self) -> usize {
        self.candidate_patterns.len()
    }

    /// 获取统计信息
    pub fn stats(&self) -> &CooccurrenceStats {
        &self.stats
    }

    /// 获取所有候选公式
    pub fn candidates(&self) -> &[CandidatePattern] {
        &self.candidate_patterns
    }

    /// 清空语料库（保留候选公式）
    pub fn clear_corpus(&mut self) {
        self.corpus.clear();
        self.last_analyzed_index = 0;
        self.stats.total_sentences = 0;
        self.stats.total_tokens = 0;
    }

    /// 获取高频模式
    pub fn top_patterns(&self, limit: usize) -> Vec<&CooccurrenceEntry> {
        let mut entries: Vec<_> = self.pattern_counts.values().collect();
        entries.sort_by(|a, b| b.count.cmp(&a.count));
        entries.into_iter().take(limit).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_creation() {
        let engine = CooccurrenceEngine::new();
        assert!(engine.corpus.is_empty());
        assert!(engine.pattern_counts.is_empty());
        assert_eq!(engine.min_frequency, 3);
    }

    #[test]
    fn test_add_sentence() {
        let mut engine = CooccurrenceEngine::new();

        let tokens = vec![
            TokenInfo::new("我", 0),
            TokenInfo::new("是", 1),
            TokenInfo::new("程序员", 2),
        ];

        engine.add_sentence("我是程序员", tokens, "test.txt");

        assert_eq!(engine.corpus_size(), 1);
        assert_eq!(engine.stats().total_sentences, 1);
    }

    #[test]
    fn test_pattern_extraction() {
        let engine = CooccurrenceEngine::new();

        let tokens = vec![
            TokenInfo::new("我", 0),
            TokenInfo::new("是", 1),
            TokenInfo::new("程序员", 2),
        ];

        let patterns = engine.extract_patterns(&tokens);

        // 应该提取出多个窗口大小的模式
        assert!(!patterns.is_empty());
    }

    #[test]
    fn test_candidate_generation() {
        let mut engine = CooccurrenceEngine::with_config(1, vec![3]);

        // 添加多个相似的句子
        for _ in 0..5 {
            let tokens = vec![
                TokenInfo::new("我", 0),
                TokenInfo::new("是", 1),
                TokenInfo::new("程序员", 2),
            ];
            engine.add_sentence("我是程序员", tokens, "test.txt");
        }

        let candidates = engine.analyze_incremental();

        // 应该生成候选公式
        assert!(!candidates.is_empty());
    }

    #[test]
    fn test_confidence_calculation() {
        let engine = CooccurrenceEngine::new();

        let slots = vec![
            SlotDefinition {
                name: "slot_0".to_string(),
                position: (0, 1),
                candidate_words: HashSet::new(),
                inferred_type: InferredSlotType::Entity,
                confidence: 0.8,
                linguistic_label: Some("实体".to_string()),
                type_distribution: HashMap::new(),
            },
            SlotDefinition {
                name: "slot_2".to_string(),
                position: (2, 3),
                candidate_words: HashSet::new(),
                inferred_type: InferredSlotType::Entity,
                confidence: 0.8,
                linguistic_label: Some("实体".to_string()),
                type_distribution: HashMap::new(),
            },
        ];

        let confidence = engine.calculate_confidence(10, &slots);
        assert!(confidence > 0.0 && confidence <= 1.0);
    }

    #[test]
    fn test_infer_token_type() {
        let engine = CooccurrenceEngine::new();

        assert_eq!(engine.infer_token_type("吃"), InferredSlotType::Action);
        assert_eq!(engine.infer_token_type("大"), InferredSlotType::Attribute);
        assert_eq!(engine.infer_token_type("在"), InferredSlotType::Locative);
        assert_eq!(engine.infer_token_type("苹果"), InferredSlotType::Entity);
        assert_eq!(engine.infer_token_type("是"), InferredSlotType::Copula);
        assert_eq!(engine.infer_token_type("有"), InferredSlotType::Existential);
        assert_eq!(engine.infer_token_type("不"), InferredSlotType::Negation);
        assert_eq!(engine.infer_token_type("吗"), InferredSlotType::Question);
    }

    #[test]
    fn test_top_patterns() {
        let mut engine = CooccurrenceEngine::with_config(1, vec![3]);

        for _ in 0..10 {
            let tokens = vec![
                TokenInfo::new("我", 0),
                TokenInfo::new("是", 1),
                TokenInfo::new("程序员", 2),
            ];
            engine.add_sentence("我是程序员", tokens, "test.txt");
        }

        engine.analyze_incremental();

        let top = engine.top_patterns(5);
        assert!(!top.is_empty());
    }

    #[test]
    fn test_clear_corpus() {
        let mut engine = CooccurrenceEngine::new();

        let tokens = vec![TokenInfo::new("测试", 0)];
        engine.add_sentence("测试", tokens, "test.txt");

        assert_eq!(engine.corpus_size(), 1);

        engine.clear_corpus();

        assert_eq!(engine.corpus_size(), 0);
    }
}
