//! 认知进化机制 - 达尔文进化论实现
//!
//! 变异-选择-遗传机制
//! 让系统策略能够自我进化

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 策略基因
///
/// 可遗传的策略特征组合
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyGene {
    /// 三天才权重偏好
    pub weight_preference: [f32; 3],
    /// 风险容忍度
    pub risk_tolerance: f32,
    /// 探索率
    pub exploration_rate: f32,
    /// 决策阈值
    pub decision_threshold: f32,
}

impl Default for StrategyGene {
    fn default() -> Self {
        Self {
            weight_preference: [0.3, 0.4, 0.3],
            risk_tolerance: 0.5,
            exploration_rate: 0.1,
            decision_threshold: 0.5,
        }
    }
}

impl StrategyGene {
    /// 创建新的策略基因
    pub fn new(weights: [f32; 3], risk: f32, exploration: f32) -> Self {
        Self {
            weight_preference: weights,
            risk_tolerance: risk,
            exploration_rate: exploration,
            decision_threshold: 0.5,
        }
    }

    /// 计算与另一个基因的相似度
    pub fn similarity(&self, other: &StrategyGene) -> f32 {
        let weight_sim: f32 = self.weight_preference.iter()
            .zip(other.weight_preference.iter())
            .map(|(a, b)| 1.0 - (a - b).abs())
            .sum::<f32>() / 3.0;

        let risk_sim = 1.0 - (self.risk_tolerance - other.risk_tolerance).abs();
        let exp_sim = 1.0 - (self.exploration_rate - other.exploration_rate).abs();

        (weight_sim + risk_sim + exp_sim) / 3.0
    }
}

/// 认知基因
///
/// 带有适应度和历史信息的策略基因
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitiveGene {
    /// 基因ID
    pub id: String,
    /// 策略内容
    pub strategy: StrategyGene,
    /// 适应度分数
    pub fitness: f32,
    /// 代数
    pub generation: u32,
    /// 父代ID
    pub parent_ids: Vec<String>,
    /// 创建时间戳
    pub created_at: u64,
}

impl Default for CognitiveGene {
    fn default() -> Self {
        Self {
            id: "gene_0".to_string(),
            strategy: StrategyGene::default(),
            fitness: 0.5,
            generation: 0,
            parent_ids: Vec::new(),
            created_at: 0,
        }
    }
}

impl CognitiveGene {
    /// 创建新基因
    pub fn new(id: String, strategy: StrategyGene, generation: u32) -> Self {
        Self {
            id,
            strategy,
            fitness: 0.5,
            generation,
            parent_ids: Vec::new(),
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }
}

/// 进化记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvolutionRecord {
    /// 代数
    pub generation: u32,
    /// 最佳适应度
    pub best_fitness: f32,
    /// 平均适应度
    pub avg_fitness: f32,
    /// 变异数量
    pub mutation_count: usize,
    /// 交叉数量
    pub crossover_count: usize,
    /// 选择压力
    pub selection_pressure: f32,
}

/// 进化统计
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EvolutionStatistics {
    pub total_generations: u32,
    pub total_mutations: usize,
    pub total_crossovers: usize,
    pub best_fitness_ever: f32,
    pub avg_fitness_trend: Vec<f32>,
}

/// 认知进化引擎
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitiveEvolution {
    /// 变异率
    pub mutation_rate: f32,
    /// 选择压力
    pub selection_pressure: f32,
    /// 遗传保留比例
    pub inheritance_ratio: f32,
    /// 基因库
    pub gene_pool: Vec<CognitiveGene>,
    /// 进化历史
    pub evolution_history: Vec<EvolutionRecord>,
    /// 当前代数
    pub generation: u32,
    /// 统计信息
    pub statistics: EvolutionStatistics,
    /// 最大基因库大小
    pub max_pool_size: usize,
}

impl Default for CognitiveEvolution {
    fn default() -> Self {
        Self {
            mutation_rate: 0.1,
            selection_pressure: 0.5,
            inheritance_ratio: 0.7,
            gene_pool: vec![CognitiveGene::default()],
            evolution_history: Vec::new(),
            generation: 0,
            statistics: EvolutionStatistics::default(),
            max_pool_size: 100,
        }
    }
}

impl CognitiveEvolution {
    pub fn new() -> Self {
        Self::default()
    }

    /// 创建带自定义参数的进化引擎
    pub fn with_params(mutation_rate: f32, selection_pressure: f32, max_pool_size: usize) -> Self {
        Self {
            mutation_rate,
            selection_pressure,
            max_pool_size,
            ..Default::default()
        }
    }

