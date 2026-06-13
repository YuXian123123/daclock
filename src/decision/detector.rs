//! 优化建议检测器
//!
//! 系统自检检测器，用于发现系统优化机会

use super::types::{OptimizationSuggestion, SuggestionType, ImpactScope};
use crate::probe::explore::{AutophagyMetrics, ExploreStats};
use crate::probe::parser_generator::FactStore;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

/// 检测器类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DetectorType {
    /// 失败模式聚类检测器
    FailurePatternClustering,
    /// 性能基线偏离检测器
    PerformanceBaselineDeviation,
    /// 知识结构质量检测器
    KnowledgeStructureQuality,
    /// 规则/种子覆盖缺口检测器
    RuleSeedCoverageGap,
    /// 系统边界触发检测器
    SystemBoundaryTrigger,
    /// 经验矿场检测器
    ExperienceMinerDetector,
}

/// 检测器基线数据
#[derive(Debug, Clone, Default)]
pub struct DetectorBaseline {
    /// 自噬成功率基线
    pub autophagy_success_rate: f64,
    /// 知识密度基线
    pub knowledge_density: f64,
    /// 平均处理时间基线（秒）
    pub avg_processing_time_sec: f64,
    /// 边界触发次数
    pub boundary_triggers: usize,
    /// 振荡检测状态
    pub oscillation_detected: bool,
}

/// 优化建议检测器
pub struct OptimizationDetector {
    /// 各检测器的基线数据
    baselines: HashMap<DetectorType, DetectorBaseline>,
    /// 探索计数器
    explore_count: usize,
    /// 上次失败聚类分析
    last_failure_patterns: Vec<String>,
    /// 连续优化失败计数
    consecutive_optimization_failures: usize,
}

impl OptimizationDetector {
    /// 创建新的检测器
    pub fn new() -> Self {
        let mut baselines = HashMap::new();

        // 初始化各检测器的基线
        baselines.insert(
            DetectorType::FailurePatternClustering,
            DetectorBaseline {
                autophagy_success_rate: 70.0, // 70% 基线
                ..Default::default()
            },
        );
        baselines.insert(
            DetectorType::PerformanceBaselineDeviation,
            DetectorBaseline {
                avg_processing_time_sec: 5.0, // 5秒基线
                ..Default::default()
            },
        );
        baselines.insert(
            DetectorType::KnowledgeStructureQuality,
            DetectorBaseline {
                knowledge_density: 1.0,
                ..Default::default()
            },
        );

        Self {
            baselines,
            explore_count: 0,
            last_failure_patterns: Vec::new(),
            consecutive_optimization_failures: 0,
        }
    }

    /// 运行所有检测器
    pub fn run_all_detectors(
        &mut self,
        stats: &ExploreStats,
        metrics: &AutophagyMetrics,
    ) -> Vec<OptimizationSuggestion> {
        let mut suggestions = Vec::new();

        self.explore_count += 1;

        // 1. 失败模式聚类检测器（每次探索后运行）
        suggestions.extend(self.run_failure_pattern_detector(metrics));

        // 2. 性能基线偏离检测器（每10次探索后运行）
        if self.explore_count % 10 == 0 {
            suggestions.extend(self.run_performance_detector(stats, metrics));
        }

        // 3. 知识结构质量检测器（每50次探索后运行）
        if self.explore_count % 50 == 0 {
            suggestions.extend(self.run_knowledge_quality_detector(stats, metrics));
        }

        // 4. 规则/种子覆盖缺口检测器（在自噬失败聚类后触发）
        if metrics.trigger_rate() > 0.0 && metrics.success_rate() < 80.0 {
            suggestions.extend(self.run_coverage_gap_detector(metrics));
        }

        // 5. 系统边界触发检测器（边界触发频率异常时触发）
        let baseline = self.baselines.get(&DetectorType::SystemBoundaryTrigger);
        if baseline.map_or(false, |b| b.boundary_triggers > 10) {
            suggestions.extend(self.run_boundary_trigger_detector());
        }

        suggestions
    }

