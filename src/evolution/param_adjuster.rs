//! 参数调整建议生成器
//!
//! 根据性能指标偏离生成参数调整建议。

use super::evolvable_param::{AdjustmentSuggestion, EvolvableParam, ParamModule};
use std::collections::HashMap;

/// 性能指标
#[derive(Debug, Clone)]
pub struct PerformanceMetrics {
    /// 推理成功率
    pub inference_success_rate: f64,
    /// 平均置信度
    pub avg_confidence: f64,
    /// 平均推理深度
    pub avg_depth_used: f64,
    /// 决策一致性
    pub decision_consistency: f64,
    /// 黑塔批准率
    pub black_tower_approve_rate: f64,
    /// 螺丝否决率
    pub screwllum_veto_rate: f64,
    /// 知识密度
    pub knowledge_density: f64,
    /// 闭环率
    pub closure_rate: f64,
    /// 相似度准确率
    pub similarity_accuracy: f64,
}

impl Default for PerformanceMetrics {
    fn default() -> Self {
        Self {
            inference_success_rate: 0.75,
            avg_confidence: 0.7,
            avg_depth_used: 5.0,
            decision_consistency: 0.8,
            black_tower_approve_rate: 0.7,
            screwllum_veto_rate: 0.1,
            knowledge_density: 0.5,
            closure_rate: 0.6,
            similarity_accuracy: 0.7,
        }
    }
}

/// 性能偏离报告
#[derive(Debug, Clone)]
pub struct DeviationReport {
    /// 偏离的指标名称
    pub metric_name: String,
    /// 当前值
    pub current_value: f64,
    /// 基线值
    pub baseline_value: f64,
    /// 偏离程度（百分比）
    pub deviation_percent: f64,
    /// 偏离方向
    pub direction: DeviationDirection,
    /// 严重程度
    pub severity: DeviationSeverity,
}

/// 偏离方向
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviationDirection {
    /// 低于基线
    Below,
    /// 高于基线
    Above,
}

/// 偏离严重程度
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviationSeverity {
    /// 轻微 (<5%)
    Minor,
    /// 中等 (5-15%)
    Moderate,
    /// 严重 (>15%)
    Severe,
}

/// 参数调整生成器
pub struct ParamAdjuster {
    /// 性能基线
    baselines: HashMap<String, f64>,
    /// 偏离阈值（触发调整的最小偏离）
    deviation_threshold: f64,
    /// 预期收益阈值（黑塔审批条件）
    expected_improvement_threshold: f64,
}

impl Default for ParamAdjuster {
    fn default() -> Self {
        Self {
            baselines: Self::default_baselines(),
            deviation_threshold: 0.10,      // 10% 偏离触发
            expected_improvement_threshold: 0.05, // 5% 预期收益
        }
    }
}

impl ParamAdjuster {
    /// 创建新的参数调整生成器
    pub fn new() -> Self {
        Self::default()
    }

    /// 默认性能基线
    fn default_baselines() -> HashMap<String, f64> {
        let mut baselines = HashMap::new();
        baselines.insert("inference_success_rate".to_string(), 0.75);
        baselines.insert("avg_confidence".to_string(), 0.70);
        baselines.insert("decision_consistency".to_string(), 0.80);
        baselines.insert("closure_rate".to_string(), 0.60);
        baselines.insert("similarity_accuracy".to_string(), 0.70);
        baselines
    }

    /// 设置偏离阈值
    pub fn with_deviation_threshold(mut self, threshold: f64) -> Self {
        self.deviation_threshold = threshold;
        self
    }

    /// 设置预期收益阈值
    pub fn with_improvement_threshold(mut self, threshold: f64) -> Self {
        self.expected_improvement_threshold = threshold;
        self
    }

