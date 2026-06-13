//! 问题池模块
//!
//! 在系统空闲时自动发现研究问题，通过三维天才裁决过滤低价值问题。
//!
//! 核心功能：
//! - 扫描知识边界，发现潜在研究问题
//! - 分析矛盾模式，识别重复出现的悖论
//! - 从元知识归纳研究问题
//! - 三维裁决过滤低价值问题
//!
//! 集成位置：IdleDetector::maybe_scan()

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Instant;
use serde::{Deserialize, Serialize};

use crate::knowledge::DualLabelEngine;
use crate::FactStore;
use crate::web_search::trinity_adjudicator::TrinityAdjudicator;

/// 发现的研究问题
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredProblem {
    /// 问题ID
    pub id: String,
    /// 问题标题
    pub title: String,
    /// 问题描述
    pub description: String,
    /// 问题来源
    pub source: ProblemSource,
    /// 相关实体ID列表
    pub related_entities: Vec<String>,
    /// 新颖性评分 (0.0-1.0)
    pub novelty_score: f32,
    /// 可行性评分 (0.0-1.0)
    pub feasibility_score: f32,
    /// 相关性评分 (0.0-1.0)
    pub relevance_score: f32,
    /// 综合价值评分 (0.0-1.0)
    pub value_score: f32,
    /// 三维裁决结果
    pub trinity_verdict: Option<TrinityVerdict>,
    /// 发现时间
    pub discovered_at: u64,
    /// 状态
    pub status: ProblemStatus,
}

/// 问题来源
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ProblemSource {
    /// 知识边界扫描
    KnowledgeBoundary {
        cluster_a: String,
        cluster_b: String,
        bridge_potential: f32,
    },
    /// 矛盾模式分析
    ParadoxPattern {
        pattern_id: String,
        occurrence_count: usize,
        example_instances: Vec<String>,
    },
    /// 元知识归纳
    MetaKnowledge {
        source_type: String,
        insight: String,
    },
    /// 主动性探索
    CuriosityDriven {
        vacuum_type: String,
        context: String,
    },
}

/// 三维裁决结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrinityVerdict {
    /// 黑塔意见
    pub black_tower: GeniusOpinion,
    /// 螺丝咕姆意见
    pub screwllum: GeniusOpinion,
    /// 拉蒂奥意见
    pub latio: GeniusOpinion,
    /// 最终决定
    pub approved: bool,
}

/// 天才意见
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeniusOpinion {
    /// 是否同意
    pub approve: bool,
    /// 理由
    pub reason: String,
    /// 信心度
    pub confidence: f32,
}

/// 问题状态
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ProblemStatus {
    /// 待审核
    Pending,
    /// 三维裁决通过
    Approved,
    /// 三维裁决拒绝
    Rejected,
    /// 已开始研究
    InProgress,
    /// 已解决
    Resolved,
    /// 已归档
    Archived,
}

/// 问题池
#[derive(Debug)]
pub struct ProblemPool {
    /// 问题列表
    problems: Vec<DiscoveredProblem>,
    /// 最大容量
    max_size: usize,
    /// 冷却时间（防止重复发现）
    cooldown: HashMap<String, Instant>,
    /// 问题ID计数器
    id_counter: u64,
}

impl ProblemPool {
    /// 创建新问题池
    pub fn new(max_size: usize) -> Self {
        Self {
            problems: Vec::new(),
            max_size,
            cooldown: HashMap::new(),
            id_counter: 0,
        }
    }

