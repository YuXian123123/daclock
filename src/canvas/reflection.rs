//! 反思模块 - 二阶推理
//!
//! 反思不是"自我审视"。在这个架构中，反思是对推理画布的二次推理。
//! 反思的结果只能作为"反思痕迹"输出给用户，绝不写回所知层。

// 预留功能模块，部分API待后续版本启用
#![allow(dead_code)]

use super::types::*;
use super::{CanvasError, KnowledgeReadOnlyProxy};
use std::collections::HashMap;

/// 反思引擎
pub struct ReflectionEngine {
    /// 所知层只读代理（二阶推理也必须遵守硬锁定）
    knowledge: KnowledgeReadOnlyProxy,

    /// 检测到的逻辑谬误
    fallacies: Vec<FallacyDetection>,

    /// 推理改进建议
    suggestions: Vec<ReflectionSuggestion>,
}

/// 逻辑谬误类型
#[derive(Debug, Clone)]
pub enum FallacyType {
    /// 确认偏差 - 只寻找支持性证据
    ConfirmationBias,

    /// 过度概括 - 从有限样本得出普遍结论
    Overgeneralization,

    /// 循环论证 - 结论包含在前提中
    CircularReasoning,

    /// 滑坡谬误 - 夸大因果链条
    SlipperySlope,

    /// 虚假两难 - 忽略中间选项
    FalseDichotomy,

    /// 相关性不等于因果性
    CorrelationCausation,

    /// 采样偏差 - 数据代表性不足
    SamplingBias,

    /// 未考虑的替代解释
    UnconsideredAlternatives,
}

impl FallacyType {
    /// 获取谬误类型的中文描述
    pub fn description(&self) -> &'static str {
        match self {
            Self::ConfirmationBias => "确认偏差：推理过程偏向支持性证据",
            Self::Overgeneralization => "过度概括：从有限样本得出过强结论",
            Self::CircularReasoning => "循环论证：结论隐含在前提中",
            Self::SlipperySlope => "滑坡谬误：夸大因果链条的影响",
            Self::FalseDichotomy => "虚假两难：忽略了其他可能性",
            Self::CorrelationCausation => "相关性≠因果性：误将相关性当作因果",
            Self::SamplingBias => "采样偏差：数据可能不具代表性",
            Self::UnconsideredAlternatives => "未考虑替代解释：可能存在其他解释",
        }
    }

    /// 获取严重程度（0.0-1.0）
    pub fn severity(&self) -> f32 {
        match self {
            Self::CircularReasoning => 0.9,
            Self::ConfirmationBias => 0.8,
            Self::FalseDichotomy => 0.7,
            Self::SamplingBias => 0.7,
            Self::Overgeneralization => 0.6,
            Self::CorrelationCausation => 0.6,
            Self::SlipperySlope => 0.5,
            Self::UnconsideredAlternatives => 0.4,
        }
    }
}

/// 谬误检测结果
#[derive(Debug, Clone)]
pub struct FallacyDetection {
    /// 谬误类型
    pub fallacy_type: FallacyType,

    /// 涉及的推理步骤
    pub steps: Vec<usize>,

    /// 详细描述
    pub description: String,

    /// 置信度调整建议（负值表示应降低）
    pub confidence_adjustment: f32,
}

/// 反思建议
#[derive(Debug, Clone)]
pub struct ReflectionSuggestion {
    /// 建议类型
    pub suggestion_type: SuggestionType,

    /// 建议内容
    pub content: String,

    /// 优先级（1-5，5最高）
    pub priority: u8,
}

/// 建议类型
#[derive(Debug, Clone)]
pub enum SuggestionType {
    /// 需要额外信息
    NeedMoreInfo,

    /// 建议验证假设
    VerifyAssumption,

    /// 建议考虑替代方案
    ConsiderAlternative,

    /// 建议重新评估置信度
    ReevaluateConfidence,

    /// 建议深度优先探索
    DeepenExploration,
}

/// 反思结果
#[derive(Debug, Clone)]
pub struct ReflectionResult {
    /// 原推理的置信度
    pub original_confidence: f32,

    /// 调整后的置信度
    pub adjusted_confidence: f32,

    /// 检测到的谬误列表
    pub fallacies: Vec<FallacyDetection>,

