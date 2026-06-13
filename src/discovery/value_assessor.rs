//! 问题价值评估器
//!
//! 综合评估发现问题的研究价值，计算优先级评分。
//!
//! # 评估维度
//!
//! 1. **新颖性**：问题是否涉及未知领域
//! 2. **可行性**：当前知识是否足以支撑研究
//! 3. **相关性**：问题与现有知识网络的关联度
//! 4. **影响力**：解决问题后的知识增益
//! 5. **紧迫性**：问题是否阻塞其他研究
//!
//! # 评分公式
//!
//! ```text
//! priority = (novelty * 0.25 + feasibility * 0.20 + relevance * 0.20 + impact * 0.25 + urgency * 0.10)
//!          * difficulty_factor
//! ```
//!
//! # 使用示例
//!
//! ```ignore
//! use discovery::value_assessor::ValueAssessor;
//!
//! let assessor = ValueAssessor::new(knowledge.clone());
//! let assessment = assessor.assess(&problem);
//!
//! println!("问题价值: {:.2}, 难度: {:.2}", assessment.total_value, assessment.difficulty);
//! ```

use super::{DiscoveredProblem, ProblemSource};
use crate::probe::parser_generator::FactStore;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};

// ============ 核心数据结构 ============

/// 价值评估结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValueAssessment {
    /// 问题ID
    pub problem_id: String,

    /// 新颖性评分 (0-1)
    pub novelty: f32,

    /// 可行性评分 (0-1)
    pub feasibility: f32,

    /// 相关性评分 (0-1)
    pub relevance: f32,

    /// 影响力评分 (0-1)
    pub impact: f32,

    /// 紧迫性评分 (0-1)
    pub urgency: f32,

    /// 综合价值 (加权平均)
    pub total_value: f32,

    /// 预估难度 (0-1)
    pub difficulty: f32,

    /// 优先级评分 (价值/难度)
    pub priority: f32,

    /// 各维度详情
    pub details: Vec<AssessmentDimension>,
}

/// 单个评估维度详情
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssessmentDimension {
    /// 维度名称
    pub name: String,

    /// 评分
    pub score: f32,

    /// 评分理由
    pub reason: String,

    /// 权重
    pub weight: f32,
}

/// 评估配置
#[derive(Debug, Clone)]
pub struct AssessmentConfig {
    /// 新颖性权重
    pub novelty_weight: f32,

    /// 可行性权重
    pub feasibility_weight: f32,

    /// 相关性权重
    pub relevance_weight: f32,

    /// 影响力权重
    pub impact_weight: f32,

    /// 紧迫性权重
    pub urgency_weight: f32,

    /// 是否启用知识网络分析
    pub enable_network_analysis: bool,
}

impl Default for AssessmentConfig {
    fn default() -> Self {
        Self {
            novelty_weight: 0.25,
            feasibility_weight: 0.20,
            relevance_weight: 0.20,
            impact_weight: 0.25,
            urgency_weight: 0.10,
            enable_network_analysis: true,
        }
    }
}

// ============ 价值评估器 ============

/// 问题价值评估器
pub struct ValueAssessor {
    /// 所知层引用
    knowledge: Arc<RwLock<FactStore>>,

    /// 评估配置
    config: AssessmentConfig,

    /// 已评估问题缓存
    assessment_cache: HashMap<String, ValueAssessment>,

    /// 高价值关键词（提升影响力评分）
    high_value_keywords: Vec<String>,

    /// 低价值关键词（降低影响力评分）
    low_value_keywords: Vec<String>,
}

impl ValueAssessor {
    /// 创建新的价值评估器
    pub fn new(knowledge: Arc<RwLock<FactStore>>) -> Self {
        Self {
            knowledge,
            config: AssessmentConfig::default(),
            assessment_cache: HashMap::new(),
            high_value_keywords: vec![
                "核心".to_string(),
                "关键".to_string(),
                "基础".to_string(),
                "模式".to_string(),
                "机制".to_string(),
            ],
            low_value_keywords: vec![
                "临时".to_string(),
                "测试".to_string(),
                "示例".to_string(),
            ],
        }
    }

    /// 使用配置创建
    pub fn with_config(knowledge: Arc<RwLock<FactStore>>, config: AssessmentConfig) -> Self {
        Self {
            knowledge,
            config,
            assessment_cache: HashMap::new(),
            high_value_keywords: vec![
                "核心".to_string(),
                "关键".to_string(),
                "基础".to_string(),
            ],
            low_value_keywords: vec![
                "临时".to_string(),
                "测试".to_string(),
            ],
        }
    }

