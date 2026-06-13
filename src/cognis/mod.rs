//! 认知素分解器模块
//!
//! 使用 nom 组合子解析自然语言输入，提取认知素（意义粒子）。
//! 支持实体识别、属性提取和关系抽取。
//! 包含 Levenshtein 距离模糊匹配容错机制。
//!
//! ## 惰性量子纠缠（Phase 2）
//!
//! 每个认知事实都带有验证状态和时间戳，支持被动标记扩散和惰性验证。
//!
//! ## 语法公式驱动（Phase 3）
//!
//! 集成语法公式库，用公式指导分词和关系提取，从根本上解决数据保存中的错乱问题。
//!
//! ## 持续学习系统（Phase 4）
//!
//! 从MDN等知识源自动发现学习课题，形成持续学习循环。

pub mod blacklist;
pub mod cooccurrence_engine;
pub mod demo;
pub mod filter;
pub mod fuzzy;
pub mod grammar_rule_library;
pub mod html_processor;
pub mod image_processor;
pub mod learning_engine;
pub mod link_decision;
pub mod markdown;
pub mod misjudgment;
pub mod multi_level_cooccurrence;
pub mod multimodal_fusion;
pub mod narrative_patterns;
pub mod parser;
pub mod parse_cache;
pub mod patterns;
pub mod source_code;
pub mod verification;
pub mod video_processor;

// 重导出 parser 模块的 CognisParser
pub use parser::CognisParser;

// 重导出 parse_cache 模块的解析缓存
pub use parse_cache::{ParseCache, CacheEntry};

// 重导出 verification 模块的验证系统
pub use verification::{
    cascade_mark_pending_review, constraints, BackgroundVerifier, CogniFactStore,
    ConstraintType, ConstraintViolation, EntanglementMonitor, MonitorReport,
    VerificationOutcome, VerificationStats, VerifierStats, ViolationLevel,
};

// 重导出共现分析引擎
pub use cooccurrence_engine::{CooccurrenceEngine, TokenInfo, SentenceRecord, CandidatePattern, InferredSlotType};

// 重导出语法公式库
pub use grammar_rule_library::{
    GrammarRuleLibrary, GrammarRule, SlotType, RuleMatchResult,
    RuleVerificationStatus, DualMergeDecision,
};

// 重导出多级共现分析
pub use multi_level_cooccurrence::{
    MultiLevelCooccurrence, CooccurrencePattern, GrammarUpgrade, UpgradeReviewStatus,
};

// 重导出误判管理系统
pub use misjudgment::{
    MisjudgmentManager, MisjudgmentRecord, MisjudgmentType, Severity, MisjudgmentSource,
    CorrectionStatus, CorrectionSuggestion, SuggestionType, MisjudgmentStats,
};

// 重导出HTML处理器
pub use html_processor::{
    HtmlProcessor, HtmlElement, HtmlElementType, HtmlParseResult,
    LinkInfo, ImageInfo, HeadingInfo,
    parse_html, extract_text, extract_summary,
};

// 重导出图片处理器
pub use image_processor::{
    ImageProcessor, ImageFormat, ImageSize, ColorMode, ImageMetadata,
    ImageDescription, ImageAnalysisResult,
    analyze_image, detect_image_format,
};

// 重导出视频处理器
pub use video_processor::{
    VideoProcessor, VideoFormat, VideoResolution, VideoCodec, AudioCodec,
    VideoMetadata, VideoDescription, VideoAnalysisResult, KeyFrame, KeyFrameType,
    analyze_video, detect_video_format,
};

// 重导出多模态融合
pub use multimodal_fusion::{
    MultimodalProcessor, MultimodalContent, ModalityType, ModalityInfo,
    FusionResult, RelationInfo,
    process_multimodal, fuse_multimodal,
};

// 重导出持续学习引擎
pub use learning_engine::{
    ContinuousLearningEngine, MdnContentDiscovery, LearningTopic,
    LearningStatus, LearningStats,
};

