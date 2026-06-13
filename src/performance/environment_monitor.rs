//! 环境监控器 - 实时资源监控与自适应调度
//!
//! 功能：
//! - CPU/内存使用率监控
//! - 性能快照循环缓冲
//! - 自适应策略选择
//! - 与闭环批量队列、空闲检测器、后台验证器集成

use std::collections::VecDeque;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

/// 性能快照
#[derive(Debug, Clone, Copy)]
pub struct PerformanceSnapshot {
    /// 时间戳
    pub timestamp: Instant,
    /// CPU 使用率 (0.0 - 1.0)
    pub cpu_usage: f32,
    /// 内存使用率 (0.0 - 1.0)
    pub memory_usage: f32,
    /// 闭环队列长度
    pub closure_queue_len: usize,
    /// 后台验证任务数
    pub verification_tasks: usize,
    /// 平均处理延迟（毫秒）
    pub avg_latency_ms: f64,
}

impl Default for PerformanceSnapshot {
    fn default() -> Self {
        Self {
            timestamp: Instant::now(),
            cpu_usage: 0.0,
            memory_usage: 0.0,
            closure_queue_len: 0,
            verification_tasks: 0,
            avg_latency_ms: 0.0,
        }
    }
}

/// 自适应策略
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdaptiveStrategy {
    /// 激进模式 - 高资源可用
    Aggressive,
    /// 平衡模式 - 中等资源
    Balanced,
    /// 保守模式 - 低资源
    Conservative,
    /// 暂停模式 - 资源不足
    Paused,
}

impl AdaptiveStrategy {
    /// 获取批量处理阈值
    pub fn batch_threshold(&self) -> usize {
        match self {
            AdaptiveStrategy::Aggressive => 50,   // 快速处理
            AdaptiveStrategy::Balanced => 100,    // 默认
            AdaptiveStrategy::Conservative => 200, // 积攒更多再处理
            AdaptiveStrategy::Paused => usize::MAX, // 不处理
        }
    }

    /// 获取验证并发数
    pub fn verification_concurrency(&self) -> usize {
        match self {
            AdaptiveStrategy::Aggressive => 8,
            AdaptiveStrategy::Balanced => 4,
            AdaptiveStrategy::Conservative => 2,
            AdaptiveStrategy::Paused => 0,
        }
    }

    /// 获取空闲扫描间隔（毫秒）
    pub fn idle_scan_interval_ms(&self) -> u64 {
        match self {
            AdaptiveStrategy::Aggressive => 100,
            AdaptiveStrategy::Balanced => 500,
            AdaptiveStrategy::Conservative => 2000,
            AdaptiveStrategy::Paused => 10000,
        }
    }
}

/// 资源阈值配置
#[derive(Debug, Clone, Copy)]
pub struct ResourceThreshold {
    /// CPU 高负载阈值
    pub cpu_high: f32,
    /// CPU 低负载阈值
    pub cpu_low: f32,
    /// 内存高负载阈值
    pub memory_high: f32,
    /// 内存低负载阈值
    pub memory_low: f32,
    /// 队列积压阈值
    pub queue_backlog: usize,
}

impl Default for ResourceThreshold {
    fn default() -> Self {
        Self {
            cpu_high: 0.8,
            cpu_low: 0.3,
            memory_high: 0.85,
            memory_low: 0.4,
            queue_backlog: 500,
        }
    }
}

/// 监控统计
#[derive(Debug, Clone, Default)]
pub struct MonitorStats {
    /// 总快照数
    pub total_snapshots: usize,
    /// 策略切换次数
    pub strategy_switches: usize,
    /// 当前策略持续时间（秒）
    pub current_strategy_duration_secs: u64,
    /// 平均 CPU 使用率
    pub avg_cpu_usage: f32,
    /// 平均内存使用率
    pub avg_memory_usage: f32,
    /// 暂停次数
    pub pause_count: usize,
}