    /// 评估问题价值
    pub fn assess(&mut self, problem: &DiscoveredProblem) -> ValueAssessment {
        // 检查缓存
        if let Some(cached) = self.assessment_cache.get(&problem.id) {
            return cached.clone();
        }

        let mut details = Vec::new();

        // 评估各维度
        let novelty = self.assess_novelty(problem, &mut details);
        let feasibility = self.assess_feasibility(problem, &mut details);
        let relevance = self.assess_relevance(problem, &mut details);
        let impact = self.assess_impact(problem, &mut details);
        let urgency = self.assess_urgency(problem, &mut details);
        let difficulty = self.assess_difficulty(problem);

        // 计算综合价值
        let total_value = novelty * self.config.novelty_weight
            + feasibility * self.config.feasibility_weight
            + relevance * self.config.relevance_weight
            + impact * self.config.impact_weight
            + urgency * self.config.urgency_weight;

        // 计算优先级（价值/难度，难度越高优先级越低）
        let difficulty_factor = 1.0 / (difficulty + 0.1); // 避免除零
        let priority = total_value * difficulty_factor;

        let assessment = ValueAssessment {
            problem_id: problem.id.clone(),
            novelty,
            feasibility,
            relevance,
            impact,
            urgency,
            total_value,
            difficulty,
            priority,
            details,
        };

        // 缓存结果
        self.assessment_cache.insert(problem.id.clone(), assessment.clone());

        assessment
    }

    /// 评估新颖性
    fn assess_novelty(&self, problem: &DiscoveredProblem, details: &mut Vec<AssessmentDimension>) -> f32 {
        let (score, reason) = match &problem.source {
            ProblemSource::KnowledgeBoundary { similarity, .. } => {
                // 相似度适中时新颖性最高（太相似不新颖，太不相似难以关联）
                let optimal_similarity = 0.5;
                let deviation = (similarity - optimal_similarity).abs();
                let score = 1.0 - deviation * 2.0;
                (score.max(0.1), format!("边界相似度 {:.2}，偏离最优值 {:.2}", similarity, deviation))
            }
            ProblemSource::ParadoxClustering { occurrence_count, .. } => {
                // 出现次数越多越重要，但新颖性略低（已知问题）
                let score = 0.8 - (*occurrence_count as f32 / 50.0).min(0.5);
                (score.max(0.3), format!("矛盾出现 {} 次", occurrence_count))
            }
            ProblemSource::MetaKnowledgeInduction { confidence, .. } => {
                // 置信度越高，元知识越可靠
                (*confidence, format!("元知识置信度 {:.2}", confidence))
            }
            ProblemSource::CuriosityDriven { vacuum_score, .. } => {
                // 真空评分直接反映新颖性
                (*vacuum_score, format!("认知真空评分 {:.2}", vacuum_score))
            }
            ProblemSource::UserRequested { .. } => {
                // 用户请求的问题新颖性适中
                (0.6, "用户请求的问题".to_string())
            }
        };

        details.push(AssessmentDimension {
            name: "新颖性".to_string(),
            score,
            reason,
            weight: self.config.novelty_weight,
        });

        score
    }

    /// 评估可行性
    fn assess_feasibility(&self, problem: &DiscoveredProblem, details: &mut Vec<AssessmentDimension>) -> f32 {
        let store = match self.knowledge.read() {
            Ok(s) => s,
            Err(_) => {
                details.push(AssessmentDimension {
                    name: "可行性".to_string(),
                    score: 0.5,
                    reason: "无法读取知识库".to_string(),
                    weight: self.config.feasibility_weight,
                });
                return 0.5;
            }
        };

        // 基于相关知识节点数量评估可行性
        let related_count = problem.related_nodes.len();
        let knowledge_count = store.facts.len();

        // 知识覆盖率
        let coverage = if knowledge_count > 0 {
            (related_count as f32 / 10.0).min(1.0)
        } else {
            0.1
        };

        // 检查相关节点是否存在于知识库
        let existing_count = problem.related_nodes.iter()
            .filter(|id| store.facts.contains_key(*id))
            .count();

        let existence_rate = if related_count > 0 {
            existing_count as f32 / related_count as f32
        } else {
            0.5
        };

        let score = (coverage * 0.4 + existence_rate * 0.6).max(0.1);

        details.push(AssessmentDimension {
            name: "可行性".to_string(),
            score,
            reason: format!(
                "知识覆盖率 {:.2}，相关节点存在率 {:.2}",
                coverage, existence_rate
            ),
            weight: self.config.feasibility_weight,
        });

        score
    }

