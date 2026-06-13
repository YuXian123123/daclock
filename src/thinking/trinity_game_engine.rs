//! 三层博弈架构 - 冯诺依曼设计
//!
//! 架构：元层 → 变换层 → 执行层
//! 基于欧拉三角稳定性、爱因斯坦相对论、苏格拉底辩证法、图灵计算边界

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 天才标识
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Genius {
    BlackTower,   // 黑塔 - 创新
    Screwllum,    // 螺丝咕姆 - 安全
    Latio,        // 拉蒂奥 - 优雅
}

impl std::fmt::Display for Genius {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Genius::BlackTower => write!(f, "黑塔"),
            Genius::Screwllum => write!(f, "螺丝咕姆"),
            Genius::Latio => write!(f, "拉蒂奥"),
        }
    }
}

/// 立场
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Stance {
    Approve,
    Reject,
    Neutral,
    PendingReview,
}

/// 执行层天才状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionGenius {
    pub genius: Genius,
    pub score: f32,
    pub score_history: Vec<f32>,
    pub stance: Stance,
    pub opinion_vector: Vec<f32>,
    pub resource_holdings: f32,
}

impl Default for ExecutionGenius {
    fn default() -> Self {
        Self {
            genius: Genius::BlackTower,
            score: 0.5,
            score_history: Vec::new(),
            stance: Stance::Neutral,
            opinion_vector: vec![0.5, 0.5, 0.5],
            resource_holdings: 1.0,
        }
    }
}

/// 执行层裁决结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionVerdict {
    pub geniuses: [ExecutionGenius; 3],
    pub decision: bool,
    pub total_score: f32,
    pub conflict_intensity: f32,
    pub triangle_stability: f32,
}

/// 变换类型（苏格拉底启发：固定vs流动）
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum TransformType {
    Fixed,   // 固定变换：保持原有立场
    Fluid,   // 流动变换：允许立场漂移
    Jump,    // 跃迁变换：突破性策略转换
    Dual,    // 对偶变换：立场互换
}

/// 策略变换算子
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyTransform {
    pub matrix: [[f32; 3]; 3],
    pub transform_type: TransformType,
    pub strength: f32,
}

impl Default for StrategyTransform {
    fn default() -> Self {
        Self {
            matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            transform_type: TransformType::Fixed,
            strength: 1.0,
        }
    }
}

/// 变换层输出
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransformOutput {
    pub transformed_geniuses: [ExecutionGenius; 3],
    pub evidence_fusion_score: f32,
    pub requires_meta: bool,
}

/// 元层输出
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaOutput {
    pub weight_adjustment: Option<[f32; 3]>,
    pub godel_warning: Option<String>,
    pub system_health: f32,
    pub meta_insight: String,
}

/// 三层博弈引擎
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrinityGameEngine {
    /// 当前权重配置 [创新, 安全, 优雅]
    pub weights: [f32; 3],
    /// 三天才状态
    pub geniuses: [ExecutionGenius; 3],
    /// 决策历史
    pub verdict_history: Vec<ExecutionVerdict>,
}

impl Default for TrinityGameEngine {
    fn default() -> Self {
        Self {
            weights: [0.3, 0.4, 0.3],
            geniuses: [
                ExecutionGenius { genius: Genius::BlackTower, ..Default::default() },
                ExecutionGenius { genius: Genius::Screwllum, ..Default::default() },
                ExecutionGenius { genius: Genius::Latio, ..Default::default() },
            ],
            verdict_history: Vec::new(),
        }
    }
}