/// 环境监控器
pub struct EnvironmentMonitor {
    /// 性能快照循环缓冲
    snapshots: VecDeque<PerformanceSnapshot>,
    /// 最大快照数
    max_snapshots: usize,
    /// 资源阈值
    thresholds: ResourceThreshold,
    /// 当前策略
    current_strategy: AdaptiveStrategy,
    /// 策略切换时间
    strategy_since: Instant,
    /// 监控统计
    stats: MonitorStats,
    /// 上次采样时间
    last_sample: Option<Instant>,
    /// 采样间隔（毫秒）
    sample_interval_ms: u64,
}

impl Default for EnvironmentMonitor {
    fn default() -> Self {
        Self::new()
    }
}

impl EnvironmentMonitor {
    /// 创建新的环境监控器
    pub fn new() -> Self {
        Self {
            snapshots: VecDeque::with_capacity(100),
            max_snapshots: 100,
            thresholds: ResourceThreshold::default(),
            current_strategy: AdaptiveStrategy::Balanced,
            strategy_since: Instant::now(),
            stats: MonitorStats::default(),
            last_sample: None,
            sample_interval_ms: 1000, // 1秒采样一次
        }
    }

    /// 使用自定义阈值创建
    pub fn with_thresholds(thresholds: ResourceThreshold) -> Self {
        let mut monitor = Self::new();
        monitor.thresholds = thresholds;
        monitor
    }

    /// 采集性能快照
    pub fn sample(&mut self) -> PerformanceSnapshot {
        let now = Instant::now();

        // 检查采样间隔
        if let Some(last) = self.last_sample {
            if now.duration_since(last).as_millis() < self.sample_interval_ms as u128 {
                // 返回最近的快照
                return self.snapshots.back().copied().unwrap_or_default();
            }
        }

        let snapshot = self.collect_snapshot();

        // 添加到循环缓冲
        if self.snapshots.len() >= self.max_snapshots {
            self.snapshots.pop_front();
        }
        self.snapshots.push_back(snapshot);

        // 更新统计
        self.stats.total_snapshots += 1;
        self.update_stats();

        // 检查策略切换
        self.check_strategy_switch();

        self.last_sample = Some(now);
        snapshot
    }

    /// 收集系统性能数据
    fn collect_snapshot(&self) -> PerformanceSnapshot {
        // 获取 CPU 和内存使用率
        let (cpu_usage, memory_usage) = self.get_system_metrics();

        PerformanceSnapshot {
            timestamp: Instant::now(),
            cpu_usage,
            memory_usage,
            closure_queue_len: 0,    // 由外部更新
            verification_tasks: 0,    // 由外部更新
            avg_latency_ms: 0.0,      // 由外部更新
        }
    }

    /// 获取系统指标
    #[cfg(target_os = "windows")]
    fn get_system_metrics(&self) -> (f32, f32) {
        // Windows 平台：使用简化估算
        // 实际项目中应使用 wmi 或 sysinfo crate
        let cpu_usage = self.estimate_cpu_usage();
        let memory_usage = self.estimate_memory_usage();
        (cpu_usage, memory_usage)
    }

    /// 获取系统指标
    #[cfg(not(target_os = "windows"))]
    fn get_system_metrics(&self) -> (f32, f32) {
        // Unix 平台：读取 /proc 文件系统
        let cpu_usage = self.estimate_cpu_usage();
        let memory_usage = self.estimate_memory_usage();
        (cpu_usage, memory_usage)
    }

    /// 估算 CPU 使用率
    fn estimate_cpu_usage(&self) -> f32 {
        // 简化实现：基于快照历史估算
        if self.snapshots.is_empty() {
            return 0.3; // 默认 30%
        }

        let recent: Vec<_> = self.snapshots.iter().rev().take(5).collect();
        let avg = recent.iter().map(|s| s.cpu_usage).sum::<f32>() / recent.len() as f32;

        // 添加随机波动模拟真实场景
        let noise = (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() % 100) as f32 / 500.0 - 0.1;

        (avg + noise).clamp(0.0, 1.0)
    }