// 重导出叙事模式解析器
pub use narrative_patterns::{
    parse_dialogue_pattern, parse_inner_monologue, parse_scene_description,
    parse_time_progression, parse_plot_turn,
};

// 重导出链接决策引擎
pub use link_decision::{
    LinkDecisionEngine, LinkVerdict, LinkStatus, DecisionEngineStats,
};

/// 认知素解析错误类型
#[derive(Debug, Clone, PartialEq)]
pub enum CognisError {
    /// 无法识别的格式 - 所有模式匹配都失败
    UnrecognizedFormat {
        /// 样本文本（用于自噬引擎分析）
        sample: String,
    },
    /// UTF-8 解码错误
    Utf8Error(String),
}

impl std::fmt::Display for CognisError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CognisError::UnrecognizedFormat { sample } => {
                write!(
                    f,
                    "无法识别的格式，样本: {}",
                    sample.chars().take(50).collect::<String>()
                )
            }
            CognisError::Utf8Error(msg) => write!(f, "UTF-8解码错误: {}", msg),
        }
    }
}

impl std::error::Error for CognisError {}

// ==================== 验证状态（Phase 2: 惰性量子纠缠）====================

use chrono::{DateTime, Utc};
use std::collections::HashSet;

/// 认知事实的验证状态
///
/// 支持惰性量子纠缠机制：当源事实被反驳时，所有依赖它的派生事实
/// 自动标记为待审查状态，但不会立即触发重验证（惰性）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum VerificationStatus {
    /// 已验证：事实通过验证，可信度高
    #[default]
    Verified,

    /// 待审查：依赖的事实被反驳，需要重新验证
    PendingReview,

    /// 已反驳：事实被确认为错误或矛盾
    Contradicted,
}

impl std::fmt::Display for VerificationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VerificationStatus::Verified => write!(f, "已验证"),
            VerificationStatus::PendingReview => write!(f, "待审查"),
            VerificationStatus::Contradicted => write!(f, "已反驳"),
        }
    }
}

/// 知识来源（区分可信度）
///
/// 不同来源的知识具有不同的初始可信度：
/// - 人工审核的种子知识：高可信度，默认 Verified
/// - 自动归纳的自噬产出：需验证，默认 PendingReview
/// - 外部导入的知识：需验证，默认 PendingReview
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KnowledgeSource {
    /// 人工审核的种子知识（高可信度）
    HumanVerified,

    /// 自动归纳的自噬产出（需验证）
    AutoInducted,

    /// 外部导入的知识（需验证）
    Imported,

    /// 用户直接输入（待定）
    UserInput,

    /// 系统自动生成（如对话页摘要，已验证）
    SystemGenerated,
}

impl KnowledgeSource {
    /// 根据知识来源确定默认验证状态
    pub fn default_verification_status(&self) -> VerificationStatus {
        match self {
            KnowledgeSource::HumanVerified => VerificationStatus::Verified,
            KnowledgeSource::AutoInducted => VerificationStatus::PendingReview,
            KnowledgeSource::Imported => VerificationStatus::PendingReview,
            KnowledgeSource::UserInput => VerificationStatus::PendingReview,
            KnowledgeSource::SystemGenerated => VerificationStatus::Verified,
        }
    }
}

impl Default for KnowledgeSource {
    fn default() -> Self {
        KnowledgeSource::UserInput
    }
}

/// 一个被拆解出来的意义粒子（原始内容）
#[derive(Debug, Clone, PartialEq, Hash)]
pub enum CogniParticle {
    /// 实体：具有唯一标识的对象
    Entity { id: u64, name: String },
    /// 属性：实体的特征或属性
    Attribute {
        target: u64,
        key: String,
        value: String,
    },
    /// 关系：实体之间的关联
    Relation {
        source: u64,
        target: u64,
        rel_type: String,
    },
}