    /// 评估相关性
    fn assess_relevance(&self, problem: &DiscoveredProblem, details: &mut Vec<AssessmentDimension>) -> f32 {
        let store = match self.knowledge.read() {
            Ok(s) => s,
            Err(_) => {
                details.push(AssessmentDimension {
                    name: "相关性".to_string(),
                    score: 0.5,
                    reason: "无法读取知识库".to_string(),
                    weight: self.config.relevance_weight,
                });
                return 0.5;
            }
        };

        if !self.config.enable_network_analysis {
            details.push(AssessmentDimension {
                name: "相关性".to_string(),
                score: 0.5,
                reason: "网络分析未启用".to_string(),
                weight: self.config.relevance_weight,
            });
            return 0.5;
        }

        // 计算问题与知识网络的关联度
        let mut total_connections = 0;
        let mut max_connections = 0;

        for node_id in &problem.related_nodes {
            // 计算该节点的连接数
            if let Some(edges) = store.knowledge_edges.get(node_id) {
                total_connections += edges.len();
            }
            if let Some(relations) = store.relations.get(node_id) {
                total_connections += relations.len();
            }
            max_connections += 1;
        }

        // 平均连接度
        let avg_connectivity = if max_connections > 0 {
            (total_connections as f32 / max_connections as f32).min(5.0) / 5.0
        } else {
            0.5
        };

        // 基于问题来源调整
        let source_bonus = match &problem.source {
            ProblemSource::KnowledgeBoundary { .. } => 0.2,
            ProblemSource::ParadoxClustering { .. } => 0.15,
            ProblemSource::MetaKnowledgeInduction { .. } => 0.1,
            _ => 0.0,
        };

        let score = (avg_connectivity + source_bonus).min(1.0);

        details.push(AssessmentDimension {
            name: "相关性".to_string(),
            score,
            reason: format!(
                "平均连接度 {:.2}，来源加成 {:.2}",
                avg_connectivity, source_bonus
            ),
            weight: self.config.relevance_weight,
        });

        score
    }

    /// 评估影响力
    fn assess_impact(&self, problem: &DiscoveredProblem, details: &mut Vec<AssessmentDimension>) -> f32 {
        let mut score: f32 = 0.5; // 基础分

        // 检查高价值关键词
        for keyword in &self.high_value_keywords {
            if problem.statement.contains(keyword) {
                score += 0.1;
            }
        }

        // 检查低价值关键词
        for keyword in &self.low_value_keywords {
            if problem.statement.contains(keyword) {
                score -= 0.15;
            }
        }

        // 基于问题来源调整
        match &problem.source {
            ProblemSource::KnowledgeBoundary { similarity, .. } => {
                // 边界问题可能连接两个孤岛，影响力较高
                if *similarity > 0.6 && *similarity < 0.8 {
                    score += 0.15; // 最佳相似度范围
                }
            }
            ProblemSource::ParadoxClustering { occurrence_count, .. } => {
                // 高频矛盾影响范围广
                if *occurrence_count >= 5 {
                    score += 0.1;
                }
            }
            ProblemSource::MetaKnowledgeInduction { confidence, .. } => {
                // 高置信度元知识影响深远
                if *confidence > 0.8 {
                    score += 0.1;
                }
            }
            _ => {}
        }

        // 基于相关节点数量
        if problem.related_nodes.len() >= 5 {
            score += 0.1;
        }

        let score: f32 = score.clamp(0.1, 1.0);

        details.push(AssessmentDimension {
            name: "影响力".to_string(),
            score,
            reason: format!(
                "关键词分析 + 来源分析，相关节点 {} 个",
                problem.related_nodes.len()
            ),
            weight: self.config.impact_weight,
        });

        score
    }

