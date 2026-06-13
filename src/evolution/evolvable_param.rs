//! 可进化参数定义
//!
//! 提供参数进化框架的核心数据结构，支持参数随数据自动调整。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 可进化参数
///
/// 表示一个可以随数据自动调整的参数。
/// 包含当前值、边界、调整步长、历史记录和性能基线。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvolvableParam {
    /// 参数名称
    pub name: String,
    /// 当前值
    pub current_value: f64,
    /// 最小值（安全边界）
    pub min_value: f64,
    /// 最大值（安全边界）
    pub max_value: f64,
    /// 调整步长
    pub adjustment_step: f64,
    /// 历史快照
    pub history: Vec<ParamSnapshot>,
    /// 性能基线
    pub performance_baseline: f64,
    /// 所属模块
    pub module: ParamModule,
    /// 冷却期结束时间（防止振荡）
    pub cooldown_until: Option<DateTime<Utc>>,
}

/// 参数所属模块
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ParamModule {
    /// 推理画布
    Canvas,
    /// 决策中枢
    Decision,
    /// 知识闭环
    Knowledge,
    /// 认知素解析
    Cognis,
    /// 创造引擎
    Creation,
}

/// 参数快照
///
/// 记录参数在某一时刻的状态，用于回滚和审计。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamSnapshot {
    /// 快照ID
    pub id: String,
    /// 参数值
    pub value: f64,
    /// 时间戳
    pub timestamp: DateTime<Utc>,
    /// 性能指标
    pub performance_metrics: HashMap<String, f64>,
    /// 调整原因
    pub adjustment_reason: String,
    /// 三维审批结果
    pub approved_by: TrinityApproval,
    /// 版本号
    pub version: u64,
}

/// 三维审批结果
///
/// 记录三位天才对参数调整的裁决。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrinityApproval {
    /// 黑塔审批（风险容忍视角）
    pub black_tower_approve: bool,
    /// 黑塔意见
    pub black_tower_reason: String,
    /// 螺丝咕姆审批（安全验证视角）
    pub screwllum_approve: bool,
    /// 螺丝咕姆意见
    pub screwllum_reason: String,
    /// 拉蒂奥审批（最优幅度视角）
    pub latio_approve: bool,
    /// 拉蒂奥意见
    pub latio_reason: String,
    /// 最终决定
    pub final_decision: bool,
}

impl TrinityApproval {
    /// 创建全票通过
    pub fn all_approved() -> Self {
        Self {
            black_tower_approve: true,
            black_tower_reason: "预期收益超过阈值".to_string(),
            screwllum_approve: true,
            screwllum_reason: "参数在安全边界内".to_string(),
            latio_approve: true,
            latio_reason: "调整幅度合理".to_string(),
            final_decision: true,
        }
    }

    /// 创建全票拒绝
    pub fn all_rejected(reason: &str) -> Self {
        Self {
            black_tower_approve: false,
            black_tower_reason: reason.to_string(),
            screwllum_approve: false,
            screwllum_reason: reason.to_string(),
            latio_approve: false,
            latio_reason: reason.to_string(),
            final_decision: false,
        }
    }

    /// 检查是否全票通过
    pub fn is_unanimous(&self) -> bool {
        self.black_tower_approve && self.screwllum_approve && self.latio_approve
    }

    /// 检查是否多数通过（2/3）
    pub fn is_majority(&self) -> bool {
        let approve_count =
            self.black_tower_approve as u8 +
            self.screwllum_approve as u8 +
            self.latio_approve as u8;
        approve_count >= 2
    }
}

impl EvolvableParam {
    /// 创建新的可进化参数
    pub fn new(
        name: &str,
        initial_value: f64,
        min_value: f64,
        max_value: f64,
        adjustment_step: f64,
        module: ParamModule,
    ) -> Self {
        Self {
            name: name.to_string(),
            current_value: initial_value.clamp(min_value, max_value),
            min_value,
            max_value,
            adjustment_step,
            history: Vec::new(),
            performance_baseline: 0.0,
            module,
            cooldown_until: None,
        }
    }

