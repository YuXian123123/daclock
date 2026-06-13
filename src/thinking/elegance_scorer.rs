//! 优雅度评分引擎
//!
//! 实现拉蒂奥教授（真理医生）的审美决策维度。
//! 当螺丝咕姆验证了正确性之后，从多条正确的推理链中选择最优雅的那一条。
//!
//! 评分维度：
//! - 简洁性：推理步数越少越优
//! - 对称性：知识结构是否平衡
//! - 抽象层级：高层公式优先
//! - 信息效率：每步传递的信息量

use std::sync::{Arc, RwLock};
use serde::{Deserialize, Serialize};

use crate::probe::parser_generator::FactStore;

/// 优雅度评分
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EleganceScore {
    /// 简洁性：推理步数越少越优 [0.0, 1.0]
    pub simplicity: f32,
    /// 对称性：知识结构是否平衡 [0.0, 1.0]
    pub symmetry: f32,
    /// 抽象层级：高层公式优先 [0.0, 1.0]
    pub abstraction: f32,
    /// 信息效率：每步传递的信息量 [0.0, 1.0]
    pub efficiency: f32,
    /// 综合优雅度 [0.0, 1.0]
    pub total: f32,
}

impl Default for EleganceScore {
    fn default() -> Self {
        Self {
            simplicity: 0.5,
            symmetry: 0.5,
            abstraction: 0.5,
            efficiency: 0.5,
            total: 0.5,
        }
    }
}

impl EleganceScore {
    /// 创建新的优雅度评分
    pub fn new(simplicity: f32, symmetry: f32, abstraction: f32, efficiency: f32) -> Self {
        // 权重配置
        const W_SIMPLICITY: f32 = 0.30;
        const W_SYMMETRY: f32 = 0.25;
        const W_ABSTRACTION: f32 = 0.25;
        const W_EFFICIENCY: f32 = 0.20;

        let total = simplicity * W_SIMPLICITY
            + symmetry * W_SYMMETRY
            + abstraction * W_ABSTRACTION
            + efficiency * W_EFFICIENCY;

        Self {
            simplicity: simplicity.clamp(0.0, 1.0),
            symmetry: symmetry.clamp(0.0, 1.0),
            abstraction: abstraction.clamp(0.0, 1.0),
            efficiency: efficiency.clamp(0.0, 1.0),
            total: total.clamp(0.0, 1.0),
        }
    }

    /// 从推理链计算优雅度
    pub fn from_reasoning_chain(chain: &ReasoningChain) -> Self {
        let simplicity = Self::calculate_simplicity(chain.steps.len());
        let symmetry = Self::calculate_symmetry(chain);
        let abstraction = Self::calculate_abstraction(chain);
        let efficiency = Self::calculate_efficiency(chain);

        Self::new(simplicity, symmetry, abstraction, efficiency)
    }

    /// 计算简洁性
    /// 公式：simplicity = 1.0 / (1.0 + steps * 0.1)
    fn calculate_simplicity(steps: usize) -> f32 {
        1.0 / (1.0 + steps as f32 * 0.1)
    }

    /// 计算对称性
    /// 评估推理链中节点的入度/出度平衡
    fn calculate_symmetry(chain: &ReasoningChain) -> f32 {
        if chain.steps.is_empty() {
            return 0.5;
        }

        // 统计每个节点的入度和出度
        let mut in_degrees: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        let mut out_degrees: std::collections::HashMap<String, usize> = std::collections::HashMap::new();

        for step in &chain.steps {
            // 源节点的出度+1
            *out_degrees.entry(step.source.clone()).or_default() += 1;
            // 目标节点的入度+1
            *in_degrees.entry(step.target.clone()).or_default() += 1;
        }

        // 计算所有节点的对称性
        let mut symmetry_scores = Vec::new();
        for node in in_degrees.keys().chain(out_degrees.keys()) {
            let in_deg = *in_degrees.get(node).unwrap_or(&0) as f32;
            let out_deg = *out_degrees.get(node).unwrap_or(&0) as f32;

            if in_deg + out_deg > 0.0 {
                // 比值越接近1.0，对称性越好
                let ratio = if out_deg > 0.0 { in_deg / out_deg } else { 0.0 };
                let node_symmetry = 1.0 - (ratio - 1.0).abs() * 0.5;
                symmetry_scores.push(node_symmetry.max(0.0).min(1.0));
            }
        }

        if symmetry_scores.is_empty() {
            0.5
        } else {
            symmetry_scores.iter().sum::<f32>() / symmetry_scores.len() as f32
        }
    }