    /// 运行所有检测器（包含经验矿场）
    ///
    /// 这是 run_all_detectors 的扩展版本，包含经验矿场的失败模式聚类
    pub async fn run_all_detectors_with_experience(
        &mut self,
        stats: &ExploreStats,
        metrics: &AutophagyMetrics,
        knowledge: &Arc<FactStore>,
        experience_log_dir: Option<&Path>,
    ) -> Vec<OptimizationSuggestion> {
        // 先运行常规检测器
        let mut suggestions = self.run_all_detectors(stats, metrics);

        // 运行经验矿场检测器（如果提供了日志目录）
        if let Some(log_dir) = experience_log_dir {
            suggestions.extend(self.run_experience_detectors(knowledge, log_dir).await);
        }

        suggestions
    }

    /// 运行经验矿场相关的检测器
    ///
    /// 调用经验矿场模块，获取从失败案例中归纳出的模式，
    /// 将其转化为优化建议。
    pub async fn run_experience_detectors(
        &mut self,
        _knowledge: &Arc<FactStore>,
        experience_log_dir: &Path,
    ) -> Vec<OptimizationSuggestion> {
        let mut suggestions = Vec::new();

        // 调用经验矿场获取失败模式聚类
        match crate::experience::mine_failure_patterns(experience_log_dir, 100).await {
            Ok(patterns) => {
                if !patterns.is_empty() {
                    println!("[经验矿场检测器] 发现 {} 个失败模式聚类", patterns.len());

                    for pattern in patterns {
                        // 只对影响多个文件的失败模式生成建议
                        if pattern.affected_file_count >= 3 {
                            let suggestion = OptimizationSuggestion::new(
                                "ExperienceMinerDetector".to_string(),
                                SuggestionType::AddSeedKnowledge,
                                format!(
                                    "经验矿场发现失败模式 '{}' 影响了 {} 个文件，建议: {}",
                                    pattern.pattern_type,
                                    pattern.affected_file_count,
                                    pattern.suggested_strategy.as_deref().unwrap_or("分析并补充相关知识")
                                ),
                            )
                            .with_benefit(
                                pattern.suggested_strategy.clone()
                                    .unwrap_or_else(|| "减少同类失败".to_string())
                            )
                            .with_risk("新知识可能存在冗余".to_string())
                            .with_impact(ImpactScope::MultipleModules);

                            suggestions.push(suggestion);
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("[经验矿场检测器] 警告: 获取失败模式失败: {}", e);
            }
        }

        suggestions
    }

    /// 失败模式聚类检测器
    fn run_failure_pattern_detector(
        &mut self,
        metrics: &AutophagyMetrics,
    ) -> Vec<OptimizationSuggestion> {
        let mut suggestions = Vec::new();

        // 检查成功率是否低于基线
        let baseline = self
            .baselines
            .get(&DetectorType::FailurePatternClustering)
            .cloned()
            .unwrap_or_default();

        if metrics.success_rate() < baseline.autophagy_success_rate {
            let suggestion = OptimizationSuggestion::new(
                "FailurePatternClustering".to_string(),
                SuggestionType::AddSeedKnowledge,
                format!(
                    "自噬成功率({:.1}%)低于基线({:.1}%)，建议分析失败模式并补充相关种子知识",
                    metrics.success_rate(),
                    baseline.autophagy_success_rate
                ),
            )
            .with_benefit("提升自噬成功率，减少无解析器文件处理时间".to_string())
            .with_risk("种子知识可能存在冗余或质量不佳".to_string())
            .with_impact(ImpactScope::SingleModule);

            suggestions.push(suggestion);
        }

        suggestions
    }

    /// 性能基线偏离检测器
    fn run_performance_detector(
        &mut self,
        _stats: &ExploreStats,
        metrics: &AutophagyMetrics,
    ) -> Vec<OptimizationSuggestion> {
        let mut suggestions = Vec::new();

        let baseline = self
            .baselines
            .get(&DetectorType::PerformanceBaselineDeviation)
            .cloned()
            .unwrap_or_default();

        // 检查处理时间是否偏离基线超过50%
        let avg_time = metrics.avg_time_per_file();
        if avg_time > baseline.avg_processing_time_sec * 1.5 {
            let suggestion = OptimizationSuggestion::new(
                "PerformanceBaselineDeviation".to_string(),
                SuggestionType::AdjustParserTemplate,
                format!(
                    "平均处理时间({:.2}秒)偏离基线({:.2}秒)超过50%",
                    avg_time,
                    baseline.avg_processing_time_sec
                ),
            )
            .with_benefit("提升处理效率，降低资源消耗".to_string())
            .with_risk("调整可能影响解析准确性".to_string())
            .with_impact(ImpactScope::MultipleModules);

            suggestions.push(suggestion);
        }

        suggestions
    }

    /// 知识结构质量检测器
    fn run_knowledge_quality_detector(
        &mut self,
        _stats: &ExploreStats,
        metrics: &AutophagyMetrics,
    ) -> Vec<OptimizationSuggestion> {
        let mut suggestions = Vec::new();

        let baseline = self
            .baselines
            .get(&DetectorType::KnowledgeStructureQuality)
            .cloned()
            .unwrap_or_default();

        // 检查知识密度
        let density = metrics.knowledge_density();
        if density < baseline.knowledge_density * 0.5 {
            let suggestion = OptimizationSuggestion::new(
                "KnowledgeStructureQuality".to_string(),
                SuggestionType::ModifyCognisFilter,
                format!(
                    "知识密度({:.2}条/KB)低于基线({:.2}条/KB)的50%",
                    density,
                    baseline.knowledge_density
                ),
            )
            .with_benefit("提升知识提取效率，减少噪声".to_string())
            .with_risk("过滤器调整可能误删有效知识".to_string())
            .with_impact(ImpactScope::GlobalConfig);

            suggestions.push(suggestion);
        }

        suggestions
    }

    /// 规则/种子覆盖缺口检测器
    fn run_coverage_gap_detector(
        &mut self,
        metrics: &AutophagyMetrics,
    ) -> Vec<OptimizationSuggestion> {
        let mut suggestions = Vec::new();

        // 分析失败的文件类型
        if metrics.trigger_rate() > 80.0 && metrics.success_rate() < 80.0 {
            let suggestion = OptimizationSuggestion::new(
                "RuleSeedCoverageGap".to_string(),
                SuggestionType::AddSeedKnowledge,
                "检测到解析器覆盖缺口：高触发率但成功率低".to_string(),
            )
            .with_benefit("填补解析器缺口，提升整体解析能力".to_string())
            .with_risk("新种子知识需验证质量".to_string())
            .with_impact(ImpactScope::MultipleModules);

            suggestions.push(suggestion);
        }

        suggestions
    }

    /// 系统边界触发检测器
    fn run_boundary_trigger_detector(&self) -> Vec<OptimizationSuggestion> {
        let mut suggestions = Vec::new();

        let suggestion = OptimizationSuggestion::new(
            "SystemBoundaryTrigger".to_string(),
            SuggestionType::OtherOptimization,
            "系统边界触发频率异常，建议检查边界条件设置".to_string(),
        )
        .with_benefit("优化边界条件，减少无效触发".to_string())
        .with_risk("边界调整可能影响系统安全".to_string())
        .with_impact(ImpactScope::SecurityRelated);

        suggestions.push(suggestion);
        suggestions
    }

    /// 更新基线数据
    pub fn update_baseline(&mut self, detector: DetectorType, baseline: DetectorBaseline) {
        self.baselines.insert(detector, baseline);
    }

    /// 根据优化结果更新基线
    ///
    /// 如果优化成功且指标改善，更新基线为新指标
    pub fn update_baseline_from_metrics(
        &mut self,
        detector: DetectorType,
        metrics: &crate::probe::explore::AutophagyMetrics,
    ) {
        let baseline = DetectorBaseline {
            autophagy_success_rate: metrics.success_rate(),
            knowledge_density: metrics.knowledge_density(),
            avg_processing_time_sec: metrics.avg_time_per_file(),
            boundary_triggers: 0,
            oscillation_detected: false,
        };
        self.baselines.insert(detector, baseline);
    }

    /// 记录优化结果（用于振荡检测）
    pub fn record_optimization_result(&mut self, success: bool) {
        if success {
            self.consecutive_optimization_failures = 0;
        } else {
            self.consecutive_optimization_failures += 1;
        }
    }

    /// 检查是否触发边际效益递减终止
    pub fn check_diminishing_returns(&self) -> bool {
        self.consecutive_optimization_failures >= 3
    }

    /// 获取探索计数
    pub fn explore_count(&self) -> usize {
        self.explore_count
    }

    /// 标记策略为无效
    ///
    /// 当连续优化失败时，记录无效策略
    pub fn mark_strategy_invalid(&mut self, strategy_type: &str) {
        self.last_failure_patterns.push(format!("无效策略: {}", strategy_type));
    }

    /// 检查策略是否已被标记为无效
    pub fn is_strategy_invalid(&self, strategy_type: &str) -> bool {
        self.last_failure_patterns
            .iter()
            .any(|p| p.contains(strategy_type))
    }
}

impl Default for OptimizationDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detector_creation() {
        let detector = OptimizationDetector::new();
        assert_eq!(detector.explore_count(), 0);
    }

    #[test]
    fn test_failure_pattern_detection() {
        let mut detector = OptimizationDetector::new();
        let stats = ExploreStats::default();
        let metrics = AutophagyMetrics {
            parser_generated: 5,
            autophagy_triggered: 20, // 25% 成功率，低于70%基线
            ..Default::default()
        };

        let suggestions = detector.run_all_detectors(&stats, &metrics);
        assert!(!suggestions.is_empty());
    }

    #[test]
    fn test_diminishing_returns() {
        let mut detector = OptimizationDetector::new();

        detector.record_optimization_result(false);
        detector.record_optimization_result(false);
        detector.record_optimization_result(false);

        assert!(detector.check_diminishing_returns());
    }

    #[test]
    fn test_diminishing_returns_reset_on_success() {
        let mut detector = OptimizationDetector::new();

        detector.record_optimization_result(false);
        detector.record_optimization_result(false);
        detector.record_optimization_result(true); // 成功重置计数

        assert!(!detector.check_diminishing_returns());
    }

    #[test]
    fn test_strategy_invalidation() {
        let mut detector = OptimizationDetector::new();

        detector.mark_strategy_invalid("AddSeedKnowledge");

        assert!(detector.is_strategy_invalid("AddSeedKnowledge"));
        assert!(!detector.is_strategy_invalid("OtherStrategy"));
    }

    #[test]
    fn test_baseline_update_from_metrics() {
        let mut detector = OptimizationDetector::new();
        // success_rate = parser_generated / autophagy_triggered * 100
        // 8 / 10 * 100 = 80%
        let metrics = AutophagyMetrics {
            parser_generated: 8,
            autophagy_triggered: 10, // 80% 成功率
            total_time_ms: 5000,    // 5秒
            total_particles: 100,
            total_bytes: 1000,
            files_without_parser: 2,
            extraction_success: 6,
            scanned_bytes: 2000,
            skipped_bytes: 0,
            ..Default::default()
        };

        detector.update_baseline_from_metrics(DetectorType::FailurePatternClustering, &metrics);

        let baseline = detector.baselines.get(&DetectorType::FailurePatternClustering).unwrap();
        assert_eq!(baseline.autophagy_success_rate, 80.0);
    }

    #[test]
    fn test_explore_count_increment() {
        let mut detector = OptimizationDetector::new();
        let stats = ExploreStats::default();
        let metrics = AutophagyMetrics::default();

        assert_eq!(detector.explore_count(), 0);
        detector.run_all_detectors(&stats, &metrics);
        assert_eq!(detector.explore_count(), 1);
        detector.run_all_detectors(&stats, &metrics);
        assert_eq!(detector.explore_count(), 2);
    }
}
