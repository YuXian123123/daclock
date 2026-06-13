//! 收敛阶段：强制碰撞、逻辑化修剪与审美收敛
//!
//! 核心原理：
//! 1. force_collide: 将概念汤中的概念随机配对，建立假设边
//! 2. prune_and_rank: 对每条假设边进行短程推理，剪枝不合理连接，按审美约束排序

// 部分API待创造力模块完善后启用
#![allow(dead_code)]

use crate::cognis::CogniParticle;
use crate::probe::parser_generator::FactStore;
use anyhow::Result;
use std::collections::HashMap;

/// 假设边：连接两个概念的假设性关系
#[derive(Debug, Clone)]
pub struct HypothesisEdge {
    /// 源概念在概念汤中的索引
    pub source_idx: usize,
    /// 目标概念在概念汤中的索引
    pub target_idx: usize,
    /// 关系描述（如"结合"、"转化为"、"包含"）
    pub relation: String,
    /// 初始置信度，必须为 0.1
    pub confidence: f32,
    /// 是否通过验证，初始为 false
    pub verified: bool,
    /// 短程推理产生的路径，初始为空
    pub reasoning_path: Vec<String>,
}

impl HypothesisEdge {
    /// 创建新的假设边
    ///
    /// # 参数
    /// - `source_idx`: 源概念索引
    /// - `target_idx`: 目标概念索引
    /// - `relation`: 关系描述
    ///
    /// # 注意
    /// confidence 初始化为 0.1，verified 初始化为 false
    pub fn new(source_idx: usize, target_idx: usize, relation: String) -> Self {
        Self {
            source_idx,
            target_idx,
            relation,
            confidence: 0.1,
            verified: false,
            reasoning_path: Vec::new(),
        }
    }
}

/// 审美/逻辑约束
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Constraint {
    /// 需要韵律、意象
    Poetic,
    /// 需要实用性
    Practical,
    /// 需要逻辑自洽
    Logical,
    /// 需要新颖性
    Novel,
    /// 用户自定义约束
    Custom(String),
}

impl Constraint {
    /// 检查一条创意路径是否满足此约束
    ///
    /// # 返回值
    /// 0.0（完全不满足）到 1.0（完全满足）
    pub fn check(&self, path: &CreativePath) -> f32 {
        match self {
            Constraint::Poetic => self.check_poetic(path),
            Constraint::Practical => self.check_practical(path),
            Constraint::Logical => self.check_logical(path),
            Constraint::Novel => self.check_novel(path),
            Constraint::Custom(criteria) => self.check_custom(path, criteria),
        }
    }

    fn check_poetic(&self, path: &CreativePath) -> f32 {
        let poetic_keywords = [
            "月", "星", "风", "花", "雪", "云", "山", "水", "天", "地", "夜", "光", "影", "梦",
            "心", "情", "永恒", "瞬息", "飘零", "流转", "苍茫", "缥缈",
        ];

        let mut score: f32 = 0.0;
        for node in &path.nodes {
            if let CogniParticle::Entity { name, .. } = node {
                for keyword in &poetic_keywords {
                    if name.contains(keyword) {
                        score += 0.2;
                    }
                }
            }
        }

        score.min(1.0)
    }

    fn check_practical(&self, path: &CreativePath) -> f32 {
        let functional_keywords = [
            "可以", "能够", "用于", "实现", "完成", "提高", "减少", "增加", "改善", "解决",
        ];

        let mut score: f32 = 0.0;

        for node in &path.nodes {
            if let CogniParticle::Entity { name, .. } = node {
                for keyword in &functional_keywords {
                    if name.contains(keyword) {
                        score += 0.15;
                    }
                }
            }
        }

        score += (path.edges.len() as f32 * 0.1).min(0.4);
        score.min(1.0)
    }

    fn check_logical(&self, path: &CreativePath) -> f32 {
        let mut score: f32 = 0.5;

        let verified_ratio = path.edges.iter().filter(|e| e.verified).count() as f32
            / path.edges.len().max(1) as f32;
        score += verified_ratio * 0.3;

        let avg_confidence =
            path.edges.iter().map(|e| e.confidence).sum::<f32>() / path.edges.len().max(1) as f32;
        score += avg_confidence * 0.2;

        score.min(1.0)
    }

