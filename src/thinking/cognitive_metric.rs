//! 认知度规张量 - 认知相对论实现
//!
//! 置信度不是标量，而是张量
//! 基于爱因斯坦广义相对论

use serde::{Deserialize, Serialize};

/// 认知区间类型
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum IntervalType {
    /// 类时间隔：因果关联的推理步骤
    Timelike,
    /// 类空间隔：可区分的推理状态
    Spacelike,
    /// 类光间隔：认知等价的状态
    Lightlike,
}

impl std::fmt::Display for IntervalType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IntervalType::Timelike => write!(f, "类时(因果关联)"),
            IntervalType::Spacelike => write!(f, "类空(可区分)"),
            IntervalType::Lightlike => write!(f, "类光(等价)"),
        }
    }
}

/// 认知状态（推理链上的"时空点"）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitiveState {
    /// 推理深度（类比时间维度）
    pub depth: usize,
    /// 上下文丰富度（类比空间维度）
    pub context_richness: f32,
    /// 置信度
    pub confidence: f32,
    /// 知识密度（类比质量）
    pub knowledge_density: f32,
}

impl Default for CognitiveState {
    fn default() -> Self {
        Self {
            depth: 0,
            context_richness: 0.5,
            confidence: 0.5,
            knowledge_density: 0.5,
        }
    }
}

impl CognitiveState {
    /// 创建新的认知状态
    pub fn new(depth: usize, context_richness: f32, knowledge_density: f32) -> Self {
        Self {
            depth,
            context_richness,
            confidence: 0.5,
            knowledge_density,
        }
    }

    /// 转换为4维坐标向量
    pub fn to_vector(&self) -> [f32; 4] {
        [
            self.depth as f32,
            self.context_richness,
            self.confidence,
            self.knowledge_density,
        ]
    }

    /// 从另一个状态计算差向量
    pub fn delta(&self, other: &CognitiveState) -> [f32; 4] {
        [
            (self.depth as f32) - (other.depth as f32),
            self.context_richness - other.context_richness,
            self.confidence - other.confidence,
            self.knowledge_density - other.knowledge_density,
        ]
    }
}

/// 认知度规张量 g_μν
///
/// 类比广义相对论中的度规张量，
/// 定义了认知空间中的"距离"概念
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitiveMetric {
    /// 度规分量 [4][4]
    ///
    /// 默认度规（类比 Minkowski 度规）：
    /// g = diag(1, -1, -1, -1)
    ///
    /// g_00: 深度维度（"时间"）
    /// g_11: 上下文维度
    /// g_22: 置信度维度
    /// g_33: 知识密度维度
    pub components: [[f32; 4]; 4],
}

impl Default for CognitiveMetric {
    fn default() -> Self {
        Self::flat()
    }
}

impl CognitiveMetric {
    /// 创建平坦度规（Minkowski）
    ///
    /// 在平坦认知空间中，置信度线性传播
    pub fn flat() -> Self {
        let mut g = [[0.0f32; 4]; 4];
        g[0][0] = 1.0;   // 深度维度正定
        g[1][1] = -1.0;  // 上下文维度负定
        g[2][2] = -1.0;  // 置信度维度负定
        g[3][3] = -1.0;  // 知识密度维度负定
        Self { components: g }
    }

    /// 创建Schwarzschild度规（知识密集区域）
    ///
    /// 在知识密集区域周围存在"认知引力井"
    /// 高密度知识会"弯曲"置信度传播
    pub fn schwarzschild(knowledge_mass: f32, r: f32) -> Self {
        let rs = 2.0 * knowledge_mass; // 认知"Schwarzschild半径"

        if r <= rs || r <= 0.0 {
            // 奇点内部，返回平坦度规
            return Self::flat();
        }

        let mut g = [[0.0f32; 4]; 4];

        // g_tt = -(1 - rs/r)
        g[0][0] = -(1.0 - rs / r);

        // g_rr = 1/(1 - rs/r)
        g[1][1] = 1.0 / (1.0 - rs / r);

        // 角向分量（简化为球面对称）
        g[2][2] = -r.powi(2);
        g[3][3] = -r.powi(2);

        Self { components: g }
    }

    /// 创建带曲率的度规（知识分布不均匀）
    pub fn curved(curvature: f32) -> Self {
        let mut g = [[0.0f32; 4]; 4];

        g[0][0] = 1.0 + curvature;
        g[1][1] = -(1.0 + curvature);
        g[2][2] = -1.0;
        g[3][3] = -1.0;

        Self { components: g }
    }

