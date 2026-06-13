//! 信息素系统
//!
//! 提供环境反馈、注意力引导、路径标记能力。
//! 与液态神经网络和规则系统形成"螺旋升天"正反馈循环。

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 信息素类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PheromoneType {
    /// 成功信息素（标记成功路径）
    Success,
    /// 失败信息素（标记危险区域）
    Failure,
    /// 新鲜度信息素（标记新知识）
    Freshness,
    /// 重要性信息素（标记关键知识）
    Importance,
    /// 访问频率信息素
    Frequency,
    /// 规则激活信息素
    RuleActivation,
    /// 网络奖励信息素
    NetworkReward,
}

impl std::fmt::Display for PheromoneType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PheromoneType::Success => write!(f, "成功"),
            PheromoneType::Failure => write!(f, "失败"),
            PheromoneType::Freshness => write!(f, "新鲜"),
            PheromoneType::Importance => write!(f, "重要"),
            PheromoneType::Frequency => write!(f, "频率"),
            PheromoneType::RuleActivation => write!(f, "规则激活"),
            PheromoneType::NetworkReward => write!(f, "网络奖励"),
        }
    }
}

/// 单个信息素
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pheromone {
    /// 信息素类型
    pub pheromone_type: PheromoneType,
    /// 浓度 [0, 1]
    pub concentration: f32,
    /// 来源节点
    pub source: String,
    /// 释放时间
    pub timestamp: f64,
    /// 半衰期（秒）
    pub half_life: f64,
}

impl Pheromone {
    /// 创建新信息素
    pub fn new(
        pheromone_type: PheromoneType,
        concentration: f32,
        source: &str,
        timestamp: f64,
        half_life: f64,
    ) -> Self {
        Self {
            pheromone_type,
            concentration: concentration.clamp(0.0, 1.0),
            source: source.to_string(),
            timestamp,
            half_life,
        }
    }

    /// 计算当前浓度（考虑衰减）
    pub fn current_concentration(&self, current_time: f64) -> f32 {
        let elapsed = current_time - self.timestamp;
        let decay = (-elapsed / self.half_life).exp() as f32;
        self.concentration * decay
    }

    /// 检查是否已消散
    pub fn is_dissipated(&self, current_time: f64) -> bool {
        self.current_concentration(current_time) < 0.01
    }
}

/// 信息素场
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PheromoneField {
    /// 位置 → 信息素列表
    concentrations: HashMap<String, Vec<Pheromone>>,
    /// 扩散系数
    pub diffusion_rate: f32,
    /// 蒸发系数
    pub evaporation_rate: f32,
    /// 全局时间
    pub time: f64,
    /// 统计信息
    stats: PheromoneStats,
}

/// 信息素统计
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PheromoneStats {
    /// 总释放次数
    pub total_releases: u64,
    /// 总蒸发次数
    pub total_evaporations: u64,
    /// 总扩散次数
    pub total_diffusions: u64,
    /// 峰值浓度
    pub peak_concentration: f32,
    /// 按类型统计
    pub by_type: HashMap<PheromoneType, f32>,
}

impl Default for PheromoneField {
    fn default() -> Self {
        Self::new()
    }
}

impl PheromoneField {
    /// 创建新信息素场
    pub fn new() -> Self {
        Self {
            concentrations: HashMap::new(),
            diffusion_rate: 0.1,
            evaporation_rate: 0.01,
            time: 0.0,
            stats: PheromoneStats::default(),
        }
    }

    /// 创建带参数的信息素场
    pub fn with_params(diffusion_rate: f32, evaporation_rate: f32) -> Self {
        Self {
            concentrations: HashMap::new(),
            diffusion_rate,
            evaporation_rate,
            time: 0.0,
            stats: PheromoneStats::default(),
        }
    }

    /// 释放信息素
    pub fn release(
        &mut self,
        location: &str,
        pheromone_type: PheromoneType,
        amount: f32,
        source: &str,
    ) {
        self.release_with_halflife(location, pheromone_type, amount, source, 3600.0)
    }

