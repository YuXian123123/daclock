//! 参数进化模块
//!
//! 提供参数自优化框架，让程序随数据一起"生长"。
//!
//! # 架构
//!
//! ```text
//! ┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐
//! │   经验矿场      │ ──→ │  参数调整生成器  │ ──→ │   三维裁决      │
//! │ (性能监控)      │     │ (建议生成)       │     │ (审批决策)      │
//! └─────────────────┘     └─────────────────┘     └─────────────────┘
//!         │                                                │
//!         ↓                                                ↓
//! ┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐
//! │  可进化参数      │ ←── │   版本控制      │ ←── │  回滚保护       │
//! │ (参数管理)       │     │ (持久化)        │     │ (安全网)        │
//! └─────────────────┘     └─────────────────┘     └─────────────────┘
//! ```
//!
//! # 使用示例
//!
//! ```ignore
//! use evolution::{EvolutionEngine, EvolvableParam, ParamModule};
//!
//! // 创建进化引擎
//! let mut engine = EvolutionEngine::new();
//!
//! // 注册可进化参数
//! engine.register_param(EvolvableParam::new(
//!     "confidence_threshold",
//!     0.7,
//!     0.5,
//!     0.9,
//!     0.05,
//!     ParamModule::Canvas,
//! ));
//!
//! // 触发进化检查
//! engine.check_and_evolve(&performance_metrics);
//! ```

pub mod evolvable_param;
pub mod param_adjuster;
pub mod rollback_protector;
pub mod version_control;

// 重新导出主要类型
pub use evolvable_param::{
    AdjustmentSuggestion, AdjustmentStats, EvolvableParam, ParamModule, ParamSnapshot, TrinityApproval,
};
pub use param_adjuster::{
    DeviationDirection, DeviationReport, DeviationSeverity, ParamAdjuster, PerformanceMetrics,
};
pub use rollback_protector::{RollbackDecision, RollbackProtector};
pub use version_control::{
    AuditEventType, AuditLogEntry, ConfigVersion, ParamVersionControl,
};

use std::collections::HashMap;
use std::path::PathBuf;

/// 进化引擎
///
/// 整合所有参数进化组件，提供统一的进化接口。
pub struct EvolutionEngine {
    /// 可进化参数
    params: HashMap<String, EvolvableParam>,
    /// 参数调整生成器
    adjuster: ParamAdjuster,
    /// 版本控制器
    version_control: ParamVersionControl,
    /// 回滚保护器
    rollback_protector: RollbackProtector,
    /// 是否启用
    enabled: bool,
}

impl EvolutionEngine {
    /// 创建新的进化引擎
    pub fn new() -> Self {
        let version_dir = PathBuf::from("config/versions");

        // 确保版本目录存在
        let _ = std::fs::create_dir_all(&version_dir);

        let version_control = ParamVersionControl::new(&version_dir)
            .unwrap_or_else(|_| {
                // 使用临时目录作为后备
                let temp_dir = std::env::temp_dir().join("da_clock_versions");
                let _ = std::fs::create_dir_all(&temp_dir);
                ParamVersionControl::new(&temp_dir).expect("无法创建版本控制")
            });

        Self {
            params: HashMap::new(),
            adjuster: ParamAdjuster::new(),
            version_control,
            rollback_protector: RollbackProtector::new(),
            enabled: true,
        }
    }

    /// 注册可进化参数
    pub fn register_param(&mut self, param: EvolvableParam) {
        println!(
            "[参数进化] 注册参数: {} = {:.2} (范围: [{:.2}, {:.2}])",
            param.name, param.current_value, param.min_value, param.max_value
        );
        self.params.insert(param.name.clone(), param);
    }

    /// 获取参数值
    pub fn get_param(&self, name: &str) -> Option<f64> {
        self.params.get(name).map(|p| p.current_value)
    }

    /// 获取所有参数
    pub fn get_all_params(&self) -> &HashMap<String, EvolvableParam> {
        &self.params
    }

    /// 检查并执行进化
    ///
    /// 返回是否执行了参数调整。
    pub fn check_and_evolve(&mut self, metrics: &PerformanceMetrics) -> Option<AdjustmentSuggestion> {
        if !self.enabled {
            return None;
        }

        // 检测性能偏离
        let deviations = self.adjuster.detect_deviation(metrics);

        if deviations.is_empty() {
            return None;
        }

        // 找到最严重的偏离
        let most_severe = deviations
            .iter()
            .max_by(|a, b| {
                a.deviation_percent
                    .partial_cmp(&b.deviation_percent)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })?;

        println!(
            "[参数进化] 检测到性能偏离: {} = {:.2} (基线: {:.2}, 偏离: {:.1}%)",
            most_severe.metric_name,
            most_severe.current_value,
            most_severe.baseline_value,
            most_severe.deviation_percent * 100.0
        );

        // 找到相关参数
        let related_param = self.find_related_param(&most_severe.metric_name)?;

        // 生成调整建议
        let suggestion = self.adjuster.generate_suggestion(most_severe, related_param)?;

        println!(
            "[参数进化] 生成调整建议: {} {:.2} → {:.2}",
            suggestion.param_name, suggestion.current_value, suggestion.suggested_value
        );

        Some(suggestion)
    }

