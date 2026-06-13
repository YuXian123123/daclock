//! 问题发现引擎模块
//!
//! 让大时钟自主发现值得研究的问题。扫描知识边界、分析矛盾模式、归纳元知识，
//! 构建按优先级排序的问题池。
//!
//! # 核心能力
//!
//! 1. **知识边界扫描**：发现孤岛群之间的潜在关联
//! 2. **矛盾聚类分析**：识别重复出现的矛盾模式
//! 3. **元知识归纳**：从标签进化历史中归纳研究问题
//! 4. **问题价值评估**：综合新颖性、可行性、相关性评分
//! 5. **三维裁决集成**：高价值问题通过裁决后进入研究队列
//!
//! # 模块结构
//!
//! ```text
//! discovery/
//! ├── mod.rs                    - 模块入口
//! ├── problem_discovery_engine.rs - 核心引擎
//! ├── boundary_scanner.rs       - 知识边界扫描
//! ├── paradox_clustering.rs     - 矛盾聚类分析
//! └── value_assessor.rs         - 问题价值评估
//! ```
//!
//! # 使用示例
//!
//! ```ignore
//! use discovery::{ProblemDiscoveryEngine, ProblemPool};
//!
//! // 创建问题发现引擎
//! let engine = ProblemDiscoveryEngine::new(knowledge);
//!
//! // 执行全面扫描
//! let problems = engine.discover();
//!
//! // 提交给三维裁决
//! for problem in problems {
//!     let verdict = engine.submit_to_trinity(&problem);
//!     if verdict.final_approve {
//!         engine.problem_pool.add(problem);
//!     }
//! }
//! ```

pub mod problem_discovery_engine;
pub mod boundary_scanner;
pub mod paradox_clustering;
pub mod value_assessor;

// 重新导出核心类型
pub use problem_discovery_engine::{
    ProblemDiscoveryEngine, ProblemPool, ProblemPoolConfig,
};

pub use boundary_scanner::{
    BoundaryScanner, BoundaryScanResult, KnowledgeClusterInfo,
};

pub use paradox_clustering::{
    ParadoxClustering, ParadoxCluster, ParadoxPattern,
};

pub use value_assessor::{
    ValueAssessor, ValueAssessment, AssessmentDimension,
};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 发现的问题
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredProblem {
    /// 问题ID
    pub id: String,

    /// 问题陈述
    pub statement: String,

    /// 发现来源
    pub source: ProblemSource,

    /// 预估价值 (0-1)
    pub estimated_value: f32,

    /// 预估难度 (0-1)
    pub estimated_difficulty: f32,

    /// 优先级评分 (综合价值/难度)
    pub priority_score: f32,

    /// 相关知识节点
    pub related_nodes: Vec<String>,

    /// 发现时间
    pub discovered_at: DateTime<Utc>,
}

impl DiscoveredProblem {
    /// 创建新问题
    pub fn new(statement: String, source: ProblemSource) -> Self {
        let id = format!("prob_{}", uuid::Uuid::new_v4());
        Self {
            id,
            statement,
            source,
            estimated_value: 0.5,
            estimated_difficulty: 0.5,
            priority_score: 0.5,
            related_nodes: Vec::new(),
            discovered_at: Utc::now(),
        }
    }

    /// 设置价值评估
    pub fn with_assessment(mut self, value: f32, difficulty: f32) -> Self {
        self.estimated_value = value;
        self.estimated_difficulty = difficulty;
        // 优先级 = 价值 / (难度 + 0.1) （避免除零）
        self.priority_score = value / (difficulty + 0.1);
        self
    }

    /// 设置相关知识节点
    pub fn with_related_nodes(mut self, nodes: Vec<String>) -> Self {
        self.related_nodes = nodes;
        self
    }
}

/// 问题来源
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProblemSource {
    /// 知识边界扫描 - 发现拓扑相似的孤岛对
    KnowledgeBoundary {
        /// 孤岛A的ID
        cluster_a: String,
        /// 孤岛B的ID
        cluster_b: String,
        /// 拓扑相似度
        similarity: f32,
    },

    /// 矛盾聚类 - 发现重复出现的矛盾模式
    ParadoxClustering {
        /// 矛盾类型
        paradox_type: String,
        /// 出现次数
        occurrence_count: usize,
    },

    /// 元知识归纳 - 从标签进化中归纳
    MetaKnowledgeInduction {
        /// 发现的模式
        pattern: String,
        /// 置信度
        confidence: f32,
    },

    /// 好奇心驱动 - 认知真空触发
    CuriosityDriven {
        /// 真空类型
        vacuum_type: String,
        /// 真空评分
        vacuum_score: f32,
    },

    /// 用户请求 - 用户明确提出
    UserRequested {
        /// 用户输入
        user_input: String,
    },
}

impl ProblemSource {
    /// 获取来源类型名称
    pub fn type_name(&self) -> &'static str {
        match self {
            ProblemSource::KnowledgeBoundary { .. } => "知识边界",
            ProblemSource::ParadoxClustering { .. } => "矛盾聚类",
            ProblemSource::MetaKnowledgeInduction { .. } => "元知识归纳",
            ProblemSource::CuriosityDriven { .. } => "好奇心驱动",
            ProblemSource::UserRequested { .. } => "用户请求",
        }
    }
}