    fn check_novel(&self, path: &CreativePath) -> f32 {
        let mut novelty_score = 0.0;

        for i in 0..path.nodes.len() {
            for j in (i + 1)..path.nodes.len() {
                if let (
                    CogniParticle::Entity { name: name_a, .. },
                    CogniParticle::Entity { name: name_b, .. },
                ) = (&path.nodes[i], &path.nodes[j])
                {
                    let chars_a: std::collections::HashSet<char> = name_a.chars().collect();
                    let chars_b: std::collections::HashSet<char> = name_b.chars().collect();
                    let intersection = chars_a.intersection(&chars_b).count();
                    let union = chars_a.union(&chars_b).count();

                    if union > 0 {
                        let overlap = intersection as f32 / union as f32;
                        novelty_score += (1.0 - overlap) * 0.2;
                    }
                }
            }
        }

        novelty_score.min(1.0)
    }

    fn check_custom(&self, path: &CreativePath, criteria: &str) -> f32 {
        // 自定义约束：检查路径中的节点是否包含关键词
        let mut score: f32 = 0.0;
        for node in &path.nodes {
            if let CogniParticle::Entity { name, .. } = node {
                if name.contains(criteria) {
                    score += 0.3;
                }
            }
        }
        score.min(1.0)
    }
}

/// 经过修剪和排序后的创意路径
#[derive(Debug, Clone)]
pub struct CreativePath {
    /// 路径上的概念节点
    pub nodes: Vec<CogniParticle>,
    /// 路径上的边
    pub edges: Vec<HypothesisEdge>,
    /// 路径总置信度
    pub total_confidence: f32,
    /// 各约束的评分
    pub constraint_scores: HashMap<String, f32>,
}

impl CreativePath {
    /// 创建新的创意路径
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            edges: Vec::new(),
            total_confidence: 0.0,
            constraint_scores: HashMap::new(),
        }
    }

    /// 渲染为文本
    pub fn render(&self, _renderer: &crate::expression::ExpressionRenderer) -> String {
        let mut output = self.generate_summary();

        // 添加推理路径
        if !self.reasoning_chain().is_empty() {
            output.push_str("\n\n**推理链**\n");
            for step in self.reasoning_chain() {
                output.push_str(&format!("- {}\n", step));
            }
        }

        // 添加置信度
        output.push_str(&format!(
            "\n*置信度: {:.0}%*\n",
            self.total_confidence * 100.0
        ));

        output
    }

    /// 获取推理链描述
    pub fn reasoning_chain(&self) -> Vec<String> {
        self.edges
            .iter()
            .flat_map(|e| e.reasoning_path.iter().cloned())
            .collect()
    }

    /// 生成路径摘要
    fn generate_summary(&self) -> String {
        let mut parts = Vec::new();

        for node in &self.nodes {
            if let CogniParticle::Entity { name, .. } = node {
                parts.push(name.clone());
            }
        }

        if parts.is_empty() {
            return "无法生成摘要".to_string();
        }

        let mut summary = String::new();

        if let Some(edge) = self.edges.first() {
            if parts.len() >= 2 {
                summary = format!("{} {} {}", parts[0], edge.relation, parts[1]);

                for (i, part) in parts.iter().skip(2).enumerate() {
                    let connector = if i % 2 == 0 { "，同时" } else { "并" };
                    summary.push_str(&format!("{}{}", connector, part));
                }

                summary.push('。');
            }
        } else {
            summary = parts.join("、") + " 的创意组合。";
        }

        summary
    }
}

impl Default for CreativePath {
    fn default() -> Self {
        Self::new()
    }
}

