//! 会话快照模块
//!
//! 实现完整的研究状态序列化与反序列化，支持跨会话持续迭代。
//!
//! # 架构
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────┐
//! │                    SessionSnapshot                          │
//! ├─────────────────────────────────────────────────────────────┤
//! │  - version: 快照版本                                        │
//! │  - timestamp: 创建时间戳                                    │
//! │  - session_id: 会话唯一标识                                 │
//! │  - active_projects: 活跃项目列表                            │
//! │  - problem_pool: 问题池状态                                 │
//! │  - knowledge_snapshot: 全局知识库快照                       │
//! │  - evolution_state: 参数进化状态                            │
//! │  - long_term_goals: 长期研究目标                            │
//! │  - research_history: 研究历史摘要                           │
//! └─────────────────────────────────────────────────────────────┘
//! ```
//!
//! # 使用示例
//!
//! ```ignore
//! use session::snapshot::{SessionSnapshot, SnapshotMetadata};
//!
//! // 创建快照
//! let snapshot = SessionSnapshot::from_current_state(&scheduler, &discovery_engine);
//!
//! // 序列化为 JSON
//! let json = serde_json::to_string_pretty(&snapshot)?;
//!
//! // 从 JSON 恢复
//! let recovered: SessionSnapshot = serde_json::from_str(&json)?;
//! ```

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

// 导入现有类型用于快照
use crate::probe::parser_generator::FactStore;
use crate::evolution::{EvolvableParam, ParamModule};

/// 生成当前时间戳（秒）
pub fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// 生成唯一会话ID
pub fn generate_session_id() -> String {
    format!("session_{}", current_timestamp())
}

/// 快照元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotMetadata {
    /// 快照版本（兼容性检查）
    pub version: String,
    /// 创建时间戳
    pub timestamp: u64,
    /// 会话ID
    pub session_id: String,
    /// 大时钟版本
    pub clock_version: String,
    /// 快照来源（自动保存/手动保存/关闭时保存）
    pub source: SnapshotSource,
}

/// 快照来源
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SnapshotSource {
    /// 自动保存
    AutoSave,
    /// 手动保存
    ManualSave,
    /// 关闭时保存
    ShutdownSave,
    /// 崩溃恢复
    CrashRecovery,
}

/// 会话快照（完整的研究状态）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSnapshot {
    /// 元数据
    pub metadata: SnapshotMetadata,

    // === 核心状态 ===
    /// 全局知识库快照
    pub knowledge_snapshot: KnowledgeSnapshot,

    /// 参数进化状态
    pub evolution_state: EvolutionSnapshot,

    /// 问题池状态（L5：全局问题发现引擎）
    pub problem_pool: ProblemPoolSnapshot,

    /// 调度器状态（L5：多项目资源调度器）
    pub scheduler_state: SchedulerSnapshot,

    // === 历史记录 ===
    /// 研究历史摘要
    pub research_history: Vec<ResearchHistoryEntry>,

    /// 长期研究目标
    pub long_term_goals: Vec<LongTermGoal>,

    // === 统计信息 ===
    /// 会话统计
    pub stats: SessionStats,
}

/// 知识库快照
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeSnapshot {
    /// 事实存储
    pub facts: HashMap<String, String>,

    /// 关联关系
    pub relations: HashMap<String, Vec<String>>,

    /// 知识图边
    pub knowledge_edges: HashMap<String, Vec<(String, String)>>, // (边类型, 目标ID)

    /// 知识条目总数
    pub total_facts: usize,

    /// 知识边总数
    pub total_edges: usize,

    /// 快照哈希（用于去重）
    pub content_hash: String,
}