    /// 扫描知识边界，发现研究问题
    ///
    /// 复用 DualLabelEngine 检测孤岛群之间的潜在关联，生成研究问题
    pub fn scan_knowledge_boundaries(
        &mut self,
        knowledge: &FactStore,
        label_engine: &DualLabelEngine,
    ) -> Vec<DiscoveredProblem> {
        let mut new_problems = Vec::new();

        // 获取所有孤岛群
        let clusters = self.detect_island_clusters(knowledge);

        // 分析群之间的潜在关联
        for i in 0..clusters.len() {
            for j in (i + 1)..clusters.len() {
                let cluster_a = &clusters[i];
                let cluster_b = &clusters[j];

                // 计算桥接潜力
                let bridge_potential = self.calculate_bridge_potential(
                    cluster_a,
                    cluster_b,
                    knowledge,
                );

                if bridge_potential > 0.5 {
                    let problem_id = format!("boundary_{}_{}", cluster_a.id, cluster_b.id);

                    // 检查冷却时间
                    if self.is_on_cooldown(&problem_id) {
                        continue;
                    }

                    let problem = DiscoveredProblem {
                        id: problem_id.clone(),
                        title: format!("探索「{}」与「{}」之间的潜在关联",
                            cluster_a.label, cluster_b.label),
                        description: format!(
                            "发现两个知识孤岛群「{}」（{}个实体）和「{}」（{}个实体）之间可能存在关联，\
                             桥接潜力为 {:.1}%。研究这个问题可能揭示新的知识结构。",
                            cluster_a.label, cluster_a.entity_count,
                            cluster_b.label, cluster_b.entity_count,
                            bridge_potential * 100.0
                        ),
                        source: ProblemSource::KnowledgeBoundary {
                            cluster_a: cluster_a.id.clone(),
                            cluster_b: cluster_b.id.clone(),
                            bridge_potential,
                        },
                        related_entities: vec![cluster_a.id.clone(), cluster_b.id.clone()],
                        novelty_score: self.assess_novelty(&problem_id),
                        feasibility_score: self.assess_feasibility(bridge_potential),
                        relevance_score: self.assess_relevance(knowledge, &cluster_a.id, &cluster_b.id),
                        value_score: 0.0, // 稍后计算
                        trinity_verdict: None,
                        discovered_at: current_timestamp(),
                        status: ProblemStatus::Pending,
                    };

                    new_problems.push(problem);
                    self.set_cooldown(problem_id);
                }
            }
        }

        new_problems
    }

    /// 分析所知层中的矛盾标记，识别重复出现的矛盾模式
    pub fn cluster_paradoxes(
        &mut self,
        knowledge: &FactStore,
    ) -> Vec<DiscoveredProblem> {
        let mut new_problems = Vec::new();
        let mut pattern_counts: HashMap<String, Vec<String>> = HashMap::new();

        // 收集所有矛盾标记
        for (id, _content) in &knowledge.facts {
            if let Some(labels) = knowledge.fact_labels.get(id) {
                for label in labels {
                    if label.starts_with("矛盾:") || label.starts_with("paradox:") {
                        // 提取矛盾模式
                        let pattern = self.extract_paradox_pattern(label);
                        pattern_counts
                            .entry(pattern)
                            .or_default()
                            .push(id.clone());
                    }
                }
            }
        }

        // 分析重复出现的矛盾模式
        for (pattern, instances) in pattern_counts {
            if instances.len() >= 2 {
                let problem_id = format!("paradox_{}", self.simple_hash(&pattern));

                if self.is_on_cooldown(&problem_id) {
                    continue;
                }

                let example_instances: Vec<String> = instances.iter()
                    .take(3)
                    .cloned()
                    .collect();

                let problem = DiscoveredProblem {
                    id: problem_id.clone(),
                    title: format!("研究矛盾模式：「{}」", pattern),
                    description: format!(
                        "发现矛盾模式「{}」在 {} 个实体中重复出现。\
                         这可能指示系统性的认知冲突，值得深入研究。",
                        pattern,
                        instances.len()
                    ),
                    source: ProblemSource::ParadoxPattern {
                        pattern_id: pattern.clone(),
                        occurrence_count: instances.len(),
                        example_instances,
                    },
                    related_entities: instances,
                    novelty_score: 0.8, // 矛盾模式通常具有较高新颖性
                    feasibility_score: 0.6,
                    relevance_score: 0.7,
                    value_score: 0.0,
                    trinity_verdict: None,
                    discovered_at: current_timestamp(),
                    status: ProblemStatus::Pending,
                };

                new_problems.push(problem);
                self.set_cooldown(problem_id);
            }
        }

        new_problems
    }