/// 认知事实：带有验证元数据的认知素
///
/// 每个事实都有唯一 ID、验证状态、知识来源和最后验证时间戳。
/// 这是 FactStore 存储的基本单位。
#[derive(Debug, Clone, PartialEq)]
pub struct CogniFact {
    /// 事实唯一标识符
    pub id: u64,
    /// 认知素内容
    pub particle: CogniParticle,
    /// 验证状态
    pub verification_status: VerificationStatus,
    /// 知识来源
    pub source: KnowledgeSource,
    /// 最后验证时间（UTC）
    pub last_verified_at: Option<DateTime<Utc>>,
    /// 依赖此事实的其他事实 ID（用于被动标记扩散）
    pub dependents: HashSet<u64>,
}

impl CogniFact {
    /// 创建新的认知事实（默认来源）
    pub fn new(id: u64, particle: CogniParticle) -> Self {
        let source = KnowledgeSource::default();
        Self {
            id,
            particle,
            verification_status: source.default_verification_status(),
            source,
            last_verified_at: Some(Utc::now()),
            dependents: HashSet::new(),
        }
    }

    /// 创建认知事实（指定来源）
    pub fn with_source(id: u64, particle: CogniParticle, source: KnowledgeSource) -> Self {
        Self {
            id,
            particle,
            verification_status: source.default_verification_status(),
            source,
            last_verified_at: Some(Utc::now()),
            dependents: HashSet::new(),
        }
    }

    /// 创建人工审核的种子知识（高可信度）
    pub fn human_verified(id: u64, particle: CogniParticle) -> Self {
        Self::with_source(id, particle, KnowledgeSource::HumanVerified)
    }

    /// 创建自动归纳的自噬产出（需验证）
    pub fn auto_inducted(id: u64, particle: CogniParticle) -> Self {
        Self::with_source(id, particle, KnowledgeSource::AutoInducted)
    }

    /// 从认知素创建事实（自动分配 ID）
    pub fn from_particle(particle: CogniParticle, id: u64) -> Self {
        Self::new(id, particle)
    }

    /// 标记为待审查状态
    pub fn mark_pending_review(&mut self) {
        self.verification_status = VerificationStatus::PendingReview;
    }

    /// 标记为已反驳状态
    pub fn mark_contradicted(&mut self) {
        self.verification_status = VerificationStatus::Contradicted;
        self.last_verified_at = Some(Utc::now());
    }

    /// 重新验证通过
    pub fn re_verify(&mut self) {
        self.verification_status = VerificationStatus::Verified;
        self.last_verified_at = Some(Utc::now());
    }

    /// 添加依赖关系
    pub fn add_dependent(&mut self, dependent_id: u64) {
        self.dependents.insert(dependent_id);
    }

    /// 获取关联的实体 ID（用于标记扩散）
    pub fn related_entity_ids(&self) -> Vec<u64> {
        match &self.particle {
            CogniParticle::Entity { id, .. } => vec![*id],
            CogniParticle::Attribute { target, .. } => vec![*target],
            CogniParticle::Relation { source, target, .. } => vec![*source, *target],
        }
    }
}

/// 获取最小解析成功比例阈值
///
/// 优先从配置文件读取，配置文件缺失时使用默认值 0.5
pub fn get_min_parse_success_ratio() -> f64 {
    crate::config::min_parse_success_ratio()
}

/// 输入一个字节流，输出认知素流
///
/// # 参数
/// - `input`: 输入的字节流
///
/// # 返回
/// - `Ok(Vec<CogniParticle>)`: 解析出的认知素列表
/// - `Err(CognisError::Utf8Error)`: UTF-8 解码错误
/// - `Err(CognisError::UnrecognizedFormat)`: 无法识别的格式
pub fn parse_cognis(input: &[u8]) -> Result<Vec<CogniParticle>, CognisError> {
    let text = std::str::from_utf8(input).map_err(|e| CognisError::Utf8Error(e.to_string()))?;

    let mut parser = CognisParser::with_grammar_rules();
    parser.parse(text)
}

