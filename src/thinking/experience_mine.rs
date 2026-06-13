//! 经验矿 - 策略归纳与进化
//!
//! 功能：
//! - 记录策略执行结果
//! - 归纳成功模式
//! - 生成策略改进建议

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 策略执行记录
#[derive(Debug, Clone)]
pub struct StrategyExecutionRecord {
    /// 策略ID
    pub strategy_id: String,
    /// 问题类型
    pub problem_type: String,
    /// 输入摘要
    pub input_summary: String,
    /// 输出摘要
    pub output_summary: String,
    /// 是否成功
    pub success: bool,
    /// 执行时间（毫秒）
    pub execution_time_ms: u64,
    /// 置信度
    pub confidence: f32,
    /// 时间戳
    pub timestamp: std::time::Instant,
}

/// 成功模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuccessPattern {
    /// 模式ID
    pub id: String,
    /// 相关策略
    pub strategy_ids: Vec<String>,
    /// 适用条件
    pub conditions: Vec<String>,
    /// 成功率
    pub success_rate: f32,
    /// 样本数
    pub sample_count: usize,
}

/// 策略改进建议
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyImprovement {
    /// 目标策略ID
    pub target_strategy: String,
    /// 改进类型
    pub improvement_type: ImprovementType,
    /// 改进描述
    pub description: String,
    /// 支持证据
    pub evidence: Vec<String>,
    /// 建议优先级
    pub priority: u8,
}

/// 改进类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ImprovementType {
    /// 添加步骤
    AddStep,
    /// 移除步骤
    RemoveStep,
    /// 修改步骤
    ModifyStep,
    /// 添加前置条件
    AddPrecondition,
    /// 更新版本
    VersionUpdate,
}

/// 经验矿
pub struct ExperienceMine {
    /// 执行记录库
    execution_records: Vec<StrategyExecutionRecord>,
    /// 成功模式库
    success_patterns: HashMap<String, SuccessPattern>,
    /// 策略改进建议
    improvement_suggestions: Vec<StrategyImprovement>,
    /// 最大记录数
    max_records: usize,
}

impl ExperienceMine {
    /// 创建经验矿
    pub fn new() -> Self {
        Self {
            execution_records: Vec::new(),
            success_patterns: HashMap::new(),
            improvement_suggestions: Vec::new(),
            max_records: 10000,
        }
    }

    /// 记录策略执行
    pub fn record_execution(&mut self, record: StrategyExecutionRecord) {
        // 检查是否需要归纳
        let should_induce = self.execution_records.len() % 100 == 0 && self.execution_records.len() > 0;

        self.execution_records.push(record);

        // 保持记录数在限制内
        if self.execution_records.len() > self.max_records {
            self.execution_records.remove(0);
        }

        // 定期归纳
        if should_induce {
            self.induce_patterns();
        }
    }

    /// 归纳成功模式
    pub fn induce_patterns(&mut self) {
        // 按策略分组统计
        let mut strategy_stats: HashMap<String, (usize, usize)> = HashMap::new();

        for record in &self.execution_records {
            let entry = strategy_stats.entry(record.strategy_id.clone()).or_insert((0, 0));
            if record.success {
                entry.0 += 1;
            }
            entry.1 += 1;
        }

        // 更新成功模式
        for (strategy_id, (successes, total)) in strategy_stats {
            if total >= 5 { // 至少5次执行才统计
                let success_rate = successes as f32 / total as f32;

                let pattern = SuccessPattern {
                    id: format!("pattern_{}", strategy_id),
                    strategy_ids: vec![strategy_id.clone()],
                    conditions: vec!["默认条件".to_string()],
                    success_rate,
                    sample_count: total,
                };

                self.success_patterns.insert(strategy_id, pattern);
            }
        }

        // 生成改进建议
        self.generate_improvements();
    }

    /// 生成改进建议
    fn generate_improvements(&mut self) {
        for (strategy_id, pattern) in &self.success_patterns {
            if pattern.success_rate < 0.5 && pattern.sample_count >= 10 {
                // 成功率低于50%且样本足够，建议改进
                self.improvement_suggestions.push(StrategyImprovement {
                    target_strategy: strategy_id.clone(),
                    improvement_type: ImprovementType::ModifyStep,
                    description: format!(
                        "成功率仅 {:.1}%，建议分析失败案例并调整步骤",
                        pattern.success_rate * 100.0
                    ),
                    evidence: vec![format!("样本数: {}", pattern.sample_count)],
                    priority: 1,
                });
            } else if pattern.success_rate > 0.9 && pattern.sample_count >= 20 {
                // 成功率高于90%且样本充足，建议版本升级
                self.improvement_suggestions.push(StrategyImprovement {
                    target_strategy: strategy_id.clone(),
                    improvement_type: ImprovementType::VersionUpdate,
                    description: "表现优异，建议提升版本号并推广".to_string(),
                    evidence: vec![
                        format!("成功率: {:.1}%", pattern.success_rate * 100.0),
                        format!("样本数: {}", pattern.sample_count),
                    ],
                    priority: 3,
                });
            }
        }

        // 按优先级排序
        self.improvement_suggestions.sort_by_key(|s| s.priority);
    }