    /// 从标签进化和策略成功记录中归纳研究问题
    pub fn induce_from_meta_knowledge(
        &mut self,
        knowledge: &FactStore,
        strategy_records: &[StrategyExecutionRecord],
    ) -> Vec<DiscoveredProblem> {
        let mut new_problems = Vec::new();

        // 分析策略成功模式
        let mut success_patterns: HashMap<String, usize> = HashMap::new();
        let mut failure_patterns: HashMap<String, usize> = HashMap::new();

        for record in strategy_records {
            if record.success {
                *success_patterns.entry(record.strategy_name.clone()).or_default() += 1;
            } else {
                *failure_patterns.entry(record.strategy_name.clone()).or_default() += 1;
            }
        }

        // 识别高失败率的策略
        for (strategy, fail_count) in &failure_patterns {
            let success_count = success_patterns.get(strategy).copied().unwrap_or(0);
            let total = fail_count + success_count;

            if total >= 3 && *fail_count as f32 / total as f32 > 0.5 {
                let problem_id = format!("meta_strategy_{}", self.simple_hash(strategy));

                if self.is_on_cooldown(&problem_id) {
                    continue;
                }

                let problem = DiscoveredProblem {
                    id: problem_id.clone(),
                    title: format!("优化策略「{}」的执行效果", strategy),
                    description: format!(
                        "策略「{}」的成功率仅为 {:.1}%（{}次成功，{}次失败）。\
                         需要分析失败原因并优化策略参数或适用条件。",
                        strategy,
                        success_count as f32 / total as f32 * 100.0,
                        success_count,
                        fail_count
                    ),
                    source: ProblemSource::MetaKnowledge {
                        source_type: "strategy_performance".to_string(),
                        insight: format!("策略失败率过高: {:.1}%", *fail_count as f32 / total as f32 * 100.0),
                    },
                    related_entities: vec![],
                    novelty_score: 0.5,
                    feasibility_score: 0.8, // 优化策略通常可行
                    relevance_score: 0.9, // 高相关性
                    value_score: 0.0,
                    trinity_verdict: None,
                    discovered_at: current_timestamp(),
                    status: ProblemStatus::Pending,
                };

                new_problems.push(problem);
                self.set_cooldown(problem_id);
            }
        }

        // 分析标签进化模式
        let label_evolution = self.analyze_label_evolution(knowledge);
        for evolution in label_evolution {
            let problem_id = format!("meta_label_{}", self.simple_hash(&evolution.pattern));

            if self.is_on_cooldown(&problem_id) {
                continue;
            }

            let problem = DiscoveredProblem {
                id: problem_id.clone(),
                title: format!("研究标签进化模式：「{}」", evolution.pattern),
                description: evolution.description,
                source: ProblemSource::MetaKnowledge {
                    source_type: "label_evolution".to_string(),
                    insight: evolution.pattern,
                },
                related_entities: evolution.entities,
                novelty_score: 0.6,
                feasibility_score: 0.7,
                relevance_score: 0.8,
                value_score: 0.0,
                trinity_verdict: None,
                discovered_at: current_timestamp(),
                status: ProblemStatus::Pending,
            };

            new_problems.push(problem);
            self.set_cooldown(problem_id);
        }

        new_problems
    }

    /// 综合评估问题价值
    pub fn assess_value(&self, problem: &mut DiscoveredProblem) -> f32 {
        // 加权综合评分
        let value = problem.novelty_score * 0.3
            + problem.feasibility_score * 0.3
            + problem.relevance_score * 0.4;

        problem.value_score = value;
        value
    }

