//! 资源预算管理模块
//!
//! 实现任务资源预估和超预算告警，防止资源耗尽。
//!
//! # 架构
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────┐
//! │                    ResourceBudget                           │
//! ├─────────────────────────────────────────────────────────────┤
//! │  ┌─────────────┐     ┌─────────────┐     ┌─────────────┐   │
//! │  │ 资源预估器  │ ──→ │ 预算跟踪器  │ ──→ │ 告警系统    │   │
//! │  └─────────────┘     └─────────────┘     └─────────────┘   │
//! │         ↑                   │                   │          │
//! │         │                   ↓                   ↓          │
//! │  ┌─────────────┐     ┌─────────────┐     ┌─────────────┐   │
//! │  │ 任务分析    │     │ 消耗统计    │     │ 暂停/恢复   │   │
//! │  └─────────────┘     └─────────────┘     └─────────────┘   │
//! └─────────────────────────────────────────────────────────────┘
//! ```
//!
//! # 使用示例
//!
//! ```ignore
//! use session::resource_budget::{ResourceBudget, BudgetTracker};
//!
//! // 创建预算跟踪器
//! let mut tracker = BudgetTracker::new(global_limit);
//!
//! // 预估任务资源
//! let estimate = tracker.estimate_task(&problem);
//!
//! // 检查是否超预算
//! if tracker.can_allocate(&estimate) {
//!     tracker.allocate(&estimate);
//!     // 执行任务...
//!     tracker.release(&estimate);
//! }
//! ```

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

// ============ 核心数据结构 ============

/// 资源预算
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ResourceBudget {
    /// 预估CPU时间（毫秒）
    pub cpu_time_ms: u64,

    /// 预估内存峰值（MB）
    pub memory_peak_mb: u64,

    /// 预估API调用次数
    pub api_calls: u32,

    /// 预估存储需求（MB）
    pub storage_mb: u64,

    /// 预估网络流量（KB）
    pub network_kb: u64,
}

impl ResourceBudget {
    /// 创建空预算
    pub fn empty() -> Self {
        Self::default()
    }

    /// 创建研究循环的基础预算
    pub fn for_research_cycle() -> Self {
        Self {
            cpu_time_ms: 5000,        // 5秒
            memory_peak_mb: 100,       // 100MB
            api_calls: 10,             // 10次搜索
            storage_mb: 5,             // 5MB临时知识
            network_kb: 500,           // 500KB
        }
    }

    /// 创建知识闭环的预算
    pub fn for_knowledge_closure() -> Self {
        Self {
            cpu_time_ms: 10000,       // 10秒
            memory_peak_mb: 200,       // 200MB
            api_calls: 0,              // 不需要API
            storage_mb: 10,            // 10MB
            network_kb: 0,
        }
    }

    /// 创建参数进化的预算
    pub fn for_param_evolution() -> Self {
        Self {
            cpu_time_ms: 1000,        // 1秒
            memory_peak_mb: 50,        // 50MB
            api_calls: 0,
            storage_mb: 1,             // 1MB配置
            network_kb: 0,
        }
    }

    /// 相加两个预算
    pub fn add(&self, other: &ResourceBudget) -> ResourceBudget {
        ResourceBudget {
            cpu_time_ms: self.cpu_time_ms.saturating_add(other.cpu_time_ms),
            memory_peak_mb: self.memory_peak_mb.saturating_add(other.memory_peak_mb),
            api_calls: self.api_calls.saturating_add(other.api_calls),
            storage_mb: self.storage_mb.saturating_add(other.storage_mb),
            network_kb: self.network_kb.saturating_add(other.network_kb),
        }
    }

    /// 相减两个预算
    pub fn sub(&self, other: &ResourceBudget) -> ResourceBudget {
        ResourceBudget {
            cpu_time_ms: self.cpu_time_ms.saturating_sub(other.cpu_time_ms),
            memory_peak_mb: self.memory_peak_mb.saturating_sub(other.memory_peak_mb),
            api_calls: self.api_calls.saturating_sub(other.api_calls),
            storage_mb: self.storage_mb.saturating_sub(other.storage_mb),
            network_kb: self.network_kb.saturating_sub(other.network_kb),
        }
    }

    /// 检查是否超过另一个预算
    pub fn exceeds(&self, limit: &ResourceBudget) -> bool {
        self.cpu_time_ms > limit.cpu_time_ms
            || self.memory_peak_mb > limit.memory_peak_mb
            || self.api_calls > limit.api_calls
            || self.storage_mb > limit.storage_mb
            || self.network_kb > limit.network_kb
    }