    /// 计算抽象层级
    /// 高层公式优先
    fn calculate_abstraction(chain: &ReasoningChain) -> f32 {
        if chain.steps.is_empty() {
            return 0.5;
        }

        // 计算平均抽象层级
        let total_level: u8 = chain.steps.iter().map(|s| s.abstraction_level).sum();
        let avg_level = total_level as f32 / chain.steps.len() as f32;

        // 假设最高层级为5，归一化
        const MAX_LEVEL: f32 = 5.0;
        (avg_level / MAX_LEVEL).min(1.0)
    }

    /// 计算信息效率
    /// 每步传递的信息量越大越优
    fn calculate_efficiency(chain: &ReasoningChain) -> f32 {
        if chain.steps.is_empty() {
            return 0.5;
        }

        // 计算信息增益总量
        let total_info_gain: f32 = chain.steps.iter().map(|s| s.information_gain).sum();

        // 效率 = 信息增益 / 步数
        if chain.steps.is_empty() {
            0.5
        } else {
            let efficiency = total_info_gain / chain.steps.len() as f32;
            // 归一化到 [0, 1]
            efficiency.clamp(0.0, 1.0)
        }
    }
}

impl std::fmt::Display for EleganceScore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "简洁性:{:.2} | 对称性:{:.2} | 抽象层级:{:.2} | 信息效率:{:.2} | 综合:{:.2}",
            self.simplicity, self.symmetry, self.abstraction, self.efficiency, self.total
        )
    }
}

/// 推理步骤
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReasoningStep {
    /// 步骤ID
    pub id: String,
    /// 源节点
    pub source: String,
    /// 目标节点
    pub target: String,
    /// 推理内容
    pub content: String,
    /// 抽象层级 (0-5)
    pub abstraction_level: u8,
    /// 信息增益
    pub information_gain: f32,
    /// 使用的规则/公式ID
    pub rule_id: Option<String>,
}

/// 推理链
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReasoningChain {
    /// 链ID
    pub id: String,
    /// 问题
    pub question: String,
    /// 结论
    pub conclusion: String,
    /// 置信度
    pub confidence: f32,
    /// 步骤列表
    pub steps: Vec<ReasoningStep>,
    /// 是否通过正确性验证
    pub verified: bool,
}

impl ReasoningChain {
    /// 创建新的推理链
    pub fn new(id: &str, question: &str, conclusion: &str, confidence: f32) -> Self {
        Self {
            id: id.to_string(),
            question: question.to_string(),
            conclusion: conclusion.to_string(),
            confidence,
            steps: Vec::new(),
            verified: false,
        }
    }

    /// 添加步骤
    pub fn add_step(&mut self, step: ReasoningStep) {
        self.steps.push(step);
    }

    /// 获取步数
    pub fn step_count(&self) -> usize {
        self.steps.len()
    }
}

/// 优雅度评分引擎
pub struct EleganceScorer {
    /// 所知层引用（用于知识结构评估）
    knowledge: Arc<RwLock<FactStore>>,
}

impl EleganceScorer {
    /// 创建新的评分引擎
    pub fn new(knowledge: Arc<RwLock<FactStore>>) -> Self {
        Self { knowledge }
    }

    /// 评估单条推理链的优雅度
    pub fn score_reasoning_chain(&self, chain: &ReasoningChain) -> EleganceScore {
        EleganceScore::from_reasoning_chain(chain)
    }