impl From<&FactStore> for KnowledgeSnapshot {
    fn from(store: &FactStore) -> Self {
        let total_facts = store.facts.len();
        let total_edges = store.knowledge_edges.values().map(|v| v.len()).sum();

        // 转换知识边为可序列化格式
        let knowledge_edges: HashMap<String, Vec<(String, String)>> = store
            .knowledge_edges
            .iter()
            .map(|(k, v)| {
                let edges: Vec<(String, String)> = v
                    .iter()
                    .map(|(edge, target)| (format!("{}", edge), target.clone()))
                    .collect();
                (k.clone(), edges)
            })
            .collect();

        // 计算内容哈希
        let content_hash = Self::calculate_hash(&store.facts, &knowledge_edges);

        Self {
            facts: store.facts.clone(),
            relations: store.relations.clone(),
            knowledge_edges,
            total_facts,
            total_edges,
            content_hash,
        }
    }
}

impl KnowledgeSnapshot {
    /// 计算内容哈希
    fn calculate_hash(
        facts: &HashMap<String, String>,
        edges: &HashMap<String, Vec<(String, String)>>,
    ) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();

        // 对 facts 按键排序后哈希
        let mut sorted_facts: Vec<_> = facts.iter().collect();
        sorted_facts.sort_by_key(|(k, _)| *k);
        for (k, v) in sorted_facts {
            k.hash(&mut hasher);
            v.hash(&mut hasher);
        }

        // 对 edges 按键排序后哈希
        let mut sorted_edges: Vec<_> = edges.iter().collect();
        sorted_edges.sort_by_key(|(k, _)| *k);
        for (k, v) in sorted_edges {
            k.hash(&mut hasher);
            let mut sorted_v: Vec<_> = v.iter().collect();
            sorted_v.sort();
            for (edge_type, target) in sorted_v {
                edge_type.hash(&mut hasher);
                target.hash(&mut hasher);
            }
        }

        format!("{:016x}", hasher.finish())
    }

    /// 转换为 FactStore
    pub fn to_fact_store(&self) -> FactStore {
        use crate::probe::parser_generator::KnowledgeEdge;

        // 转换知识边
        let knowledge_edges: HashMap<String, Vec<(KnowledgeEdge, String)>> = self
            .knowledge_edges
            .iter()
            .map(|(k, v)| {
                let edges: Vec<(KnowledgeEdge, String)> = v
                    .iter()
                    .filter_map(|(edge_type, target)| {
                        // 尝试解析边类型
                        match edge_type.as_str() {
                            "RelatedTo" => Some((KnowledgeEdge::RelatedTo, target.clone())),
                            "InstanceOf" => Some((KnowledgeEdge::InstanceOf, target.clone())),
                            "InferredFrom" => Some((KnowledgeEdge::InferredFrom, target.clone())),
                            "Calls" => Some((KnowledgeEdge::Calls, target.clone())),
                            "References" => Some((KnowledgeEdge::References, target.clone())),
                            "Contains" => Some((KnowledgeEdge::Contains, target.clone())),
                            "MethodOf" => Some((KnowledgeEdge::MethodOf, target.clone())),
                            "DocReferences" => Some((KnowledgeEdge::DocReferences, target.clone())),
                            "Inherits" => Some((KnowledgeEdge::Inherits, target.clone())),
                            "Imports" => Some((KnowledgeEdge::Imports, target.clone())),
                            _ => None, // 忽略未知边类型
                        }
                    })
                    .collect();
                (k.clone(), edges)
            })
            .collect();

        FactStore {
            facts: self.facts.clone(),
            relations: self.relations.clone(),
            knowledge_edges,
            fact_labels: HashMap::new(),
            fact_domains: HashMap::new(),
            verification_statuses: HashMap::new(),
        }
    }

    /// 计算与另一个快照的差异
    pub fn diff(&self, other: &KnowledgeSnapshot) -> KnowledgeDiff {
        let added_facts: Vec<String> = other
            .facts
            .keys()
            .filter(|k| !self.facts.contains_key(*k))
            .cloned()
            .collect();

        let removed_facts: Vec<String> = self
            .facts
            .keys()
            .filter(|k| !other.facts.contains_key(*k))
            .cloned()
            .collect();

        let modified_facts: Vec<String> = self
            .facts
            .iter()
            .filter(|(k, v)| {
                other.facts.get(*k).map_or(false, |other_v| other_v != *v)
            })
            .map(|(k, _)| k.clone())
            .collect();

        KnowledgeDiff {
            added_facts,
            removed_facts,
            modified_facts,
            added_count: other.facts.len().saturating_sub(self.facts.len()),
        }
    }

    /// 估计内存占用（字节）
    pub fn estimated_size(&self) -> usize {
        let facts_size: usize = self
            .facts
            .iter()
            .map(|(k, v)| k.len() + v.len())
            .sum();

        let relations_size: usize = self
            .relations
            .iter()
            .map(|(k, v)| k.len() + v.iter().map(|s| s.len()).sum::<usize>())
            .sum();

        let edges_size: usize = self
            .knowledge_edges
            .iter()
            .map(|(k, v)| k.len() + v.iter().map(|(e, t)| e.len() + t.len()).sum::<usize>())
            .sum();

        facts_size + relations_size + edges_size
    }
}

