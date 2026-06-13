//! 哥德尔自指层 - 不完备性检测
//!
//! 让系统能"看见自己而不被困住"
//! 基于哥德尔不完备性定理

use serde::{Deserialize, Serialize};

use super::trinity_game_engine::ExecutionVerdict;

/// 警告类型
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum WarningType {
    Cycle,         // 循环依赖
    Contradiction, // 自相矛盾
    Undecidable,   // 不可判定
    SelfReference, // 自指悖论
}

impl std::fmt::Display for WarningType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WarningType::Cycle => write!(f, "循环依赖"),
            WarningType::Contradiction => write!(f, "自相矛盾"),
            WarningType::Undecidable => write!(f, "不可判定"),
            WarningType::SelfReference => write!(f, "自指悖论"),
        }
    }
}

/// 跳出系统路径
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscapeRoute {
    pub new_axiom: String,
    pub abstraction_lift: u8,
    pub meta_strategy: String,
}

impl Default for EscapeRoute {
    fn default() -> Self {
        Self {
            new_axiom: "引入元认知视角".to_string(),
            abstraction_lift: 1,
            meta_strategy: "从外部观察决策过程".to_string(),
        }
    }
}

/// 哥德尔警告
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GodelWarning {
    pub warning_type: WarningType,
    pub description: String,
    pub escape_route: EscapeRoute,
    pub severity: f32,
}

/// 哥德尔自指结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GodelSelfReference {
    pub self_statement: String,
    pub incompleteness_marker: bool,
    pub escape_capability: f32,
    pub detected_issues: Vec<GodelWarning>,
}

impl Default for GodelSelfReference {
    fn default() -> Self {
        Self {
            self_statement: "本系统在当前权重配置下可证明决策正确性".to_string(),
            incompleteness_marker: false,
            escape_capability: 1.0,
            detected_issues: Vec::new(),
        }
    }
}

impl GodelSelfReference {
    pub fn new() -> Self {
        Self::default()
    }

    /// 创建自指语句（类似哥德尔编码）
    ///
    /// "本系统在权重配置(x, y, z)下，{可以|无法}证明此决策的正确性"
    pub fn create_self_statement(&self, weights: [f32; 3]) -> String {
        format!(
            "本系统在权重配置({:.2}, {:.2}, {:.2})下，{}证明此决策的正确性",
            weights[0], weights[1], weights[2],
            if self.incompleteness_marker { "无法在系统内" } else { "可以" }
        )
    }

    /// 检测不完备性
    ///
    /// 哥德尔第一不完备性定理：任何足够强的形式系统都存在
    /// 在系统内不可证明的真命题
    pub fn detect_incompleteness(&mut self, verdicts: &[ExecutionVerdict]) -> Option<GodelWarning> {
        // 检测循环依赖
        let has_cycle = self.detect_cycle(verdicts);

        // 检测自相矛盾
        let has_contradiction = self.detect_self_contradiction(verdicts);

        // 检测不可判定
        let has_undecidable = self.detect_undecidable(verdicts);

        // 检测自指悖论
        let has_self_reference = self.detect_self_reference(verdicts);

        if has_cycle || has_contradiction || has_undecidable || has_self_reference {
            self.incompleteness_marker = true;

            let warning_type = if has_cycle {
                WarningType::Cycle
            } else if has_contradiction {
                WarningType::Contradiction
            } else if has_self_reference {
                WarningType::SelfReference
            } else {
                WarningType::Undecidable
            };

            let warning = GodelWarning {
                warning_type,
                description: format!(
                    "检测到{}，需要元层介入以跳出系统",
                    warning_type
                ),
                escape_route: self.generate_escape_route(),
                severity: self.calculate_severity(verdicts),
            };

            self.detected_issues.push(warning.clone());
            Some(warning)
        } else {
            None
        }
    }

    /// 检测循环依赖
    fn detect_cycle(&self, verdicts: &[ExecutionVerdict]) -> bool {
        if verdicts.len() < 3 {
            return false;
        }

        // 检查是否有连续的高冲突决策
        let recent: Vec<_> = verdicts.iter().rev().take(3).collect();
        recent.iter().all(|v| v.conflict_intensity > 0.7)
    }

    /// 检测自相矛盾
    fn detect_self_contradiction(&self, verdicts: &[ExecutionVerdict]) -> bool {
        if verdicts.len() < 2 {
            return false;
        }

        let last = &verdicts[verdicts.len() - 1];
        let prev = &verdicts[verdicts.len() - 2];

        // 检查决策翻转且高冲突
        last.decision != prev.decision && last.conflict_intensity > 0.8
    }