    /// 提交三维天才裁决
    pub fn submit_to_trinity(
        &mut self,
        problem: &mut DiscoveredProblem,
        adjudicator: &mut TrinityAdjudicator,
    ) -> bool {
        // 构建裁决请求
        let verdict = adjudicator.adjudicate_research_problem(
            &problem.title,
            problem.novelty_score,
            problem.feasibility_score,
            problem.relevance_score,
        );

        let approved = verdict.final_approve;

        problem.trinity_verdict = Some(TrinityVerdict {
            black_tower: GeniusOpinion {
                approve: verdict.black_tower.approve,
                reason: verdict.black_tower.reason.clone(),
                confidence: verdict.black_tower.confidence,
            },
            screwllum: GeniusOpinion {
                approve: verdict.screwllum.approve,
                reason: verdict.screwllum.reason.clone(),
                confidence: verdict.screwllum.confidence,
            },
            latio: GeniusOpinion {
                approve: verdict.latio.approve,
                reason: verdict.latio.reason.clone(),
                confidence: verdict.latio.confidence,
            },
            approved,
        });

        problem.status = if approved {
            ProblemStatus::Approved
        } else {
            ProblemStatus::Rejected
        };

        approved
    }

    /// 添加问题到池中
    pub fn add_problem(&mut self, problem: DiscoveredProblem) {
        if self.problems.len() >= self.max_size {
            // 移除最低价值的已解决问题
            self.evict_low_value();
        }

        self.problems.push(problem);
        self.id_counter += 1;
    }

    /// 获取所有待处理问题（按优先级排序）
    pub fn get_pending_problems(&self) -> Vec<&DiscoveredProblem> {
        let mut pending: Vec<_> = self.problems.iter()
            .filter(|p| p.status == ProblemStatus::Pending || p.status == ProblemStatus::Approved)
            .collect();

        pending.sort_by(|a, b| {
            b.value_score.partial_cmp(&a.value_score).unwrap_or(std::cmp::Ordering::Equal)
        });

        pending
    }

    /// 获取问题数量
    pub fn len(&self) -> usize {
        self.problems.len()
    }

    /// 检查是否为空
    pub fn is_empty(&self) -> bool {
        self.problems.is_empty()
    }

    /// 清理已过期的问题
    pub fn cleanup_expired(&mut self, max_age_hours: u64) -> usize {
        let current_time = current_timestamp();
        let max_age_seconds = max_age_hours * 3600;

        let before = self.problems.len();
        self.problems.retain(|p| {
            current_time - p.discovered_at < max_age_seconds
                || p.status == ProblemStatus::InProgress
        });

        before - self.problems.len()
    }

    // ===== 私有辅助方法 =====

    /// 检测孤岛群
    fn detect_island_clusters(&self, knowledge: &FactStore) -> Vec<IslandCluster> {
        let mut clusters: HashMap<String, IslandCluster> = HashMap::new();

        // 分析知识库中的孤立实体
        for (id, _content) in &knowledge.facts {
            // 检查是否为孤立实体（没有或很少有连接）
            let connection_count = knowledge.knowledge_edges.get(id)
                .map(|e| e.len())
                .unwrap_or(0)
                + knowledge.relations.get(id)
                    .map(|r| r.len())
                    .unwrap_or(0);

            if connection_count <= 2 {
                // 尝试归入现有群
                let mut assigned = false;
                if let Some(labels) = knowledge.fact_labels.get(id) {
                    for label in labels {
                        if let Some(cluster) = clusters.get_mut(label) {
                            cluster.entity_count += 1;
                            cluster.entities.push(id.clone());
                            assigned = true;
                            break;
                        }
                    }
                }

                // 创建新群
                if !assigned {
                    if let Some(labels) = knowledge.fact_labels.get(id) {
                        if let Some(first_label) = labels.first() {
                            clusters.insert(first_label.clone(), IslandCluster {
                                id: format!("cluster_{}", self.simple_hash(first_label)),
                                label: first_label.clone(),
                                entity_count: 1,
                                entities: vec![id.clone()],
                            });
                        }
                    }
                }
            }
        }

        clusters.into_values().filter(|c| c.entity_count >= 2).collect()
    }