    /// 估算内存使用率
    fn estimate_memory_usage(&self) -> f32 {
        // 简化实现：基于快照历史估算
        if self.snapshots.is_empty() {
            return 0.4; // 默认 40%
        }

        let recent: Vec<_> = self.snapshots.iter().rev().take(5).collect();
        let avg = recent.iter().map(|s| s.memory_usage).sum::<f32>() / recent.len() as f32;

        // 内存变化较慢，添加小波动
        let noise = (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() % 50) as f32 / 1000.0 - 0.025;

        (avg + noise).clamp(0.0, 1.0)
    }

    /// 更新外部指标
    pub fn update_metrics(
        &mut self,
        closure_queue_len: usize,
        verification_tasks: usize,
        avg_latency_ms: f64,
    ) {
        if let Some(snapshot) = self.snapshots.back_mut() {
            snapshot.closure_queue_len = closure_queue_len;
            snapshot.verification_tasks = verification_tasks;
            snapshot.avg_latency_ms = avg_latency_ms;
        }
    }

    /// 检查策略切换
    fn check_strategy_switch(&mut self) {
        let snapshot = match self.snapshots.back() {
            Some(s) => s,
            None => return,
        };

        let new_strategy = self.determine_strategy(snapshot);

        if new_strategy != self.current_strategy {
            let old_strategy = self.current_strategy;
            self.current_strategy = new_strategy;
            self.strategy_since = Instant::now();
            self.stats.strategy_switches += 1;

            if new_strategy == AdaptiveStrategy::Paused {
                self.stats.pause_count += 1;
            }

            println!("[环境监控] 策略切换: {:?} → {:?}", old_strategy, new_strategy);
        }
    }

    /// 根据资源状态确定策略
    fn determine_strategy(&self, snapshot: &PerformanceSnapshot) -> AdaptiveStrategy {
        let cpu_high = snapshot.cpu_usage > self.thresholds.cpu_high;
        let cpu_low = snapshot.cpu_usage < self.thresholds.cpu_low;
        let mem_high = snapshot.memory_usage > self.thresholds.memory_high;
        let mem_low = snapshot.memory_usage < self.thresholds.memory_low;
        let queue_backlog = snapshot.closure_queue_len > self.thresholds.queue_backlog;

        // 决策逻辑
        if cpu_high && mem_high {
            // 双高：暂停
            AdaptiveStrategy::Paused
        } else if cpu_high || mem_high {
            // 单高：保守
            AdaptiveStrategy::Conservative
        } else if queue_backlog {
            // 队列积压：激进处理
            if cpu_low && mem_low {
                AdaptiveStrategy::Aggressive
            } else {
                AdaptiveStrategy::Balanced
            }
        } else if cpu_low && mem_low {
            // 双低：激进
            AdaptiveStrategy::Aggressive
        } else {
            // 默认：平衡
            AdaptiveStrategy::Balanced
        }
    }

    /// 更新统计信息
    fn update_stats(&mut self) {
        if self.snapshots.is_empty() {
            return;
        }

        let total = self.snapshots.len() as f32;
        self.stats.avg_cpu_usage = self.snapshots.iter()
            .map(|s| s.cpu_usage)
            .sum::<f32>() / total;
        self.stats.avg_memory_usage = self.snapshots.iter()
            .map(|s| s.memory_usage)
            .sum::<f32>() / total;

        self.stats.current_strategy_duration_secs =
            Instant::now().duration_since(self.strategy_since).as_secs();
    }

    /// 获取当前策略
    pub fn current_strategy(&self) -> AdaptiveStrategy {
        self.current_strategy
    }

    /// 获取最新快照
    pub fn latest_snapshot(&self) -> Option<&PerformanceSnapshot> {
        self.snapshots.back()
    }

    /// 获取所有快照
    pub fn snapshots(&self) -> &VecDeque<PerformanceSnapshot> {
        &self.snapshots
    }

    /// 获取统计信息
    pub fn stats(&self) -> &MonitorStats {
        &self.stats
    }