    /// 评估紧迫性
    fn assess_urgency(&self, problem: &DiscoveredProblem, details: &mut Vec<AssessmentDimension>) -> f32 {
        let (score, reason) = match &problem.source {
            ProblemSource::ParadoxClustering { occurrence_count, .. } => {
                // 高频矛盾更紧迫
                let urgency = (*occurrence_count as f32 / 10.0).min(1.0);
                (urgency, format!("矛盾出现 {} 次，紧迫性高", occurrence_count))
            }
            ProblemSource::UserRequested { .. } => {
                // 用户请求的问题紧迫性较高
                (0.8, "用户请求的问题".to_string())
            }
            ProblemSource::CuriosityDriven { vacuum_score, .. } => {
                // 认知真空评分高的更紧迫
                (*vacuum_score, format!("认知真空评分 {:.2}", vacuum_score))
            }
            _ => {
                // 其他问题紧迫性适中
                (0.5, "常规优先级".to_string())
            }
        };

        details.push(AssessmentDimension {
            name: "紧迫性".to_string(),
            score,
            reason,
            weight: self.config.urgency_weight,
        });

        score
    }

    /// 评估难度
    fn assess_difficulty(&self, problem: &DiscoveredProblem) -> f32 {
        let mut difficulty = 0.5; // 基础难度

        // 基于问题来源
        match &problem.source {
            ProblemSource::KnowledgeBoundary { similarity, .. } => {
                // 相似度越低，关联越难发现
                difficulty += (1.0 - similarity) * 0.3;
            }
            ProblemSource::ParadoxClustering { occurrence_count, .. } => {
                // 出现次数多说明难以解决
                difficulty += (*occurrence_count as f32 / 20.0).min(0.3);
            }
            ProblemSource::MetaKnowledgeInduction { .. } => {
                // 元知识归纳难度较高
                difficulty += 0.2;
            }
            _ => {}
        }

        // 基于相关节点数量（越多越复杂）
        if problem.related_nodes.len() > 5 {
            difficulty += 0.1;
        }
        if problem.related_nodes.len() > 10 {
            difficulty += 0.1;
        }

        difficulty.clamp(0.1, 1.0)
    }

    /// 批量评估
    pub fn assess_batch(&mut self, problems: &[DiscoveredProblem]) -> Vec<ValueAssessment> {
        problems.iter().map(|p| self.assess(p)).collect()
    }

    /// 清除缓存
    pub fn clear_cache(&mut self) {
        self.assessment_cache.clear();
    }

    /// 获取缓存大小
    pub fn cache_size(&self) -> usize {
        self.assessment_cache.len()
    }

    /// 设置高价值关键词
    pub fn set_high_value_keywords(&mut self, keywords: Vec<String>) {
        self.high_value_keywords = keywords;
    }

    /// 设置低价值关键词
    pub fn set_low_value_keywords(&mut self, keywords: Vec<String>) {
        self.low_value_keywords = keywords;
    }
}