    /// 计算桥接潜力
    fn calculate_bridge_potential(
        &self,
        cluster_a: &IslandCluster,
        cluster_b: &IslandCluster,
        _knowledge: &FactStore,
    ) -> f32 {
        // 基于标签相似度计算桥接潜力
        let label_similarity = self.calculate_label_similarity(&cluster_a.label, &cluster_b.label);

        // 基于实体数量加权
        let size_weight = ((cluster_a.entity_count + cluster_b.entity_count) as f32).ln() / 10.0;

        (label_similarity + size_weight).min(1.0)
    }

    /// 计算标签相似度
    fn calculate_label_similarity(&self, label_a: &str, label_b: &str) -> f32 {
        // 简单的字面相似度
        let words_a: HashSet<char> = label_a.chars().collect();
        let words_b: HashSet<char> = label_b.chars().collect();

        let intersection = words_a.intersection(&words_b).count();
        let union = words_a.union(&words_b).count();

        if union == 0 {
            0.0
        } else {
            intersection as f32 / union as f32
        }
    }

    /// 评估新颖性
    fn assess_novelty(&self, problem_id: &str) -> f32 {
        // 基于历史问题评估新颖性
        let similar_count = self.problems.iter()
            .filter(|p| p.id.contains(problem_id) || problem_id.contains(&p.id))
            .count();

        1.0 / (1.0 + similar_count as f32)
    }

    /// 评估可行性
    fn assess_feasibility(&self, bridge_potential: f32) -> f32 {
        // 桥接潜力越高，可行性越高
        bridge_potential * 0.8 + 0.2
    }

    /// 评估相关性
    fn assess_relevance(&self, knowledge: &FactStore, cluster_a_id: &str, cluster_b_id: &str) -> f32 {
        // 基于知识库中的实体活跃度评估相关性
        let entity_count = knowledge.facts.len();
        let relevance = (entity_count as f32).ln() / 20.0;

        relevance.min(1.0)
    }

    /// 提取矛盾模式
    fn extract_paradox_pattern(&self, label: &str) -> String {
        // 提取矛盾的核心模式
        if label.starts_with("矛盾:") {
            label.strip_prefix("矛盾:").unwrap_or(label).to_string()
        } else if label.starts_with("paradox:") {
            label.strip_prefix("parox:").unwrap_or(label).to_string()
        } else {
            label.to_string()
        }
    }

    /// 分析标签进化模式
    fn analyze_label_evolution(&self, knowledge: &FactStore) -> Vec<LabelEvolution> {
        let mut evolutions = Vec::new();

        // 分析标签变化历史（简化版）
        let mut label_counts: HashMap<String, usize> = HashMap::new();
        for (_id, _content) in &knowledge.facts {
            if let Some(labels) = knowledge.fact_labels.get(_id) {
                for label in labels {
                    *label_counts.entry(label.clone()).or_default() += 1;
                }
            }
        }

        // 识别高频标签作为进化模式
        for (label, count) in label_counts {
            if count >= 5 {
                evolutions.push(LabelEvolution {
                    pattern: format!("高频标签: {}", label),
                    description: format!(
                        "标签「{}」出现 {} 次，可能指示重要的知识聚类方向",
                        label, count
                    ),
                    entities: vec![],
                });
            }
        }

        evolutions
    }

    /// 检查冷却状态
    fn is_on_cooldown(&self, problem_id: &str) -> bool {
        if let Some(&last_time) = self.cooldown.get(problem_id) {
            last_time.elapsed().as_secs() < 3600 // 1小时冷却
        } else {
            false
        }
    }

    /// 设置冷却时间
    fn set_cooldown(&mut self, problem_id: String) {
        self.cooldown.insert(problem_id, Instant::now());
    }

    /// 简单哈希
    fn simple_hash(&self, s: &str) -> u64 {
        let mut hash: u64 = 0;
        for c in s.chars() {
            hash = hash.wrapping_mul(31).wrapping_add(c as u64);
        }
        hash
    }

