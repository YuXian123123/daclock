//! 全局资源池
//!
//! 管理全局资源限制和分配，确保多项目运行时不会超限。

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 全局资源预算
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceBudget {
    /// CPU 时间限制（毫秒/周期）
    pub cpu_limit_ms: u64,

    /// 内存限制（MB）
    pub memory_limit_mb: u64,

    /// API 调用限制（次/周期）
    pub api_limit: u32,

    /// 存储限制（MB）
    pub storage_limit_mb: u64,

    /// 网络流量限制（KB/周期）
    pub network_limit_kb: u64,
}

impl Default for ResourceBudget {
    fn default() -> Self {
        Self {
            cpu_limit_ms: 10000,       // 10秒
            memory_limit_mb: 2048,     // 2GB
            api_limit: 50,             // 50次API调用
            storage_limit_mb: 1000,    // 1GB
            network_limit_kb: 10000,   // 10MB
        }
    }
}

impl ResourceBudget {
    /// 创建空预算（用于初始化已使用资源）
    pub fn empty() -> Self {
        Self {
            cpu_limit_ms: 0,
            memory_limit_mb: 0,
            api_limit: 0,
            storage_limit_mb: 0,
            network_limit_kb: 0,
        }
    }

    /// 创建高配额预算
    pub fn high_quota() -> Self {
        Self {
            cpu_limit_ms: 20000,
            memory_limit_mb: 4096,
            api_limit: 100,
            storage_limit_mb: 2000,
            network_limit_kb: 20000,
        }
    }

    /// 创建低配额预算
    pub fn low_quota() -> Self {
        Self {
            cpu_limit_ms: 5000,
            memory_limit_mb: 512,
            api_limit: 20,
            storage_limit_mb: 200,
            network_limit_kb: 5000,
        }
    }
}

/// 资源分配
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceAllocation {
    /// 项目ID
    pub project_id: String,

    /// 分配的 CPU 时间（毫秒）
    pub cpu_allocated_ms: u64,

    /// 分配的内存（MB）
    pub memory_allocated_mb: u64,

    /// 分配的 API 调用次数
    pub api_allocated: u32,

    /// 分配的存储（MB）
    pub storage_allocated_mb: u64,

    /// 分配的网络流量（KB）
    pub network_allocated_kb: u64,

    /// 分配时间
    pub allocated_at: u64,
}

impl Default for ResourceAllocation {
    fn default() -> Self {
        Self {
            project_id: String::new(),
            cpu_allocated_ms: 1000,
            memory_allocated_mb: 100,
            api_allocated: 5,
            storage_allocated_mb: 50,
            network_allocated_kb: 500,
            allocated_at: 0,
        }
    }
}

/// 全局资源池
#[derive(Debug, Clone)]
pub struct GlobalResourcePool {
    /// 全局资源限制
    pub global_limit: ResourceBudget,

    /// 当前已使用的资源
    pub used: ResourceBudget,

    /// 各项目的资源分配
    pub allocations: HashMap<String, ResourceAllocation>,

    /// 警告阈值（百分比）
    pub warning_threshold: f32,

    /// 资源使用历史
    pub usage_history: Vec<ResourceSnapshot>,
}

/// 资源使用快照
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceSnapshot {
    /// 时间戳
    pub timestamp: u64,

    /// CPU 使用率
    pub cpu_usage_percent: f32,

    /// 内存使用率
    pub memory_usage_percent: f32,

    /// API 使用率
    pub api_usage_percent: f32,

    /// 活跃项目数
    pub active_projects: usize,
}

impl Default for GlobalResourcePool {
    fn default() -> Self {
        Self::new(ResourceBudget::default())
    }
}

impl GlobalResourcePool {
    /// 创建新的资源池
    pub fn new(global_limit: ResourceBudget) -> Self {
        Self {
            global_limit,
            used: ResourceBudget::empty(),
            allocations: HashMap::new(),
            warning_threshold: 80.0,
            usage_history: Vec::new(),
        }
    }

    /// 检查是否有足够资源
    pub fn can_allocate(&self, request: &ResourceBudget) -> bool {
        self.used.cpu_limit_ms + request.cpu_limit_ms <= self.global_limit.cpu_limit_ms
            && self.used.memory_limit_mb + request.memory_limit_mb <= self.global_limit.memory_limit_mb
            && self.used.api_limit + request.api_limit <= self.global_limit.api_limit
            && self.used.storage_limit_mb + request.storage_limit_mb <= self.global_limit.storage_limit_mb
            && self.used.network_limit_kb + request.network_limit_kb <= self.global_limit.network_limit_kb
    }