    /// 检测不可判定
    fn detect_undecidable(&self, verdicts: &[ExecutionVerdict]) -> bool {
        if verdicts.len() < 5 {
            return false;
        }

        // 检查连续5次决策接近阈值（0.5）
        let recent: Vec<_> = verdicts.iter().rev().take(5).collect();
        recent.iter().all(|v| (v.total_score - 0.5).abs() < 0.1)
    }

    /// 检测自指悖论
    fn detect_self_reference(&self, verdicts: &[ExecutionVerdict]) -> bool {
        // 检查是否有三角稳定性的振荡
        if verdicts.len() < 4 {
            return false;
        }

        let recent: Vec<_> = verdicts.iter().rev().take(4).collect();
        let stabilities: Vec<f32> = recent.iter().map(|v| v.triangle_stability).collect();

        // 检查是否在高低之间振荡
        let oscillating = (stabilities[0] - stabilities[1]).abs() > 0.3
            && (stabilities[1] - stabilities[2]).abs() > 0.3
            && (stabilities[0] - stabilities[2]).abs() < 0.1;

        oscillating
    }

    /// 计算严重程度
    fn calculate_severity(&self, verdicts: &[ExecutionVerdict]) -> f32 {
        if verdicts.is_empty() {
            return 0.0;
        }

        let avg_conflict: f32 = verdicts.iter()
            .rev()
            .take(5)
            .map(|v| v.conflict_intensity)
            .sum::<f32>() / 5.0_f32.min(verdicts.len() as f32);

        avg_conflict
    }

    /// 生成"跳出系统"的路径
    fn generate_escape_route(&self) -> EscapeRoute {
        EscapeRoute {
            new_axiom: "引入元认知视角：从外部观察决策过程".to_string(),
            abstraction_lift: 1,
            meta_strategy: "提升抽象层级，重新审视问题边界".to_string(),
        }
    }

    /// 尝试逃离不完备性
    pub fn attempt_escape(&mut self) -> Option<EscapeRoute> {
        if self.incompleteness_marker && self.escape_capability > 0.5 {
            self.incompleteness_marker = false;
            self.escape_capability *= 0.9; // 消耗逃逸能力
            Some(self.generate_escape_route())
        } else {
            None
        }
    }

    /// 恢复逃逸能力
    pub fn restore_escape_capability(&mut self, amount: f32) {
        self.escape_capability = (self.escape_capability + amount).min(1.0);
    }
}

/// 元认知监控器
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaCognitiveMonitor {
    pub history_length: usize,
    pub cognitive_load: f32,
    pub learning_rate: f32,
    pub attention_threshold: f32,
}

impl Default for MetaCognitiveMonitor {
    fn default() -> Self {
        Self {
            history_length: 100,
            cognitive_load: 0.0,
            learning_rate: 0.1,
            attention_threshold: 0.7,
        }
    }
}

impl MetaCognitiveMonitor {
    pub fn new() -> Self {
        Self::default()
    }

    /// 监控决策过程
    pub fn monitor(&mut self, verdicts: &[ExecutionVerdict]) -> MetaInsight {
        // 计算认知负荷
        self.cognitive_load = self.compute_cognitive_load(verdicts);

        // 检测模式
        let patterns = self.detect_patterns(verdicts);

        // 生成洞察
        MetaInsight {
            insight_type: self.classify_insight(&patterns),
            description: self.generate_description(&patterns),
            suggested_action: self.suggest_action(&patterns),
            confidence: self.compute_confidence(&patterns),
            cognitive_load: self.cognitive_load,
        }
    }

    /// 计算认知负荷
    fn compute_cognitive_load(&self, verdicts: &[ExecutionVerdict]) -> f32 {
        if verdicts.is_empty() {
            return 0.0;
        }

        // 基于最近的冲突强度和稳定性
        let recent: Vec<_> = verdicts.iter().rev().take(10).collect();
        let avg_conflict: f32 = recent.iter().map(|v| v.conflict_intensity).sum::<f32>()
            / recent.len() as f32;
        let avg_stability: f32 = recent.iter().map(|v| v.triangle_stability).sum::<f32>()
            / recent.len() as f32;

        // 高冲突 + 低稳定性 = 高认知负荷
        avg_conflict * (1.0 - avg_stability)
    }