    /// 认知变异：随机扰动策略
    ///
    /// 变异率与性能负相关：
    /// MutationRate = BaseRate × (1 - PerformanceScore)
    pub fn mutate(&self, gene: &CognitiveGene) -> CognitiveGene {
        let mut new_gene = gene.clone();
        new_gene.id = format!("gene_{}_{}", self.generation, self.gene_pool.len());
        new_gene.parent_ids = vec![gene.id.clone()];
        new_gene.generation = self.generation;

        // 变异权重偏好
        for w in new_gene.strategy.weight_preference.iter_mut() {
            let delta = (rand_random() - 0.5) * 2.0 * self.mutation_rate;
            *w = (*w + delta).clamp(0.1, 0.8);
        }

        // 归一化权重
        let sum: f32 = new_gene.strategy.weight_preference.iter().sum();
        for w in new_gene.strategy.weight_preference.iter_mut() {
            *w /= sum;
        }

        // 变异风险容忍度
        new_gene.strategy.risk_tolerance += (rand_random() - 0.5) * self.mutation_rate;
        new_gene.strategy.risk_tolerance = new_gene.strategy.risk_tolerance.clamp(0.0, 1.0);

        // 变异探索率
        new_gene.strategy.exploration_rate += (rand_random() - 0.5) * self.mutation_rate * 0.5;
        new_gene.strategy.exploration_rate = new_gene.strategy.exploration_rate.clamp(0.01, 0.5);

        // 重置适应度
        new_gene.fitness = 0.0;

        new_gene
    }

    /// 环境选择：根据适应度筛选
    pub fn select(&mut self, candidates: Vec<CognitiveGene>) -> Vec<CognitiveGene> {
        // 按适应度排序
        let mut sorted = candidates;
        sorted.sort_by(|a, b| b.fitness.partial_cmp(&a.fitness).unwrap());

        // 选择前N个
        let keep_count = ((sorted.len() as f32 * self.inheritance_ratio).ceil() as usize)
            .min(self.max_pool_size);

        sorted.into_iter().take(keep_count).collect()
    }

    /// 特征遗传：交叉产生后代
    pub fn inherit(&self, parent1: &CognitiveGene, parent2: &CognitiveGene) -> CognitiveGene {
        let mut child = CognitiveGene::default();
        child.id = format!("gene_{}_{}_c", self.generation, self.gene_pool.len());
        child.parent_ids = vec![parent1.id.clone(), parent2.id.clone()];
        child.generation = self.generation;

        // 单点交叉
        let cross_point = if rand_random() > 0.5 { 1 } else { 2 };

        for i in 0..3 {
            if i < cross_point {
                child.strategy.weight_preference[i] = parent1.strategy.weight_preference[i];
            } else {
                child.strategy.weight_preference[i] = parent2.strategy.weight_preference[i];
            }
        }

        // 归一化
        let sum: f32 = child.strategy.weight_preference.iter().sum();
        for w in child.strategy.weight_preference.iter_mut() {
            *w /= sum;
        }

        // 其他参数交叉
        child.strategy.risk_tolerance =
            (parent1.strategy.risk_tolerance + parent2.strategy.risk_tolerance) / 2.0;
        child.strategy.exploration_rate =
            (parent1.strategy.exploration_rate + parent2.strategy.exploration_rate) / 2.0;
        child.strategy.decision_threshold =
            (parent1.strategy.decision_threshold + parent2.strategy.decision_threshold) / 2.0;

        child
    }

    /// 执行一代进化
    pub fn evolve_generation(
        &mut self,
        fitness_evaluator: impl Fn(&StrategyGene) -> f32,
    ) -> EvolutionRecord {
        self.generation += 1;
        let mut mutation_count = 0;
        let mut crossover_count = 0;

        // 评估适应度
        for gene in self.gene_pool.iter_mut() {
            gene.fitness = fitness_evaluator(&gene.strategy);
        }

        // 更新最佳适应度
        let current_best = self.gene_pool.iter()
            .map(|g| g.fitness)
            .fold(f32::NEG_INFINITY, f32::max);
        self.statistics.best_fitness_ever = self.statistics.best_fitness_ever.max(current_best);

        // 选择
        let selected = self.select(self.gene_pool.clone());

        // 变异
        let mut new_pool = Vec::new();
        for gene in &selected {
            let mutated = self.mutate(gene);
            mutation_count += 1;
            new_pool.push(mutated);
        }

        // 交叉
        if selected.len() >= 2 {
            for i in 0..selected.len() - 1 {
                if rand_random() < 0.3 { // 30% 交叉概率
                    let child = self.inherit(&selected[i], &selected[i + 1]);
                    crossover_count += 1;
                    new_pool.push(child);
                }
            }
        }

        // 保留精英
        new_pool.extend(selected);

        // 更新基因库
        self.gene_pool = new_pool;
        self.gene_pool.truncate(self.max_pool_size);

        // 计算统计信息
        let best_fitness = self.gene_pool.iter()
            .map(|g| g.fitness)
            .fold(f32::NEG_INFINITY, f32::max);
        let avg_fitness = self.gene_pool.iter()
            .map(|g| g.fitness)
            .sum::<f32>() / self.gene_pool.len() as f32;

        let record = EvolutionRecord {
            generation: self.generation,
            best_fitness,
            avg_fitness,
            mutation_count,
            crossover_count,
            selection_pressure: self.selection_pressure,
        };

        self.evolution_history.push(record.clone());
        self.statistics.total_generations += 1;
        self.statistics.total_mutations += mutation_count;
        self.statistics.total_crossovers += crossover_count;
        self.statistics.avg_fitness_trend.push(avg_fitness);

        record
    }