/// 三维裁决结果（用于问题审批）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProblemVerdict {
    /// 问题ID
    pub problem_id: String,

    /// 黑塔意见（新颖性评估）
    pub black_tower_opinion: GeniusOpinion,

    /// 螺丝咕姆意见（安全性验证）
    pub screwllum_opinion: GeniusOpinion,

    /// 拉蒂奥意见（优雅度评估）
    pub latio_opinion: GeniusOpinion,

    /// 最终是否通过
    pub final_approve: bool,

    /// 建议优先级调整
    pub suggested_priority: f32,
}

/// 单个天才的意见
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeniusOpinion {
    /// 天才名称
    pub name: String,

    /// 是否同意
    pub approve: bool,

    /// 评分 (0-1)
    pub score: f32,

    /// 理由
    pub reason: String,
}

/// 问题发现配置
#[derive(Debug, Clone)]
pub struct DiscoveryConfig {
    /// 问题池最大大小
    pub max_pool_size: usize,

    /// 扫描冷却时间（秒）
    pub scan_cooldown_secs: u64,

    /// 相似度阈值（用于边界扫描）
    pub similarity_threshold: f32,

    /// 矛盾出现次数阈值
    pub paradox_occurrence_threshold: usize,

    /// 元知识置信度阈值
    pub meta_confidence_threshold: f32,

    /// 是否启用各发现策略
    pub enable_boundary_scan: bool,
    pub enable_paradox_clustering: bool,
    pub enable_meta_induction: bool,
    pub enable_curiosity: bool,
}

impl Default for DiscoveryConfig {
    fn default() -> Self {
        Self {
            max_pool_size: 50,
            scan_cooldown_secs: 300, // 5分钟
            similarity_threshold: 0.6,
            paradox_occurrence_threshold: 3,
            meta_confidence_threshold: 0.7,
            enable_boundary_scan: true,
            enable_paradox_clustering: true,
            enable_meta_induction: true,
            enable_curiosity: true,
        }
    }
}

/// 问题发现统计
#[derive(Debug, Clone, Default)]
pub struct DiscoveryStats {
    /// 总扫描次数
    pub total_scans: usize,

    /// 发现的问题总数
    pub total_problems_found: usize,

    /// 各来源发现数量
    pub boundary_found: usize,
    pub paradox_found: usize,
    pub meta_found: usize,
    pub curiosity_found: usize,

    /// 三维裁决通过数
    pub trinity_approved: usize,

    /// 三维裁决拒绝数
    pub trinity_rejected: usize,

    /// 当前问题池大小
    pub pool_size: usize,
}

// ============ 测试 ============

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_discovered_problem_creation() {
        let source = ProblemSource::KnowledgeBoundary {
            cluster_a: "cluster_a".to_string(),
            cluster_b: "cluster_b".to_string(),
            similarity: 0.78,
        };

        let problem = DiscoveredProblem::new(
            "跨语言函数调用模式研究".to_string(),
            source,
        );

        assert!(!problem.id.is_empty());
        assert_eq!(problem.statement, "跨语言函数调用模式研究");
        assert_eq!(problem.source.type_name(), "知识边界");
    }

    #[test]
    fn test_problem_with_assessment() {
        let source = ProblemSource::CuriosityDriven {
            vacuum_type: "KnowledgeBoundary".to_string(),
            vacuum_score: 0.85,
        };

        let problem = DiscoveredProblem::new("测试问题".to_string(), source)
            .with_assessment(0.8, 0.5);

        assert_eq!(problem.estimated_value, 0.8);
        // priority = 0.8 / (0.5 + 0.1) ≈ 1.33
        assert!(problem.priority_score > 1.0);
    }

    #[test]
    fn test_default_config() {
        let config = DiscoveryConfig::default();
        assert_eq!(config.max_pool_size, 50);
        assert_eq!(config.scan_cooldown_secs, 300);
        assert!(config.enable_boundary_scan);
    }

    #[test]
    fn test_problem_source_type_name() {
        let sources = [
            ProblemSource::KnowledgeBoundary { cluster_a: "a".to_string(), cluster_b: "b".to_string(), similarity: 0.5 },
            ProblemSource::ParadoxClustering { paradox_type: "type".to_string(), occurrence_count: 5 },
            ProblemSource::MetaKnowledgeInduction { pattern: "pattern".to_string(), confidence: 0.8 },
            ProblemSource::CuriosityDriven { vacuum_type: "vacuum".to_string(), vacuum_score: 0.7 },
            ProblemSource::UserRequested { user_input: "input".to_string() },
        ];

        let names = ["知识边界", "矛盾聚类", "元知识归纳", "好奇心驱动", "用户请求"];
        for (source, name) in sources.iter().zip(names.iter()) {
            assert_eq!(source.type_name(), *name);
        }
    }
}