    /// 移除低价值问题
    fn evict_low_value(&mut self) {
        // 移除最低价值的已解决问题
        if let Some(min_idx) = self.problems.iter()
            .enumerate()
            .filter(|(_, p)| p.status == ProblemStatus::Resolved || p.status == ProblemStatus::Rejected)
            .min_by(|(_, a), (_, b)| a.value_score.partial_cmp(&b.value_score).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(i, _)| i)
        {
            self.problems.remove(min_idx);
        } else {
            // 如果没有已解决/拒绝的问题，移除最低价值的待处理问题
            if let Some(min_idx) = self.problems.iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| a.value_score.partial_cmp(&b.value_score).unwrap_or(std::cmp::Ordering::Equal))
                .map(|(i, _)| i)
            {
                self.problems.remove(min_idx);
            }
        }
    }
}

impl Default for ProblemPool {
    fn default() -> Self {
        Self::new(100)
    }
}

/// 孤岛群
#[derive(Debug, Clone)]
struct IslandCluster {
    id: String,
    label: String,
    entity_count: usize,
    entities: Vec<String>,
}

/// 标签进化模式
#[derive(Debug, Clone)]
struct LabelEvolution {
    pattern: String,
    description: String,
    entities: Vec<String>,
}

/// 策略执行记录（简化版，用于归纳）
#[derive(Debug, Clone)]
pub struct StrategyExecutionRecord {
    pub strategy_name: String,
    pub success: bool,
    pub timestamp: u64,
}

/// 获取当前时间戳
fn current_timestamp() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

// ===== 三维裁决扩展 =====

impl TrinityAdjudicator {
    /// 裁决研究问题
    pub fn adjudicate_research_problem(
        &mut self,
        title: &str,
        novelty: f32,
        feasibility: f32,
        relevance: f32,
    ) -> ResearchProblemVerdict {
        // 黑塔：关注新颖性和潜在突破
        let black_tower_approve = novelty > 0.3;
        let black_tower_reason = if black_tower_approve {
            format!("新颖性 {:.1}% 符合创新要求", novelty * 100.0)
        } else {
            format!("新颖性 {:.1}% 过低，缺乏突破潜力", novelty * 100.0)
        };

        // 螺丝咕姆：关注可行性
        let screwllum_approve = feasibility > 0.4;
        let screwllum_reason = if screwllum_approve {
            format!("可行性 {:.1}% 在安全范围内", feasibility * 100.0)
        } else {
            format!("可行性 {:.1}% 过低，存在执行风险", feasibility * 100.0)
        };

        // 拉蒂奥：关注综合价值
        let combined_score = novelty * 0.3 + feasibility * 0.3 + relevance * 0.4;
        let latio_approve = combined_score > 0.5;
        let latio_reason = if latio_approve {
            format!("综合价值 {:.1}% 达到投入标准", combined_score * 100.0)
        } else {
            format!("综合价值 {:.1}% 不值得投入资源", combined_score * 100.0)
        };

        let final_approve = black_tower_approve && screwllum_approve && latio_approve;

        ResearchProblemVerdict {
            black_tower: GeniusOpinionView {
                approve: black_tower_approve,
                reason: black_tower_reason,
                confidence: novelty,
            },
            screwllum: GeniusOpinionView {
                approve: screwllum_approve,
                reason: screwllum_reason,
                confidence: feasibility,
            },
            latio: GeniusOpinionView {
                approve: latio_approve,
                reason: latio_reason,
                confidence: combined_score,
            },
            final_approve,
        }
    }
}

/// 研究问题裁决结果
#[derive(Debug, Clone)]
pub struct ResearchProblemVerdict {
    pub black_tower: GeniusOpinionView,
    pub screwllum: GeniusOpinionView,
    pub latio: GeniusOpinionView,
    pub final_approve: bool,
}