// ============ 测试 ============

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn create_test_knowledge() -> Arc<RwLock<FactStore>> {
        Arc::new(RwLock::new(FactStore::default()))
    }

    fn create_test_problem() -> DiscoveredProblem {
        DiscoveredProblem {
            id: "test_prob_1".to_string(),
            statement: "研究核心模式机制".to_string(),
            source: ProblemSource::KnowledgeBoundary {
                cluster_a: "cluster_a".to_string(),
                cluster_b: "cluster_b".to_string(),
                similarity: 0.65,
            },
            estimated_value: 0.5,
            estimated_difficulty: 0.5,
            priority_score: 0.5,
            related_nodes: vec!["node_1".to_string(), "node_2".to_string()],
            discovered_at: Utc::now(),
        }
    }

    #[test]
    fn test_value_assessor_creation() {
        let knowledge = create_test_knowledge();
        let assessor = ValueAssessor::new(knowledge);
        assert!(assessor.assessment_cache.is_empty());
    }

    #[test]
    fn test_assess_problem() {
        let knowledge = create_test_knowledge();
        let mut assessor = ValueAssessor::new(knowledge);

        let problem = create_test_problem();
        let assessment = assessor.assess(&problem);

        assert_eq!(assessment.problem_id, "test_prob_1");
        assert!(assessment.total_value > 0.0);
        assert!(assessment.priority > 0.0);
        assert!(!assessment.details.is_empty());
    }

    #[test]
    fn test_assessment_dimensions() {
        let knowledge = create_test_knowledge();
        let mut assessor = ValueAssessor::new(knowledge);

        let problem = create_test_problem();
        let assessment = assessor.assess(&problem);

        // 应该有5个维度
        assert_eq!(assessment.details.len(), 5);

        let dimension_names: Vec<&str> = assessment.details.iter()
            .map(|d| d.name.as_str())
            .collect();

        assert!(dimension_names.contains(&"新颖性"));
        assert!(dimension_names.contains(&"可行性"));
        assert!(dimension_names.contains(&"相关性"));
        assert!(dimension_names.contains(&"影响力"));
        assert!(dimension_names.contains(&"紧迫性"));
    }

    #[test]
    fn test_assessment_caching() {
        let knowledge = create_test_knowledge();
        let mut assessor = ValueAssessor::new(knowledge);

        let problem = create_test_problem();
        let _ = assessor.assess(&problem);

        // 应该被缓存
        assert_eq!(assessor.cache_size(), 1);

        // 再次评估应该使用缓存
        let _ = assessor.assess(&problem);
        assert_eq!(assessor.cache_size(), 1);
    }

    #[test]
    fn test_high_value_keywords() {
        let knowledge = create_test_knowledge();
        let mut assessor = ValueAssessor::new(knowledge);

        // 问题包含高价值关键词
        let problem = create_test_problem();
        let assessment = assessor.assess(&problem);

        // 影响力评分应该较高（包含"核心"、"模式"、"机制"）
        assert!(assessment.impact > 0.5);
    }

    #[test]
    fn test_paradox_urgency() {
        let knowledge = create_test_knowledge();
        let mut assessor = ValueAssessor::new(knowledge);

        let problem = DiscoveredProblem {
            id: "test_prob_2".to_string(),
            statement: "测试问题".to_string(),
            source: ProblemSource::ParadoxClustering {
                paradox_type: "语义矛盾".to_string(),
                occurrence_count: 10,
            },
            estimated_value: 0.5,
            estimated_difficulty: 0.5,
            priority_score: 0.5,
            related_nodes: vec![],
            discovered_at: Utc::now(),
        };

        let assessment = assessor.assess(&problem);

        // 高频矛盾紧迫性应该较高
        assert!(assessment.urgency > 0.5);
    }

    #[test]
    fn test_batch_assessment() {
        let knowledge = create_test_knowledge();
        let mut assessor = ValueAssessor::new(knowledge);

        let problems = vec![
            create_test_problem(),
            DiscoveredProblem {
                id: "test_prob_2".to_string(),
                statement: "测试问题2".to_string(),
                source: ProblemSource::UserRequested { user_input: "test".to_string() },
                estimated_value: 0.5,
                estimated_difficulty: 0.5,
                priority_score: 0.5,
                related_nodes: vec![],
                discovered_at: Utc::now(),
            },
        ];

        let assessments = assessor.assess_batch(&problems);
        assert_eq!(assessments.len(), 2);
    }

    #[test]
    fn test_difficulty_assessment() {
        let knowledge = create_test_knowledge();
        let mut assessor = ValueAssessor::new(knowledge);

        // 高相关节点数的问题
        let problem = DiscoveredProblem {
            id: "test_prob_complex".to_string(),
            statement: "复杂问题".to_string(),
            source: ProblemSource::MetaKnowledgeInduction {
                pattern: "pattern".to_string(),
                confidence: 0.8,
            },
            estimated_value: 0.5,
            estimated_difficulty: 0.5,
            priority_score: 0.5,
            related_nodes: (0..12).map(|i| format!("node_{}", i)).collect(),
            discovered_at: Utc::now(),
        };

        let assessment = assessor.assess(&problem);

        // 元知识归纳 + 高节点数 = 高难度
        assert!(assessment.difficulty > 0.6);
    }

    #[test]
    fn test_clear_cache() {
        let knowledge = create_test_knowledge();
        let mut assessor = ValueAssessor::new(knowledge);

        let problem = create_test_problem();
        let _ = assessor.assess(&problem);

        assessor.clear_cache();
        assert!(assessor.assessment_cache.is_empty());
    }

    #[test]
    fn test_custom_keywords() {
        let knowledge = create_test_knowledge();
        let mut assessor = ValueAssessor::new(knowledge);

        assessor.set_high_value_keywords(vec!["重要".to_string()]);
        assessor.set_low_value_keywords(vec!["忽略".to_string()]);

        let problem = DiscoveredProblem {
            id: "test_prob_custom".to_string(),
            statement: "这是一个重要问题".to_string(),
            source: ProblemSource::UserRequested { user_input: "test".to_string() },
            estimated_value: 0.5,
            estimated_difficulty: 0.5,
            priority_score: 0.5,
            related_nodes: vec![],
            discovered_at: Utc::now(),
        };

        let assessment = assessor.assess(&problem);
        assert!(assessment.impact > 0.5); // 包含"重要"
    }
}