    /// 计算使用百分比（相对于限制）
    pub fn usage_percent(&self, limit: &ResourceBudget) -> ResourceUsagePercent {
        ResourceUsagePercent {
            cpu_percent: if limit.cpu_time_ms > 0 {
                (self.cpu_time_ms as f64 / limit.cpu_time_ms as f64) * 100.0
            } else {
                0.0
            },
            memory_percent: if limit.memory_peak_mb > 0 {
                (self.memory_peak_mb as f64 / limit.memory_peak_mb as f64) * 100.0
            } else {
                0.0
            },
            api_percent: if limit.api_calls > 0 {
                (self.api_calls as f64 / limit.api_calls as f64) * 100.0
            } else {
                0.0
            },
            storage_percent: if limit.storage_mb > 0 {
                (self.storage_mb as f64 / limit.storage_mb as f64) * 100.0
            } else {
                0.0
            },
        }
    }
}

/// 资源使用百分比
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceUsagePercent {
    pub cpu_percent: f64,
    pub memory_percent: f64,
    pub api_percent: f64,
    pub storage_percent: f64,
}

impl ResourceUsagePercent {
    /// 获取最高使用百分比
    pub fn max_percent(&self) -> f64 {
        self.cpu_percent
            .max(self.memory_percent)
            .max(self.api_percent)
            .max(self.storage_percent)
    }

    /// 获取平均使用百分比
    pub fn avg_percent(&self) -> f64 {
        (self.cpu_percent + self.memory_percent + self.api_percent + self.storage_percent) / 4.0
    }
}

// ============ 预算跟踪器 ============

/// 预算跟踪器
pub struct BudgetTracker {
    /// 全局资源限制
    global_limit: ResourceBudget,

    /// 当前已分配
    allocated: ResourceBudget,

    /// 当前已消耗
    consumed: ResourceBudget,

    /// 任务分配记录
    allocations: HashMap<String, ResourceBudget>,

    /// 预警阈值（百分比）
    warning_threshold: f64,

    /// 告警历史
    alerts: Vec<BudgetAlert>,

    /// 开始时间
    start_time: Instant,
}

/// 预算告警
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetAlert {
    /// 告警时间
    pub timestamp: u64,

    /// 告警类型
    pub alert_type: AlertType,

    /// 告警消息
    pub message: String,

    /// 当前使用情况
    pub usage: ResourceUsagePercent,
}

/// 告警类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AlertType {
    /// 警告（接近限制）
    Warning,

    /// 超限（超过软限制）
    OverBudget,

    /// 硬限制（超过硬限制，必须停止）
    HardLimit,

    /// 恢复（回到正常范围）
    Recovered,
}

impl BudgetTracker {
    /// 创建新的预算跟踪器
    pub fn new(global_limit: ResourceBudget) -> Self {
        Self {
            global_limit,
            allocated: ResourceBudget::empty(),
            consumed: ResourceBudget::empty(),
            allocations: HashMap::new(),
            warning_threshold: 80.0,
            alerts: Vec::new(),
            start_time: Instant::now(),
        }
    }

    /// 创建默认的预算跟踪器
    pub fn with_defaults() -> Self {
        Self::new(ResourceBudget {
            cpu_time_ms: 600_000,      // 10分钟
            memory_peak_mb: 2048,       // 2GB
            api_calls: 500,             // 500次
            storage_mb: 1000,           // 1GB
            network_kb: 50_000,         // 50MB
        })
    }

    /// 预估任务资源消耗
    pub fn estimate_task(&self, task_type: TaskType) -> ResourceBudget {
        match task_type {
            TaskType::ResearchCycle => ResourceBudget::for_research_cycle(),
            TaskType::KnowledgeClosure => ResourceBudget::for_knowledge_closure(),
            TaskType::ParamEvolution => ResourceBudget::for_param_evolution(),
            TaskType::ProblemDiscovery => ResourceBudget {
                cpu_time_ms: 3000,
                memory_peak_mb: 150,
                api_calls: 5,
                storage_mb: 2,
                network_kb: 100,
            },
            TaskType::MultiProject => ResourceBudget {
                cpu_time_ms: 10000,
                memory_peak_mb: 300,
                api_calls: 20,
                storage_mb: 15,
                network_kb: 1000,
            },
        }
    }

    /// 检查是否可以分配
    pub fn can_allocate(&self, request: &ResourceBudget) -> bool {
        let projected = self.allocated.add(request);
        !projected.exceeds(&self.global_limit)
    }

