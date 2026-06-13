//! 经验矿场集成模块
//!
//! 将推理元知识写入所知层，并在推理画布初始化时注入元知识
//!
//! 闭环架构（第三级）：
//! - 元知识与推理涉及的认知素建立 InferredFrom 关联边
//! - 追溯推理来源，形成知识溯源链

use super::pattern::MetaKnowledge;
use crate::probe::parser_generator::{FactStore, KnowledgeEdge};
use std::sync::{Arc, RwLock};

/// 推理上下文：记录推理过程中涉及的认知素
#[derive(Debug, Clone, Default)]
pub struct InferenceContext {
    /// 涉及的事实ID列表
    pub involved_fact_ids: Vec<String>,
    /// 推理路径描述
    pub inference_path: String,
}

/// 将推理元知识写入所知层（带闭环关联）
///
/// # 参数
/// - `meta_knowledge`: 元知识列表
/// - `knowledge`: 所知层可变引用
/// - `inference_context`: 推理上下文（可选）
///
/// # 返回
/// - 成功注入的数量
pub async fn inject_meta_knowledge(
    meta_knowledge: &[MetaKnowledge],
    knowledge: &Arc<RwLock<FactStore>>,
    inference_context: Option<&InferenceContext>,
) -> Result<usize, super::ExperienceError> {
    if meta_knowledge.is_empty() {
        return Ok(0);
    }

    let mut knowledge_ref = knowledge.write().unwrap();
    let mut injected_count = 0;

    for meta in meta_knowledge {
        // 创建认知素格式的元知识
        let cogni_id = format!(
            "meta_{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        );

        // 构建认知素内容
        let content = format!(
            "推理元知识: 当{}时，{}。置信度: {:.2}。来源: {}",
            meta.condition, meta.strategy, meta.confidence, meta.source_batch
        );

        // 存入所知层（使用带闭环的 add_fact）
        knowledge_ref.add_fact(cogni_id.clone(), content.clone(), vec![]);

        // [闭环] 建立 InferredFrom 关联边
        if let Some(ctx) = inference_context {
            for involved_id in &ctx.involved_fact_ids {
                knowledge_ref.add_knowledge_edge(
                    cogni_id.clone(),
                    KnowledgeEdge::InferredFrom,
                    involved_id.clone(),
                );
                println!("[闭环] 元知识 {} InferredFrom {}", cogni_id, involved_id);
            }
        }

        println!(
            "[经验矿场] 注入元知识: {}",
            content.chars().take(80).collect::<String>()
        );
        injected_count += 1;
    }

    println!("[经验矿场] 成功注入 {} 条元知识到所知层", injected_count);

    Ok(injected_count)
}

/// 推理元知识查询器
///
/// 在推理画布初始化时，查询适用的元知识作为启发式公理
pub struct MetaKnowledgeQuery {
    /// 所知层引用
    knowledge: Arc<FactStore>,
}

impl MetaKnowledgeQuery {
    /// 创建新的查询器
    pub fn new(knowledge: Arc<FactStore>) -> Self {
        Self { knowledge }
    }

    /// 查询适用于特定问题类型的元知识
    ///
    /// # 参数
    /// - `problem_features`: 问题特征列表
    ///
    /// # 返回
    /// - 匹配的元知识列表（按置信度排序）
    pub fn query_applicable(&self, problem_features: &[&str]) -> Vec<MetaKnowledge> {
        let mut applicable = Vec::new();

        // 遍历所知层中的元知识
        // 检查条件是否匹配问题特征
        for feature in problem_features {
            // 从所知层搜索相关元知识
            let results = self.knowledge.search(&["推理元知识", feature]);

            for (_id, content) in results {
                // 解析元知识
                if let Some(meta) = self.parse_meta_knowledge(&content) {
                    // 检查条件是否匹配
                    if self.matches_features(&meta.condition, problem_features) {
                        applicable.push(meta);
                    }
                }
            }
        }

        // 按置信度排序
        applicable.sort_by(|a, b| {
            b.confidence
                .partial_cmp(&a.confidence)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        applicable
    }

    /// 解析元知识内容
    fn parse_meta_knowledge(&self, content: &str) -> Option<MetaKnowledge> {
        // 格式: "推理元知识: 当X时，Y。置信度: Z。来源: W"
        if !content.starts_with("推理元知识:") {
            return None;
        }

        let parts: Vec<&str> = content.split("。").collect();
        if parts.len() < 3 {
            return None;
        }

        // 提取条件
        let condition = parts.first()?
            .strip_prefix("推理元知识: 当")?
            .strip_suffix("时")?
            .to_string();

        // 提取策略
        let strategy = parts.get(1)?.to_string();

        // 提取置信度
        let confidence_str = parts.get(2)?.strip_prefix("置信度: ")?;
        let confidence: f32 = confidence_str.parse().ok()?;

        Some(MetaKnowledge::new(condition, strategy, confidence))
    }

    /// 检查条件是否匹配问题特征
    fn matches_features(&self, condition: &str, features: &[&str]) -> bool {
        let condition_lower = condition.to_lowercase();

        for feature in features {
            if condition_lower.contains(&feature.to_lowercase()) {
                return true;
            }
        }

        false
    }
}

/// 为推理画布生成启发式公理
///
/// # 参数
/// - `knowledge`: 所知层引用
/// - `question_or_features`: 当前问题或特征字符串
///
/// # 返回
/// - 适用的启发式规则列表
pub fn generate_heuristics(knowledge: &FactStore, question_or_features: &str) -> Vec<String> {
    // 从问题/特征字符串中提取特征
    let features = extract_features_from_string(question_or_features);

    // 直接查询适用的元知识
    let applicable = query_applicable_meta_knowledge(knowledge, &features);

    // 转换为启发式公理格式
    applicable
        .into_iter()
        .map(|meta| format!("[启发式] {}", meta.strategy))
        .collect()
}

/// 直接查询适用的元知识（简化版，不依赖 MetaKnowledgeQuery）
fn query_applicable_meta_knowledge(knowledge: &FactStore, features: &[&'static str]) -> Vec<crate::experience::pattern::MetaKnowledge> {
    use crate::experience::pattern::MetaKnowledge;

    // 搜索与特征相关的元知识
    let mut results = Vec::new();
    for feature in features {
        let search_results = knowledge.search(&[*feature]);
        for (id, content) in search_results {
            // 尝试解析为 MetaKnowledge
            if id.starts_with("meta_") {
                if let Ok(meta) = serde_json::from_str::<MetaKnowledge>(&content) {
                    results.push(meta);
                }
            }
        }
    }
    results
}

/// 从字符串中提取特征（支持问题文本或特征标签）
fn extract_features_from_string(input: &str) -> Vec<&'static str> {
    let input_lower = input.to_lowercase();
    let mut features = Vec::new();

    // 检查是否已经是特征标签格式
    if input_lower.contains("causal_chain") {
        features.push("causal_chain");
    }
    if input_lower.contains("procedural") {
        features.push("procedural");
    }
    if input_lower.contains("comparison") {
        features.push("comparison");
    }
    if input_lower.contains("paradox") {
        features.push("paradox");
    }
    if input_lower.contains("analogy") {
        features.push("analogy");
    }

    // 如果没有匹配特征标签，尝试从自然语言提取
    if features.is_empty() {
        if input_lower.contains("为什么")
            || input_lower.contains("原因")
            || input_lower.contains("因果")
        {
            features.push("causal_chain");
        }

        if input_lower.contains("如何")
            || input_lower.contains("怎么")
            || input_lower.contains("方法")
        {
            features.push("procedural");
        }

        if input_lower.contains("比较")
            || input_lower.contains("区别")
            || input_lower.contains("相似")
        {
            features.push("comparison");
        }

        if input_lower.contains("悖论") || input_lower.contains("矛盾") {
            features.push("paradox");
        }

        if input_lower.contains("类比") || input_lower.contains("类似") {
            features.push("analogy");
        }
    }

    if features.is_empty() {
        features.push("general");
    }

    features
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_inject_meta_knowledge_empty() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let meta: Vec<MetaKnowledge> = vec![];

        let result = inject_meta_knowledge(&meta, &knowledge, None)
            .await
            .unwrap();
        assert_eq!(result, 0);
    }

    #[tokio::test]
    async fn test_inject_meta_knowledge() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));

        let meta = vec![MetaKnowledge::new(
            "测试条件".to_string(),
            "测试策略".to_string(),
            0.8,
        )];

        let result = inject_meta_knowledge(&meta, &knowledge, None)
            .await
            .unwrap();
        assert_eq!(result, 1);
    }

    #[tokio::test]
    async fn test_inject_meta_knowledge_with_inference_context() {
        let knowledge = Arc::new(RwLock::new(FactStore::empty()));

        // 先写入一些推理涉及的事实
        {
            let mut knowledge_ref = knowledge.write().unwrap();
            knowledge_ref.add_fact("fact_1".to_string(), "前提事实".to_string(), vec![]);
            knowledge_ref.add_fact("fact_2".to_string(), "中间结论".to_string(), vec![]);
        }

        // 创建推理上下文
        let ctx = InferenceContext {
            involved_fact_ids: vec!["fact_1".to_string(), "fact_2".to_string()],
            inference_path: "fact_1 -> fact_2 -> meta".to_string(),
        };

        // 注入元知识
        let meta = vec![MetaKnowledge::new(
            "当推理深度较大时".to_string(),
            "使用并行探索策略".to_string(),
            0.75,
        )];

        let result = inject_meta_knowledge(&meta, &knowledge, Some(&ctx))
            .await
            .unwrap();
        assert_eq!(result, 1);

        // 验证 InferredFrom 边已建立
        let knowledge_ref = knowledge.read().unwrap();
        // 查找元知识ID
        let meta_id = knowledge_ref
            .facts
            .keys()
            .find(|id| id.starts_with("meta_"))
            .cloned();

        if let Some(mid) = meta_id {
            let neighbors = knowledge_ref.get_neighbors(&mid);
            let inferred_from_count = neighbors
                .iter()
                .filter(|(e, _, _)| *e == KnowledgeEdge::InferredFrom)
                .count();
            assert_eq!(inferred_from_count, 2, "应建立 2 条 InferredFrom 边");
            println!(
                "[测试] 元知识闭环: {} 有 {} 条 InferredFrom 边",
                mid, inferred_from_count
            );
        }
    }

    #[test]
    fn test_extract_features_from_string() {
        let features = extract_features_from_string("为什么会发生这种情况？");
        assert!(features.contains(&"causal_chain"));

        let features = extract_features_from_string("如何解决这个问题？");
        assert!(features.contains(&"procedural"));

        // 测试特征标签格式
        let features = extract_features_from_string("causal_chain procedural");
        assert!(features.contains(&"causal_chain"));
        assert!(features.contains(&"procedural"));
    }

    #[test]
    fn test_meta_knowledge_query_creation() {
        let knowledge = Arc::new(FactStore::default());
        let query = MetaKnowledgeQuery::new(knowledge);

        let applicable = query.query_applicable(&["test"]);
        // 默认所知层没有元知识
        assert!(applicable.is_empty());
    }
}