    /// 检测模式
    fn detect_patterns(&self, verdicts: &[ExecutionVerdict]) -> Vec<Pattern> {
        let mut patterns = Vec::new();

        if verdicts.len() < 3 {
            return patterns;
        }

        // 检测趋势
        let recent: Vec<_> = verdicts.iter().rev().take(5).collect();
        let scores: Vec<f32> = recent.iter().map(|v| v.total_score).collect();

        // 上升趋势
        if scores.windows(2).all(|w| w[0] >= w[1]) {
            patterns.push(Pattern::UpwardTrend);
        }

        // 下降趋势
        if scores.windows(2).all(|w| w[0] <= w[1]) {
            patterns.push(Pattern::DownwardTrend);
        }

        // 振荡模式
        let oscillations = scores.windows(2)
            .filter(|w| (w[0] - w[1]).abs() > 0.2)
            .count();
        if oscillations >= 2 {
            patterns.push(Pattern::Oscillating);
        }

        patterns
    }

    fn classify_insight(&self, patterns: &[Pattern]) -> InsightType {
        if patterns.contains(&Pattern::Oscillating) {
            InsightType::Instability
        } else if patterns.contains(&Pattern::DownwardTrend) {
            InsightType::DecliningPerformance
        } else if patterns.contains(&Pattern::UpwardTrend) {
            InsightType::ImprovingPerformance
        } else {
            InsightType::Stable
        }
    }

    fn generate_description(&self, patterns: &[Pattern]) -> String {
        if patterns.is_empty() {
            return "系统运行稳定".to_string();
        }

        let descriptions: Vec<String> = patterns.iter().map(|p| match p {
            Pattern::UpwardTrend => "决策质量上升".to_string(),
            Pattern::DownwardTrend => "决策质量下降".to_string(),
            Pattern::Oscillating => "决策质量振荡".to_string(),
        }).collect();

        descriptions.join("，")
    }

    fn suggest_action(&self, patterns: &[Pattern]) -> String {
        if patterns.contains(&Pattern::Oscillating) {
            "建议降低学习率，增加稳定性".to_string()
        } else if patterns.contains(&Pattern::DownwardTrend) {
            "建议提高学习率，探索新策略".to_string()
        } else {
            "保持当前策略".to_string()
        }
    }

    fn compute_confidence(&self, patterns: &[Pattern]) -> f32 {
        if patterns.is_empty() {
            return 0.5;
        }
        0.7 + 0.1 * patterns.len() as f32
    }

    /// 自适应学习率调整
    pub fn adapt_learning_rate(&mut self, performance: f32) {
        if performance > 0.8 {
            self.learning_rate *= 0.95; // 收敛
        } else if performance < 0.5 {
            self.learning_rate *= 1.05; // 探索
        }
        self.learning_rate = self.learning_rate.clamp(0.01, 0.5);
    }
}

/// 模式类型
#[derive(Debug, Clone, Copy, PartialEq)]
enum Pattern {
    UpwardTrend,
    DownwardTrend,
    Oscillating,
}

/// 洞察类型
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum InsightType {
    Stable,
    Instability,
    DecliningPerformance,
    ImprovingPerformance,
}

/// 元认知洞察
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaInsight {
    pub insight_type: InsightType,
    pub description: String,
    pub suggested_action: String,
    pub confidence: f32,
    pub cognitive_load: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_godel_creation() {
        let godel = GodelSelfReference::new();
        assert!(!godel.incompleteness_marker);
    }

    #[test]
    fn test_self_statement() {
        let godel = GodelSelfReference::new();
        let stmt = godel.create_self_statement([0.3, 0.4, 0.3]);
        assert!(stmt.contains("0.30"));
        assert!(stmt.contains("可以"));
    }

    #[test]
    fn test_no_incompleteness() {
        let mut godel = GodelSelfReference::new();
        let mut engine = super::super::trinity_game_engine::TrinityGameEngine::new();

        let verdict = engine.decide([0.6, 0.7, 0.6]);
        let warning = godel.detect_incompleteness(&[verdict]);

        assert!(warning.is_none());
    }

    #[test]
    fn test_meta_monitor() {
        let mut monitor = MetaCognitiveMonitor::new();
        let mut engine = super::super::trinity_game_engine::TrinityGameEngine::new();

        let verdict = engine.decide([0.6, 0.7, 0.6]);
        let insight = monitor.monitor(&[verdict]);

        assert!(insight.confidence > 0.0);
    }
}