    /// 分配资源给任务
    pub fn allocate(&mut self, task_id: &str, budget: ResourceBudget) -> Result<(), BudgetError> {
        if !self.can_allocate(&budget) {
            let usage = self.allocated.usage_percent(&self.global_limit);
            self.add_alert(AlertType::OverBudget, "资源分配失败：超过全局限制", usage.clone());
            return Err(BudgetError::OverBudget {
                requested: budget.clone(),
                available: self.global_limit.sub(&self.allocated),
            });
        }

        // 检查是否需要发出警告
        let projected = self.allocated.add(&budget);
        let usage = projected.usage_percent(&self.global_limit);
        if usage.max_percent() >= self.warning_threshold {
            self.add_alert(
                AlertType::Warning,
                &format!("资源使用超过 {:.0}%", self.warning_threshold),
                usage,
            );
        }

        self.allocations.insert(task_id.to_string(), budget.clone());
        self.allocated = self.allocated.add(&budget);

        Ok(())
    }

    /// 释放任务资源
    pub fn release(&mut self, task_id: &str) {
        if let Some(budget) = self.allocations.remove(task_id) {
            self.allocated = self.allocated.sub(&budget);

            // 检查是否恢复正常
            let usage = self.allocated.usage_percent(&self.global_limit);
            if usage.max_percent() < self.warning_threshold {
                self.add_alert(
                    AlertType::Recovered,
                    "资源使用恢复正常",
                    usage,
                );
            }
        }
    }

    /// 记录实际消耗
    pub fn record_consumption(&mut self, budget: &ResourceBudget) {
        self.consumed = self.consumed.add(budget);

        // 检查是否超过硬限制
        if self.consumed.exceeds(&self.global_limit) {
            let usage = self.consumed.usage_percent(&self.global_limit);
            self.add_alert(
                AlertType::HardLimit,
                "资源消耗超过硬限制，必须暂停任务",
                usage,
            );
        }
    }

    /// 检查是否超过硬限制
    pub fn is_over_hard_limit(&self) -> bool {
        self.consumed.exceeds(&self.global_limit)
    }

    /// 获取剩余可用资源
    pub fn available(&self) -> ResourceBudget {
        self.global_limit.sub(&self.allocated)
    }

    /// 获取当前使用情况
    pub fn usage(&self) -> ResourceUsagePercent {
        self.consumed.usage_percent(&self.global_limit)
    }

    /// 获取运行时间
    pub fn runtime(&self) -> Duration {
        self.start_time.elapsed()
    }

    /// 添加告警
    fn add_alert(&mut self, alert_type: AlertType, message: &str, usage: ResourceUsagePercent) {
        let alert = BudgetAlert {
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            alert_type,
            message: message.to_string(),
            usage,
        };

        println!(
            "[资源预算] {}: {}",
            match alert.alert_type {
                AlertType::Warning => "⚠️ 警告",
                AlertType::OverBudget => "🔴 超限",
                AlertType::HardLimit => "🚨 硬限制",
                AlertType::Recovered => "✅ 恢复",
            },
            alert.message
        );

        self.alerts.push(alert);

        // 限制告警历史大小
        if self.alerts.len() > 100 {
            self.alerts.remove(0);
        }
    }

    /// 获取最近的告警
    pub fn recent_alerts(&self, count: usize) -> &[BudgetAlert] {
        let start = self.alerts.len().saturating_sub(count);
        &self.alerts[start..]
    }

    /// 重置跟踪器
    pub fn reset(&mut self) {
        self.allocated = ResourceBudget::empty();
        self.consumed = ResourceBudget::empty();
        self.allocations.clear();
        self.alerts.clear();
        self.start_time = Instant::now();
    }

    /// 设置预警阈值
    pub fn set_warning_threshold(&mut self, threshold: f64) {
        self.warning_threshold = threshold.clamp(0.0, 100.0);
    }

    /// 获取统计信息
    pub fn stats(&self) -> BudgetStats {
        BudgetStats {
            global_limit: self.global_limit.clone(),
            allocated: self.allocated.clone(),
            consumed: self.consumed.clone(),
            active_tasks: self.allocations.len(),
            total_alerts: self.alerts.len(),
            runtime_secs: self.runtime().as_secs(),
        }
    }
}

/// 任务类型（用于资源预估）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskType {
    /// 研究循环
    ResearchCycle,
    /// 知识闭环
    KnowledgeClosure,
    /// 参数进化
    ParamEvolution,
    /// 问题发现
    ProblemDiscovery,
    /// 多项目调度
    MultiProject,
}

/// 预算错误
#[derive(Debug, Clone, thiserror::Error)]
pub enum BudgetError {
    #[error("超过预算限制: 请求 {requested:?}, 可用 {available:?}")]
    OverBudget {
        requested: ResourceBudget,
        available: ResourceBudget,
    },

    #[error("资源耗尽: {0}")]
    Exhausted(String),
}

/// 预算统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetStats {
    pub global_limit: ResourceBudget,
    pub allocated: ResourceBudget,
    pub consumed: ResourceBudget,
    pub active_tasks: usize,
    pub total_alerts: usize,
    pub runtime_secs: u64,
}