    /// 计算剩余可用资源
    pub fn available(&self) -> ResourceBudget {
        ResourceBudget {
            cpu_limit_ms: self.global_limit.cpu_limit_ms.saturating_sub(self.used.cpu_limit_ms),
            memory_limit_mb: self.global_limit.memory_limit_mb.saturating_sub(self.used.memory_limit_mb),
            api_limit: self.global_limit.api_limit.saturating_sub(self.used.api_limit),
            storage_limit_mb: self.global_limit.storage_limit_mb.saturating_sub(self.used.storage_limit_mb),
            network_limit_kb: self.global_limit.network_limit_kb.saturating_sub(self.used.network_limit_kb),
        }
    }

    /// 分配资源给项目
    pub fn allocate(&mut self, project_id: &str, allocation: ResourceAllocation) -> Result<(), ResourceError> {
        let request = ResourceBudget {
            cpu_limit_ms: allocation.cpu_allocated_ms,
            memory_limit_mb: allocation.memory_allocated_mb,
            api_limit: allocation.api_allocated,
            storage_limit_mb: allocation.storage_allocated_mb,
            network_limit_kb: allocation.network_allocated_kb,
        };

        if !self.can_allocate(&request) {
            return Err(ResourceError::InsufficientResources {
                requested: request,
                available: self.available(),
            });
        }

        // 更新已使用资源
        self.used.cpu_limit_ms += allocation.cpu_allocated_ms;
        self.used.memory_limit_mb += allocation.memory_allocated_mb;
        self.used.api_limit += allocation.api_allocated;
        self.used.storage_limit_mb += allocation.storage_allocated_mb;
        self.used.network_limit_kb += allocation.network_allocated_kb;

        // 记录分配
        let mut allocation = allocation;
        allocation.project_id = project_id.to_string();
        allocation.allocated_at = current_timestamp();
        self.allocations.insert(project_id.to_string(), allocation);

        // 检查是否需要警告
        self.check_warning();

        Ok(())
    }

    /// 释放项目的资源
    pub fn release(&mut self, project_id: &str) {
        if let Some(allocation) = self.allocations.remove(project_id) {
            self.used.cpu_limit_ms = self.used.cpu_limit_ms.saturating_sub(allocation.cpu_allocated_ms);
            self.used.memory_limit_mb = self.used.memory_limit_mb.saturating_sub(allocation.memory_allocated_mb);
            self.used.api_limit = self.used.api_limit.saturating_sub(allocation.api_allocated);
            self.used.storage_limit_mb = self.used.storage_limit_mb.saturating_sub(allocation.storage_allocated_mb);
            self.used.network_limit_kb = self.used.network_limit_kb.saturating_sub(allocation.network_allocated_kb);
        }
    }

    /// 按优先级分配资源
    ///
    /// 高优先级项目获得更多资源
    /// 自动限制在可用资源范围内
    pub fn allocate_by_priority(
        &mut self,
        project_id: &str,
        priority_weight: f32,
        base_allocation: &ResourceBudget,
    ) -> Result<ResourceAllocation, ResourceError> {
        // 获取当前可用资源
        let available = self.available();

        // 计算请求的资源（不超过可用资源）
        let requested_cpu = (base_allocation.cpu_limit_ms as f32 * priority_weight) as u64;
        let requested_memory = (base_allocation.memory_limit_mb as f32 * priority_weight) as u64;
        let requested_api = (base_allocation.api_limit as f32 * priority_weight) as u32;
        let requested_storage = (base_allocation.storage_limit_mb as f32 * priority_weight) as u64;
        let requested_network = (base_allocation.network_limit_kb as f32 * priority_weight) as u64;

        // 限制在可用资源范围内
        let allocation = ResourceAllocation {
            project_id: project_id.to_string(),
            cpu_allocated_ms: requested_cpu.min(available.cpu_limit_ms),
            memory_allocated_mb: requested_memory.min(available.memory_limit_mb),
            api_allocated: requested_api.min(available.api_limit),
            storage_allocated_mb: requested_storage.min(available.storage_limit_mb),
            network_allocated_kb: requested_network.min(available.network_limit_kb),
            allocated_at: 0,
        };

        self.allocate(project_id, allocation.clone())?;
        Ok(allocation)
    }