    /// 释放信息素（指定半衰期）
    pub fn release_with_halflife(
        &mut self,
        location: &str,
        pheromone_type: PheromoneType,
        amount: f32,
        source: &str,
        half_life: f64,
    ) {
        let pheromone = Pheromone::new(pheromone_type, amount, source, self.time, half_life);

        self.concentrations
            .entry(location.to_string())
            .or_default()
            .push(pheromone);

        // 更新统计
        self.stats.total_releases += 1;
        let type_total = self.stats.by_type.entry(pheromone_type).or_insert(0.0);
        *type_total += amount;
        if amount > self.stats.peak_concentration {
            self.stats.peak_concentration = amount;
        }
    }

    /// 批量释放信息素
    pub fn release_batch(&mut self, releases: &[PheromoneRelease]) {
        for r in releases {
            self.release(&r.location, r.pheromone_type, r.amount, &r.source);
        }
    }

    /// 推进时间并执行蒸发
    pub fn advance_and_evaporate(&mut self, dt: f32) {
        self.time += dt as f64;
        self.evaporate();
    }

    /// 蒸发信息素（模拟自然衰减）
    pub fn evaporate(&mut self) {
        for pheromones in self.concentrations.values_mut() {
            let before_count = pheromones.len();

            // 移除已消散的信息素
            pheromones.retain(|p| !p.is_dissipated(self.time));

            self.stats.total_evaporations += (before_count - pheromones.len()) as u64;
        }

        // 移除空位置
        self.concentrations.retain(|_, ps| !ps.is_empty());
    }

    /// 扩散信息素（模拟空间传播）
    pub fn diffuse(&mut self, topology: &HashMap<String, Vec<String>>, dt: f32) {
        let mut diffusions = Vec::new();

        for (location, neighbors) in topology {
            if let Some(pheromones) = self.concentrations.get(location) {
                for p in pheromones {
                    // 计算当前浓度
                    let current = p.current_concentration(self.time);
                    if current < 0.01 {
                        continue;
                    }

                    // 向邻居扩散
                    let diffuse_amount = current * self.diffusion_rate * dt;
                    if diffuse_amount > 0.001 {
                        for neighbor in neighbors {
                            diffusions.push((
                                neighbor.clone(),
                                p.pheromone_type,
                                diffuse_amount,
                                format!("diffuse_from_{}", location),
                                p.half_life * 0.8, // 扩散后半衰期缩短
                            ));
                        }
                    }
                }
            }
        }

        // 应用扩散
        for (neighbor, p_type, amount, source, half_life) in diffusions {
            self.release_with_halflife(&neighbor, p_type, amount, &source, half_life);
            self.stats.total_diffusions += 1;
        }
    }

    /// 嗅探信息素（感知某位置的信息素浓度）
    pub fn sniff(&self, location: &str, pheromone_type: PheromoneType) -> f32 {
        self.concentrations
            .get(location)
            .map(|pheromones| {
                pheromones.iter()
                    .filter(|p| p.pheromone_type == pheromone_type)
                    .map(|p| p.current_concentration(self.time))
                    .sum()
            })
            .unwrap_or(0.0)
    }

    /// 嗅探所有类型的信息素
    pub fn sniff_all(&self, location: &str) -> HashMap<PheromoneType, f32> {
        let mut result = HashMap::new();

        if let Some(pheromones) = self.concentrations.get(location) {
            for p in pheromones {
                let current = p.current_concentration(self.time);
                *result.entry(p.pheromone_type).or_insert(0.0) += current;
            }
        }

        result
    }

    /// 获取位置的信号强度（所有信息素加权总和）
    pub fn signal_strength(&self, location: &str) -> f32 {
        let weights = [
            (PheromoneType::Success, 1.0),
            (PheromoneType::Failure, -0.5),
            (PheromoneType::Freshness, 0.3),
            (PheromoneType::Importance, 0.8),
            (PheromoneType::Frequency, 0.2),
            (PheromoneType::RuleActivation, 0.5),
            (PheromoneType::NetworkReward, 0.7),
        ];

        weights.iter()
            .map(|(t, w)| self.sniff(location, *t) * w)
            .sum()
    }