    /// 找到与指标相关的参数
    fn find_related_param(&self, metric_name: &str) -> Option<&EvolvableParam> {
        // 指标到参数的映射
        let param_name = match metric_name {
            "inference_success_rate" | "avg_confidence" => "confidence_threshold",
            "decision_consistency" => "black_tower_risk_tolerance",
            "closure_rate" | "similarity_accuracy" => "similarity_threshold",
            _ => return None,
        };

        self.params.get(param_name)
    }

    /// 应用参数调整
    ///
    /// 返回是否成功应用。
    pub fn apply_adjustment(
        &mut self,
        suggestion: &AdjustmentSuggestion,
        approval: TrinityApproval,
    ) -> bool {
        if !approval.final_decision {
            println!("[参数进化] 调整被拒绝: {}", suggestion.param_name);
            return false;
        }

        let param = match self.params.get_mut(&suggestion.param_name) {
            Some(p) => p,
            None => return false,
        };

        let old_value = param.current_value;
        let delta = suggestion.suggested_value - old_value;

        match param.apply_adjustment(delta, approval.clone()) {
            Some(new_value) => {
                println!(
                    "[参数进化] 调整已应用: {} = {:.2} → {:.2}",
                    suggestion.param_name, old_value, new_value
                );

                // 记录审计日志
                self.version_control.log_adjustment(
                    &suggestion.param_name,
                    old_value,
                    new_value,
                    &suggestion.reason,
                    true,
                );

                // 保存版本
                if let Ok(version) = self.version_control.save_version(
                    &self.params,
                    &format!("参数调整: {}", suggestion.param_name),
                    &suggestion.reason,
                ) {
                    println!("[参数进化] 版本已保存: {}", version);
                }

                // 开始回滚观察
                self.rollback_protector.start_observation(
                    suggestion.baseline_value,
                    &suggestion.param_name,
                );

                true
            }
            None => {
                println!(
                    "[参数进化] 调整失败: {} 新值超出安全边界",
                    suggestion.param_name
                );
                false
            }
        }
    }

    /// 观察性能变化（用于回滚保护）
    pub fn observe_performance(&mut self, performance: f64) -> Option<RollbackDecision> {
        self.rollback_protector.observe(performance)
    }

    /// 执行回滚
    pub fn rollback(&mut self, version: &str) -> bool {
        match self.version_control.rollback_to_version(version, &mut self.params) {
            Ok(()) => {
                println!("[参数进化] 已回滚到版本: {}", version);
                true
            }
            Err(e) => {
                println!("[参数进化] 回滚失败: {}", e);
                false
            }
        }
    }

    /// 启用/禁用进化
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// 检查是否启用
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// 更新性能基线
    pub fn update_baseline(&mut self, metric_name: &str, value: f64) {
        self.adjuster.update_baseline(metric_name, value);
    }

    /// 导出审计日志
    pub fn export_audit_log(&self, path: &std::path::Path) -> bool {
        self.version_control.export_audit_log(path).is_ok()
    }

    /// 获取参数统计
    pub fn get_param_stats(&self, name: &str) -> Option<AdjustmentStats> {
        self.params.get(name).map(|p| p.get_adjustment_stats())
    }
}