    /// 获取资源使用率
    pub fn usage_percent(&self) -> ResourceUsagePercent {
        ResourceUsagePercent {
            cpu_percent: if self.global_limit.cpu_limit_ms > 0 {
                (self.used.cpu_limit_ms as f64 / self.global_limit.cpu_limit_ms as f64) * 100.0
            } else {
                0.0
            },
            memory_percent: if self.global_limit.memory_limit_mb > 0 {
                (self.used.memory_limit_mb as f64 / self.global_limit.memory_limit_mb as f64) * 100.0
            } else {
                0.0
            },
            api_percent: if self.global_limit.api_limit > 0 {
                (self.used.api_limit as f64 / self.global_limit.api_limit as f64) * 100.0
            } else {
                0.0
            },
            storage_percent: if self.global_limit.storage_limit_mb > 0 {
                (self.used.storage_limit_mb as f64 / self.global_limit.storage_limit_mb as f64) * 100.0
            } else {
                0.0
            },
        }
    }

    /// 检查并发出警告
    fn check_warning(&self) {
        let usage = self.usage_percent();
        if usage.max_percent() >= self.warning_threshold as f64 {
            println!(
                "[资源池] ⚠️ 资源使用率超过 {:.0}%: CPU {:.1}% | 内存 {:.1}% | API {:.1}%",
                self.warning_threshold,
                usage.cpu_percent,
                usage.memory_percent,
                usage.api_percent
            );
        }
    }

    /// 记录使用快照
    pub fn record_snapshot(&mut self, active_projects: usize) {
        let usage = self.usage_percent();
        let snapshot = ResourceSnapshot {
            timestamp: current_timestamp(),
            cpu_usage_percent: usage.cpu_percent as f32,
            memory_usage_percent: usage.memory_percent as f32,
            api_usage_percent: usage.api_percent as f32,
            active_projects,
        };

        self.usage_history.push(snapshot);

        // 限制历史大小
        if self.usage_history.len() > 1000 {
            self.usage_history.remove(0);
        }
    }

    /// 重置周期资源使用
    pub fn reset_period(&mut self) {
        // 只重置周期性资源（API调用），保留持续资源（内存、存储）
        self.used.api_limit = 0;
        self.used.cpu_limit_ms = 0;
        self.used.network_limit_kb = 0;

        // 重置所有项目的周期配额
        for allocation in self.allocations.values_mut() {
            // 不修改分配，只是标记新周期
        }
    }