    /// 找到最强信号的位置
    pub fn find_strongest(&self, pheromone_type: PheromoneType) -> Option<(String, f32)> {
        self.concentrations.keys()
            .map(|loc| (loc.clone(), self.sniff(loc, pheromone_type)))
            .filter(|(_, strength)| *strength > 0.0)
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    }

    /// 获取所有活跃位置
    pub fn active_locations(&self) -> Vec<String> {
        self.concentrations.keys().cloned().collect()
    }

    /// 获取统计信息
    pub fn stats(&self) -> &PheromoneStats {
        &self.stats
    }

    /// 获取总浓度
    pub fn total_concentration(&self) -> f32 {
        self.concentrations.values()
            .flat_map(|ps| ps.iter())
            .map(|p| p.current_concentration(self.time))
            .sum()
    }

    /// 清空信息素场
    pub fn clear(&mut self) {
        self.concentrations.clear();
    }
}

/// 信息素释放请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PheromoneRelease {
    pub location: String,
    pub pheromone_type: PheromoneType,
    pub amount: f32,
    pub source: String,
}

/// 信息素梯度（用于导航）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PheromoneGradient {
    /// 位置
    pub location: String,
    /// 梯度方向（归一化）
    pub direction: Vec<f32>,
    /// 梯度强度
    pub strength: f32,
}