    /// 检测性能偏离
    pub fn detect_deviation(&self, metrics: &PerformanceMetrics) -> Vec<DeviationReport> {
        let mut deviations = Vec::new();

        // 检查推理成功率
        if let Some(baseline) = self.baselines.get("inference_success_rate") {
            if let Some(dev) = self.check_deviation(
                "inference_success_rate",
                metrics.inference_success_rate,
                *baseline,
            ) {
                deviations.push(dev);
            }
        }

        // 检查平均置信度
        if let Some(baseline) = self.baselines.get("avg_confidence") {
            if let Some(dev) =
                self.check_deviation("avg_confidence", metrics.avg_confidence, *baseline)
            {
                deviations.push(dev);
            }
        }

        // 检查决策一致性
        if let Some(baseline) = self.baselines.get("decision_consistency") {
            if let Some(dev) =
                self.check_deviation("decision_consistency", metrics.decision_consistency, *baseline)
            {
                deviations.push(dev);
            }
        }

        // 检查闭环率
        if let Some(baseline) = self.baselines.get("closure_rate") {
            if let Some(dev) = self.check_deviation("closure_rate", metrics.closure_rate, *baseline)
            {
                deviations.push(dev);
            }
        }

        deviations
    }

    /// 检查单个指标的偏离
    fn check_deviation(
        &self,
        metric_name: &str,
        current: f64,
        baseline: f64,
    ) -> Option<DeviationReport> {
        if baseline == 0.0 {
            return None;
        }

        let deviation = (current - baseline) / baseline;
        let deviation_percent = deviation.abs();

        if deviation_percent < self.deviation_threshold {
            return None;
        }

        let direction = if current < baseline {
            DeviationDirection::Below
        } else {
            DeviationDirection::Above
        };

        let severity = if deviation_percent < 0.05 {
            DeviationSeverity::Minor
        } else if deviation_percent < 0.15 {
            DeviationSeverity::Moderate
        } else {
            DeviationSeverity::Severe
        };

        Some(DeviationReport {
            metric_name: metric_name.to_string(),
            current_value: current,
            baseline_value: baseline,
            deviation_percent,
            direction,
            severity,
        })
    }

    /// 根据偏离生成调整建议
    pub fn generate_suggestion(
        &self,
        deviation: &DeviationReport,
        param: &EvolvableParam,
    ) -> Option<AdjustmentSuggestion> {
        // 只处理低于基线的情况（需要改进）
        if deviation.direction != DeviationDirection::Below {
            return None;
        }

        let delta = self.calculate_adjustment_delta(deviation, param);
        let suggested_value = param.current_value + delta;

        // 检查是否在安全边界内
        if !param.is_in_safe_bounds(suggested_value) {
            return None;
        }

        let expected_improvement = deviation.deviation_percent * 0.5; // 保守估计

        let suggestion = AdjustmentSuggestion::new(
            &param.name,
            param.current_value,
            suggested_value,
            &format!(
                "{} 低于基线 {:.1}%，建议调整参数",
                deviation.metric_name,
                deviation.deviation_percent * 100.0
            ),
            expected_improvement,
        )
        .with_trigger(&deviation.metric_name, deviation.current_value, deviation.baseline_value)
        .with_confidence(self.calculate_confidence(deviation));

        Some(suggestion)
    }

    /// 计算调整幅度
    fn calculate_adjustment_delta(
        &self,
        deviation: &DeviationReport,
        param: &EvolvableParam,
    ) -> f64 {
        // 基础调整：使用参数的调整步长
        let base_delta = param.adjustment_step;

        // 根据偏离程度调整幅度
        let severity_factor = match deviation.severity {
            DeviationSeverity::Minor => 0.5,
            DeviationSeverity::Moderate => 1.0,
            DeviationSeverity::Severe => 1.5,
        };

        // 根据指标类型决定调整方向
        let direction = self.get_adjustment_direction(&deviation.metric_name, param);

        direction * base_delta * severity_factor
    }

    /// 获取调整方向
    ///
    /// 不同指标对参数的影响方向不同：
    /// - 推理成功率低 → 降低置信度阈值（放宽条件）
    /// - 闭环率低 → 降低相似度阈值（放宽匹配）
    fn get_adjustment_direction(&self, metric_name: &str, param: &EvolvableParam) -> f64 {
        match (metric_name, param.name.as_str()) {
            // 推理成功率低 → 降低阈值
            ("inference_success_rate", "confidence_threshold") => -1.0,
            ("inference_success_rate", "parallel_branch_threshold") => -1.0,
            // 闭环率低 → 降低阈值
            ("closure_rate", "similarity_threshold") => -1.0,
            ("closure_rate", "quality_threshold") => -1.0,
            // 决策一致性低 → 提高严格度
            ("decision_consistency", "black_tower_risk_tolerance") => -1.0,
            ("decision_consistency", "screwllum_strictness") => 1.0,
            // 默认：降低阈值
            _ => -1.0,
        }
    }