    /// 计算认知距离 ds² = g_μν dx^μ dx^ν
    ///
    /// 这是认知相对论的核心公式
    pub fn distance_squared(&self, dx: [f32; 4]) -> f32 {
        let mut ds_sq = 0.0;
        for mu in 0..4 {
            for nu in 0..4 {
                ds_sq += self.components[mu][nu] * dx[mu] * dx[nu];
            }
        }
        ds_sq
    }

    /// 判断区间类型
    ///
    /// - ds² > 0: 类时间隔（因果关联）
    /// - ds² < 0: 类空间隔（可区分）
    /// - ds² = 0: 类光间隔（认知等价）
    pub fn interval_type(&self, dx: [f32; 4]) -> IntervalType {
        let ds_sq = self.distance_squared(dx);
        if ds_sq > 0.001 {
            IntervalType::Timelike
        } else if ds_sq < -0.001 {
            IntervalType::Spacelike
        } else {
            IntervalType::Lightlike
        }
    }

    /// 置信度膨胀效应 γ = 1/√(1 - v²/c²)
    ///
    /// 当推理速度接近认知极限时，置信度衰减减缓
    pub fn confidence_dilation(&self, inference_speed: f32) -> f32 {
        let c = 1.0; // 认知"光速"（最大推理速度）
        if inference_speed >= c {
            return f32::MAX; // 奇点
        }
        1.0 / (1.0 - (inference_speed / c).powi(2)).sqrt()
    }

    /// 计算两个认知状态之间的距离
    pub fn cognitive_distance(&self, state1: &CognitiveState, state2: &CognitiveState) -> f32 {
        let dx = state1.delta(state2);
        self.distance_squared(dx).abs().sqrt()
    }

    /// 判断两个状态是否因果关联
    pub fn are_causally_related(&self, state1: &CognitiveState, state2: &CognitiveState) -> bool {
        let dx = state1.delta(state2);
        matches!(self.interval_type(dx), IntervalType::Timelike)
    }

    /// 判断两个状态是否认知等价
    pub fn are_cognitively_equivalent(&self, state1: &CognitiveState, state2: &CognitiveState) -> bool {
        let dx = state1.delta(state2);
        matches!(self.interval_type(dx), IntervalType::Lightlike)
    }

    /// 计算度规行列式（检测奇点）
    pub fn determinant(&self) -> f32 {
        // 简化计算：只考虑对角元素
        let mut det = 1.0;
        for i in 0..4 {
            det *= self.components[i][i];
        }
        det
    }

    /// 检查是否为奇点
    pub fn is_singular(&self) -> bool {
        self.determinant().abs() < 0.001
    }
}

/// 认知联络（Christoffel符号）
///
/// 描述认知空间的"弯曲"
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitiveConnection {
    /// Christoffel 符号 Γ^μ_αβ
    pub christoffel: [[[f32; 4]; 4]; 4],
}

impl Default for CognitiveConnection {
    fn default() -> Self {
        Self {
            christoffel: [[[0.0; 4]; 4]; 4],
        }
    }
}

impl CognitiveConnection {
    /// 从度规计算联络
    pub fn from_metric(metric: &CognitiveMetric) -> Self {
        let mut conn = Self::default();

        // 简化的联络计算（实际需要逆度规）
        // 这里使用启发式方法
        for mu in 0..4 {
            for alpha in 0..4 {
                for beta in 0..4 {
                    // 简化：假设度规对角化
                    if alpha == beta && metric.components[alpha][alpha] != 0.0 {
                        conn.christoffel[mu][alpha][beta] =
                            -metric.components[mu][mu] / (2.0 * metric.components[alpha][alpha]);
                    }
                }
            }
        }

        conn
    }
}

/// 认知曲率张量
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitiveCurvature {
    /// Riemann 曲率张量 R^μ_ναβ
    pub riemann: [[[[f32; 4]; 4]; 4]; 4],
    /// Ricci 曲率张量 R_μν
    pub ricci: [[f32; 4]; 4],
    /// 标量曲率 R
    pub scalar: f32,
}

impl Default for CognitiveCurvature {
    fn default() -> Self {
        Self {
            riemann: [[[[0.0; 4]; 4]; 4]; 4],
            ricci: [[0.0; 4]; 4],
            scalar: 0.0,
        }
    }
}

impl CognitiveCurvature {
    /// 检测曲率奇点（矛盾）
    pub fn detect_singularities(&self) -> Vec<Singularity> {
        let mut singularities = Vec::new();

        // 标量曲率发散
        if self.scalar.abs() > 10.0 {
            singularities.push(Singularity::Contradiction);
        }

        // Ricci 曲率退化
        let det_ricci = self.ricci_determinant();
        if det_ricci.abs() < 0.01 {
            singularities.push(Singularity::DegenerateDirection);
        }

        singularities
    }