    /// 检查是否可以调整（不在冷却期）
    pub fn can_adjust(&self, now: DateTime<Utc>) -> bool {
        match self.cooldown_until {
            Some(cooldown_end) => now >= cooldown_end,
            None => true,
        }
    }

    /// 检查值是否在安全边界内
    pub fn is_in_safe_bounds(&self, value: f64) -> bool {
        value >= self.min_value && value <= self.max_value
    }

    /// 应用调整
    ///
    /// 返回新值，如果调整成功。如果新值超出边界，返回 None。
    pub fn apply_adjustment(&mut self, delta: f64, approval: TrinityApproval) -> Option<f64> {
        if !approval.final_decision {
            return None;
        }

        let new_value = self.current_value + delta;
        if !self.is_in_safe_bounds(new_value) {
            return None;
        }

        // 记录历史快照
        let snapshot = ParamSnapshot {
            id: format!("snap_{}", self.history.len() + 1),
            value: self.current_value,
            timestamp: Utc::now(),
            performance_metrics: HashMap::new(),
            adjustment_reason: format!("调整: {} -> {}", self.current_value, new_value),
            approved_by: approval,
            version: self.history.len() as u64 + 1,
        };

        self.history.push(snapshot);
        self.current_value = new_value;

        // 设置冷却期（30秒）
        self.cooldown_until = Some(Utc::now() + chrono::Duration::seconds(30));

        Some(self.current_value)
    }

    /// 回滚到上一个值
    pub fn rollback(&mut self) -> Option<f64> {
        if let Some(snapshot) = self.history.pop() {
            self.current_value = snapshot.value;
            Some(self.current_value)
        } else {
            None
        }
    }

    /// 回滚到指定版本
    pub fn rollback_to_version(&mut self, version: u64) -> Option<f64> {
        // 找到指定版本的快照
        let target_idx = self.history.iter().position(|s| s.version == version)?;

        // 保留目标版本之前的快照
        self.history.truncate(target_idx + 1);

        if let Some(snapshot) = self.history.last() {
            self.current_value = snapshot.value;
            Some(self.current_value)
        } else {
            None
        }
    }

    /// 更新性能基线
    pub fn update_baseline(&mut self, performance: f64) {
        self.performance_baseline = performance;
    }

    /// 获取调整历史统计
    pub fn get_adjustment_stats(&self) -> AdjustmentStats {
        let total_adjustments = self.history.len();
        let approved_count = self.history.iter().filter(|s| s.approved_by.final_decision).count();
        let rejected_count = total_adjustments - approved_count;

        AdjustmentStats {
            total_adjustments,
            approved_count,
            rejected_count,
            current_value: self.current_value,
            baseline_value: self.performance_baseline,
        }
    }
}

/// 调整统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdjustmentStats {
    /// 总调整次数
    pub total_adjustments: usize,
    /// 批准次数
    pub approved_count: usize,
    /// 拒绝次数
    pub rejected_count: usize,
    /// 当前值
    pub current_value: f64,
    /// 基线值
    pub baseline_value: f64,
}

/// 参数调整建议
///
/// 由经验矿场生成的参数调整建议。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdjustmentSuggestion {
    /// 参数名称
    pub param_name: String,
    /// 当前值
    pub current_value: f64,
    /// 建议值
    pub suggested_value: f64,
    /// 调整幅度
    pub delta: f64,
    /// 建议原因
    pub reason: String,
    /// 预期性能提升
    pub expected_improvement: f64,
    /// 置信度
    pub confidence: f64,
    /// 触发指标
    pub trigger_metric: String,
    /// 触发值
    pub trigger_value: f64,
    /// 基线值
    pub baseline_value: f64,
}

impl AdjustmentSuggestion {
    /// 创建新的调整建议
    pub fn new(
        param_name: &str,
        current_value: f64,
        suggested_value: f64,
        reason: &str,
        expected_improvement: f64,
    ) -> Self {
        Self {
            param_name: param_name.to_string(),
            current_value,
            suggested_value,
            delta: suggested_value - current_value,
            reason: reason.to_string(),
            expected_improvement,
            confidence: 0.5,
            trigger_metric: String::new(),
            trigger_value: 0.0,
            baseline_value: 0.0,
        }
    }

