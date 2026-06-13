//! 推理模式归纳模块
//!
//! 从匿名化记录中归纳推理元知识

use super::miner::{AnonymizedRecord, Outcome};
use crate::probe::parser_generator::FactStore;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 推理元知识
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaKnowledge {
    /// 适用条件
    pub condition: String,
    /// 推荐策略
    pub strategy: String,
    /// 置信度
    pub confidence: f32,
    /// 来源批次
    pub source_batch: String,
}

impl MetaKnowledge {
    /// 创建新的元知识
    pub fn new(condition: String, strategy: String, confidence: f32) -> Self {
        Self {
            condition,
            strategy,
            confidence,
            source_batch: format!("经验矿场-{}", chrono::Utc::now().format("%Y%m%d")),
        }
    }
}

/// 从匿名化记录中归纳推理元知识
///
/// # 参数
/// - `records`: 匿名化的推理记录
/// - `knowledge`: 所知层引用（用于参考现有知识）
///
/// # 返回
/// - 归纳出的元知识列表
pub async fn induce_patterns(
    records: &[AnonymizedRecord],
    _knowledge: &FactStore,
) -> Result<Vec<MetaKnowledge>, super::ExperienceError> {
    if records.is_empty() {
        return Ok(Vec::new());
    }

    let mut meta_knowledge = Vec::new();

    // 按问题特征分组
    let feature_groups = group_by_features(records);

    // 分析每种特征组合的成功模式
    for (features, group_records) in feature_groups {
        let success_rate = calculate_success_rate(&group_records);

        // 只有成功率超过阈值的模式才值得提取
        if success_rate < 0.5 {
            continue;
        }

        // 分析成功的记录
        let successful_records: Vec<_> = group_records
            .iter()
            .filter(|r| r.outcome == Outcome::Success)
            .copied()
            .collect();

        if successful_records.is_empty() {
            continue;
        }

        // 提取成功模式
        if let Some(pattern) = extract_success_pattern(&features, &successful_records) {
            meta_knowledge.push(pattern);
        }
    }

    // 提取通用规则
    let general_rules = extract_general_rules(records);
    meta_knowledge.extend(general_rules);

    // 按置信度排序
    meta_knowledge.sort_by(|a, b| {
        b.confidence
            .partial_cmp(&a.confidence)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    // 限制数量
    meta_knowledge.truncate(20);

    println!("[模式归纳] 提取了 {} 条元知识", meta_knowledge.len());

    Ok(meta_knowledge)
}

/// 按问题特征分组
fn group_by_features(
    records: &[AnonymizedRecord],
) -> std::collections::HashMap<String, Vec<&AnonymizedRecord>> {
    let mut groups = std::collections::HashMap::new();

    for record in records {
        let key = record.problem_features.join(",");
        groups.entry(key).or_insert_with(Vec::new).push(record);
    }

    groups
}

/// 计算成功率
fn calculate_success_rate(records: &[&AnonymizedRecord]) -> f32 {
    if records.is_empty() {
        return 0.0;
    }

    let success_count = records
        .iter()
        .filter(|r| r.outcome == Outcome::Success)
        .count();

    success_count as f32 / records.len() as f32
}

/// 提取成功模式
fn extract_success_pattern(features: &str, records: &[&AnonymizedRecord]) -> Option<MetaKnowledge> {
    if records.is_empty() {
        return None;
    }

    // 分析路径拓扑特征
    let avg_depth = records
        .iter()
        .map(|r| r.path_topology.max_depth)
        .sum::<usize>() as f32
        / records.len() as f32;

    let avg_branching = records
        .iter()
        .map(|r| r.path_topology.branching_factors.iter().sum::<usize>())
        .sum::<usize>() as f32
        / records.len() as f32;

    // 根据特征生成策略
    let (condition, strategy) = if features.contains("causal_chain") {
        if avg_depth > 3.0 {
            (
                "当问题涉及多步因果链时".to_string(),
                "优先使用并行探索，分支数=3，以避免单一路径陷入局部最优".to_string(),
            )
        } else {
            (
                "当问题涉及简单因果时".to_string(),
                "使用线性推理，选择最高置信度路径".to_string(),
            )
        }
    } else if features.contains("paradox") {
        (
            "当遇到悖论或矛盾时".to_string(),
            "先检查所知层是否存在过时事实，然后使用类比推理寻找替代解释".to_string(),
        )
    } else if features.contains("analogy") {
        (
            "当需要类比推理时".to_string(),
            "寻找结构相似的历史案例，置信度按相似度加权".to_string(),
        )
    } else if features.contains("parallel_exploration") && avg_branching > 2.0 {
        (
            "当并行探索效果良好时".to_string(),
            "保持并行策略，分支数根据深度动态调整（深度越大分支越多）".to_string(),
        )
    } else if avg_depth > 5.0 {
        (
            "当推理深度较大时".to_string(),
            "考虑提前剪枝低置信度分支，避免计算资源浪费".to_string(),
        )
    } else {
        return None;
    };

    // 计算置信度
    let confidence = calculate_confidence(records);

    Some(MetaKnowledge::new(condition, strategy, confidence))
}

/// 提取通用规则
fn extract_general_rules(records: &[AnonymizedRecord]) -> Vec<MetaKnowledge> {
    let mut rules = Vec::new();

    // 分析边类型使用情况
    let mut deduction_success = 0;
    let mut deduction_total = 0;
    let mut induction_success = 0;
    let mut induction_total = 0;
    let mut analogy_success = 0;
    let mut analogy_total = 0;

    for record in records {
        let dist = &record.path_topology.edge_type_distribution;
        let is_success = record.outcome == Outcome::Success;

        if dist.deduction_count > 0 {
            deduction_total += 1;
            if is_success {
                deduction_success += 1;
            }
        }
        if dist.induction_count > 0 {
            induction_total += 1;
            if is_success {
                induction_success += 1;
            }
        }
        if dist.analogy_count > 0 {
            analogy_total += 1;
            if is_success {
                analogy_success += 1;
            }
        }
    }

    // 演绎推理规则
    if deduction_total > 3 {
        let rate = deduction_success as f32 / deduction_total as f32;
        if rate > 0.7 {
            rules.push(MetaKnowledge::new(
                "当有明确的前提-结论关系时".to_string(),
                "优先使用演绎推理，置信度传递更可靠".to_string(),
                rate,
            ));
        }
    }

    // 归纳推理规则
    if induction_total > 3 {
        let rate = induction_success as f32 / induction_total as f32;
        if rate > 0.6 {
            rules.push(MetaKnowledge::new(
                "当需要从实例中提取规律时".to_string(),
                "使用归纳推理，但注意样本偏差风险".to_string(),
                rate,
            ));
        }
    }

    // 类比推理规则
    if analogy_total > 3 {
        let rate = analogy_success as f32 / analogy_total as f32;
        rules.push(MetaKnowledge::new(
            "当缺乏直接证据时".to_string(),
            "可尝试类比推理，但需验证结构相似性".to_string(),
            rate * 0.8, // 类比置信度降低
        ));
    }

    // 深度规则
    let avg_depth = records
        .iter()
        .map(|r| r.path_topology.max_depth)
        .sum::<usize>() as f32
        / records.len() as f32;

    if avg_depth > 5.0 {
        rules.push(MetaKnowledge::new(
            "当推理路径普遍较长时".to_string(),
            "考虑引入中间检查点，避免无效探索".to_string(),
            0.7,
        ));
    }

    rules
}

/// 计算元知识置信度
fn calculate_confidence(records: &[&AnonymizedRecord]) -> f32 {
    let success_rate = calculate_success_rate(records);
    let sample_size_factor = (records.len() as f32 / 10.0).min(1.0);

    success_rate * sample_size_factor
}

#[cfg(test)]
mod tests {
    use super::super::miner::{EdgeTypeDistribution, PathTopology};
    use super::*;

    fn create_test_record(outcome: Outcome, features: Vec<&str>) -> AnonymizedRecord {
        AnonymizedRecord {
            problem_features: features.iter().map(|s| s.to_string()).collect(),
            path_topology: PathTopology {
                node_count: 5,
                edge_count: 4,
                max_depth: 3,
                branching_factors: vec![1, 2],
                edge_type_distribution: EdgeTypeDistribution {
                    deduction_count: 3,
                    induction_count: 1,
                    analogy_count: 0,
                    question_count: 0,
                },
            },
            outcome,
            source_file: None,
        }
    }

    #[tokio::test]
    async fn test_induce_patterns_empty() {
        let knowledge = std::sync::RwLock::new(FactStore::default());
        let records: Vec<AnonymizedRecord> = vec![];
        let knowledge_read = knowledge.read().unwrap();
        let result = induce_patterns(&records, &*knowledge_read).await.unwrap();
        assert!(result.is_empty());
    }

    #[tokio::test]
    async fn test_induce_patterns_with_records() {
        let knowledge = std::sync::RwLock::new(FactStore::default());

        let records = vec![
            create_test_record(Outcome::Success, vec!["causal_chain"]),
            create_test_record(Outcome::Success, vec!["causal_chain"]),
            create_test_record(Outcome::PartialSuccess, vec!["causal_chain"]),
        ];

        let knowledge_read = knowledge.read().unwrap();
        let result = induce_patterns(&records, &*knowledge_read).await.unwrap();
        assert!(!result.is_empty());
    }

    #[test]
    fn test_meta_knowledge_creation() {
        let meta = MetaKnowledge::new("测试条件".to_string(), "测试策略".to_string(), 0.8);

        assert_eq!(meta.condition, "测试条件");
        assert_eq!(meta.strategy, "测试策略");
        assert_eq!(meta.confidence, 0.8);
    }

    #[test]
    fn test_calculate_success_rate() {
        let r1 = create_test_record(Outcome::Success, vec!["test"]);
        let r2 = create_test_record(Outcome::Success, vec!["test"]);
        let r3 = create_test_record(Outcome::Failure, vec!["test"]);
        let records = vec![&r1, &r2, &r3];

        let rate = calculate_success_rate(&records);
        assert!((rate - 0.666).abs() < 0.01);
    }
}