    /// 获取最优策略
    pub fn get_best_strategy(&self) -> &StrategyGene {
        let best_gene = self.gene_pool.iter()
            .max_by(|a, b| a.fitness.partial_cmp(&b.fitness).unwrap())
            .unwrap();
        &best_gene.strategy
    }

    /// 获取最优基因
    pub fn get_best_gene(&self) -> &CognitiveGene {
        self.gene_pool.iter()
            .max_by(|a, b| a.fitness.partial_cmp(&b.fitness).unwrap())
            .unwrap()
    }

    /// 自适应变异率调整
    ///
    /// MutationRate = BaseRate × (1 - PerformanceScore)
    pub fn adapt_mutation_rate(&mut self, performance: f32) {
        self.mutation_rate = 0.1 * (1.0 - performance);
        self.mutation_rate = self.mutation_rate.clamp(0.01, 0.5);
    }

    /// 从能力成熟度计算适应度
    pub fn fitness_from_maturity(maturity: f32, defect_count: usize) -> f32 {
        maturity * 0.6 + (1.0 - (defect_count as f32 / 10.0).min(1.0)) * 0.4
    }

    /// 获取进化趋势
    pub fn get_trend(&self) -> EvolutionTrend {
        if self.evolution_history.len() < 2 {
            return EvolutionTrend::Stable;
        }

        let recent: Vec<_> = self.evolution_history.iter().rev().take(5).collect();
        let older: Vec<_> = self.evolution_history.iter()
            .rev()
            .skip(5)
            .take(5)
            .collect();

        if older.is_empty() {
            return EvolutionTrend::Stable;
        }

        let recent_avg: f32 = recent.iter().map(|r| r.avg_fitness).sum::<f32>() / recent.len() as f32;
        let older_avg: f32 = older.iter().map(|r| r.avg_fitness).sum::<f32>() / older.len() as f32;

        let diff = recent_avg - older_avg;

        if diff > 0.05 {
            EvolutionTrend::Improving
        } else if diff < -0.05 {
            EvolutionTrend::Declining
        } else {
            EvolutionTrend::Stable
        }
    }

    /// 导出基因库
    pub fn export_gene_pool(&self) -> Vec<StrategyGene> {
        self.gene_pool.iter().map(|g| g.strategy.clone()).collect()
    }

    /// 导入基因
    pub fn import_gene(&mut self, strategy: StrategyGene) {
        let gene = CognitiveGene::new(
            format!("imported_{}", self.gene_pool.len()),
            strategy,
            self.generation,
        );
        self.gene_pool.push(gene);
    }
}

/// 进化趋势
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum EvolutionTrend {
    Improving,
    Declining,
    Stable,
}

/// 简单的随机数生成（避免依赖 rand crate）
fn rand_random() -> f32 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    // 简单的伪随机
    let x = nanos.wrapping_mul(1103515245).wrapping_add(12345);
    (x % 10000) as f32 / 10000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evolution_creation() {
        let evolution = CognitiveEvolution::new();
        assert_eq!(evolution.gene_pool.len(), 1);
        assert_eq!(evolution.generation, 0);
    }

    #[test]
    fn test_get_best_strategy() {
        let evolution = CognitiveEvolution::new();
        let strategy = evolution.get_best_strategy();
        assert!((strategy.weight_preference.iter().sum::<f32>() - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_evolve_generation() {
        let mut evolution = CognitiveEvolution::new();

        let record = evolution.evolve_generation(|s| {
            s.weight_preference[1] // 简单适应度：偏好安全
        });

        assert_eq!(record.generation, 1);
        assert!(record.mutation_count > 0);
    }

    #[test]
    fn test_fitness_from_maturity() {
        let fitness = CognitiveEvolution::fitness_from_maturity(0.8, 2);
        assert!(fitness > 0.5);
    }

    #[test]
    fn test_strategy_similarity() {
        let s1 = StrategyGene::default();
        let s2 = StrategyGene::default();
        assert!(s1.similarity(&s2) > 0.99);

        let s3 = StrategyGene::new([0.5, 0.3, 0.2], 0.3, 0.2);
        assert!(s1.similarity(&s3) < 0.9);
    }

    #[test]
    fn test_trend() {
        let mut evolution = CognitiveEvolution::new();

        // 执行几代进化
        for _ in 0..10 {
            evolution.evolve_generation(|s| s.weight_preference[1]);
        }

        let trend = evolution.get_trend();
        // 趋势应该是改进或稳定
        assert!(matches!(trend, EvolutionTrend::Improving | EvolutionTrend::Stable));
    }
}