    /// 设置触发指标
    pub fn with_trigger(mut self, metric: &str, value: f64, baseline: f64) -> Self {
        self.trigger_metric = metric.to_string();
        self.trigger_value = value;
        self.baseline_value = baseline;
        self
    }

    /// 设置置信度
    pub fn with_confidence(mut self, confidence: f64) -> Self {
        self.confidence = confidence.clamp(0.0, 1.0);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evolvable_param_creation() {
        let param = EvolvableParam::new(
            "confidence_threshold",
            0.7,
            0.5,
            0.9,
            0.05,
            ParamModule::Canvas,
        );
        assert_eq!(param.name, "confidence_threshold");
        assert_eq!(param.current_value, 0.7);
        assert!(param.history.is_empty());
    }

    #[test]
    fn test_param_bounds_check() {
        let param = EvolvableParam::new(
            "test",
            0.7,
            0.5,
            0.9,
            0.05,
            ParamModule::Canvas,
        );
        assert!(param.is_in_safe_bounds(0.6));
        assert!(param.is_in_safe_bounds(0.9));
        assert!(!param.is_in_safe_bounds(0.4));
        assert!(!param.is_in_safe_bounds(1.0));
    }

    #[test]
    fn test_apply_adjustment() {
        let mut param = EvolvableParam::new(
            "test",
            0.7,
            0.5,
            0.9,
            0.05,
            ParamModule::Canvas,
        );

        let approval = TrinityApproval::all_approved();
        let result = param.apply_adjustment(0.05, approval);

        assert_eq!(result, Some(0.75));
        assert_eq!(param.current_value, 0.75);
        assert_eq!(param.history.len(), 1);
    }

    #[test]
    fn test_adjustment_rejected() {
        let mut param = EvolvableParam::new(
            "test",
            0.7,
            0.5,
            0.9,
            0.05,
            ParamModule::Canvas,
        );

        let approval = TrinityApproval::all_rejected("测试拒绝");
        let result = param.apply_adjustment(0.05, approval);

        assert!(result.is_none());
        assert_eq!(param.current_value, 0.7);
        assert!(param.history.is_empty());
    }

    #[test]
    fn test_rollback() {
        let mut param = EvolvableParam::new(
            "test",
            0.7,
            0.5,
            0.9,
            0.05,
            ParamModule::Canvas,
        );

        // 应用两次调整
        param.apply_adjustment(0.05, TrinityApproval::all_approved());
        param.apply_adjustment(0.05, TrinityApproval::all_approved());

        assert_eq!(param.current_value, 0.8);
        assert_eq!(param.history.len(), 2);

        // 回滚一次
        let result = param.rollback();
        assert_eq!(result, Some(0.75));
        assert_eq!(param.current_value, 0.75);
        assert_eq!(param.history.len(), 1);
    }

    #[test]
    fn test_trinity_approval() {
        let approved = TrinityApproval::all_approved();
        assert!(approved.is_unanimous());
        assert!(approved.is_majority());
        assert!(approved.final_decision);

        let rejected = TrinityApproval::all_rejected("测试");
        assert!(!rejected.is_unanimous());
        assert!(!rejected.is_majority());
        assert!(!rejected.final_decision);
    }

    #[test]
    fn test_adjustment_suggestion() {
        let suggestion = AdjustmentSuggestion::new(
            "confidence_threshold",
            0.7,
            0.65,
            "推理成功率低于基线",
            0.08,
        )
        .with_trigger("inference_success_rate", 0.65, 0.75)
        .with_confidence(0.8);

        // 使用近似比较避免浮点精度问题
        assert!((suggestion.delta - (-0.05)).abs() < 0.0001);
        assert_eq!(suggestion.trigger_metric, "inference_success_rate");
        assert!((suggestion.confidence - 0.8).abs() < 0.0001);
    }

    #[test]
    fn test_cooldown() {
        let param = EvolvableParam::new(
            "test",
            0.7,
            0.5,
            0.9,
            0.05,
            ParamModule::Canvas,
        );

        // 初始无冷却
        assert!(param.can_adjust(Utc::now()));
    }
}