    /// 从多条推理链中选择最优
    /// 返回最优链的索引
    pub fn compare_chains(&self, chains: &[ReasoningChain]) -> Option<usize> {
        if chains.is_empty() {
            return None;
        }

        // 只考虑已通过正确性验证的链
        let verified_indices: Vec<usize> = chains
            .iter()
            .enumerate()
            .filter(|(_, c)| c.verified)
            .map(|(i, _)| i)
            .collect();

        if verified_indices.is_empty() {
            // 如果没有验证过的链，返回置信度最高的
            return chains.iter().enumerate()
                .max_by(|a, b| a.1.confidence.partial_cmp(&b.1.confidence).unwrap())
                .map(|(i, _)| i);
        }

        // 对验证过的链进行优雅度评分
        let mut best_idx = verified_indices[0];
        let mut best_score = self.score_reasoning_chain(&chains[best_idx]);

        for &idx in &verified_indices[1..] {
            let score = self.score_reasoning_chain(&chains[idx]);
            if score.total > best_score.total {
                best_score = score;
                best_idx = idx;
            } else if (score.total - best_score.total).abs() < 0.01 {
                // 同分裁决：选择逻辑骨架更清晰的（步数更少）
                if chains[idx].step_count() < chains[best_idx].step_count() {
                    best_idx = idx;
                    best_score = score;
                }
            }
        }

        Some(best_idx)
    }

    /// 评估知识簇的对称性
    pub fn score_knowledge_structure(&self, cluster_id: &str) -> EleganceScore {
        let knowledge = self.knowledge.read().unwrap();

        // 收集与该簇相关的知识边
        let mut in_degree = 0;
        let mut out_degree = 0;
        let mut abstraction_levels = Vec::new();
        let mut info_count = 0;

        // 遍历知识边
        for (source, edges) in &knowledge.knowledge_edges {
            if source.starts_with(cluster_id) {
                out_degree += edges.len();
                for (_, target) in edges {
                    if target.starts_with(cluster_id) {
                        in_degree += 1;
                    }
                }
                info_count += 1;
            }
        }

        // 计算对称性
        let symmetry = if in_degree + out_degree > 0 {
            let ratio = if out_degree > 0 { in_degree as f32 / out_degree as f32 } else { 0.0 };
            1.0 - (ratio - 1.0).abs() * 0.5
        } else {
            0.5
        };

        // 简洁性：知识越集中越简洁
        let simplicity = if info_count > 0 {
            1.0 / (1.0 + info_count as f32 * 0.05)
        } else {
            0.5
        };

        // 抽象层级：从知识ID推断
        let abstraction = if !abstraction_levels.is_empty() {
            let avg = abstraction_levels.iter().sum::<u8>() as f32 / abstraction_levels.len() as f32;
            (avg / 5.0).min(1.0)
        } else {
            0.5
        };

        // 效率：边的密度
        let efficiency = if info_count > 0 {
            ((in_degree + out_degree) as f32 / info_count as f32 / 10.0).min(1.0)
        } else {
            0.5
        };

        EleganceScore::new(simplicity, symmetry, abstraction, efficiency)
    }

    /// 批量评分并排序
    pub fn rank_chains(&self, chains: &[ReasoningChain]) -> Vec<(usize, EleganceScore)> {
        let mut scored: Vec<(usize, EleganceScore)> = chains
            .iter()
            .enumerate()
            .map(|(i, c)| (i, self.score_reasoning_chain(c)))
            .collect();

        // 按总分降序排序
        scored.sort_by(|a, b| b.1.total.partial_cmp(&a.1.total).unwrap());
        scored
    }

    /// 生成优雅度评分报告
    pub fn generate_report(&self, chains: &[ReasoningChain]) -> EleganceReport {
        let rankings = self.rank_chains(chains);
        let best_idx = rankings.first().map(|(i, _)| *i);

        EleganceReport {
            chain_count: chains.len(),
            rankings,
            best_chain_index: best_idx,
        }
    }
}

/// 优雅度评分报告
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EleganceReport {
    /// 推理链数量
    pub chain_count: usize,
    /// 排名列表（索引，评分）
    pub rankings: Vec<(usize, EleganceScore)>,
    /// 最优链索引
    pub best_chain_index: Option<usize>,
}