    /// 改进建议
    pub suggestions: Vec<ReflectionSuggestion>,

    /// 元标注
    pub meta_annotation: String,
}

impl ReflectionEngine {
    /// 创建新的反思引擎
    pub fn new(knowledge: KnowledgeReadOnlyProxy) -> Self {
        Self {
            knowledge,
            fallacies: Vec::new(),
            suggestions: Vec::new(),
        }
    }

    /// 执行反思 - 对冻结的推理日志进行二阶推理
    ///
    /// # 参数
    /// - `log`: 推理日志条目列表
    /// - `path`: 推理路径
    /// - `nodes`: 推理节点映射
    ///
    /// # 返回
    /// - 反思结果（包含谬误检测和改进建议）
    pub fn reflect(
        &mut self,
        log: &[InferenceLogEntry],
        path: &[NodeId],
        nodes: &HashMap<NodeId, InferenceNode>,
    ) -> Result<ReflectionResult, CanvasError> {
        println!("[反思引擎] 开始二阶推理...");

        // 清空之前的检测结果
        self.fallacies.clear();
        self.suggestions.clear();

        // 计算原始置信度
        let original_confidence = self.calculate_original_confidence(path, nodes);

        // 执行各项检测
        self.detect_confirmation_bias(log, nodes);
        self.detect_overgeneralization(log, nodes);
        self.detect_circular_reasoning(path, nodes);
        self.detect_slippery_slope(log);
        self.detect_false_dichotomy(log, nodes);
        self.detect_sampling_bias(log, nodes);
        self.detect_unconsidered_alternatives(log, nodes);

        // 计算置信度调整
        let total_adjustment: f32 = self.fallacies.iter().map(|f| f.confidence_adjustment).sum();

        let adjusted_confidence = (original_confidence + total_adjustment).clamp(0.0, 1.0);

        // 生成改进建议
        self.generate_suggestions();

        // 生成元标注
        let meta_annotation =
            self.generate_meta_annotation(original_confidence, adjusted_confidence);

        println!(
            "[反思引擎] 反思完成，检测到 {} 个潜在问题",
            self.fallacies.len()
        );

        Ok(ReflectionResult {
            original_confidence,
            adjusted_confidence,
            fallacies: self.fallacies.clone(),
            suggestions: self.suggestions.clone(),
            meta_annotation,
        })
    }

    /// 计算原始推理路径的置信度
    fn calculate_original_confidence(
        &self,
        path: &[NodeId],
        nodes: &HashMap<NodeId, InferenceNode>,
    ) -> f32 {
        if path.is_empty() {
            return 0.0;
        }

        let mut confidence = 1.0;
        for node_id in path {
            if let Some(node) = nodes.get(node_id) {
                confidence *= node.confidence;
            }
        }

        confidence
    }

    /// 检测确认偏差
    fn detect_confirmation_bias(
        &mut self,
        log: &[InferenceLogEntry],
        _nodes: &HashMap<NodeId, InferenceNode>,
    ) {
        // 检查是否只探索了支持性证据
        let supporting_count = log
            .iter()
            .filter(|entry| entry.confidence_delta > 0.0)
            .count();

        let total_count = log.len();

        if total_count > 3 && supporting_count as f32 / total_count as f32 > 0.8 {
            // 超过80%的步骤都在确认而非质疑
            self.fallacies.push(FallacyDetection {
                fallacy_type: FallacyType::ConfirmationBias,
                steps: (1..=total_count).collect(),
                description: "推理过程高度偏向确认性证据，可能忽略了反驳信息".to_string(),
                confidence_adjustment: -0.15,
            });
        }
    }

    /// 检测过度概括
    fn detect_overgeneralization(
        &mut self,
        log: &[InferenceLogEntry],
        nodes: &HashMap<NodeId, InferenceNode>,
    ) {
        // 检查推理路径是否过短但置信度很高
        if log.len() < 3 {
            // 检查最终置信度
            let final_confidence = log
                .last()
                .map(|e| {
                    let node_id = e.nodes.first().copied().unwrap_or(0);
                    nodes
                        .values()
                        .find(|n| n.id == node_id)
                        .map(|n| n.confidence)
                        .unwrap_or(1.0)
                })
                .unwrap_or(1.0);

            if final_confidence > 0.9 {
                self.fallacies.push(FallacyDetection {
                    fallacy_type: FallacyType::Overgeneralization,
                    steps: vec![log.len()],
                    description: format!(
                        "推理步数仅{}步，但置信度高达{:.2}，可能存在过度概括",
                        log.len(),
                        final_confidence
                    ),
                    confidence_adjustment: -0.2,
                });
            }
        }
    }