    /// 获取策略统计
    pub fn get_strategy_stats(&self, strategy_id: &str) -> Option<(f32, usize)> {
        self.success_patterns.get(strategy_id)
            .map(|p| (p.success_rate, p.sample_count))
    }

    /// 获取改进建议
    pub fn get_improvements(&self) -> &[StrategyImprovement] {
        &self.improvement_suggestions
    }

    /// 应用改进
    pub fn apply_improvement(&mut self, improvement: &StrategyImprovement) -> bool {
        // 从建议列表中移除
        let idx = self.improvement_suggestions.iter()
            .position(|i| i.target_strategy == improvement.target_strategy &&
                         std::mem::discriminant(&i.improvement_type) == std::mem::discriminant(&improvement.improvement_type));

        if let Some(i) = idx {
            self.improvement_suggestions.remove(i);
            true
        } else {
            false
        }
    }

    /// 获取执行记录数
    pub fn record_count(&self) -> usize {
        self.execution_records.len()
    }

    /// 获取模式数
    pub fn pattern_count(&self) -> usize {
        self.success_patterns.len()
    }

    /// 清除所有记录
    pub fn clear(&mut self) {
        self.execution_records.clear();
        self.success_patterns.clear();
        self.improvement_suggestions.clear();
    }

    // ============ 参数进化集成 ============

    /// 计算推理性能指标
    ///
    /// 用于参数进化模块监控推理画布性能
    pub fn calculate_inference_metrics(&self) -> Option<InferenceMetrics> {
        if self.execution_records.is_empty() {
            return None;
        }

        let total = self.execution_records.len();
        let successes: usize = self.execution_records.iter().map(|r| r.success as usize).sum();
        let avg_confidence: f32 = self.execution_records.iter()
            .map(|r| r.confidence)
            .sum::<f32>() / total as f32;

        Some(InferenceMetrics {
            success_rate: successes as f32 / total as f32,
            avg_confidence,
            total_executions: total,
        })
    }

    /// 获取策略成功率
    pub fn get_success_rate(&self) -> f32 {
        if self.execution_records.is_empty() {
            return 0.0;
        }

        let successes: usize = self.execution_records.iter().map(|r| r.success as usize).sum();
        successes as f32 / self.execution_records.len() as f32
    }

    /// 获取平均置信度
    pub fn get_avg_confidence(&self) -> f32 {
        if self.execution_records.is_empty() {
            return 0.0;
        }

        self.execution_records.iter()
            .map(|r| r.confidence)
            .sum::<f32>() / self.execution_records.len() as f32
    }

    /// 检测性能偏离
    ///
    /// 对比当前性能与历史基线
    pub fn detect_performance_deviation(&self, baseline_success_rate: f32) -> Option<DeviationAlert> {
        let current_rate = self.get_success_rate();

        if baseline_success_rate == 0.0 {
            return None;
        }

        let deviation = (current_rate - baseline_success_rate) / baseline_success_rate;

        // 只在偏离超过10%时报警
        if deviation.abs() > 0.10 {
            Some(DeviationAlert {
                metric: "success_rate".to_string(),
                current_value: current_rate,
                baseline_value: baseline_success_rate,
                deviation_percent: deviation.abs(),
                direction: if deviation > 0.0 { "improvement" } else { "degradation" }.to_string(),
            })
        } else {
            None
        }
    }
}

/// 推理性能指标
#[derive(Debug, Clone)]
pub struct InferenceMetrics {
    /// 成功率
    pub success_rate: f32,
    /// 平均置信度
    pub avg_confidence: f32,
    /// 总执行次数
    pub total_executions: usize,
}

/// 性能偏离警报
#[derive(Debug, Clone)]
pub struct DeviationAlert {
    /// 指标名称
    pub metric: String,
    /// 当前值
    pub current_value: f32,
    /// 基线值
    pub baseline_value: f32,
    /// 偏离百分比
    pub deviation_percent: f32,
    /// 偏离方向
    pub direction: String,
}

impl Default for ExperienceMine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_record_execution() {
        let mut mine = ExperienceMine::new();

        mine.record_execution(StrategyExecutionRecord {
            strategy_id: "test_strategy".to_string(),
            problem_type: "TestProblem".to_string(),
            input_summary: "test input".to_string(),
            output_summary: "test output".to_string(),
            success: true,
            execution_time_ms: 100,
            confidence: 0.8,
            timestamp: std::time::Instant::now(),
        });

