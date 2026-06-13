//! 知识管理模块
//!
//! 提供双模标签推断引擎和孤岛归并功能。
//! 让大时钟的知识组织从"静态归档"进化为"动态生命体"。
//!
//! ## 知识闭环加速优化
//!
//! - `local_hash_index`: 局部哈希索引，O(n) → O(1) 候选搜索
//! - `dual_pruner`: 双模预剪枝，快速筛选候选
//! - `closure_batch`: 闭环批量异步处理
//! - `dual_label_engine`: 双模标签推断引擎
//! - `hierarchical_topology`: 分层知识拓扑，三层知识组织架构

pub mod dual_label_engine;
pub mod local_hash_index;
pub mod dual_pruner;
pub mod closure_batch;
pub mod hierarchical_topology;

pub use dual_label_engine::{
    DualLabelEngine, LabelInferenceResult, InferredLabel, LabelSource,
    IsolatedCluster, MergeSuggestion, MergeDecision, LabelMetaKnowledge,
    NodeVerificationStatus,
};

pub use local_hash_index::{
    LocalHashIndex, CogniFeature, HashIndexStats,
};

pub use dual_pruner::{
    DualPruner, KnowledgeCluster, PruneStats,
};

pub use closure_batch::{
    ClosureBatchQueue, PendingCogni, BatchResult, BatchStats,
};
