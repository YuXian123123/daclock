//! 会话管理模块
//!
//! 实现跨会话记忆与迭代闭环，支持大时钟 L5 级智能。
//!
//! # 模块结构
//!
//! ```text
//! session/
//! ├── mod.rs           - 模块入口（本文件）
//! ├── snapshot.rs      - 会话快照数据结构
//! ├── manager.rs       - 跨会话管理器
//! ├── resource_budget.rs - 资源预算管理
//! └── knowledge_merger.rs - 历史知识合并
//! ```
//!
//! # 核心能力
//!
//! 1. **会话快照**：完整序列化研究状态，支持 JSON 格式存储
//! 2. **自动保存**：定期保存快照，不阻塞主流程
//! 3. **自动恢复**：启动时检测并恢复上次会话
//! 4. **资源预算**：预估任务资源消耗，防止资源耗尽
//! 5. **知识合并**：跨会话知识去重合并，隔离矛盾
//!
//! # 使用示例
//!
//! ```ignore
//! use session::{CrossSessionManager, SessionSnapshot, ResourceBudget};
//!
//! // 创建跨会话管理器
//! let mut manager = CrossSessionManager::new("./sessions")?;
//!
//! // 尝试恢复上次会话
//! if let Some(snapshot) = manager.recover()? {
//!     println!("恢复会话: {}", snapshot.metadata.session_id);
//!     // 恢复知识库...
//! }
//!
//! // 运行时定期保存
//! manager.maybe_auto_save(&knowledge, &params, &baselines, &stats)?;
//!
//! // 关闭时保存
//! manager.save_on_shutdown(&knowledge, &params, &baselines, &stats)?;
//! ```
//!
//! # L5 集成
//!
//! 此模块为 L5 级智能的基础设施：
//! - Phase 1: 跨会话记忆（本模块）
//! - Phase 2: 全局问题发现引擎（依赖本模块的状态恢复）
//! - Phase 3: 多项目资源调度器（依赖本模块的资源预算）

pub mod snapshot;
pub mod manager;
pub mod resource_budget;
pub mod knowledge_merger;

// 重新导出主要类型
pub use snapshot::{
    SessionSnapshot, SnapshotMetadata, SnapshotSource,
    KnowledgeSnapshot, KnowledgeDiff, EvolutionSnapshot,
    ProblemPoolSnapshot, ProblemEntry, SchedulerSnapshot,
    ResearchHistoryEntry, LongTermGoal, GoalStatus, SessionStats,
    current_timestamp, generate_session_id, SnapshotError,
};

pub use manager::{
    CrossSessionManager, ManagerConfig, ManagerStats,
    RecoveryStrategy, SessionError,
};

pub use resource_budget::{
    ResourceBudget, ResourceUsagePercent, BudgetTracker,
    BudgetAlert, AlertType, TaskType, BudgetError, BudgetStats,
};

pub use knowledge_merger::{
    KnowledgeMerger, IncrementalMerger,
    MergeResult, MergeStats, MergeStrategy, MergeError,
    ContradictionEntry, ContradictionType,
};

/// 会话模块版本
pub const SESSION_MODULE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// 默认快照目录
pub const DEFAULT_SNAPSHOT_DIR: &str = "sessions";

/// 默认自动保存间隔（秒）
pub const DEFAULT_AUTO_SAVE_INTERVAL_SECS: u64 = 60;

/// 默认最大历史快照数
pub const DEFAULT_MAX_HISTORY_SNAPSHOTS: usize = 10;

// ============ 便捷函数 ============

/// 创建默认配置的跨会话管理器
pub fn create_default_manager() -> Result<CrossSessionManager, SessionError> {
    CrossSessionManager::new(DEFAULT_SNAPSHOT_DIR)
}

/// 检查是否存在上次会话
pub fn has_previous_session() -> bool {
    std::path::Path::new(DEFAULT_SNAPSHOT_DIR)
        .join("latest.json")
        .exists()
}

/// 快速恢复上次会话
pub fn quick_recover() -> Result<Option<SessionSnapshot>, SessionError> {
    let manager = create_default_manager()?;
    manager.recover()
}

// ============ 测试 ============

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_create_default_manager() {
        let temp_dir = TempDir::new().unwrap();
        std::env::set_current_dir(temp_dir.path()).ok();

        let result = create_default_manager();
        assert!(result.is_ok());
    }

    #[test]
    fn test_module_version() {
        assert!(!SESSION_MODULE_VERSION.is_empty());
    }

    #[test]
    fn test_default_constants() {
        assert_eq!(DEFAULT_AUTO_SAVE_INTERVAL_SECS, 60);
        assert_eq!(DEFAULT_MAX_HISTORY_SNAPSHOTS, 10);
    }
}