    /// 检测循环论证
    fn detect_circular_reasoning(
        &mut self,
        path: &[NodeId],
        nodes: &HashMap<NodeId, InferenceNode>,
    ) {
        // 检查路径中是否有重复的节点内容
        let mut seen_contents: HashMap<String, usize> = HashMap::new();

        for (i, node_id) in path.iter().enumerate() {
            if let Some(node) = nodes.get(node_id) {
                let content_key = node
                    .content
                    .chars()
                    .take(50) // 取前50个字符作为关键
                    .collect::<String>();

                if let Some(&prev_step) = seen_contents.get(&content_key) {
                    self.fallacies.push(FallacyDetection {
                        fallacy_type: FallacyType::CircularReasoning,
                        steps: vec![prev_step, i + 1],
                        description: format!(
                            "步骤{}和步骤{}涉及相似内容，可能存在循环论证",
                            prev_step,
                            i + 1
                        ),
                        confidence_adjustment: -0.3,
                    });
                } else {
                    seen_contents.insert(content_key, i + 1);
                }
            }
        }
    }

    /// 检测滑坡谬误
    fn detect_slippery_slope(&mut self, log: &[InferenceLogEntry]) {
        // 检查置信度是否快速下降但推理仍在继续
        let mut cumulative_delta = 0.0;

        for (i, entry) in log.iter().enumerate() {
            cumulative_delta += entry.confidence_delta;

            // 如果累积损失超过0.5但推理还在继续
            if cumulative_delta < -0.5 && i < log.len() - 1 {
                self.fallacies.push(FallacyDetection {
                    fallacy_type: FallacyType::SlipperySlope,
                    steps: (i + 1..=log.len()).collect(),
                    description: format!(
                        "从步骤{}开始，累积置信度损失已达{:.2}，后续推理可能不可靠",
                        i + 1,
                        cumulative_delta.abs()
                    ),
                    confidence_adjustment: -0.1,
                });
                break;
            }
        }
    }

    /// 检测虚假两难
    fn detect_false_dichotomy(
        &mut self,
        log: &[InferenceLogEntry],
        _nodes: &HashMap<NodeId, InferenceNode>,
    ) {
        // 检查是否过早收敛到二元选择
        let question_edges: Vec<_> = log
            .iter()
            .filter(|e| e.action.contains("反问") || e.action.contains("Question"))
            .collect();

        if question_edges.len() == 1 && log.len() < 5 {
            self.fallacies.push(FallacyDetection {
                fallacy_type: FallacyType::FalseDichotomy,
                steps: vec![1, log.len()],
                description: "推理过程可能过早排除了其他可能性".to_string(),
                confidence_adjustment: -0.1,
            });
        }
    }

    /// 检测采样偏差
    fn detect_sampling_bias(
        &mut self,
        _log: &[InferenceLogEntry],
        nodes: &HashMap<NodeId, InferenceNode>,
    ) {
        // 检查事实来源的多样性
        let fact_sources: Vec<_> = nodes
            .values()
            .filter_map(|n| match &n.source {
                Source::Fact(id) => Some(id.clone()),
                _ => None,
            })
            .collect();

        // 如果所有事实都来自同一来源
        if fact_sources.len() > 2 {
            let unique_sources: std::collections::HashSet<_> = fact_sources.iter().collect();
            if unique_sources.len() == 1 {
                self.fallacies.push(FallacyDetection {
                    fallacy_type: FallacyType::SamplingBias,
                    steps: vec![2], // 通常从第二步开始引入事实
                    description: "所有事实来源相同，可能存在采样偏差".to_string(),
                    confidence_adjustment: -0.15,
                });
            }
        }
    }