impl PheromoneField {
    /// 计算信息素梯度（用于导航）
    pub fn compute_gradient(
        &self,
        location: &str,
        neighbors: &[String],
        pheromone_type: PheromoneType,
    ) -> PheromoneGradient {
        let current = self.sniff(location, pheromone_type);

        let gradients: Vec<f32> = neighbors.iter()
            .map(|n| self.sniff(n, pheromone_type) - current)
            .collect();

        let strength: f32 = gradients.iter().map(|g| g.abs()).sum();

        // 归一化
        let direction = if strength > 0.001 {
            gradients.iter().map(|g| g / strength).collect()
        } else {
            vec![0.0; neighbors.len()]
        };

        PheromoneGradient {
            location: location.to_string(),
            direction,
            strength,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pheromone_creation() {
        let p = Pheromone::new(PheromoneType::Success, 0.8, "test", 0.0, 3600.0);
        assert_eq!(p.pheromone_type, PheromoneType::Success);
        assert!((p.concentration - 0.8).abs() < 0.01);
    }

    #[test]
    fn test_pheromone_decay() {
        let p = Pheromone::new(PheromoneType::Success, 1.0, "test", 0.0, 1.0);

        // 初始浓度
        assert!((p.current_concentration(0.0) - 1.0).abs() < 0.01);

        // 1个半衰期后
        let after_half = p.current_concentration(1.0);
        println!("1个半衰期后浓度: {:.3}", after_half);
        // e^(-1) ≈ 0.368
        assert!(after_half < 0.5 && after_half > 0.3);

        // 2个半衰期后
        let after_two = p.current_concentration(2.0);
        println!("2个半衰期后浓度: {:.3}", after_two);
        // e^(-2) ≈ 0.135
        assert!(after_two < 0.2);
    }

    #[test]
    fn test_pheromone_field_release() {
        let mut field = PheromoneField::new();

        field.release("node_1", PheromoneType::Success, 0.8, "test");

        let strength = field.sniff("node_1", PheromoneType::Success);
        println!("释放后浓度: {:.3}", strength);
        assert!(strength > 0.7);
    }

    #[test]
    fn test_pheromone_field_evaporate() {
        let mut field = PheromoneField::new();
        field.evaporation_rate = 0.1;

        field.release("node_1", PheromoneType::Success, 0.8, "test");

        // 推进时间
        for i in 0..10 {
            field.advance_and_evaporate(0.1);
            let strength = field.sniff("node_1", PheromoneType::Success);
            println!("Step {}: 浓度 = {:.3}", i, strength);
        }

        // 浓度应该下降
        let final_strength = field.sniff("node_1", PheromoneType::Success);
        assert!(final_strength < 0.8);
    }

    #[test]
    fn test_pheromone_field_diffuse() {
        let mut field = PheromoneField::new();
        field.diffusion_rate = 0.3;

        // 建立拓扑
        let mut topology = HashMap::new();
        topology.insert("center".to_string(), vec!["left".to_string(), "right".to_string()]);

        // 在中心释放信息素
        field.release("center", PheromoneType::Success, 1.0, "test");

        // 扩散
        field.diffuse(&topology, 0.1);

        // 检查邻居是否有信息素
        let left = field.sniff("left", PheromoneType::Success);
        let right = field.sniff("right", PheromoneType::Success);

        println!("左侧浓度: {:.3}, 右侧浓度: {:.3}", left, right);
        assert!(left > 0.0);
        assert!(right > 0.0);
    }

    #[test]
    fn test_signal_strength() {
        let mut field = PheromoneField::new();

        field.release("node_1", PheromoneType::Success, 0.8, "test");
        field.release("node_1", PheromoneType::Importance, 0.5, "test");

        let signal = field.signal_strength("node_1");
        println!("信号强度: {:.3}", signal);

        // Success权重1.0, Importance权重0.8
        assert!(signal > 0.8);
    }

    #[test]
    fn test_find_strongest() {
        let mut field = PheromoneField::new();

        field.release("node_1", PheromoneType::Success, 0.3, "test");
        field.release("node_2", PheromoneType::Success, 0.9, "test");
        field.release("node_3", PheromoneType::Success, 0.5, "test");

        let strongest = field.find_strongest(PheromoneType::Success);
        assert!(strongest.is_some());

        let (location, strength) = strongest.unwrap();
        println!("最强位置: {}, 强度: {:.3}", location, strength);
        assert_eq!(location, "node_2");
    }

    #[test]
    fn test_pheromone_gradient() {
        let mut field = PheromoneField::new();

        // 创建梯度
        field.release("center", PheromoneType::Success, 0.5, "test");
        field.release("left", PheromoneType::Success, 0.3, "test");
        field.release("right", PheromoneType::Success, 0.9, "test");

        let gradient = field.compute_gradient(
            "center",
            &["left".to_string(), "right".to_string()],
            PheromoneType::Success,
        );

        println!("梯度方向: {:?}", gradient.direction);
        println!("梯度强度: {:.3}", gradient.strength);

        // right方向梯度应为正（0.9-0.5=0.4）
        // left方向梯度应为负（0.3-0.5=-0.2）
        assert!(gradient.direction[1] > gradient.direction[0]);
    }

    #[test]
    fn test_multiple_types() {
        let mut field = PheromoneField::new();

        field.release("node_1", PheromoneType::Success, 0.8, "test");
        field.release("node_1", PheromoneType::Failure, 0.2, "test");
        field.release("node_1", PheromoneType::Importance, 0.5, "test");

        let all = field.sniff_all("node_1");

        println!("所有信息素类型:");
        for (t, c) in &all {
            println!("  {:?}: {:.3}", t, c);
        }

        assert_eq!(all.len(), 3);
    }

    #[test]
    fn test_stats() {
        let mut field = PheromoneField::new();

        for i in 0..10 {
            field.release(&format!("node_{}", i), PheromoneType::Success, 0.5, "test");
        }

        let stats = field.stats();
        println!("统计: 释放{}次, 峰值{:.3}", stats.total_releases, stats.peak_concentration);

        assert_eq!(stats.total_releases, 10);
        assert!((stats.peak_concentration - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_pheromone_field_benchmark() {
        let mut field = PheromoneField::new();

        let start = std::time::Instant::now();

        // 大量释放
        for i in 0..1000 {
            field.release(
                &format!("node_{}", i % 100),
                PheromoneType::Success,
                (i as f32 / 1000.0).fract(),
                "benchmark",
            );
        }

        // 蒸发
        field.evaporate();

        // 嗅探
        for i in 0..100 {
            field.sniff(&format!("node_{}", i), PheromoneType::Success);
        }

        let elapsed = start.elapsed();
        println!("基准测试: {:?}", elapsed);

        assert!(elapsed.as_millis() < 50, "应该在50ms内完成");
    }
}
