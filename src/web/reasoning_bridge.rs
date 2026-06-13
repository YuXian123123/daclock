//! 认知推理层桥接器
//!
//! L6.2 实现：将自然语言意图转换为具体推理策略。
//!
//! 核心流程：
//! 1. 用户输入 → ReasoningParameterExtractor::extract() → ReasoningIntent
//! 2. ReasoningIntent → ReasoningBridge::execute() → 推理结果

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ==================== 推理意图类型 ====================

/// 推理意图子类型
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ReasoningIntent {
    /// 假设演绎："如果A会发生什么"
    HypothesisDeduction {
        hypothesis: String,
        context: Option<String>,
    },
    /// 跨域类比："A和B有什么相似之处"
    CrossDomainAnalogy {
        source: String,
        target: String,
    },
    /// 反事实推理："如果不是A会怎样"
    Counterfactual {
        premise: String,
        alternative: String,
    },
    /// 抽象阶梯："A的本质是什么"
    AbstractionLadder {
        subject: String,
        target_level: u8,
    },
    /// 因果推理："为什么A导致B"
    CausalReasoning {
        cause: String,
        effect: String,
    },
}

/// 推理结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReasoningResult {
    /// 推理类型
    pub reasoning_type: ReasoningIntent,
    /// 推理结论
    pub conclusion: String,
    /// 推理步骤
    pub steps: Vec<String>,
    /// 置信度
    pub confidence: f32,
    /// 是否需要用户确认
    pub needs_confirmation: bool,
}

// ==================== 推理参数提取器 ====================

/// 推理参数提取器
///
/// 从自然语言中检测推理模式并提取参数。
pub struct ReasoningParameterExtractor {
    /// 因果词列表
    causal_words: Vec<String>,
    /// 假设词列表
    hypothesis_words: Vec<String>,
    /// 类比词列表
    analogy_words: Vec<String>,
    /// 反事实词列表
    counterfactual_words: Vec<String>,
}

impl Default for ReasoningParameterExtractor {
    fn default() -> Self {
        Self::new()
    }
}

impl ReasoningParameterExtractor {
    /// 创建新的参数提取器
    pub fn new() -> Self {
        Self {
            causal_words: vec![
                "导致".to_string(),
                "引起".to_string(),
                "造成".to_string(),
                "使得".to_string(),
            ],
            hypothesis_words: vec![
                "如果".to_string(),
                "假如".to_string(),
                "假设".to_string(),
                "若".to_string(),
            ],
            analogy_words: vec![
                "相似".to_string(),
                "类似".to_string(),
                "相同".to_string(),
                "共同点".to_string(),
                "区别".to_string(),
            ],
            counterfactual_words: vec![
                "如果不是".to_string(),
                "如果没有".to_string(),
                "假如不".to_string(),
            ],
        }
    }

    /// 从文本提取推理意图
    ///
    /// # Arguments
    /// * `text` - 输入文本
    ///
    /// # Returns
    /// 如果检测到推理模式，返回对应的 ReasoningIntent
    pub fn extract(&self, text: &str) -> Option<ReasoningIntent> {
        // 检测反事实模式："如果不是...会怎样"（优先于假设演绎，因为更具体）
        if let Some(intent) = self.extract_counterfactual(text) {
            return Some(intent);
        }

        // 检测假设演绎模式："如果...会..."
        if let Some(intent) = self.extract_hypothesis(text) {
            return Some(intent);
        }

        // 检测因果推理模式："为什么...导致..."
        if let Some(intent) = self.extract_causal(text) {
            return Some(intent);
        }

        // 检测跨域类比模式："A和B的相似之处"
        if let Some(intent) = self.extract_analogy(text) {
            return Some(intent);
        }

        None
    }

    /// 检测并提取假设演绎
    fn extract_hypothesis(&self, text: &str) -> Option<ReasoningIntent> {
        // 检测 "如果...会..." 模式
        for word in &self.hypothesis_words {
            if text.starts_with(word) || text.contains(&format!("{}是", word)) {
                // 提取假设内容
                let hypothesis = text.to_string();
                return Some(ReasoningIntent::HypothesisDeduction {
                    hypothesis,
                    context: None,
                });
            }
        }
        None
    }

    /// 检测并提取因果推理
    fn extract_causal(&self, text: &str) -> Option<ReasoningIntent> {
        // 检测 "为什么...导致..." 模式
        let has_why = text.starts_with("为什么") || text.contains("原因");
        let has_causal = self.causal_words.iter().any(|w| text.contains(w));

        if has_why && has_causal {
            // 提取因果关系
            let cause = text.to_string();
            let effect = text.to_string();
            return Some(ReasoningIntent::CausalReasoning { cause, effect });
        }
        None
    }

    /// 检测并提取跨域类比
    fn extract_analogy(&self, text: &str) -> Option<ReasoningIntent> {
        // 检测相似性模式
        for word in &self.analogy_words {
            if text.contains(word) {
                // 简单提取：假设有两个实体
                let source = "A".to_string();
                let target = "B".to_string();
                return Some(ReasoningIntent::CrossDomainAnalogy { source, target });
            }
        }
        None
    }

    /// 检测并提取反事实推理
    fn extract_counterfactual(&self, text: &str) -> Option<ReasoningIntent> {
        // 检测反事实模式
        for word in &self.counterfactual_words {
            if text.contains(word) {
                let premise = text.to_string();
                let alternative = text.to_string();
                return Some(ReasoningIntent::Counterfactual { premise, alternative });
            }
        }
        None
    }
}

// ==================== 测试 ====================

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试1: 检测假设演绎模式 "如果...会..."
    #[test]
    fn test_extract_hypothesis_deduction() {
        let extractor = ReasoningParameterExtractor::new();

        let intent = extractor.extract("如果温度升高会怎么样？");

        assert!(intent.is_some());
        let intent = intent.unwrap();
        assert!(matches!(intent, ReasoningIntent::HypothesisDeduction { .. }));

        if let ReasoningIntent::HypothesisDeduction { hypothesis, context } = intent {
            assert!(hypothesis.contains("如果"));
            assert!(context.is_none());
        }
    }

    /// 测试2: 检测因果推理模式 "为什么...导致..."
    #[test]
    fn test_extract_causal_reasoning() {
        let extractor = ReasoningParameterExtractor::new();

        let intent = extractor.extract("为什么高温会导致金属变软？");

        assert!(intent.is_some());
        let intent = intent.unwrap();
        assert!(matches!(intent, ReasoningIntent::CausalReasoning { .. }));
    }

    /// 测试3: 检测跨域类比模式
    #[test]
    fn test_extract_cross_domain_analogy() {
        let extractor = ReasoningParameterExtractor::new();

        let intent = extractor.extract("A和B有什么相似之处？");

        assert!(intent.is_some());
        let intent = intent.unwrap();
        assert!(matches!(intent, ReasoningIntent::CrossDomainAnalogy { .. }));
    }

    /// 测试4: 检测反事实推理模式
    #[test]
    fn test_extract_counterfactual() {
        let extractor = ReasoningParameterExtractor::new();

        let intent = extractor.extract("如果不是这样会怎样？");

        assert!(intent.is_some());
        let intent = intent.unwrap();
        assert!(matches!(intent, ReasoningIntent::Counterfactual { .. }));
    }

    /// 测试5: 无推理模式时返回 None
    #[test]
    fn test_extract_no_match() {
        let extractor = ReasoningParameterExtractor::new();

        let intent = extractor.extract("今天天气不错");

        assert!(intent.is_none());
    }
}