    /// 计算置信度
    fn calculate_confidence(&self, deviation: &DeviationReport) -> f64 {
        // 偏离越严重，置信度越高
        match deviation.severity {
            DeviationSeverity::Minor => 0.5,
            DeviationSeverity::Moderate => 0.7,
            DeviationSeverity::Severe => 0.9,
        }
    }

    /// 更新基线
    pub fn update_baseline(&mut self, metric_name: &str, value: f64) {
        self.baselines.insert(metric_name.to_string(), value);
    }

    /// 获取基线
    pub fn get_baseline(&self, metric_name: &str) -> Option<f64> {
        self.baselines.get(metric_name).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adjuster_creation() {
        let adjuster = ParamAdjuster::new();
        assert!(adjuster.get_baseline("inference_success_rate").is_some());
    }

    #[test]
    fn test_no_deviation() {
        let adjuster = ParamAdjuster::new();
        let metrics = PerformanceMetrics::default();
        let deviations = adjuster.detect_deviation(&metrics);

        // 默认指标等于基线，应该没有偏离
        assert!(deviations.is_empty());
    }

    #[test]
    fn test_deviation_detection() {
        let adjuster = ParamAdjuster::new();
        let metrics = PerformanceMetrics {
            inference_success_rate: 0.60, // 低于基线 0.75
            ..Default::default()
        };

        let deviations = adjuster.detect_deviation(&metrics);
        assert!(!deviations.is_empty());

        let dev = deviations.iter().find(|d| d.metric_name == "inference_success_rate");
        assert!(dev.is_some());

        let dev = dev.unwrap();
        assert_eq!(dev.direction, DeviationDirection::Below);
        assert!(dev.deviation_percent > 0.10); // 超过10%
    }

    #[test]
    fn test_suggestion_generation() {
        let adjuster = ParamAdjuster::new();
        let param = EvolvableParam::new(
            "confidence_threshold",
            0.7,
            0.5,
            0.9,
            0.05,
            ParamModule::Canvas,
        );

        let deviation = DeviationReport {
            metric_name: "inference_success_rate".to_string(),
            current_value: 0.60,
            baseline_value: 0.75,
            deviation_percent: 0.20,
            direction: DeviationDirection::Below,
            severity: DeviationSeverity::Severe,
        };

        let suggestion = adjuster.generate_suggestion(&deviation, &param);
        assert!(suggestion.is_some());

        let suggestion = suggestion.unwrap();
        assert_eq!(suggestion.param_name, "confidence_threshold");
        // 推理成功率低 → 降低阈值
        assert!(suggestion.suggested_value < param.current_value);
    }

    #[test]
    fn test_no_suggestion_for_above_baseline() {
        let adjuster = ParamAdjuster::new();
        let param = EvolvableParam::new(
            "confidence_threshold",
            0.7,
            0.5,
            0.9,
            0.05,
            ParamModule::Canvas,
        );

        let deviation = DeviationReport {
            metric_name: "inference_success_rate".to_string(),
            current_value: 0.85, // 高于基线
            baseline_value: 0.75,
            deviation_percent: 0.13,
            direction: DeviationDirection::Above,
            severity: DeviationSeverity::Moderate,
        };

        let suggestion = adjuster.generate_suggestion(&deviation, &param);
        // 高于基线不生成调整建议
        assert!(suggestion.is_none());
    }

    #[test]
    fn test_severity_classification() {
        let adjuster = ParamAdjuster::new();

        // Minor: <5%
        let dev = adjuster.check_deviation("test", 0.72, 0.75);
        assert!(dev.is_none()); // 4% < 10% 阈值

        // Moderate: 5-15%
        let dev = adjuster.check_deviation("test", 0.65, 0.75);
        assert!(dev.is_some());
        assert_eq!(dev.unwrap().severity, DeviationSeverity::Moderate);

        // Severe: >15%
        let dev = adjuster.check_deviation("test", 0.55, 0.75);
        assert!(dev.is_some());
        assert_eq!(dev.unwrap().severity, DeviationSeverity::Severe);
    }
}