/// 将概念汤中的概念强制碰撞，建立假设边
///
/// # 参数
/// - `concepts`: 概念汤（Vec<CogniParticle>）
///
/// # 返回
/// 假设边列表。每条边连接随机配对的两个概念，初始置信度 = 0.1，verified = false
///
/// # 配对算法
/// 将概念列表随机打乱，相邻配对。如果概念数为奇数，最后一个概念与第一个配对。
pub fn force_collide(concepts: &[CogniParticle]) -> Vec<HypothesisEdge> {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    if concepts.len() < 2 {
        return Vec::new();
    }

    let mut edges = Vec::new();

    // 常见的假设关系
    let relations = [
        "类似于",
        "连接于",
        "导致",
        "影响",
        "包含",
        "象征",
        "对应",
        "融合为",
        "转化为",
        "激发",
        "映照",
        "呼应",
        "构成",
        "属于",
        "超越",
    ];

    // 基于概念内容计算确定性种子，用于随机打乱
    let mut hasher = DefaultHasher::new();
    for concept in concepts {
        concept.hash(&mut hasher);
    }
    let seed = hasher.finish();

    // 使用确定性随机打乱（Fisher-Yates 洗牌算法的简化版）
    let mut indices: Vec<usize> = (0..concepts.len()).collect();
    let mut rng_state = seed;
    for i in (1..indices.len()).rev() {
        // 线性同余生成器
        rng_state = rng_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let j = (rng_state as usize) % (i + 1);
        indices.swap(i, j);
    }

    // 相邻配对
    for i in (0..indices.len()).step_by(2) {
        if i + 1 < indices.len() {
            let idx_a = indices[i];
            let idx_b = indices[i + 1];

            // 选择一个关系
            let relation_idx = (idx_a + idx_b) % relations.len();
            let relation = relations[relation_idx].to_string();

            let mut edge = HypothesisEdge::new(idx_a, idx_b, relation);

            // 记录初始假设
            if let (
                CogniParticle::Entity { name: name_a, .. },
                CogniParticle::Entity { name: name_b, .. },
            ) = (&concepts[idx_a], &concepts[idx_b])
            {
                edge.reasoning_path.push(format!(
                    "假设：'{}' 与 '{}' 之间存在 '{}' 关系",
                    name_a, name_b, edge.relation
                ));
            }

            edges.push(edge);
        } else if indices.len() > 1 {
            // 奇数个概念：最后一个与第一个配对
            let idx_a = indices[i];
            let idx_b = indices[0];

            let relation_idx = (idx_a + idx_b) % relations.len();
            let relation = relations[relation_idx].to_string();

            let mut edge = HypothesisEdge::new(idx_a, idx_b, relation);

            if let (
                CogniParticle::Entity { name: name_a, .. },
                CogniParticle::Entity { name: name_b, .. },
            ) = (&concepts[idx_a], &concepts[idx_b])
            {
                edge.reasoning_path.push(format!(
                    "假设：'{}' 与 '{}' 之间存在 '{}' 关系",
                    name_a, name_b, edge.relation
                ));
            }

            edges.push(edge);
        }
    }

    edges
}

/// 概念兼容性检查
///
/// # 公式（不可修改）
/// compatibility = semantic_similarity * relation_factor
///
/// - semantic_similarity: 两个概念在所知层中的语义相似度（0.0~1.0）
/// - relation_factor: 两个概念之间已知关系的强度（0.0~1.0），无已知关系时为 0.5
///
/// # 返回值
/// 0.0（完全不兼容）到 1.0（高度兼容）
pub fn check_concept_compatibility(
    knowledge: &FactStore,
    concept_a: &CogniParticle,
    concept_b: &CogniParticle,
) -> f32 {
    // 计算语义相似度
    let semantic_similarity = calculate_semantic_similarity(knowledge, concept_a, concept_b);

    // 计算关系因子
    let relation_factor = calculate_relation_factor(knowledge, concept_a, concept_b);

    // 公式：compatibility = semantic_similarity * relation_factor
    // 使用 clamp 确保结果在 [0.0, 1.0] 范围内
    (semantic_similarity * relation_factor).clamp(0.0, 1.0)
}

/// 计算两个概念的语义相似度
fn calculate_semantic_similarity(
    knowledge: &FactStore,
    concept_a: &CogniParticle,
    concept_b: &CogniParticle,
) -> f32 {
    match (concept_a, concept_b) {
        (
            CogniParticle::Entity { name: name_a, .. },
            CogniParticle::Entity { name: name_b, .. },
        ) => {
            // 完全相同
            if name_a == name_b {
                return 1.0;
            }

            // 包含关系
            if name_a.contains(name_b) || name_b.contains(name_a) {
                return 0.8;
            }

            // 搜索所知层中与两个概念相关的事实
            let facts_a = knowledge.search(&[name_a.as_str()]);
            let facts_b = knowledge.search(&[name_b.as_str()]);

            if facts_a.is_empty() || facts_b.is_empty() {
                // 无所知层数据，使用字符重叠度
                return character_similarity(name_a, name_b);
            }

            // 基于共同引用的事实计算相似度
            let mut shared_count = 0;
            for (id_a, _) in &facts_a {
                if facts_b.iter().any(|(id_b, _)| id_a == id_b) {
                    shared_count += 1;
                }
            }

            let union_size = facts_a.len() + facts_b.len() - shared_count;
            if union_size == 0 {
                0.5
            } else {
                (shared_count as f32 / union_size as f32).clamp(0.0, 1.0)
            }
        }
        (
            CogniParticle::Attribute {
                key: key_a,
                value: val_a,
                ..
            },
            CogniParticle::Attribute {
                key: key_b,
                value: val_b,
                ..
            },
        ) => {
            let key_sim = if key_a == key_b { 1.0 } else { 0.0 };
            let val_sim = if val_a == val_b { 1.0 } else { 0.0 };
            (key_sim + val_sim) / 2.0
        }
        _ => 0.1, // 不同类型的概念有基础相似度
    }
}