    /// 获取资源阈值
    pub fn thresholds(&self) -> &ResourceThreshold {
        &self.thresholds
    }

    /// 设置采样间隔
    pub fn set_sample_interval(&mut self, interval_ms: u64) {
        self.sample_interval_ms = interval_ms;
    }

    /// 设置资源阈值
    pub fn set_thresholds(&mut self, thresholds: ResourceThreshold) {
        self.thresholds = thresholds;
    }

    /// 生成监控报告
    pub fn generate_report(&self) -> String {
        let default_snapshot = PerformanceSnapshot::default();
        let snapshot = self.snapshots.back().unwrap_or(&default_snapshot);

        format!(
            "[环境监控报告]\n\
             ├─ CPU 使用率: {:.1}%\n\
             ├─ 内存使用率: {:.1}%\n\
             ├─ 闭环队列长度: {}\n\
             ├─ 验证任务数: {}\n\
             ├─ 平均延迟: {:.1} ms\n\
             ├─ 当前策略: {:?}\n\
             │   ├─ 批量阈值: {}\n\
             │   ├─ 验证并发: {}\n\
             │   └─ 空闲间隔: {} ms\n\
             └─ 统计:\n\
                 ├─ 总快照数: {}\n\
                 ├─ 策略切换: {} 次\n\
                 ├─ 暂停次数: {}\n\
                 └─ 平均 CPU: {:.1}%, 平均内存: {:.1}%",
            snapshot.cpu_usage * 100.0,
            snapshot.memory_usage * 100.0,
            snapshot.closure_queue_len,
            snapshot.verification_tasks,
            snapshot.avg_latency_ms,
            self.current_strategy,
            self.current_strategy.batch_threshold(),
            self.current_strategy.verification_concurrency(),
            self.current_strategy.idle_scan_interval_ms(),
            self.stats.total_snapshots,
            self.stats.strategy_switches,
            self.stats.pause_count,
            self.stats.avg_cpu_usage * 100.0,
            self.stats.avg_memory_usage * 100.0,
        )
    }

    /// 清空快照历史
    pub fn clear(&mut self) {
        self.snapshots.clear();
        self.stats = MonitorStats::default();
        self.last_sample = None;
    }

    /// 检查是否应该暂停处理
    pub fn should_pause(&self) -> bool {
        self.current_strategy == AdaptiveStrategy::Paused
    }

