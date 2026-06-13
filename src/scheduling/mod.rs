//! 多项目资源调度器
//!
//! 让大时钟从单兵作战升级为多线并行的科学家。
//! 管理多个研究项目，分配全局资源，实现项目间知识共享。
//!
//! # 核心功能
//!
//! 1. **项目创建**：从问题池中的问题创建研究项目
//! 2. **资源分配**：按优先级分配 CPU、内存、API 配额
//! 3. **调度周期**：根据优先级和资源可用性执行研究步骤
//! 4. **知识共享**：将已完成项目的知识注入全局知识库
//!
//! # 安全约束
//!
//! - 最大并发项目数硬限制为 3（可配置）
//! - 全局资源硬限制不可突破
//! - 项目间知识共享前必须通过只读代理验证
//!
//! # 模块结构
//!
//! ```text
//! scheduling/
//! ├── mod.rs              - 模块入口，核心类型定义
//! ├── project.rs          - 研究项目定义
//! ├── resource_pool.rs    - 全局资源池
//! ├── scheduler.rs        - 调度器核心
//! └── knowledge_sharing.rs - 项目间知识共享
//! ```
//!
//! # 使用示例
//!
//! ```ignore
//! use scheduling::{MultiProjectScheduler, SchedulingStrategy};
//!
//! // 创建调度器
//! let mut scheduler = MultiProjectScheduler::new(global_resources, strategy);
//!
//! // 从问题创建项目
//! let project_id = scheduler.create_project(problem);
//!
//! // 执行调度周期
//! let actions = scheduler.schedule_cycle();
//!
//! // 查看状态
//! println!("运行中项目: {}", scheduler.running_projects().len());
//! ```

pub mod project;
pub mod resource_pool;
pub mod scheduler;
pub mod knowledge_sharing;

// 重新导出核心类型
pub use project::{ResearchProject, ProjectState, ProjectStats, ProjectPriority};
pub use resource_pool::{GlobalResourcePool, ResourceAllocation, ResourceBudget};
pub use scheduler::{MultiProjectScheduler, ScheduleAction, SchedulingStrategy};
pub use knowledge_sharing::{KnowledgeSharing, SharedKnowledge, SharingResult};

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// 调度器配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchedulerConfig {
    /// 最大并发项目数（硬限制）
    pub max_concurrent_projects: usize,

    /// 调度周期间隔（毫秒）
    pub schedule_interval_ms: u64,

    /// 项目超时时间（秒）
    pub project_timeout_secs: u64,

    /// 是否启用知识共享
    pub enable_knowledge_sharing: bool,

    /// 知识共享验证模式
    pub knowledge_sharing_validation: SharingValidationMode,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            max_concurrent_projects: 3,
            schedule_interval_ms: 1000,
            project_timeout_secs: 3600, // 1小时
            enable_knowledge_sharing: true,
            knowledge_sharing_validation: SharingValidationMode::ReadOnlyProxy,
        }
    }
}

/// 知识共享验证模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SharingValidationMode {
    /// 禁用验证（不推荐）
    NoValidation,

    /// 只读代理验证（推荐）
    ReadOnlyProxy,

    /// 完整验证（安全但慢）
    FullValidation,
}

/// 调度决策
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchedulingDecision {
    /// 决策ID
    pub id: String,

    /// 目标项目ID
    pub project_id: String,

    /// 决策类型
    pub action: ScheduleAction,

    /// 分配的资源
    pub allocated_resources: ResourceAllocation,

    /// 决策原因
    pub reason: String,

    /// 决策时间
    pub timestamp: DateTime<Utc>,
}

/// 调度统计
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SchedulerStats {
    /// 总项目数
    pub total_projects_created: usize,

    /// 已完成项目数
    pub completed_projects: usize,

    /// 失败项目数
    pub failed_projects: usize,

    /// 总调度周期数
    pub total_schedule_cycles: u64,

    /// 总知识共享次数
    pub knowledge_sharing_count: usize,

    /// 资源利用率（百分比）
    pub resource_utilization: f32,

    /// 平均项目完成时间（秒）
    pub avg_project_duration_secs: f64,
}

// ============ 测试 ============

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scheduler_config_default() {
        let config = SchedulerConfig::default();
        assert_eq!(config.max_concurrent_projects, 3);
        assert!(config.enable_knowledge_sharing);
        assert_eq!(config.knowledge_sharing_validation, SharingValidationMode::ReadOnlyProxy);
    }

    #[test]
    fn test_scheduling_decision_creation() {
        let decision = SchedulingDecision {
            id: "decision_1".to_string(),
            project_id: "project_1".to_string(),
            action: ScheduleAction::StartProject { project_id: "project_1".to_string() },
            allocated_resources: ResourceAllocation::default(),
            reason: "高优先级项目".to_string(),
            timestamp: Utc::now(),
        };

        assert_eq!(decision.project_id, "project_1");
    }

    #[test]
    fn test_scheduler_stats() {
        let mut stats = SchedulerStats::default();
        stats.total_projects_created = 5;
        stats.completed_projects = 3;

        assert_eq!(stats.total_projects_created, 5);
        assert_eq!(stats.completed_projects, 3);
    }
}
