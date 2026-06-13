//! 回滚保护机制
//!
//! 监控参数调整后的性能变化，在性能恶化时自动触发回滚。

use serde::{Deserialize, Serialize};

/// 回滚决策
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackDecision {
    /// 是否需要回滚
    pub need_rollback: bool,
    /// 回滚原因
    pub reason: String,
    /// 性能恶化程度
    pub degradation_percent: f64,
    /// 观察次数
    pub observation_count: usize,
    /// 调整前性能
    pub baseline_performance: f64,
    /// 当前性能
    pub current_performance: f64,
}

/// 回滚保护器
///
/// 监控参数调整后的性能变化，在性能恶化超过阈值时触发回滚。
pub struct RollbackProtector {
    /// 性能恶化阈值（默认20%）
    degradation_threshold: f64,
    /// 观察窗口大小（默认5次）
    observation_window: usize,
    /// 当前观察计数
    observation_count: usize,
    /// 调整前性能基线
    baseline_performance: f64,
    /// 观察期间的性能记录
    performance_history: Vec<f64>,
    /// 是否处于观察期
    in_observation: bool,
    /// 调整的参数名称
    adjusted_param: Option<String>,
}

impl Default for RollbackProtector {
    fn default() -> Self {
        Self {
            degradation_threshold: 0.20, // 20%
            observation_window: 5,
            observation_count: 0,
            baseline_performance: 0.0,
            performance_history: Vec::new(),
            in_observation: false,
            adjusted_param: None,
        }
    }
}

impl RollbackProtector {
    /// 创建新的回滚保护器
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置恶化阈值
    pub fn with_degradation_threshold(mut self, threshold: f64) -> Self {
        self.degradation_threshold = threshold;
        self
    }

    /// 设置观察窗口大小
    pub fn with_observation_window(mut self, window: usize) -> Self {
        self.observation_window = window;
        self
    }

    /// 开始观察期
    ///
    /// 在参数调整后调用，记录调整前的性能基线。
    pub fn start_observation(&mut self, baseline_performance: f64, param_name: &str) {
        self.baseline_performance = baseline_performance;
        self.observation_count = 0;
        self.performance_history.clear();
        self.in_observation = true;
        self.adjusted_param = Some(param_name.to_string());

        println!(
            "[回滚保护] 进入观察期: 参数={}, 基线={:.2}, 窗口={}次",
            param_name, baseline_performance, self.observation_window
        );
    }

    /// 记录观察结果
    ///
    /// 每次执行后调用，记录当前性能。
    pub fn observe(&mut self, current_performance: f64) -> Option<RollbackDecision> {
        if !self.in_observation {
            return None;
        }

        self.observation_count += 1;
        self.performance_history.push(current_performance);

        println!(
            "[回滚保护] 观察进度: {}/{} 当前性能={:.2}",
            self.observation_count, self.observation_window, current_performance
        );

        // 检查是否需要立即回滚（严重恶化）
        if let Some(decision) = self.check_immediate_rollback(current_performance) {
            self.end_observation();
            return Some(decision);
        }

        // 检查观察窗口是否完成
        if self.observation_count >= self.observation_window {
            let decision = self.evaluate_observation();
            self.end_observation();
            return Some(decision);
        }

        None
    }

    /// 检查是否需要立即回滚
    fn check_immediate_rollback(&self, current_performance: f64) -> Option<RollbackDecision> {
        if self.baseline_performance == 0.0 {
            return None;
        }

        let degradation = (self.baseline_performance - current_performance) / self.baseline_performance;

        // 严重恶化（超过阈值的两倍）立即回滚
        if degradation > self.degradation_threshold * 2.0 {
            return Some(RollbackDecision {
                need_rollback: true,
                reason: format!(
                    "严重性能恶化: {:.1}% > {:.1}%，立即回滚",
                    degradation * 100.0,
                    self.degradation_threshold * 200.0
                ),
                degradation_percent: degradation,
                observation_count: self.observation_count,
                baseline_performance: self.baseline_performance,
                current_performance,
            });
        }

        None
    }