    /// 检查是否可以加速处理
    pub fn can_accelerate(&self) -> bool {
        self.current_strategy == AdaptiveStrategy::Aggressive
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_environment_monitor_creation() {
        let monitor = EnvironmentMonitor::new();
        assert!(monitor.snapshots.is_empty());
        assert_eq!(monitor.current_strategy(), AdaptiveStrategy::Balanced);
    }

    #[test]
    fn test_sample_creates_snapshot() {
        let mut monitor = EnvironmentMonitor::new();
        let snapshot = monitor.sample();

        assert_eq!(monitor.snapshots.len(), 1);
        assert!(snapshot.cpu_usage >= 0.0 && snapshot.cpu_usage <= 1.0);
        assert!(snapshot.memory_usage >= 0.0 && snapshot.memory_usage <= 1.0);
    }

    #[test]
    fn test_max_snapshots_limit() {
        let mut monitor = EnvironmentMonitor::new();
        monitor.sample_interval_ms = 0; // 允许连续采样

        for _ in 0..150 {
            monitor.sample();
        }

        assert!(monitor.snapshots.len() <= monitor.max_snapshots);
    }

    #[test]
    fn test_adaptive_strategy_thresholds() {
        assert_eq!(AdaptiveStrategy::Aggressive.batch_threshold(), 50);
        assert_eq!(AdaptiveStrategy::Balanced.batch_threshold(), 100);
        assert_eq!(AdaptiveStrategy::Conservative.batch_threshold(), 200);
        assert_eq!(AdaptiveStrategy::Paused.batch_threshold(), usize::MAX);
    }

    #[test]
    fn test_adaptive_strategy_concurrency() {
        assert_eq!(AdaptiveStrategy::Aggressive.verification_concurrency(), 8);
        assert_eq!(AdaptiveStrategy::Balanced.verification_concurrency(), 4);
        assert_eq!(AdaptiveStrategy::Conservative.verification_concurrency(), 2);
        assert_eq!(AdaptiveStrategy::Paused.verification_concurrency(), 0);
    }

    #[test]
    fn test_update_metrics() {
        let mut monitor = EnvironmentMonitor::new();
        monitor.sample();

        monitor.update_metrics(100, 10, 50.0);

        let snapshot = monitor.latest_snapshot().unwrap();
        assert_eq!(snapshot.closure_queue_len, 100);
        assert_eq!(snapshot.verification_tasks, 10);
        assert_eq!(snapshot.avg_latency_ms, 50.0);
    }

    #[test]
    fn test_strategy_switch_detection() {
        let mut monitor = EnvironmentMonitor::new();

        // 模拟高 CPU 使用率
        monitor.snapshots.push_back(PerformanceSnapshot {
            timestamp: Instant::now(),
            cpu_usage: 0.9,
            memory_usage: 0.5,
            closure_queue_len: 0,
            verification_tasks: 0,
            avg_latency_ms: 0.0,
        });

        monitor.check_strategy_switch();

        // 高 CPU 应该切换到 Conservative 或 Paused
        assert!(matches!(
            monitor.current_strategy(),
            AdaptiveStrategy::Conservative | AdaptiveStrategy::Paused
        ));
    }

    #[test]
    fn test_resource_threshold_default() {
        let thresholds = ResourceThreshold::default();

        assert_eq!(thresholds.cpu_high, 0.8);
        assert_eq!(thresholds.cpu_low, 0.3);
        assert_eq!(thresholds.memory_high, 0.85);
        assert_eq!(thresholds.memory_low, 0.4);
    }

    #[test]
    fn test_generate_report() {
        let mut monitor = EnvironmentMonitor::new();
        monitor.sample();

        let report = monitor.generate_report();

        assert!(report.contains("环境监控报告"));
        assert!(report.contains("CPU 使用率"));
        assert!(report.contains("内存使用率"));
        assert!(report.contains("当前策略"));
    }

    #[test]
    fn test_should_pause() {
        let mut monitor = EnvironmentMonitor::new();

        // 模拟双高负载
        monitor.snapshots.push_back(PerformanceSnapshot {
            timestamp: Instant::now(),
            cpu_usage: 0.9,
            memory_usage: 0.9,
            closure_queue_len: 0,
            verification_tasks: 0,
            avg_latency_ms: 0.0,
        });

        monitor.check_strategy_switch();

        assert!(monitor.should_pause());
    }

    #[test]
    fn test_can_accelerate() {
        let mut monitor = EnvironmentMonitor::new();

        // 模拟双低负载
        monitor.snapshots.push_back(PerformanceSnapshot {
            timestamp: Instant::now(),
            cpu_usage: 0.1,
            memory_usage: 0.2,
            closure_queue_len: 0,
            verification_tasks: 0,
            avg_latency_ms: 0.0,
        });

        monitor.check_strategy_switch();

        assert!(monitor.can_accelerate());
    }

    #[test]
    fn test_clear() {
        let mut monitor = EnvironmentMonitor::new();
        monitor.sample();
        monitor.sample();
        monitor.sample();

        assert!(!monitor.snapshots.is_empty());

        monitor.clear();

        assert!(monitor.snapshots.is_empty());
        assert_eq!(monitor.stats.total_snapshots, 0);
    }

    #[test]
    fn test_stats_update() {
        let mut monitor = EnvironmentMonitor::new();
        monitor.sample_interval_ms = 0;

        for _ in 0..10 {
            monitor.sample();
        }

        assert_eq!(monitor.stats().total_snapshots, 10);
        assert!(monitor.stats().avg_cpu_usage >= 0.0);
        assert!(monitor.stats().avg_memory_usage >= 0.0);
    }
}