    /// 获取活跃项目数
    pub fn active_count(&self) -> usize {
        self.allocations.len()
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

/// 资源错误
#[derive(Debug, Clone, thiserror::Error)]
pub enum ResourceError {
    #[error("资源不足: 请求 {requested:?}, 可用 {available:?}")]
    InsufficientResources {
        requested: ResourceBudget,
        available: ResourceBudget,
    },

    #[error("项目 {0} 没有资源分配")]
    NoAllocation(String),

    #[error("超过最大并发项目数")]
    MaxProjectsExceeded,
}

/// 获取当前时间戳
fn current_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

// ============ 测试 ============

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resource_budget_default() {
        let budget = ResourceBudget::default();
        assert_eq!(budget.api_limit, 50);
        assert!(budget.memory_limit_mb > 0);
    }

    #[test]
    fn test_resource_pool_creation() {
        let pool = GlobalResourcePool::default();
        assert!(pool.can_allocate(&ResourceBudget::default()));
    }

    #[test]
    fn test_allocate_resources() {
        let mut pool = GlobalResourcePool::new(ResourceBudget {
            cpu_limit_ms: 10000,
            memory_limit_mb: 1000,
            api_limit: 50,
            storage_limit_mb: 500,
            network_limit_kb: 5000,
        });

        let allocation = ResourceAllocation {
            project_id: "proj_1".to_string(),
            cpu_allocated_ms: 2000,
            memory_allocated_mb: 200,
            api_allocated: 10,
            storage_allocated_mb: 100,
            network_allocated_kb: 1000,
            allocated_at: 0,
        };

        let result = pool.allocate("proj_1", allocation);
        assert!(result.is_ok());
        assert_eq!(pool.active_count(), 1);
    }

    #[test]
    fn test_allocate_insufficient() {
        let mut pool = GlobalResourcePool::new(ResourceBudget {
            cpu_limit_ms: 1000,
            memory_limit_mb: 100,
            api_limit: 5,
            storage_limit_mb: 50,
            network_limit_kb: 500,
        });

        let allocation = ResourceAllocation {
            project_id: "proj_1".to_string(),
            cpu_allocated_ms: 2000, // 超过限制
            memory_allocated_mb: 50,
            api_allocated: 2,
            storage_allocated_mb: 25,
            network_allocated_kb: 100,
            allocated_at: 0,
        };

        let result = pool.allocate("proj_1", allocation);
        assert!(result.is_err());
    }

    #[test]
    fn test_release_resources() {
        let mut pool = GlobalResourcePool::default();

        let allocation = ResourceAllocation {
            project_id: "proj_1".to_string(),
            cpu_allocated_ms: 1000,
            memory_allocated_mb: 100,
            api_allocated: 5,
            storage_allocated_mb: 50,
            network_allocated_kb: 500,
            allocated_at: 0,
        };

        pool.allocate("proj_1", allocation).unwrap();
        assert_eq!(pool.active_count(), 1);

        pool.release("proj_1");
        assert_eq!(pool.active_count(), 0);

        let available = pool.available();
        assert_eq!(available.api_limit, pool.global_limit.api_limit);
    }

    #[test]
    fn test_usage_percent() {
        let mut pool = GlobalResourcePool::new(ResourceBudget {
            cpu_limit_ms: 10000,
            memory_limit_mb: 1000,
            api_limit: 100,
            storage_limit_mb: 500,
            network_limit_kb: 5000,
        });

        // 分配一半资源
        let allocation = ResourceAllocation {
            project_id: "proj_1".to_string(),
            cpu_allocated_ms: 5000,
            memory_allocated_mb: 500,
            api_allocated: 50,
            storage_allocated_mb: 250,
            network_allocated_kb: 2500,
            allocated_at: 0,
        };

        pool.allocate("proj_1", allocation).unwrap();

        let usage = pool.usage_percent();
        assert!((usage.cpu_percent - 50.0).abs() < 1.0);
        assert!((usage.memory_percent - 50.0).abs() < 1.0);
        assert!((usage.api_percent - 50.0).abs() < 1.0);
    }

    #[test]
    fn test_allocate_by_priority() {
        let mut pool = GlobalResourcePool::default();
        let base = ResourceBudget {
            cpu_limit_ms: 1000,
            memory_limit_mb: 100,
            api_limit: 10,
            storage_limit_mb: 50,
            network_limit_kb: 500,
        };

        // 高优先级（权重 1.5）
        let result = pool.allocate_by_priority("proj_high", 1.5, &base);
        assert!(result.is_ok());

        let allocation = result.unwrap();
        assert_eq!(allocation.api_allocated, 15); // 10 * 1.5
    }

    #[test]
    fn test_available() {
        let mut pool = GlobalResourcePool::new(ResourceBudget {
            cpu_limit_ms: 10000,
            memory_limit_mb: 1000,
            api_limit: 100,
            storage_limit_mb: 500,
            network_limit_kb: 5000,
        });

        let allocation = ResourceAllocation {
            project_id: "proj_1".to_string(),
            cpu_allocated_ms: 3000,
            memory_allocated_mb: 300,
            api_allocated: 30,
            storage_allocated_mb: 150,
            network_allocated_kb: 1500,
            allocated_at: 0,
        };

        pool.allocate("proj_1", allocation).unwrap();

        let available = pool.available();
        assert_eq!(available.cpu_limit_ms, 7000);
        assert_eq!(available.api_limit, 70);
    }

    #[test]
    fn test_reset_period() {
        let mut pool = GlobalResourcePool::default();

        let allocation = ResourceAllocation {
            project_id: "proj_1".to_string(),
            cpu_allocated_ms: 1000,
            memory_allocated_mb: 100,
            api_allocated: 10,
            storage_allocated_mb: 50,
            network_allocated_kb: 500,
            allocated_at: 0,
        };

        pool.allocate("proj_1", allocation).unwrap();
        pool.reset_period();

        // API 应该被重置
        assert_eq!(pool.used.api_limit, 0);
    }
}