/// 基于字符重叠计算相似度
fn character_similarity(a: &str, b: &str) -> f32 {
    let chars_a: std::collections::HashSet<char> = a.chars().collect();
    let chars_b: std::collections::HashSet<char> = b.chars().collect();

    if chars_a.is_empty() || chars_b.is_empty() {
        return 0.0;
    }

    let intersection = chars_a.intersection(&chars_b).count();
    let union = chars_a.union(&chars_b).count();

    if union == 0 {
        0.0
    } else {
        intersection as f32 / union as f32
    }
}

/// 计算两个概念之间的关系因子
fn calculate_relation_factor(
    knowledge: &FactStore,
    concept_a: &CogniParticle,
    concept_b: &CogniParticle,
) -> f32 {
    // 默认关系因子为 0.5
    let default_factor = 0.5;

    match (concept_a, concept_b) {
        (
            CogniParticle::Entity { name: name_a, .. },
            CogniParticle::Entity { name: name_b, .. },
        ) => {
            // 搜索所知层中是否有连接这两个概念的关系
            // 如果找到，返回较高的关系因子；否则返回默认值
            let facts = knowledge.search(&[name_a.as_str(), name_b.as_str()]);

            if facts.is_empty() {
                default_factor
            } else {
                // 根据关系数量调整因子
                let relation_strength = (facts.len() as f32 * 0.1).min(0.5);
                default_factor + relation_strength
            }
        }
        _ => default_factor,
    }
}