    /// 检测未考虑的替代解释
    fn detect_unconsidered_alternatives(
        &mut self,
        log: &[InferenceLogEntry],
        _nodes: &HashMap<NodeId, InferenceNode>,
    ) {
        // 检查推理路径是否完全线性（没有任何分支探索）
        let has_parallel = log
            .iter()
            .any(|e| e.action.contains("并行") || e.action.contains("探索"));

        if !has_parallel && log.len() > 4 {
            self.fallacies.push(FallacyDetection {
                fallacy_type: FallacyType::UnconsideredAlternatives,
                steps: (1..=log.len()).collect(),
                description: "推理完全线性，未探索替代解释".to_string(),
                confidence_adjustment: -0.1,
            });
        }
    }

    /// 生成改进建议
    fn generate_suggestions(&mut self) {
        // 基于检测到的谬误生成建议
        for fallacy in &self.fallacies {
            let suggestion = match fallacy.fallacy_type {
                FallacyType::ConfirmationBias => ReflectionSuggestion {
                    suggestion_type: SuggestionType::ConsiderAlternative,
                    content: "建议主动寻找反驳证据，验证结论的稳健性".to_string(),
                    priority: 4,
                },
                FallacyType::Overgeneralization => ReflectionSuggestion {
                    suggestion_type: SuggestionType::NeedMoreInfo,
                    content: "建议收集更多样本数据后再得出结论".to_string(),
                    priority: 5,
                },
                FallacyType::CircularReasoning => ReflectionSuggestion {
                    suggestion_type: SuggestionType::VerifyAssumption,
                    content: "建议检查前提是否已经包含结论，需要独立证据支持".to_string(),
                    priority: 5,
                },
                FallacyType::SlipperySlope => ReflectionSuggestion {
                    suggestion_type: SuggestionType::ReevaluateConfidence,
                    content: "建议重新评估每一步的置信度，避免过度推演".to_string(),
                    priority: 3,
                },
                FallacyType::FalseDichotomy => ReflectionSuggestion {
                    suggestion_type: SuggestionType::ConsiderAlternative,
                    content: "建议思考是否存在其他可能性，避免二元思维".to_string(),
                    priority: 4,
                },
                FallacyType::CorrelationCausation => ReflectionSuggestion {
                    suggestion_type: SuggestionType::VerifyAssumption,
                    content: "建议验证相关性是否确实意味着因果关系".to_string(),
                    priority: 4,
                },
                FallacyType::SamplingBias => ReflectionSuggestion {
                    suggestion_type: SuggestionType::DeepenExploration,
                    content: "建议从多个独立来源收集数据，减少偏差".to_string(),
                    priority: 4,
                },
                FallacyType::UnconsideredAlternatives => ReflectionSuggestion {
                    suggestion_type: SuggestionType::ConsiderAlternative,
                    content: "建议使用并行推理模式探索其他可能的解释".to_string(),
                    priority: 3,
                },
            };

            self.suggestions.push(suggestion);
        }

        // 按优先级排序
        self.suggestions.sort_by(|a, b| b.priority.cmp(&a.priority));
    }