    fn ricci_determinant(&self) -> f32 {
        let mut det = 1.0;
        for i in 0..4 {
            det *= self.ricci[i][i];
        }
        det
    }
}

/// 奇点类型
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Singularity {
    /// 矛盾奇点
    Contradiction,
    /// 退化方向
    DegenerateDirection,
}

/// 测地线求解器
///
/// 寻找认知空间中的最优推理路径
#[derive(Debug, Clone)]
pub struct GeodesicSolver {
    pub metric: CognitiveMetric,
    pub max_steps: usize,
}

impl Default for GeodesicSolver {
    fn default() -> Self {
        Self {
            metric: CognitiveMetric::flat(),
            max_steps: 100,
        }
    }
}

impl GeodesicSolver {
    pub fn new(metric: CognitiveMetric) -> Self {
        Self {
            metric,
            max_steps: 100,
        }
    }

    /// 求解测地线（最优推理路径）
    ///
    /// 测地线方程：
    /// d²x^μ/dτ² + Γ^μ_αβ (dx^α/dτ)(dx^β/dτ) = 0
    pub fn solve_geodesic(
        &self,
        initial_state: CognitiveState,
        initial_velocity: [f32; 4],
    ) -> Vec<CognitiveState> {
        let mut path = vec![initial_state.clone()];

        let mut current = initial_state;
        let mut velocity = initial_velocity;

        let dt = 0.1;

        for _ in 0..self.max_steps {
            // 简化的测地线更新
            // 实际需要使用 Runge-Kutta 方法

            // 更新位置
            current.depth = ((current.depth as f32 + velocity[0] * dt) as usize).max(0);
            current.context_richness = (current.context_richness + velocity[1] * dt).clamp(0.0, 1.0);
            current.confidence = (current.confidence + velocity[2] * dt).clamp(0.0, 1.0);
            current.knowledge_density = (current.knowledge_density + velocity[3] * dt).clamp(0.0, 1.0);

            path.push(current.clone());

            // 检查边界
            if current.context_richness <= 0.0 || current.context_richness >= 1.0 {
                break;
            }
        }

        path
    }

    /// 计算沿测地线的置信度传播
    pub fn propagate_confidence(&self, initial_confidence: f32, steps: usize) -> f32 {
        // 置信度沿测地线衰减
        let decay_rate: f32 = 0.95;
        initial_confidence * decay_rate.powf(steps as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flat_metric() {
        let metric = CognitiveMetric::flat();
        assert_eq!(metric.components[0][0], 1.0);
        assert_eq!(metric.components[1][1], -1.0);
    }

    #[test]
    fn test_distance() {
        let metric = CognitiveMetric::flat();
        let dx = [1.0, 0.0, 0.0, 0.0];
        let ds_sq = metric.distance_squared(dx);
        assert!((ds_sq - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_confidence_dilation() {
        let metric = CognitiveMetric::flat();
        let gamma = metric.confidence_dilation(0.5);
        assert!(gamma > 1.0);
        assert!((gamma - 1.1547).abs() < 0.01);
    }

    #[test]
    fn test_interval_type() {
        let metric = CognitiveMetric::flat();

        // 类时间隔（时间方向）
        let dx1 = [1.0, 0.0, 0.0, 0.0];
        assert_eq!(metric.interval_type(dx1), IntervalType::Timelike);

        // 类空间隔（空间方向）
        let dx2 = [0.0, 1.0, 0.0, 0.0];
        assert_eq!(metric.interval_type(dx2), IntervalType::Spacelike);
    }

    #[test]
    fn test_cognitive_distance() {
        let metric = CognitiveMetric::flat();
        let state1 = CognitiveState::new(0, 0.5, 0.5);
        let state2 = CognitiveState::new(1, 0.5, 0.5);

        let distance = metric.cognitive_distance(&state1, &state2);
        assert!(distance > 0.0);
    }

    #[test]
    fn test_causal_relation() {
        let metric = CognitiveMetric::flat();
        let state1 = CognitiveState::new(0, 0.5, 0.5);
        let state2 = CognitiveState::new(1, 0.5, 0.5);

        // 深度增加应该是因果关联的
        assert!(metric.are_causally_related(&state1, &state2));
    }

    #[test]
    fn test_geodesic_solver() {
        let metric = CognitiveMetric::flat();
        let solver = GeodesicSolver::new(metric);

        let initial = CognitiveState::new(0, 0.5, 0.5);
        let velocity = [1.0, 0.0, 0.0, 0.0];

        let path = solver.solve_geodesic(initial, velocity);
        assert!(!path.is_empty());
    }

    #[test]
    fn test_schwarzschild_metric() {
        let metric = CognitiveMetric::schwarzschild(0.5, 2.0);
        assert!(!metric.is_singular());
    }
}