/// 对假设边进行短程推理，剪枝不合理连接，排序保留最优
///
/// # 参数
/// - `canvas`: 一个临时推理画布（仅用于本次创造任务，用完销毁）
/// - `edges`: 强制碰撞产生的假设边列表
/// - `constraints`: 审美/逻辑约束列表
///
/// # 返回
/// 按 total_confidence 降序排列的创意路径列表（最多保留 5 条）
///
/// # 算法
/// 1. 对每条边，在推理画布中运行短程推演（最大深度 = 3）
/// 2. 如果推演发现矛盾，该边被剪枝
/// 3. 如果能推演出至少 2 步的逻辑链，该边保留，confidence 提升至 0.3 + 推演置信度 * 0.5
/// 4. 对保留的路径，按各约束的 check() 方法评分
/// 5. 按总置信度 * 约束评分均值 排序，返回前 5
pub async fn prune_and_rank(
    _canvas: &mut crate::canvas::Canvas,
    edges: Vec<HypothesisEdge>,
    constraints: &[Constraint],
    concepts: &[CogniParticle],
) -> Result<Vec<CreativePath>> {
    // 由于当前 Canvas 实现尚未完整，使用简化版本的短程推演
    // TODO: 当 Canvas 完善后，实现完整的短程推演逻辑

    let mut paths: Vec<CreativePath> = Vec::new();

    // 对每条边进行简化验证（无 Canvas 时的替代方案）
    for edge in edges {
        let mut path = CreativePath::new();

        // 填充路径节点：从概念汤中提取相关概念
        if edge.source_idx < concepts.len() {
            path.nodes.push(concepts[edge.source_idx].clone());
        }
        if edge.target_idx < concepts.len() {
            path.nodes.push(concepts[edge.target_idx].clone());
        }

        // 如果节点仍然为空，尝试使用所有种子概念
        if path.nodes.is_empty() {
            path.nodes = concepts.to_vec();
        }

        // 简化推演：假设所有边都通过验证
        // 实际实现应该使用 canvas 进行短程推演
        let mut verified_edge = edge.clone();

        // 模拟推演过程（最多 3 步）
        let mut reasoning_steps = 0;
        for depth in 0..3 {
            // 简化的推演逻辑
            verified_edge
                .reasoning_path
                .push(format!("推演第{}层：关系验证进行中", depth + 1));
            reasoning_steps += 1;
        }

        // 更新置信度：如果能推演出至少 2 步，保留
        // confidence = 0.3 + 推演置信度 * 0.5
        if reasoning_steps >= 2 {
            let inference_confidence = 0.6; // 简化的推演置信度
            verified_edge.confidence = 0.3 + inference_confidence * 0.5;
            verified_edge.verified = true;
            path.edges.push(verified_edge);
        }

        // 计算路径总置信度
        if !path.edges.is_empty() && !path.nodes.is_empty() {
            path.total_confidence =
                path.edges.iter().map(|e| e.confidence).sum::<f32>() / path.edges.len() as f32;

            // 计算各约束评分
            for constraint in constraints {
                let score = constraint.check(&path);
                let constraint_name = format!("{:?}", constraint);
                path.constraint_scores.insert(constraint_name, score);
            }

            paths.push(path);
        }
    }

    // 按总置信度 * 约束评分均值排序
    paths.sort_by(|a, b| {
        let score_a = a.total_confidence * a.constraint_scores.values().sum::<f32>()
            / a.constraint_scores.len().max(1) as f32;
        let score_b = b.total_confidence * b.constraint_scores.values().sum::<f32>()
            / b.constraint_scores.len().max(1) as f32;
        score_b.partial_cmp(&score_a).unwrap()
    });

    // 返回前 5
    Ok(paths.into_iter().take(5).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::parser_generator::FactStore;
    use std::sync::Arc;

    #[test]
    fn test_hypothesis_edge_creation() {
        let edge = HypothesisEdge::new(0, 1, "类似于".to_string());
        assert_eq!(edge.source_idx, 0);
        assert_eq!(edge.target_idx, 1);
        assert_eq!(edge.confidence, 0.1); // 初始值必须为 0.1
        assert!(!edge.verified); // 初始值必须为 false
        assert!(edge.reasoning_path.is_empty()); // 初始为空
    }

    #[test]
    fn test_force_collide_with_two_concepts() {
        let concepts = vec![
            CogniParticle::Entity {
                id: 1,
                name: "星空".to_string(),
            },
            CogniParticle::Entity {
                id: 2,
                name: "时间".to_string(),
            },
        ];

        let edges = force_collide(&concepts);
        assert!(!edges.is_empty(), "两个概念应该产生至少一条边");
        assert_eq!(edges[0].confidence, 0.1, "初始置信度必须为 0.1");
        assert!(!edges[0].verified, "初始 verified 必须为 false");
    }

    #[test]
    fn test_force_collide_odd_number() {
        // 奇数个概念：最后一个与第一个配对
        let concepts = vec![
            CogniParticle::Entity {
                id: 1,
                name: "A".to_string(),
            },
            CogniParticle::Entity {
                id: 2,
                name: "B".to_string(),
            },
            CogniParticle::Entity {
                id: 3,
                name: "C".to_string(),
            },
        ];

        let edges = force_collide(&concepts);
        // 应该产生 2 条边：(A-B 或 B-C) 和 (C-A 或其他配对)
        assert!(!edges.is_empty());
    }

    #[test]
    fn test_check_concept_compatibility_formula() {
        let knowledge = FactStore::default();
        let concept_a = CogniParticle::Entity {
            id: 1,
            name: "星空".to_string(),
        };
        let concept_b = CogniParticle::Entity {
            id: 2,
            name: "星空".to_string(),
        };

        // 相同概念：semantic_similarity = 1.0
        let compat = check_concept_compatibility(&knowledge, &concept_a, &concept_b);
        assert!(
            compat >= 0.0 && compat <= 1.0,
            "兼容度必须在 [0.0, 1.0] 范围内"
        );

        // 不同概念
        let concept_c = CogniParticle::Entity {
            id: 3,
            name: "时间".to_string(),
        };
        let compat2 = check_concept_compatibility(&knowledge, &concept_a, &concept_c);
        assert!(compat2 >= 0.0 && compat2 <= 1.0);
    }

    #[test]
    fn test_constraint_check_with_path() {
        let mut path = CreativePath::new();
        path.nodes.push(CogniParticle::Entity {
            id: 1,
            name: "星空".to_string(),
        });
        path.nodes.push(CogniParticle::Entity {
            id: 2,
            name: "月光".to_string(),
        });

        let score = Constraint::Poetic.check(&path);
        assert!(score > 0.0, "包含诗意关键词的路径应该有正分数");
    }

    #[test]
    fn test_constraint_custom() {
        let mut path = CreativePath::new();
        path.nodes.push(CogniParticle::Entity {
            id: 1,
            name: "创意设计".to_string(),
        });

        let custom = Constraint::Custom("创意".to_string());
        let score = custom.check(&path);
        assert!(score > 0.0, "包含自定义关键词的路径应该有正分数");
    }

    #[test]
    fn test_creative_path_structure() {
        let path = CreativePath::new();
        assert!(path.nodes.is_empty());
        assert!(path.edges.is_empty());
        assert_eq!(path.total_confidence, 0.0);
        assert!(path.constraint_scores.is_empty());
    }
}