    /// 生成元标注
    fn generate_meta_annotation(
        &self,
        original_confidence: f32,
        adjusted_confidence: f32,
    ) -> String {
        if self.fallacies.is_empty() {
            format!(
                "推理过程未检测到明显谬误，置信度{:.2}可接受。",
                original_confidence
            )
        } else {
            let high_severity: Vec<_> = self
                .fallacies
                .iter()
                .filter(|f| f.fallacy_type.severity() >= 0.7)
                .collect();

            if !high_severity.is_empty() {
                format!(
                    "原结论置信度{:.2}，但检测到{}个严重问题（{}），建议复查。",
                    original_confidence,
                    high_severity.len(),
                    high_severity
                        .iter()
                        .map(|f| f.fallacy_type.description())
                        .collect::<Vec<_>>()
                        .join("；")
                )
            } else {
                format!(
                    "原结论置信度{:.2}，检测到{}个潜在问题，调整后置信度{:.2}。",
                    original_confidence,
                    self.fallacies.len(),
                    adjusted_confidence
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::parser_generator::FactStore;
    use std::sync::{Arc, RwLock};

    fn create_test_engine() -> ReflectionEngine {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let proxy = KnowledgeReadOnlyProxy::new(knowledge);
        ReflectionEngine::new(proxy)
    }

    fn create_simple_log() -> Vec<InferenceLogEntry> {
        vec![
            InferenceLogEntry::new(1, "种子注入".to_string(), vec![0], 1.0),
            InferenceLogEntry::new(2, "激活事实节点".to_string(), vec![1], -0.1),
            InferenceLogEntry::new(3, "线性推进".to_string(), vec![2], -0.1),
            InferenceLogEntry::new(4, "线性推进".to_string(), vec![3], -0.1),
        ]
    }

    fn create_test_nodes() -> HashMap<NodeId, InferenceNode> {
        let mut nodes = HashMap::new();
        nodes.insert(
            0,
            InferenceNode::new(
                0,
                Source::Axiom("问题".to_string()),
                1.0,
                "什么是X？".to_string(),
            ),
        );
        nodes.insert(
            1,
            InferenceNode::new(
                1,
                Source::Fact("fact1".to_string()),
                0.9,
                "事实1说明X是A".to_string(),
            ),
        );
        nodes.insert(
            2,
            InferenceNode::new(
                2,
                Source::Intermediate(Box::new(InferenceResult::new(
                    "中间结论".to_string(),
                    0.8,
                    vec![0, 1],
                    false,
                ))),
                0.8,
                "因此X可能是A".to_string(),
            ),
        );
        nodes.insert(
            3,
            InferenceNode::new(
                3,
                Source::Intermediate(Box::new(InferenceResult::new(
                    "最终结论".to_string(),
                    0.95,
                    vec![0, 1, 2],
                    true,
                ))),
                0.95,
                "最终答案".to_string(),
            ),
        );
        nodes
    }

    #[test]
    fn test_engine_creation() {
        let engine = create_test_engine();
        assert!(engine.fallacies.is_empty());
        assert!(engine.suggestions.is_empty());
    }

    #[test]
    fn test_fallacy_type_descriptions() {
        assert!(!FallacyType::ConfirmationBias.description().is_empty());
        assert!(FallacyType::CircularReasoning.severity() >= 0.7);
    }

    #[test]
    fn test_reflection_basic() {
        let mut engine = create_test_engine();
        let log = create_simple_log();
        let path = vec![0, 1, 2, 3];
        let nodes = create_test_nodes();

        let result = engine.reflect(&log, &path, &nodes).unwrap();

        assert!(result.original_confidence > 0.0);
        assert!(result.adjusted_confidence <= result.original_confidence);
        assert!(!result.meta_annotation.is_empty());
    }

    #[test]
    fn test_overgeneralization_detection() {
        let mut engine = create_test_engine();
        let log = vec![InferenceLogEntry::new(
            1,
            "种子注入".to_string(),
            vec![0],
            1.0,
        )];
        let path = vec![0];
        let mut nodes = HashMap::new();
        nodes.insert(
            0,
            InferenceNode::new(
                0,
                Source::Axiom("问题".to_string()),
                0.95,
                "高置信度结论".to_string(),
            ),
        );

        let result = engine.reflect(&log, &path, &nodes).unwrap();

        // 应该检测到过度概括
        assert!(!engine.fallacies.is_empty());
        assert!(engine
            .fallacies
            .iter()
            .any(|f| { matches!(f.fallacy_type, FallacyType::Overgeneralization) }));
    }

    #[test]
    fn test_circular_reasoning_detection() {
        let mut engine = create_test_engine();
        let log = create_simple_log();
        let path = vec![0, 1, 2, 0]; // 循环回到起点
        let nodes = create_test_nodes();

        let result = engine.reflect(&log, &path, &nodes).unwrap();

        // 应该检测到循环论证
        assert!(engine
            .fallacies
            .iter()
            .any(|f| { matches!(f.fallacy_type, FallacyType::CircularReasoning) }));
    }

    #[test]
    fn test_suggestion_generation() {
        let mut engine = create_test_engine();
        let log = create_simple_log();
        let path = vec![0, 1, 2, 3];
        let nodes = create_test_nodes();

        let result = engine.reflect(&log, &path, &nodes).unwrap();

        // 检查建议是否按优先级排序
        for i in 1..result.suggestions.len() {
            assert!(result.suggestions[i - 1].priority >= result.suggestions[i].priority);
        }
    }
}