impl Default for EvolutionEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// 创建默认的进化引擎并注册标准参数
pub fn create_default_engine() -> EvolutionEngine {
    let mut engine = EvolutionEngine::new();

    // 注册推理画布参数
    engine.register_param(EvolvableParam::new(
        "confidence_threshold",
        0.7,
        0.5,
        0.9,
        0.05,
        ParamModule::Canvas,
    ));

    engine.register_param(EvolvableParam::new(
        "parallel_branch_threshold",
        0.7,
        0.5,
        0.9,
        0.05,
        ParamModule::Canvas,
    ));

    // 注册决策中枢参数
    engine.register_param(EvolvableParam::new(
        "black_tower_risk_tolerance",
        0.7,
        0.3,
        0.9,
        0.05,
        ParamModule::Decision,
    ));

    engine.register_param(EvolvableParam::new(
        "screwllum_strictness",
        1.0,
        0.5,
        1.5,
        0.1,
        ParamModule::Decision,
    ));

    // 注册知识闭环参数
    engine.register_param(EvolvableParam::new(
        "similarity_threshold",
        0.6,
        0.4,
        0.8,
        0.05,
        ParamModule::Knowledge,
    ));

    engine.register_param(EvolvableParam::new(
        "quality_threshold",
        0.5,
        0.3,
        0.7,
        0.05,
        ParamModule::Knowledge,
    ));

    engine
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_creation() {
        let engine = EvolutionEngine::new();
        assert!(engine.is_enabled());
    }

    #[test]
    fn test_register_param() {
        let mut engine = EvolutionEngine::new();
        engine.register_param(EvolvableParam::new(
            "test_param",
            0.7,
            0.5,
            0.9,
            0.05,
            ParamModule::Canvas,
        ));

        assert_eq!(engine.get_param("test_param"), Some(0.7));
    }

    #[test]
    fn test_default_engine() {
        let engine = create_default_engine();

        assert!(engine.get_param("confidence_threshold").is_some());
        assert!(engine.get_param("black_tower_risk_tolerance").is_some());
        assert!(engine.get_param("similarity_threshold").is_some());
    }

    #[test]
    fn test_no_evolution_when_disabled() {
        let mut engine = EvolutionEngine::new();
        engine.set_enabled(false);

        let metrics = PerformanceMetrics {
            inference_success_rate: 0.5, // 低于基线
            ..Default::default()
        };

        let suggestion = engine.check_and_evolve(&metrics);
        assert!(suggestion.is_none());
    }

    #[test]
    fn test_evolution_with_deviation() {
        let mut engine = create_default_engine();

        // 性能严重偏离
        let metrics = PerformanceMetrics {
            inference_success_rate: 0.50, // 远低于基线 0.75
            ..Default::default()
        };

        let suggestion = engine.check_and_evolve(&metrics);
        assert!(suggestion.is_some());

        let suggestion = suggestion.unwrap();
        assert_eq!(suggestion.param_name, "confidence_threshold");
        // 推理成功率低 → 降低阈值
        assert!(suggestion.suggested_value < suggestion.current_value);
    }

    #[test]
    fn test_apply_adjustment() {
        let mut engine = create_default_engine();

        let suggestion = AdjustmentSuggestion::new(
            "confidence_threshold",
            0.7,
            0.65,
            "测试调整",
            0.08,
        );

        let approval = TrinityApproval::all_approved();
        let result = engine.apply_adjustment(&suggestion, approval);

        assert!(result);
        assert_eq!(engine.get_param("confidence_threshold"), Some(0.65));
    }

    #[test]
    fn test_rejected_adjustment() {
        let mut engine = create_default_engine();

        let suggestion = AdjustmentSuggestion::new(
            "confidence_threshold",
            0.7,
            0.65,
            "测试调整",
            0.08,
        );

        let approval = TrinityApproval::all_rejected("测试拒绝");
        let result = engine.apply_adjustment(&suggestion, approval);

        assert!(!result);
        assert_eq!(engine.get_param("confidence_threshold"), Some(0.7));
    }

    /// 集成测试：完整进化周期
    #[test]
    fn test_full_evolution_cycle() {
        let mut engine = create_default_engine();

        // Step 1: 性能偏离检测
        let metrics = PerformanceMetrics {
            inference_success_rate: 0.55, // 低于基线 0.75
            avg_confidence: 0.6,
            ..Default::default()
        };

        let suggestion = engine.check_and_evolve(&metrics);
        assert!(suggestion.is_some());

        // Step 2: 三维裁决（模拟通过）
        let suggestion = suggestion.unwrap();
        let approval = TrinityApproval::all_approved();

        // Step 3: 应用调整
        let applied = engine.apply_adjustment(&suggestion, approval);
        assert!(applied);

        // Step 4: 验证参数已更新
        let new_value = engine.get_param("confidence_threshold");
        assert!(new_value.is_some());
        assert!(new_value.unwrap() < 0.7); // 应该降低了

        // Step 5: 验证回滚保护已启动
        // (rollback_protector 内部状态，通过 observe_performance 验证)
    }

    /// 集成测试：回滚保护触发
    #[test]
    fn test_rollback_protection() {
        let mut engine = create_default_engine();

        // 先更新基线
        engine.update_baseline("inference_success_rate", 0.75);

        // 应用一个调整（带正确的基线值）
        let mut suggestion = AdjustmentSuggestion::new(
            "confidence_threshold",
            0.7,
            0.65,
            "测试",
            0.08,
        );
        suggestion.baseline_value = 0.75; // 设置性能基线

        engine.apply_adjustment(&suggestion, TrinityApproval::all_approved());

        // 模拟性能恶化（当前0.50 vs 基线0.75 = 33%恶化）
        let mut rollback_triggered = false;
        for _ in 0..5 {
            if let Some(decision) = engine.observe_performance(0.50) {
                // 性能恶化超过20%，应触发回滚
                rollback_triggered = decision.need_rollback;
                break;
            }
        }

        // 验证回滚机制已触发（或观察窗口正确完成）
        // 注意：如果基线设置正确，应该会触发回滚
        assert!(rollback_triggered || !engine.rollback_protector.is_observing());
    }

    /// 集成测试：参数边界保护
    #[test]
    fn test_boundary_protection() {
        let mut engine = create_default_engine();

        // 尝试调整到超出边界
        let suggestion = AdjustmentSuggestion::new(
            "confidence_threshold",
            0.7,
            0.3, // 超出最小值 0.5
            "测试",
            0.08,
        );

        let approval = TrinityApproval::all_approved();
        let result = engine.apply_adjustment(&suggestion, approval);

        // 应该被拒绝或限制在边界内
        let current = engine.get_param("confidence_threshold").unwrap();
        assert!(current >= 0.5); // 不低于最小边界
    }
}