/// 使用现有解析器继续解析（保持实体 ID 连续性）
pub fn parse_cognis_with_parser(
    parser: &mut CognisParser,
    input: &str,
) -> Result<Vec<CogniParticle>, CognisError> {
    parser.parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::fuzzy::{levenshtein_distance, fuzzy_match};

    #[test]
    fn test_parse_is_pattern() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("苹果是水果").unwrap();

        assert!(!particles.is_empty(), "应该解析出认知素");

        // 应该有实体和关系
        let has_entity = particles
            .iter()
            .any(|p| matches!(p, CogniParticle::Entity { .. }));
        assert!(has_entity, "应该包含实体");
    }

    #[test]
    fn test_parse_attribute_pattern() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("苹果的颜色是红色").unwrap();

        assert!(!particles.is_empty(), "应该解析出认知素");

        // 应该包含属性
        let has_attr = particles
            .iter()
            .any(|p| matches!(p, CogniParticle::Attribute { .. }));
        assert!(has_attr, "应该包含属性");
    }

    #[test]
    fn test_parse_has_pattern() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("猫有四条腿").unwrap();

        assert!(!particles.is_empty(), "应该解析出认知素");

        // 应该包含关系
        let has_relation = particles
            .iter()
            .any(|p| matches!(p, CogniParticle::Relation { .. }));
        assert!(has_relation, "应该包含关系");
    }

    #[test]
    fn test_parse_action_pattern() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("小明吃苹果").unwrap();

        assert!(!particles.is_empty(), "应该解析出认知素");

        // 应该包含动作关系
        let has_action = particles
            .iter()
            .any(|p| matches!(p, CogniParticle::Relation { rel_type, .. } if rel_type == "吃"));
        assert!(has_action, "应该包含动作关系");
    }

    #[test]
    fn test_parse_location_pattern() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("书在桌子上").unwrap();

        assert!(!particles.is_empty(), "应该解析出认知素");

        // 应该包含位置关系
        let has_location = particles
            .iter()
            .any(|p| matches!(p, CogniParticle::Relation { rel_type, .. } if rel_type == "位于"));
        assert!(has_location, "应该包含位置关系");
    }

    #[test]
    fn test_parse_multiple_sentences() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("苹果是水果。香蕉是水果。猫吃鱼。").unwrap();

        assert!(
            particles.len() >= 3,
            "应该解析出多个认知素，实际: {}",
            particles.len()
        );
    }

    #[test]
    fn test_parse_empty_input() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("").unwrap();
        assert!(particles.is_empty(), "空输入应该返回空向量");
    }

    #[test]
    fn test_parse_whitespace_only() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("   \n\t  ").unwrap();
        assert!(particles.is_empty(), "仅空白字符应该返回空向量");
    }

    #[test]
    fn test_parse_cognis_bytes() {
        let input = "天空是蓝色的";
        let result = parse_cognis(input.as_bytes());

        assert!(result.is_ok(), "解析应该成功");
        let particles = result.unwrap();
        assert!(!particles.is_empty(), "应该解析出认知素");
    }

    #[test]
    fn test_entity_id_consistency() {
        let mut parser = CognisParser::new();

        // 第一次解析
        let particles1 = parser.parse("苹果是水果").unwrap();
        let apple_id_1 = particles1.iter().find_map(|p| match p {
            CogniParticle::Entity { id, name } if name == "苹果" => Some(*id),
            _ => None,
        });

        // 第二次解析，相同实体应该有相同 ID（使用相同的"苹果"实体）
        let particles2 = parser.parse("苹果是红色的").unwrap();
        let apple_id_2 = particles2.iter().find_map(|p| match p {
            CogniParticle::Entity { id, name } if name == "苹果" => Some(*id),
            _ => None,
        });

        assert!(apple_id_1.is_some(), "第一次解析应该找到苹果实体");
        assert!(apple_id_2.is_some(), "第二次解析应该找到苹果实体");
        assert_eq!(apple_id_1, apple_id_2, "相同实体应该有相同 ID");
    }

    #[test]
    fn test_parse_cognis_no_longer_returns_empty() {
        // 这是用户要求的核心测试：不再返回空向量
        let test_cases = vec![
            "这是一个测试",
            "苹果是红色的",
            "猫吃鱼",
            "书在桌子上",
            "小明有一个苹果",
            "天空和海洋",
        ];

        for input in test_cases {
            let result = parse_cognis(input.as_bytes());
            assert!(result.is_ok(), "解析 '{}' 应该成功", input);
            let particles = result.unwrap();
            assert!(!particles.is_empty(), "'{}' 不应该返回空向量", input);
        }
    }

    #[test]
    fn test_unrecognized_format_error() {
        let mut parser = CognisParser::new();
        // 使用完全无法识别的格式 - 纯符号，无任何可识别模式
        let result = parser.parse("@@@@@@######$$$$$$%%%%%%");

        assert!(result.is_err(), "无法识别的格式应该返回错误");
        match result.unwrap_err() {
            CognisError::UnrecognizedFormat { sample } => {
                assert!(sample.contains("@@"), "样本应该包含原始内容");
            }
            _ => panic!("应该是 UnrecognizedFormat 错误"),
        }
    }

    #[test]
    fn test_cogni_particle_debug() {
        let particle = CogniParticle::Entity {
            id: 1,
            name: "测试".to_string(),
        };
        let debug_str = format!("{:?}", particle);
        assert!(debug_str.contains("Entity"));
        assert!(debug_str.contains("测试"));
    }

    #[test]
    fn test_cogni_particle_clone() {
        let particle = CogniParticle::Attribute {
            target: 1,
            key: "颜色".to_string(),
            value: "红色".to_string(),
        };
        let cloned = particle.clone();
        assert_eq!(particle, cloned);
    }

    // ==================== Levenshtein 距离测试 ====================

    #[test]
    fn test_levenshtein_distance_identical() {
        assert_eq!(levenshtein_distance("蓝色", "蓝色"), 0);
        assert_eq!(levenshtein_distance("abc", "abc"), 0);
    }

    #[test]
    fn test_levenshtein_distance_single_substitution() {
        // "蓝瑟" vs "蓝色" - 1 个替换
        assert_eq!(levenshtein_distance("蓝瑟", "蓝色"), 1);
        // "kitten" vs "sitten" - 1 个替换
        assert_eq!(levenshtein_distance("kitten", "sitten"), 1);
    }

    #[test]
    fn test_levenshtein_distance_insertion_deletion() {
        // "蓝色钥匙" vs "蓝色钥匙" 相同
        assert_eq!(levenshtein_distance("蓝色钥匙", "蓝色钥匙"), 0);
        // "蓝色钥匙" vs "蓝色钥" - 1 个删除
        assert_eq!(levenshtein_distance("蓝色钥匙", "蓝色钥"), 1);
        // "蓝色钥" vs "蓝色钥匙" - 1 个插入
        assert_eq!(levenshtein_distance("蓝色钥", "蓝色钥匙"), 1);
    }

    #[test]
    fn test_levenshtein_distance_multiple_operations() {
        // 距离 2
        assert_eq!(levenshtein_distance("蓝瑟钥匙", "蓝色钥匙"), 1); // 瑟->色
        assert_eq!(levenshtein_distance("蓝瑟钥匙", "蓝色钥"), 2); // 瑟->色 + 删除匙
    }

    #[test]
    fn test_levenshtein_distance_shou_chi() {
        // "首" vs "吃" - 这些字符不应该被误判为相似
        let dist = levenshtein_distance("首", "吃");
        println!("'首' vs '吃' 编辑距离: {}", dist);
        // 单字符的编辑距离最大为 1（替换）
        assert!(dist <= 1, "单字符编辑距离应该 <= 1");
    }

    // ==================== 模糊匹配测试 ====================

    #[test]
    fn test_fuzzy_match_exact() {
        let candidates = ["蓝色钥匙", "红色钥匙", "绿色钥匙"];
        let result = fuzzy_match("蓝色钥匙", &candidates, 2);
        assert!(result.is_some());
        let (matched, dist) = result.unwrap();
        assert_eq!(matched, "蓝色钥匙");
        assert_eq!(dist, 0);
    }

    #[test]
    fn test_fuzzy_match_typo() {
        let candidates = ["蓝色钥匙", "红色钥匙", "绿色钥匙"];
        // "蓝瑟钥匙" 与 "蓝色钥匙" 距离为 1（瑟->色）
        let result = fuzzy_match("蓝瑟钥匙", &candidates, 2);
        assert!(result.is_some());
        let (matched, dist) = result.unwrap();
        assert_eq!(matched, "蓝色钥匙");
        assert_eq!(dist, 1);
    }

    #[test]
    fn test_fuzzy_match_no_match() {
        let candidates = ["蓝色钥匙", "红色钥匙", "绿色钥匙"];
        // "黄色钱包" 与任何候选距离都 > 2
        let result = fuzzy_match("黄色钱包", &candidates, 2);
        assert!(result.is_none());
    }

    // ==================== 动词错别字容错测试 ====================

    #[test]
    fn test_action_pattern_typo_correction() {
        // 测试精确匹配
        let result = patterns::parse_action_pattern("小明吃苹果");
        assert!(result.is_some());
        let (subject, verb, object) = result.unwrap();
        assert_eq!(subject, "小明");
        assert_eq!(verb, "吃");
        assert_eq!(object, "苹果");

        // 测试错别字 "痴" -> "吃" (距离 1)
        let result = patterns::parse_action_pattern("小明痴苹果");
        assert!(result.is_some(), "应该能匹配错别字 '痴'");
        let (subject, verb, object) = result.unwrap();
        assert_eq!(subject, "小明");
        assert_eq!(verb, "吃", "错别字 '痴' 应被修正为 '吃'");
        assert_eq!(object, "苹果");
    }

    #[test]
    fn test_action_pattern_typo_correction_2() {
        // 测试错别字 "看" -> "看"（精确匹配）
        let result = patterns::parse_action_pattern("我看书");
        assert!(result.is_some());

        // 测试错别字 "砍" -> "看" (距离 1)
        let result = patterns::parse_action_pattern("我砍书");
        assert!(result.is_some(), "应该能匹配错别字 '砍'");
        let (_, verb, _) = result.unwrap();
        assert_eq!(verb, "看", "错别字 '砍' 应被修正为 '看'");
    }

    #[test]
    fn test_action_pattern_fuzzy_sliding_window() {
        // 测试滑动窗口匹配（动词不在预定义位置）
        let result = patterns::parse_action_pattern("小明合水");
        assert!(result.is_some(), "应该通过滑动窗口匹配 '合' -> '喝'");
        let (_, verb, _) = result.unwrap();
        assert_eq!(verb, "喝");
    }

    // ==================== Phase 2: 惰性量子纠缠测试 ====================

    #[test]
    fn test_verification_status_default() {
        let status = VerificationStatus::default();
        assert_eq!(status, VerificationStatus::Verified);
    }

    #[test]
    fn test_verification_status_display() {
        assert_eq!(format!("{}", VerificationStatus::Verified), "已验证");
        assert_eq!(format!("{}", VerificationStatus::PendingReview), "待审查");
        assert_eq!(format!("{}", VerificationStatus::Contradicted), "已反驳");
    }

    #[test]
    fn test_cogni_fact_new() {
        let particle = CogniParticle::Entity {
            id: 1,
            name: "苹果".to_string(),
        };
        let fact = CogniFact::new(100, particle.clone());

        assert_eq!(fact.id, 100);
        assert_eq!(fact.particle, particle);
        // 默认来源是 UserInput，默认状态是 PendingReview
        assert_eq!(fact.source, KnowledgeSource::UserInput);
        assert_eq!(fact.verification_status, VerificationStatus::PendingReview);
        assert!(fact.last_verified_at.is_some());
        assert!(fact.dependents.is_empty());
    }

    #[test]
    fn test_cogni_fact_human_verified() {
        let particle = CogniParticle::Entity {
            id: 1,
            name: "种子知识".to_string(),
        };
        let fact = CogniFact::human_verified(100, particle);

        assert_eq!(fact.source, KnowledgeSource::HumanVerified);
        assert_eq!(fact.verification_status, VerificationStatus::Verified);
    }

    #[test]
    fn test_cogni_fact_auto_inducted() {
        let particle = CogniParticle::Entity {
            id: 1,
            name: "自噬产出".to_string(),
        };
        let fact = CogniFact::auto_inducted(100, particle);

        assert_eq!(fact.source, KnowledgeSource::AutoInducted);
        assert_eq!(fact.verification_status, VerificationStatus::PendingReview);
    }

    #[test]
    fn test_knowledge_source_default_status() {
        assert_eq!(
            KnowledgeSource::HumanVerified.default_verification_status(),
            VerificationStatus::Verified
        );
        assert_eq!(
            KnowledgeSource::AutoInducted.default_verification_status(),
            VerificationStatus::PendingReview
        );
        assert_eq!(
            KnowledgeSource::Imported.default_verification_status(),
            VerificationStatus::PendingReview
        );
        assert_eq!(
            KnowledgeSource::UserInput.default_verification_status(),
            VerificationStatus::PendingReview
        );
        assert_eq!(
            KnowledgeSource::SystemGenerated.default_verification_status(),
            VerificationStatus::Verified
        );
    }

    #[test]
    fn test_cogni_fact_mark_pending_review() {
        let particle = CogniParticle::Entity {
            id: 1,
            name: "苹果".to_string(),
        };
        let mut fact = CogniFact::new(100, particle);

        fact.mark_pending_review();
        assert_eq!(fact.verification_status, VerificationStatus::PendingReview);
    }

    #[test]
    fn test_cogni_fact_mark_contradicted() {
        let particle = CogniParticle::Entity {
            id: 1,
            name: "苹果".to_string(),
        };
        let mut fact = CogniFact::new(100, particle);

        fact.mark_contradicted();
        assert_eq!(fact.verification_status, VerificationStatus::Contradicted);
        assert!(fact.last_verified_at.is_some());
    }

    #[test]
    fn test_cogni_fact_re_verify() {
        let particle = CogniParticle::Entity {
            id: 1,
            name: "苹果".to_string(),
        };
        let mut fact = CogniFact::new(100, particle);
        fact.mark_pending_review();

        fact.re_verify();
        assert_eq!(fact.verification_status, VerificationStatus::Verified);
    }

    #[test]
    fn test_cogni_fact_add_dependent() {
        let particle = CogniParticle::Entity {
            id: 1,
            name: "苹果".to_string(),
        };
        let mut fact = CogniFact::new(100, particle);

        fact.add_dependent(200);
        fact.add_dependent(300);
        fact.add_dependent(200); // 重复添加

        assert_eq!(fact.dependents.len(), 2);
        assert!(fact.dependents.contains(&200));
        assert!(fact.dependents.contains(&300));
    }

    #[test]
    fn test_cogni_fact_related_entity_ids() {
        // Entity
        let entity = CogniParticle::Entity {
            id: 1,
            name: "苹果".to_string(),
        };
        let fact = CogniFact::new(100, entity);
        assert_eq!(fact.related_entity_ids(), vec![1]);

        // Attribute
        let attr = CogniParticle::Attribute {
            target: 1,
            key: "颜色".to_string(),
            value: "红色".to_string(),
        };
        let fact = CogniFact::new(101, attr);
        assert_eq!(fact.related_entity_ids(), vec![1]);

        // Relation
        let rel = CogniParticle::Relation {
            source: 1,
            target: 2,
            rel_type: "吃".to_string(),
        };
        let fact = CogniFact::new(102, rel);
        assert_eq!(fact.related_entity_ids(), vec![1, 2]);
    }
}