// ============ 测试 ============

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_budget_addition() {
        let b1 = ResourceBudget {
            cpu_time_ms: 100,
            memory_peak_mb: 50,
            api_calls: 5,
            storage_mb: 10,
            network_kb: 100,
        };
        let b2 = ResourceBudget {
            cpu_time_ms: 50,
            memory_peak_mb: 25,
            api_calls: 3,
            storage_mb: 5,
            network_kb: 50,
        };

        let sum = b1.add(&b2);
        assert_eq!(sum.cpu_time_ms, 150);
        assert_eq!(sum.memory_peak_mb, 75);
        assert_eq!(sum.api_calls, 8);
    }

    #[test]
    fn test_budget_exceeds() {
        let limit = ResourceBudget {
            cpu_time_ms: 100,
            memory_peak_mb: 100,
            api_calls: 10,
            storage_mb: 100,
            network_kb: 100,
        };

        let under = ResourceBudget {
            cpu_time_ms: 50,
            memory_peak_mb: 50,
            api_calls: 5,
            storage_mb: 50,
            network_kb: 50,
        };
        assert!(!under.exceeds(&limit));

        let over = ResourceBudget {
            cpu_time_ms: 150,
            memory_peak_mb: 50,
            api_calls: 5,
            storage_mb: 50,
            network_kb: 50,
        };
        assert!(over.exceeds(&limit));
    }

    #[test]
    fn test_budget_tracker_allocation() {
        let limit = ResourceBudget {
            cpu_time_ms: 100,
            memory_peak_mb: 100,
            api_calls: 10,
            storage_mb: 100,
            network_kb: 100,
        };
        let mut tracker = BudgetTracker::new(limit);

        let request = ResourceBudget {
            cpu_time_ms: 60,  // 60 + 60 = 120 > 100
            memory_peak_mb: 60,
            api_calls: 6,
            storage_mb: 60,
            network_kb: 60,
        };

        // 第一次分配应该成功
        let result = tracker.allocate("task1", request.clone());
        assert!(result.is_ok());

        // 第二次分配应该失败（超限）
        let result = tracker.allocate("task2", request.clone());
        assert!(result.is_err());
    }

    #[test]
    fn test_budget_tracker_release() {
        let limit = ResourceBudget {
            cpu_time_ms: 100,
            memory_peak_mb: 100,
            api_calls: 10,
            storage_mb: 100,
            network_kb: 100,
        };
        let mut tracker = BudgetTracker::new(limit);

        let request = ResourceBudget {
            cpu_time_ms: 50,
            memory_peak_mb: 50,
            api_calls: 5,
            storage_mb: 50,
            network_kb: 50,
        };

        tracker.allocate("task1", request.clone()).unwrap();
        tracker.release("task1");

        // 释放后应该可以再次分配
        let result = tracker.allocate("task2", request);
        assert!(result.is_ok());
    }

    #[test]
    fn test_usage_percent() {
        let limit = ResourceBudget {
            cpu_time_ms: 100,
            memory_peak_mb: 100,
            api_calls: 100,
            storage_mb: 100,
            network_kb: 100,
        };

        let usage = ResourceBudget {
            cpu_time_ms: 50,
            memory_peak_mb: 75,
            api_calls: 25,
            storage_mb: 100,
            network_kb: 0,
        };

        let percent = usage.usage_percent(&limit);
        assert_eq!(percent.cpu_percent, 50.0);
        assert_eq!(percent.memory_percent, 75.0);
        assert_eq!(percent.api_percent, 25.0);
        assert_eq!(percent.storage_percent, 100.0);
    }

    #[test]
    fn test_task_estimation() {
        let tracker = BudgetTracker::with_defaults();

        let estimate = tracker.estimate_task(TaskType::ResearchCycle);
        assert!(estimate.cpu_time_ms > 0);
        assert!(estimate.api_calls > 0);

        let estimate = tracker.estimate_task(TaskType::KnowledgeClosure);
        assert!(estimate.cpu_time_ms > 0);
        assert_eq!(estimate.api_calls, 0);
    }

    #[test]
    fn test_hard_limit_detection() {
        let limit = ResourceBudget {
            cpu_time_ms: 10,
            memory_peak_mb: 10,
            api_calls: 1,
            storage_mb: 10,
            network_kb: 10,
        };
        let mut tracker = BudgetTracker::new(limit);

        // 记录超过限制的消耗
        let over = ResourceBudget {
            cpu_time_ms: 20,
            memory_peak_mb: 20,
            api_calls: 2,
            storage_mb: 20,
            network_kb: 20,
        };
        tracker.record_consumption(&over);

        assert!(tracker.is_over_hard_limit());
    }
}