impl TrinityGameEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// 创建自定义权重的引擎
    pub fn with_weights(weights: [f32; 3]) -> Self {
        let mut engine = Self::new();
        engine.weights = weights;
        engine
    }

    /// 执行三层博弈决策
    pub fn decide(&mut self, scores: [f32; 3]) -> ExecutionVerdict {
        // 更新天才评分
        for (i, score) in scores.iter().enumerate() {
            self.geniuses[i].score = *score;
            self.geniuses[i].score_history.push(*score);
        }

        // 计算加权总分
        let total: f32 = scores.iter()
            .zip(self.weights.iter())
            .map(|(s, w)| s * w)
            .sum();

        // 计算冲突强度（最高与最低评分之差）
        let max_score = scores.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        let min_score = scores.iter().cloned().fold(f32::INFINITY, f32::min);
        let conflict_intensity = (max_score - min_score).min(1.0);

        // 计算三角稳定性（欧拉启发：sin²θ + cos²θ = 1）
        let triangle_stability = self.compute_triangle_stability(&scores);

        let verdict = ExecutionVerdict {
            geniuses: self.geniuses.clone(),
            decision: total > 0.5,
            total_score: total,
            conflict_intensity,
            triangle_stability,
        };

        self.verdict_history.push(verdict.clone());
        verdict
    }

    /// 计算三角稳定性
    ///
    /// 基于欧拉恒等式启发：三天才评分平方和应接近某个常数
    /// 理想值：1/3（均匀分布时）
    pub fn compute_triangle_stability(&self, scores: &[f32; 3]) -> f32 {
        // 归一化评分
        let sum: f32 = scores.iter().sum();
        if sum == 0.0 {
            return 1.0;
        }

        let normalized: Vec<f32> = scores.iter().map(|s| s / sum).collect();

        // 计算平方和
        let sum_of_squares: f32 = normalized.iter().map(|s| s * s).sum();

        // 理想值：1/3（均匀分布）
        let ideal = 1.0 / 3.0;
        let deviation = (sum_of_squares - ideal).abs();

        // 偏离度越小，稳定性越高
        1.0 - deviation.min(1.0)
    }

    /// 应用策略变换（变换层）
    pub fn apply_transform(&mut self, transform: &StrategyTransform) -> TransformOutput {
        let mut transformed = self.geniuses.clone();

        // 应用变换矩阵
        for i in 0..3 {
            let mut new_score = 0.0;
            for j in 0..3 {
                new_score += transform.matrix[i][j] * self.geniuses[j].score;
            }
            transformed[i].score = new_score * transform.strength;
        }

        // 根据变换类型调整
        match transform.transform_type {
            TransformType::Dual => {
                // 黑塔与螺丝咕姆立场互换
                transformed.swap(0, 1);
            }
            TransformType::Jump => {
                // 跃迁变换：增加随机性
                // 实际实现中应使用随机数
            }
            _ => {}
        }

        let avg_score: f32 = transformed.iter().map(|g| g.score).sum::<f32>() / 3.0;

        TransformOutput {
            transformed_geniuses: transformed,
            evidence_fusion_score: avg_score,
            requires_meta: avg_score < 0.3 || avg_score > 0.9,
        }
    }

    /// 获取最新裁决
    pub fn latest_verdict(&self) -> Option<&ExecutionVerdict> {
        self.verdict_history.last()
    }

    /// 获取决策统计
    pub fn statistics(&self) -> EngineStatistics {
        let total = self.verdict_history.len();
        if total == 0 {
            return EngineStatistics::default();
        }

        let approved = self.verdict_history.iter().filter(|v| v.decision).count();
        let avg_stability: f32 = self.verdict_history.iter()
            .map(|v| v.triangle_stability)
            .sum::<f32>() / total as f32;
        let avg_conflict: f32 = self.verdict_history.iter()
            .map(|v| v.conflict_intensity)
            .sum::<f32>() / total as f32;

        EngineStatistics {
            total_decisions: total,
            approved_count: approved,
            rejected_count: total - approved,
            avg_triangle_stability: avg_stability,
            avg_conflict_intensity: avg_conflict,
        }
    }
}

/// 引擎统计信息
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EngineStatistics {
    pub total_decisions: usize,
    pub approved_count: usize,
    pub rejected_count: usize,
    pub avg_triangle_stability: f32,
    pub avg_conflict_intensity: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_game_engine_creation() {
        let engine = TrinityGameEngine::new();
        assert_eq!(engine.weights, [0.3, 0.4, 0.3]);
        assert_eq!(engine.geniuses.len(), 3);
    }

    #[test]
    fn test_triangle_stability() {
        let engine = TrinityGameEngine::new();
        // 均匀分布时稳定性最高
        let stability = engine.compute_triangle_stability(&[0.5, 0.5, 0.5]);
        assert!(stability > 0.9);
    }

    #[test]
    fn test_decision() {
        let mut engine = TrinityGameEngine::new();
        let verdict = engine.decide([0.8, 0.7, 0.6]);
        assert!(verdict.decision);
        assert!(verdict.total_score > 0.5);
    }

    #[test]
    fn test_conflict_intensity() {
        let mut engine = TrinityGameEngine::new();
        // 高冲突
        let verdict = engine.decide([0.9, 0.1, 0.5]);
        assert!(verdict.conflict_intensity > 0.7);
    }

    #[test]
    fn test_statistics() {
        let mut engine = TrinityGameEngine::new();
        engine.decide([0.8, 0.7, 0.6]);
        engine.decide([0.3, 0.2, 0.4]);

        let stats = engine.statistics();
        assert_eq!(stats.total_decisions, 2);
    }
}