    /// 评估观察结果
    fn evaluate_observation(&self) -> RollbackDecision {
        if self.performance_history.is_empty() || self.baseline_performance == 0.0 {
            return RollbackDecision {
                need_rollback: false,
                reason: "无足够数据".to_string(),
                degradation_percent: 0.0,
                observation_count: self.observation_count,
                baseline_performance: self.baseline_performance,
                current_performance: 0.0,
            };
        }

        // 计算平均性能
        let avg_performance: f64 = self.performance_history.iter().sum::<f64>()
            / self.performance_history.len() as f64;

        let degradation = (self.baseline_performance - avg_performance) / self.baseline_performance;

        if degradation > self.degradation_threshold {
            RollbackDecision {
                need_rollback: true,
                reason: format!(
                    "性能恶化 {:.1}% > 阈值 {:.1}%，触发回滚",
                    degradation * 100.0,
                    self.degradation_threshold * 100.0
                ),
                degradation_percent: degradation,
                observation_count: self.observation_count,
                baseline_performance: self.baseline_performance,
                current_performance: avg_performance,
            }
        } else {
            let improvement = -degradation;
            RollbackDecision {
                need_rollback: false,
                reason: format!(
                    "性能稳定或提升 {:.1}%，确认调整",
                    improvement * 100.0
                ),
                degradation_percent: degradation,
                observation_count: self.observation_count,
                baseline_performance: self.baseline_performance,
                current_performance: avg_performance,
            }
        }
    }

    /// 结束观察期
    fn end_observation(&mut self) {
        self.in_observation = false;
        self.adjusted_param = None;
    }

    /// 取消观察
    pub fn cancel_observation(&mut self) {
        self.in_observation = false;
        self.observation_count = 0;
        self.performance_history.clear();
        self.adjusted_param = None;
    }

    /// 检查是否处于观察期
    pub fn is_observing(&self) -> bool {
        self.in_observation
    }

    /// 获取当前观察进度
    pub fn get_observation_progress(&self) -> (usize, usize) {
        (self.observation_count, self.observation_window)
    }

    /// 获取调整的参数名称
    pub fn get_adjusted_param(&self) -> Option<&str> {
        self.adjusted_param.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_protector_creation() {
        let protector = RollbackProtector::new();
        assert!(!protector.is_observing());
    }

    #[test]
    fn test_start_observation() {
        let mut protector = RollbackProtector::new();
        protector.start_observation(0.75, "test_param");

        assert!(protector.is_observing());
        assert_eq!(protector.baseline_performance, 0.75);
        assert_eq!(protector.adjusted_param, Some("test_param".to_string()));
    }

    #[test]
    fn test_no_rollback_needed() {
        let mut protector = RollbackProtector::new()
            .with_observation_window(3);

        protector.start_observation(0.75, "test_param");

        // 性能提升
        let decision = protector.observe(0.80);
        assert!(decision.is_none()); // 观察未完成

        let decision = protector.observe(0.78);
        assert!(decision.is_none());

        let decision = protector.observe(0.82);
        assert!(decision.is_some());

        let decision = decision.unwrap();
        assert!(!decision.need_rollback);
    }

    #[test]
    fn test_rollback_triggered() {
        let mut protector = RollbackProtector::new()
            .with_degradation_threshold(0.15)
            .with_observation_window(3);

        protector.start_observation(0.75, "test_param");

        // 性能恶化
        let decision = protector.observe(0.60); // -20%
        assert!(decision.is_none());

        let decision = protector.observe(0.58);
        assert!(decision.is_none());

        let decision = protector.observe(0.55);
        assert!(decision.is_some());

        let decision = decision.unwrap();
        assert!(decision.need_rollback);
        assert!(decision.degradation_percent > 0.15);
    }

    #[test]
    fn test_immediate_rollback() {
        let mut protector = RollbackProtector::new()
            .with_degradation_threshold(0.20);

        protector.start_observation(0.75, "test_param");

        // 严重恶化（超过阈值两倍）
        let decision = protector.observe(0.30); // -60%
        assert!(decision.is_some());

        let decision = decision.unwrap();
        assert!(decision.need_rollback);
        assert!(decision.reason.contains("立即回滚"));
    }

    #[test]
    fn test_cancel_observation() {
        let mut protector = RollbackProtector::new();
        protector.start_observation(0.75, "test_param");
        assert!(protector.is_observing());

        protector.cancel_observation();
        assert!(!protector.is_observing());
        assert!(protector.adjusted_param.is_none());
    }

    #[test]
    fn test_observation_progress() {
        let mut protector = RollbackProtector::new()
            .with_observation_window(5);

        protector.start_observation(0.75, "test_param");

        let (count, window) = protector.get_observation_progress();
        assert_eq!(count, 0);
        assert_eq!(window, 5);

        protector.observe(0.80);
        let (count, _) = protector.get_observation_progress();
        assert_eq!(count, 1);
    }
}