/// 知识差异
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeDiff {
    /// 新增的事实
    pub added_facts: Vec<String>,
    /// 删除的事实
    pub removed_facts: Vec<String>,
    /// 修改的事实
    pub modified_facts: Vec<String>,
    /// 净增数量
    pub added_count: usize,
}

/// 参数进化状态快照
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvolutionSnapshot {
    /// 可进化参数列表
    pub params: Vec<ParamSnapshotEntry>,

    /// 性能基线
    pub baselines: HashMap<String, f64>,

    /// 版本历史摘要
    pub version_history: Vec<String>,

    /// 是否启用
    pub enabled: bool,
}

/// 参数快照条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamSnapshotEntry {
    /// 参数名称
    pub name: String,
    /// 当前值
    pub current_value: f64,
    /// 最小值
    pub min_value: f64,
    /// 最大值
    pub max_value: f64,
    /// 调整步长
    pub step: f64,
    /// 所属模块
    pub module: String,
    /// 调整次数
    pub adjustment_count: usize,
}

impl From<&EvolvableParam> for ParamSnapshotEntry {
    fn from(param: &EvolvableParam) -> Self {
        Self {
            name: param.name.clone(),
            current_value: param.current_value,
            min_value: param.min_value,
            max_value: param.max_value,
            step: param.adjustment_step,
            module: format!("{:?}", param.module),
            adjustment_count: param.history.len(),
        }
    }
}

/// 问题池快照（L5 前置：为全局问题发现引擎预留）
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProblemPoolSnapshot {
    /// 问题列表
    pub problems: Vec<ProblemEntry>,

    /// 问题总数
    pub total_count: usize,

    /// 最大问题数
    pub max_size: usize,
}

/// 问题条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProblemEntry {
    /// 问题ID
    pub id: String,
    /// 问题陈述
    pub statement: String,
    /// 发现来源
    pub source: String,
    /// 预估价值
    pub estimated_value: f32,
    /// 预估难度
    pub estimated_difficulty: f32,
    /// 优先级评分
    pub priority_score: f32,
    /// 发现时间
    pub discovered_at: u64,
}

/// 调度器快照（L5 前置：为多项目资源调度器预留）
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SchedulerSnapshot {
    /// 当前推进阶段
    pub current_phase: String,

    /// 阶段序号
    pub phase_index: usize,

    /// 执行的调度周期数
    pub schedule_cycles: u64,

    /// 最大并发项目数
    pub max_concurrent: usize,
}

/// 研究历史条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchHistoryEntry {
    /// 时间戳
    pub timestamp: u64,
    /// 动作类型
    pub action: String,
    /// 描述
    pub description: String,
    /// 结果
    pub result: String,
    /// 获得的知识数量
    pub knowledge_gained: usize,
}