        assert_eq!(mine.record_count(), 1);
    }

    #[test]
    fn test_induce_patterns() {
        let mut mine = ExperienceMine::new();

        // 添加足够的记录
        for i in 0..10 {
            mine.record_execution(StrategyExecutionRecord {
                strategy_id: "strategy_a".to_string(),
                problem_type: "TestProblem".to_string(),
                input_summary: format!("input_{}", i),
                output_summary: format!("output_{}", i),
                success: i < 7, // 70% 成功率
                execution_time_ms: 100,
                confidence: 0.8,
                timestamp: std::time::Instant::now(),
            });
        }

        mine.induce_patterns();

        let stats = mine.get_strategy_stats("strategy_a");
        assert!(stats.is_some());
        let (rate, count) = stats.unwrap();
        assert!((rate - 0.7).abs() < 0.01);
        assert_eq!(count, 10);
    }

    #[test]
    fn test_generate_improvements_low_success() {
        let mut mine = ExperienceMine::new();

        // 添加低成功率记录
        for i in 0..15 {
            mine.record_execution(StrategyExecutionRecord {
                strategy_id: "low_success".to_string(),
                problem_type: "TestProblem".to_string(),
                input_summary: format!("input_{}", i),
                output_summary: format!("output_{}", i),
                success: i < 5, // ~33% 成功率
                execution_time_ms: 100,
                confidence: 0.5,
                timestamp: std::time::Instant::now(),
            });
        }

        mine.induce_patterns();

        // 应该生成改进建议
        let improvements = mine.get_improvements();
        let low_success_improvement = improvements.iter()
            .find(|i| i.target_strategy == "low_success");

        assert!(low_success_improvement.is_some());
    }

    #[test]
    fn test_generate_improvements_high_success() {
        let mut mine = ExperienceMine::new();

        // 添加高成功率记录
        for i in 0..25 {
            mine.record_execution(StrategyExecutionRecord {
                strategy_id: "high_success".to_string(),
                problem_type: "TestProblem".to_string(),
                input_summary: format!("input_{}", i),
                output_summary: format!("output_{}", i),
                success: i < 23, // 92% 成功率
                execution_time_ms: 100,
                confidence: 0.9,
                timestamp: std::time::Instant::now(),
            });
        }

        mine.induce_patterns();

        // 应该生成版本升级建议
        let improvements = mine.get_improvements();
        let version_improvement = improvements.iter()
            .find(|i| i.target_strategy == "high_success" &&
                       matches!(i.improvement_type, ImprovementType::VersionUpdate));

        assert!(version_improvement.is_some());
    }

    #[test]
    fn test_apply_improvement() {
        let mut mine = ExperienceMine::new();

        // 添加记录并生成改进
        for i in 0..15 {
            mine.record_execution(StrategyExecutionRecord {
                strategy_id: "test".to_string(),
                problem_type: "TestProblem".to_string(),
                input_summary: format!("input_{}", i),
                output_summary: format!("output_{}", i),
                success: i < 4,
                execution_time_ms: 100,
                confidence: 0.5,
                timestamp: std::time::Instant::now(),
            });
        }

        mine.induce_patterns();

        let improvements = mine.get_improvements();
        if !improvements.is_empty() {
            let improvement = improvements[0].clone();
            let applied = mine.apply_improvement(&improvement);
            assert!(applied);
        }
    }

    #[test]
    fn test_max_records_limit() {
        let mut mine = ExperienceMine::new();
        mine.max_records = 100;

        for i in 0..150 {
            mine.record_execution(StrategyExecutionRecord {
                strategy_id: "test".to_string(),
                problem_type: "TestProblem".to_string(),
                input_summary: format!("input_{}", i),
                output_summary: format!("output_{}", i),
                success: true,
                execution_time_ms: 100,
                confidence: 0.8,
                timestamp: std::time::Instant::now(),
            });
        }

        assert_eq!(mine.record_count(), 100);
    }

    #[test]
    fn test_clear() {
        let mut mine = ExperienceMine::new();

        for i in 0..10 {
            mine.record_execution(StrategyExecutionRecord {
                strategy_id: "test".to_string(),
                problem_type: "TestProblem".to_string(),
                input_summary: format!("input_{}", i),
                output_summary: format!("output_{}", i),
                success: true,
                execution_time_ms: 100,
                confidence: 0.8,
                timestamp: std::time::Instant::now(),
            });
        }

        mine.induce_patterns();
        mine.clear();

        assert_eq!(mine.record_count(), 0);
        assert_eq!(mine.pattern_count(), 0);
        assert!(mine.get_improvements().is_empty());
    }
}