impl std::fmt::Display for EleganceReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "=== 优雅度评分报告 ===")?;
        writeln!(f, "推理链数量: {}", self.chain_count)?;
        writeln!(f)?;
        writeln!(f, "排名（从优到劣）:")?;
        for (rank, (idx, score)) in self.rankings.iter().enumerate() {
            writeln!(f, "  {}. 链{}: {}", rank + 1, idx, score)?;
        }
        if let Some(best) = self.best_chain_index {
            writeln!(f,)?;
            writeln!(f, "推荐采用: 链{}", best)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_chain(steps: usize, abstraction_level: u8) -> ReasoningChain {
        let mut chain = ReasoningChain::new("test", "测试问题", "测试结论", 0.9);
        chain.verified = true;

        for i in 0..steps {
            chain.add_step(ReasoningStep {
                id: format!("step_{}", i),
                source: format!("node_{}", i),
                target: format!("node_{}", i + 1),
                content: format!("步骤 {}", i),
                abstraction_level,
                information_gain: 0.8,
                rule_id: None,
            });
        }

        chain
    }

    #[test]
    fn test_elegance_score_creation() {
        let score = EleganceScore::new(0.8, 0.7, 0.6, 0.5);
        assert!(score.total > 0.0);
        assert!(score.total < 1.0);
        assert!((score.total - 0.665).abs() < 0.01);
    }

    #[test]
    fn test_simplicity_calculation() {
        // 步数越少，简洁性越高
        let chain1 = create_test_chain(3, 2);
        let chain2 = create_test_chain(10, 2);

        let score1 = EleganceScore::from_reasoning_chain(&chain1);
        let score2 = EleganceScore::from_reasoning_chain(&chain2);

        assert!(score1.simplicity > score2.simplicity);
    }

    #[test]
    fn test_abstraction_calculation() {
        // 抽象层级越高，评分越高
        let chain_low = create_test_chain(3, 1);
        let chain_high = create_test_chain(3, 4);

        let score_low = EleganceScore::from_reasoning_chain(&chain_low);
        let score_high = EleganceScore::from_reasoning_chain(&chain_high);

        assert!(score_high.abstraction > score_low.abstraction);
    }

    #[test]
    fn test_compare_chains() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let scorer = EleganceScorer::new(knowledge);

        let chain1 = create_test_chain(3, 4); // 更简洁，更高抽象
        let chain2 = create_test_chain(8, 1); // 更长，更低抽象

        let chains = vec![chain1, chain2];
        let best_idx = scorer.compare_chains(&chains);

        assert_eq!(best_idx, Some(0)); // chain1 应该更优
    }

    #[test]
    fn test_compare_chains_empty() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let scorer = EleganceScorer::new(knowledge);

        let chains: Vec<ReasoningChain> = vec![];
        let best_idx = scorer.compare_chains(&chains);

        assert_eq!(best_idx, None);
    }

    #[test]
    fn test_compare_chains_unverified_prefer_verified() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let scorer = EleganceScorer::new(knowledge);

        let mut chain_verified = create_test_chain(5, 2);
        chain_verified.verified = true;

        let mut chain_unverified = create_test_chain(2, 4); // 更优雅但未验证
        chain_unverified.verified = false;

        let chains = vec![chain_verified, chain_unverified];
        let best_idx = scorer.compare_chains(&chains);

        // 已验证的链应该优先
        assert_eq!(best_idx, Some(0));
    }

    #[test]
    fn test_elegance_report() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let scorer = EleganceScorer::new(knowledge);

        let chain1 = create_test_chain(3, 4);
        let chain2 = create_test_chain(5, 2);
        let chain3 = create_test_chain(8, 1);

        let chains = vec![chain1, chain2, chain3];
        let report = scorer.generate_report(&chains);

        assert_eq!(report.chain_count, 3);
        assert_eq!(report.best_chain_index, Some(0));
        assert_eq!(report.rankings.len(), 3);
    }

    #[test]
    fn test_display_format() {
        let score = EleganceScore::new(0.85, 0.72, 0.60, 0.50);
        let display = format!("{}", score);

        assert!(display.contains("简洁性:0.85"));
        assert!(display.contains("对称性:0.72"));
        assert!(display.contains("综合"));
    }
}