/// 长期研究目标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LongTermGoal {
    /// 目标ID
    pub id: String,
    /// 目标描述
    pub description: String,
    /// 创建时间
    pub created_at: u64,
    /// 目标截止时间（可选）
    pub deadline: Option<u64>,
    /// 子目标ID列表
    pub sub_goals: Vec<String>,
    /// 整体进度 (0.0 - 1.0)
    pub progress: f32,
    /// 目标状态
    pub status: GoalStatus,
}

/// 目标状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum GoalStatus {
    /// 待开始
    Pending,
    /// 进行中
    InProgress,
    /// 已完成
    Completed,
    /// 已取消
    Cancelled,
    /// 已暂停
    Paused,
}

/// 会话统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionStats {
    /// 研究循环执行次数
    pub research_cycles: u64,

    /// 搜索次数
    pub search_count: u64,

    /// 认知素提取次数
    pub cognis_extractions: u64,

    /// 三维裁决次数
    pub adjudications: u64,

    /// 参数调整次数
    pub param_adjustments: u64,

    /// 知识闭环次数
    pub knowledge_closures: u64,

    /// 总运行时间（秒）
    pub total_runtime_secs: u64,

    /// 空闲时间（秒）
    pub idle_time_secs: u64,

    /// 主动优化触发次数
    pub proactive_optimizations: u64,
}

impl Default for SessionStats {
    fn default() -> Self {
        Self {
            research_cycles: 0,
            search_count: 0,
            cognis_extractions: 0,
            adjudications: 0,
            param_adjustments: 0,
            knowledge_closures: 0,
            total_runtime_secs: 0,
            idle_time_secs: 0,
            proactive_optimizations: 0,
        }
    }
}

// ============ 会话快照实现 ============

impl SessionSnapshot {
    /// 创建新的会话快照
    pub fn new(knowledge: &FactStore) -> Self {
        Self {
            metadata: SnapshotMetadata {
                version: env!("CARGO_PKG_VERSION").to_string(),
                timestamp: current_timestamp(),
                session_id: generate_session_id(),
                clock_version: env!("CARGO_PKG_VERSION").to_string(),
                source: SnapshotSource::AutoSave,
            },
            knowledge_snapshot: KnowledgeSnapshot::from(knowledge),
            evolution_state: EvolutionSnapshot::default(),
            problem_pool: ProblemPoolSnapshot::default(),
            scheduler_state: SchedulerSnapshot::default(),
            research_history: Vec::new(),
            long_term_goals: Vec::new(),
            stats: SessionStats::default(),
        }
    }

    /// 设置快照来源
    pub fn with_source(mut self, source: SnapshotSource) -> Self {
        self.metadata.source = source;
        self
    }

    /// 设置参数进化状态
    pub fn with_evolution(mut self, params: &[EvolvableParam], baselines: &HashMap<String, f64>) -> Self {
        self.evolution_state = EvolutionSnapshot {
            params: params.iter().map(ParamSnapshotEntry::from).collect(),
            baselines: baselines.clone(),
            version_history: Vec::new(),
            enabled: true,
        };
        self
    }

    /// 添加研究历史条目
    pub fn add_history_entry(&mut self, action: &str, description: &str, result: &str, knowledge_gained: usize) {
        self.research_history.push(ResearchHistoryEntry {
            timestamp: current_timestamp(),
            action: action.to_string(),
            description: description.to_string(),
            result: result.to_string(),
            knowledge_gained,
        });

        // 限制历史条目数量
        if self.research_history.len() > 1000 {
            self.research_history.remove(0);
        }
    }

    /// 估计快照大小（字节）
    pub fn estimated_size(&self) -> usize {
        self.knowledge_snapshot.estimated_size()
            + std::mem::size_of_val(&self.metadata)
            + std::mem::size_of_val(&self.evolution_state)
            + std::mem::size_of_val(&self.problem_pool)
            + std::mem::size_of_val(&self.scheduler_state)
            + self.research_history.len() * 200  // 估计每个条目 200 字节
            + self.long_term_goals.len() * 100
    }