/// 天才意见视图
#[derive(Debug, Clone)]
pub struct GeniusOpinionView {
    pub approve: bool,
    pub reason: String,
    pub confidence: f32,
}

// ===== 测试模块 =====

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_problem_pool_creation() {
        let pool = ProblemPool::new(50);
        assert_eq!(pool.max_size, 50);
        assert!(pool.is_empty());
    }

    #[test]
    fn test_discovered_problem_creation() {
        let problem = DiscoveredProblem {
            id: "test_1".to_string(),
            title: "测试问题".to_string(),
            description: "这是一个测试问题".to_string(),
            source: ProblemSource::CuriosityDriven {
                vacuum_type: "knowledge_gap".to_string(),
                context: "测试上下文".to_string(),
            },
            related_entities: vec![],
            novelty_score: 0.8,
            feasibility_score: 0.7,
            relevance_score: 0.6,
            value_score: 0.0,
            trinity_verdict: None,
            discovered_at: current_timestamp(),
            status: ProblemStatus::Pending,
        };

        assert_eq!(problem.id, "test_1");
        assert_eq!(problem.status, ProblemStatus::Pending);
    }

    #[test]
    fn test_assess_value() {
        let mut pool = ProblemPool::new(100);
        let mut problem = DiscoveredProblem {
            id: "test_1".to_string(),
            title: "测试".to_string(),
            description: "测试".to_string(),
            source: ProblemSource::CuriosityDriven {
                vacuum_type: "test".to_string(),
                context: "test".to_string(),
            },
            related_entities: vec![],
            novelty_score: 0.8,
            feasibility_score: 0.7,
            relevance_score: 0.6,
            value_score: 0.0,
            trinity_verdict: None,
            discovered_at: current_timestamp(),
            status: ProblemStatus::Pending,
        };

        let value = pool.assess_value(&mut problem);

        // 价值应该是加权平均
        let expected = 0.8 * 0.3 + 0.7 * 0.3 + 0.6 * 0.4;
        assert!((value - expected).abs() < 0.001);
        assert!((problem.value_score - expected).abs() < 0.001);
    }

    #[test]
    fn test_add_problem() {
        let mut pool = ProblemPool::new(100);
        let problem = DiscoveredProblem {
            id: "test_1".to_string(),
            title: "测试".to_string(),
            description: "测试".to_string(),
            source: ProblemSource::CuriosityDriven {
                vacuum_type: "test".to_string(),
                context: "test".to_string(),
            },
            related_entities: vec![],
            novelty_score: 0.8,
            feasibility_score: 0.7,
            relevance_score: 0.6,
            value_score: 0.7,
            trinity_verdict: None,
            discovered_at: current_timestamp(),
            status: ProblemStatus::Pending,
        };

        pool.add_problem(problem);
        assert_eq!(pool.len(), 1);
    }

    #[test]
    fn test_max_size_eviction() {
        let mut pool = ProblemPool::new(3);

        for i in 0..5 {
            let problem = DiscoveredProblem {
                id: format!("test_{}", i),
                title: format!("测试{}", i),
                description: "测试".to_string(),
                source: ProblemSource::CuriosityDriven {
                    vacuum_type: "test".to_string(),
                    context: "test".to_string(),
                },
                related_entities: vec![],
                novelty_score: 0.5 + i as f32 * 0.1,
                feasibility_score: 0.5,
                relevance_score: 0.5,
                value_score: 0.5 + i as f32 * 0.1,
                trinity_verdict: None,
                discovered_at: current_timestamp(),
                status: ProblemStatus::Pending,
            };
            pool.add_problem(problem);
        }

        // 池应该不超过最大容量
        assert!(pool.len() <= 3);
    }

    #[test]
    fn test_get_pending_problems_sorted() {
        let mut pool = ProblemPool::new(100);

        // 添加不同价值的问题
        for i in 0..3 {
            let mut problem = DiscoveredProblem {
                id: format!("test_{}", i),
                title: format!("测试{}", i),
                description: "测试".to_string(),
                source: ProblemSource::CuriosityDriven {
                    vacuum_type: "test".to_string(),
                    context: "test".to_string(),
                },
                related_entities: vec![],
                novelty_score: 0.5,
                feasibility_score: 0.5,
                relevance_score: 0.5,
                value_score: 0.3 + i as f32 * 0.3, // 0.3, 0.6, 0.9
                trinity_verdict: None,
                discovered_at: current_timestamp(),
                status: ProblemStatus::Pending,
            };
            pool.add_problem(problem);
        }

        let pending = pool.get_pending_problems();
        assert_eq!(pending.len(), 3);

        // 应该按价值降序排列
        assert!(pending[0].value_score >= pending[1].value_score);
        assert!(pending[1].value_score >= pending[2].value_score);
    }

    #[test]
    fn test_trinity_adjudication() {
        let mut pool = ProblemPool::new(100);
        let mut adjudicator = TrinityAdjudicator::new(5);

        let mut problem = DiscoveredProblem {
            id: "test_high_value".to_string(),
            title: "高价值研究问题".to_string(),
            description: "测试".to_string(),
            source: ProblemSource::CuriosityDriven {
                vacuum_type: "test".to_string(),
                context: "test".to_string(),
            },
            related_entities: vec![],
            novelty_score: 0.8,
            feasibility_score: 0.8,
            relevance_score: 0.8,
            value_score: 0.8,
            trinity_verdict: None,
            discovered_at: current_timestamp(),
            status: ProblemStatus::Pending,
        };

        let approved = pool.submit_to_trinity(&mut problem, &mut adjudicator);

        // 高价值问题应该被批准
        assert!(approved);
        assert!(problem.trinity_verdict.is_some());
        assert_eq!(problem.status, ProblemStatus::Approved);
    }

    #[test]
    fn test_trinity_rejection() {
        let mut pool = ProblemPool::new(100);
        let mut adjudicator = TrinityAdjudicator::new(5);

        let mut problem = DiscoveredProblem {
            id: "test_low_value".to_string(),
            title: "低价值研究问题".to_string(),
            description: "测试".to_string(),
            source: ProblemSource::CuriosityDriven {
                vacuum_type: "test".to_string(),
                context: "test".to_string(),
            },
            related_entities: vec![],
            novelty_score: 0.1, // 低新颖性
            feasibility_score: 0.2, // 低可行性
            relevance_score: 0.2, // 低相关性
            value_score: 0.17,
            trinity_verdict: None,
            discovered_at: current_timestamp(),
            status: ProblemStatus::Pending,
        };

        let approved = pool.submit_to_trinity(&mut problem, &mut adjudicator);

        // 低价值问题应该被拒绝
        assert!(!approved);
        assert_eq!(problem.status, ProblemStatus::Rejected);
    }

    #[test]
    fn test_cooldown() {
        let mut pool = ProblemPool::new(100);

        // 第一次应该不被冷却
        assert!(!pool.is_on_cooldown("test_problem"));

        // 设置冷却
        pool.set_cooldown("test_problem".to_string());

        // 现在应该在冷却中
        assert!(pool.is_on_cooldown("test_problem"));
    }

    #[test]
    fn test_extract_paradox_pattern() {
        let pool = ProblemPool::new(100);

        let pattern = pool.extract_paradox_pattern("矛盾:因果关系不明确");
        assert_eq!(pattern, "因果关系不明确");

        let pattern2 = pool.extract_paradox_pattern("普通标签");
        assert_eq!(pattern2, "普通标签");
    }

    #[test]
    fn test_simple_hash() {
        let pool = ProblemPool::new(100);

        let hash1 = pool.simple_hash("test_string");
        let hash2 = pool.simple_hash("test_string");
        let hash3 = pool.simple_hash("different_string");

        // 相同字符串应该产生相同哈希
        assert_eq!(hash1, hash2);
        // 不同字符串应该产生不同哈希
        assert_ne!(hash1, hash3);
    }
}