    /// 验证快照完整性
    pub fn validate(&self) -> Result<(), SnapshotError> {
        // 检查版本兼容性
        if self.metadata.version.is_empty() {
            return Err(SnapshotError::InvalidVersion);
        }

        // 检查知识库完整性
        if self.knowledge_snapshot.total_facts != self.knowledge_snapshot.facts.len() {
            return Err(SnapshotError::KnowledgeCountMismatch);
        }

        // 检查时间戳有效性
        if self.metadata.timestamp == 0 {
            return Err(SnapshotError::InvalidTimestamp);
        }

        Ok(())
    }
}

impl Default for EvolutionSnapshot {
    fn default() -> Self {
        Self {
            params: Vec::new(),
            baselines: HashMap::new(),
            version_history: Vec::new(),
            enabled: true,
        }
    }
}

/// 快照错误
#[derive(Debug, Clone, thiserror::Error)]
pub enum SnapshotError {
    #[error("无效的快照版本")]
    InvalidVersion,

    #[error("知识条目数量不匹配")]
    KnowledgeCountMismatch,

    #[error("无效的时间戳")]
    InvalidTimestamp,

    #[error("序列化失败: {0}")]
    SerializationError(String),

    #[error("反序列化失败: {0}")]
    DeserializationError(String),

    #[error("IO 错误: {0}")]
    IoError(String),

    #[error("快照损坏: {0}")]
    Corrupted(String),
}

// ============ 测试 ============

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_knowledge_snapshot_creation() {
        let store = FactStore::default();
        let snapshot = KnowledgeSnapshot::from(&store);

        assert!(snapshot.total_facts > 0);
        assert!(!snapshot.content_hash.is_empty());
    }

    #[test]
    fn test_knowledge_snapshot_roundtrip() {
        let store = FactStore::default();
        let snapshot = KnowledgeSnapshot::from(&store);

        let recovered = snapshot.to_fact_store();
        assert_eq!(recovered.facts.len(), store.facts.len());
    }

    #[test]
    fn test_session_snapshot_creation() {
        let store = FactStore::default();
        let snapshot = SessionSnapshot::new(&store);

        assert!(!snapshot.metadata.session_id.is_empty());
        assert!(snapshot.validate().is_ok());
    }

    #[test]
    fn test_session_snapshot_serialization() {
        let store = FactStore::default();
        let snapshot = SessionSnapshot::new(&store);

        let json = serde_json::to_string(&snapshot).unwrap();
        let recovered: SessionSnapshot = serde_json::from_str(&json).unwrap();

        assert_eq!(recovered.metadata.session_id, snapshot.metadata.session_id);
        assert_eq!(recovered.knowledge_snapshot.total_facts, snapshot.knowledge_snapshot.total_facts);
    }

    #[test]
    fn test_knowledge_diff() {
        let mut store1 = FactStore::default();
        let store2 = FactStore::default();

        // 添加一些差异
        store1.facts.insert("test_1".to_string(), "value1".to_string());

        let snap1 = KnowledgeSnapshot::from(&store1);
        let snap2 = KnowledgeSnapshot::from(&store2);

        let diff = snap1.diff(&snap2);
        assert!(diff.removed_facts.contains(&"test_1".to_string()));
    }

    #[test]
    fn test_history_entry_limit() {
        let store = FactStore::default();
        let mut snapshot = SessionSnapshot::new(&store);

        // 添加超过限制的条目
        for i in 0..1100 {
            snapshot.add_history_entry("test", &format!("entry {}", i), "ok", 0);
        }

        // 应该被限制在 1000 条以内
        assert!(snapshot.research_history.len() <= 1000);
    }

    #[test]
    fn test_estimated_size() {
        let store = FactStore::default();
        let snapshot = SessionSnapshot::new(&store);

        let size = snapshot.estimated_size();
        // 快照大小应该是正数
        assert!(size > 0);
    }
}
