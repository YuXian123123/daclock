//! 思维工具库集成
//!
//! 将 src/thinking/ 模块集成到推理画布的推理流程中。
//! 当通用推理置信度不足时，自动触发四个思维策略：
//! 1. 抽象阶梯（向上抽象/向下具象）
//! 2. 假设-演绎（生成假设填补缺口）
//! 3. 跨域类比（检测结构相似的领域）
//! 4. 反事实推理（构造反事实验证）

use crate::thinking::{
    strategy_executor::{
        AbstractionLevel,
        DeductionResult,
        execute_detect_knowledge_gap, execute_generate_hypothesis, execute_deduction,
        execute_find_analogies,
        execute_identify_perturbations, execute_build_counterfactual,
        execute_abstract_up, execute_concretize_down,
    },
    verifier::{ValidationReport, Verifier},
};
use std::collections::{HashMap, HashSet};

/// 思维工具类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThinkingToolType {
    /// 假设-演绎
    Hypothesis,
    /// 跨域类比
    Analogy,
    /// 反事实推理
    Counterfactual,
    /// 抽象阶梯
    Abstraction,
    /// 具象化
    Concretization,
}

impl std::fmt::Display for ThinkingToolType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ThinkingToolType::Hypothesis => write!(f, "假设"),
            ThinkingToolType::Analogy => write!(f, "类比"),
            ThinkingToolType::Counterfactual => write!(f, "反事实"),
            ThinkingToolType::Abstraction => write!(f, "抽象"),
            ThinkingToolType::Concretization => write!(f, "具象"),
        }
    }
}

/// 思维策略结果
#[derive(Debug, Clone)]
pub struct ThinkingResult {
    /// 策略类型
    pub tool_type: ThinkingToolType,
    /// 结论内容
    pub conclusion: String,
    /// 置信度
    pub confidence: f32,
    /// 推理链标注
    pub chain_annotation: String,
    /// 是否成功
    pub success: bool,
}

impl ThinkingResult {
    pub fn new(
        tool_type: ThinkingToolType,
        conclusion: String,
        confidence: f32,
        chain_annotation: String,
    ) -> Self {
        Self {
            tool_type,
            conclusion,
            confidence,
            chain_annotation,
            success: true,
        }
    }

    pub fn failed(tool_type: ThinkingToolType, reason: String) -> Self {
        Self {
            tool_type,
            conclusion: String::new(),
            confidence: 0.0,
            chain_annotation: format!("[{}] 策略失败: {}", tool_type, reason),
            success: false,
        }
    }
}

/// 思维工具库协调器
pub struct ThinkingCoordinator {
    /// 验证引擎
    verifier: Verifier,
    /// 置信度阈值
    confidence_threshold: f32,
    /// 假设计数器
    hypothesis_counter: usize,
    /// 知识库
    knowledge_base: HashMap<String, String>,
}

impl ThinkingCoordinator {
    /// 创建新的思维协调器
    pub fn new() -> Self {
        Self {
            verifier: Verifier::new(),
            confidence_threshold: 0.7,
            hypothesis_counter: 0,
            knowledge_base: HashMap::new(),
        }
    }

    /// 设置置信度阈值
    pub fn with_threshold(mut self, threshold: f32) -> Self {
        self.confidence_threshold = threshold;
        self
    }

    /// 加载已知事实
    pub fn load_known_facts(&mut self, facts: HashSet<String>) {
        for (i, fact) in facts.into_iter().enumerate() {
            self.knowledge_base.insert(format!("fact_{}", i), fact);
        }
    }

    /// 判断是否需要触发思维工具库
    pub fn should_activate(&self, current_confidence: f32) -> bool {
        current_confidence < self.confidence_threshold
    }

    /// 检测问题类型，决定策略优先级
    pub fn detect_problem_type(&self, question: &str, fact_count: usize) -> ProblemType {
        // 知识缺口（检索到的事实不足3条）→ 优先触发假设-演绎
        if fact_count < 3 {
            return ProblemType::KnowledgeGap;
        }

        // 问题涉及因果解释（"为什么..."）→ 优先触发反事实推理
        if question.starts_with("为什么") || question.contains("原因") {
            return ProblemType::CausalExplanation;
        }

        // 问题涉及未知领域（所知层中无相关话题）→ 优先触发跨域类比
        if question.contains("如何") && (question.contains("解析") || question.contains("处理")) {
            return ProblemType::UnknownDomain;
        }

        // 问题过于具体 → 优先触发抽象阶梯
        if question.contains(".") || question.contains("具体") {
            return ProblemType::TooSpecific;
        }

        // 默认：按顺序尝试所有策略
        ProblemType::General
    }

    /// 激活思维工具库
    pub fn activate(
        &mut self,
        question: &str,
        known_facts: &HashSet<String>,
        fact_count: usize,
    ) -> Vec<ThinkingResult> {
        let mut results = Vec::new();
        let problem_type = self.detect_problem_type(question, fact_count);

        println!("[思维工具库] 检测到问题类型: {:?}", problem_type);

        // 根据问题类型决定策略执行顺序
        let strategy_order = match problem_type {
            ProblemType::KnowledgeGap => vec![
                ThinkingToolType::Hypothesis,
                ThinkingToolType::Abstraction,
                ThinkingToolType::Analogy,
                ThinkingToolType::Counterfactual,
            ],
            ProblemType::CausalExplanation => vec![
                ThinkingToolType::Counterfactual,
                ThinkingToolType::Hypothesis,
                ThinkingToolType::Abstraction,
                ThinkingToolType::Analogy,
            ],
            ProblemType::UnknownDomain => vec![
                ThinkingToolType::Analogy,
                ThinkingToolType::Abstraction,
                ThinkingToolType::Hypothesis,
                ThinkingToolType::Counterfactual,
            ],
            ProblemType::TooSpecific => vec![
                ThinkingToolType::Abstraction,
                ThinkingToolType::Analogy,
                ThinkingToolType::Hypothesis,
                ThinkingToolType::Counterfactual,
            ],
            ProblemType::General => vec![
                ThinkingToolType::Abstraction,
                ThinkingToolType::Hypothesis,
                ThinkingToolType::Analogy,
                ThinkingToolType::Counterfactual,
            ],
        };

        // 依次执行策略
        for strategy in strategy_order {
            let result = self.execute_strategy(strategy, question, known_facts);
            results.push(result);
        }

        // 过滤失败的结果，但保留至少一个
        let successful: Vec<_> = results.iter().filter(|r| r.success).cloned().collect();
        if successful.is_empty() {
            results
        } else {
            successful
        }
    }

    /// 执行单个策略
    fn execute_strategy(
        &mut self,
        strategy: ThinkingToolType,
        question: &str,
        known_facts: &HashSet<String>,
    ) -> ThinkingResult {
        match strategy {
            ThinkingToolType::Abstraction => self.execute_abstraction(question),
            ThinkingToolType::Concretization => self.execute_concretization(question),
            ThinkingToolType::Hypothesis => self.execute_hypothesis(question, known_facts),
            ThinkingToolType::Analogy => self.execute_analogy(question),
            ThinkingToolType::Counterfactual => self.execute_counterfactual(question),
        }
    }

    /// 执行抽象阶梯（向上抽象）
    fn execute_abstraction(&mut self, question: &str) -> ThinkingResult {
        let instances = vec![question.to_string()];
        let result = execute_abstract_up(&instances, 0);

        if result.description.is_empty() {
            return ThinkingResult::failed(
                ThinkingToolType::Abstraction,
                "无法抽象问题".to_string(),
            );
        }

        let annotation = format!(
            "[抽象] 此问题可抽象为：「{}」，覆盖率: {:.2}",
            result.description, result.coverage
        );

        ThinkingResult::new(
            ThinkingToolType::Abstraction,
            result.description.clone(),
            0.5,
            annotation,
        )
    }

    /// 执行向下具象
    fn execute_concretization(&mut self, question: &str) -> ThinkingResult {
        let level = AbstractionLevel {
            level: 1,
            description: question.to_string(),
            instances: vec![question.to_string()],
            coverage: 1.0,
        };

        let concrete = execute_concretize_down(&level, question);

        if concrete.is_empty() {
            return ThinkingResult::new(
                ThinkingToolType::Concretization,
                question.to_string(),
                0.5,
                format!("[具象] 保持原问题"),
            );
        }

        ThinkingResult::new(
            ThinkingToolType::Concretization,
            concrete[0].clone(),
            0.7,
            format!("[具象] 找到具体实例"),
        )
    }

    /// 执行假设-演绎
    fn execute_hypothesis(
        &mut self,
        question: &str,
        known_facts: &HashSet<String>,
    ) -> ThinkingResult {
        // 从问题中提取关键词构建推理路径
        let keywords: Vec<String> = question
            .split_whitespace()
            .filter(|w| w.chars().count() > 1)
            .take(3)
            .map(|s| s.to_string())
            .collect();

        if keywords.len() < 2 {
            return ThinkingResult::failed(
                ThinkingToolType::Hypothesis,
                "问题关键词不足".to_string(),
            );
        }

        // 检测知识缺口
        let gap = execute_detect_knowledge_gap(&keywords, known_facts);

        let gap_description = gap.unwrap_or_else(|| {
            format!("需要验证「{}」的推理步骤", question.chars().take(20).collect::<String>())
        });

        // 生成假设
        let premise = keywords.get(0).map(|s| s.as_str()).unwrap_or("");
        let target = keywords.get(1).map(|s| s.as_str()).unwrap_or("");
        let hypothesis = execute_generate_hypothesis(
            &gap_description,
            premise,
            target,
            &mut self.hypothesis_counter,
        );

        // 演绎验证
        let observations: Vec<String> = known_facts.iter().take(5).cloned().collect();
        let deduction = execute_deduction(&hypothesis, &observations);

        let confidence = match deduction {
            DeductionResult::Consistent(_) => 0.8,
            DeductionResult::Contradictory(_) => 0.2,
            DeductionResult::Inconclusive => 0.5,
        };

        ThinkingResult::new(
            ThinkingToolType::Hypothesis,
            hypothesis.content.clone(),
            confidence,
            hypothesis.content.clone(),
        )
    }

    /// 执行跨域类比
    fn execute_analogy(&mut self, question: &str) -> ThinkingResult {
        let analogies = execute_find_analogies(question, &self.knowledge_base, 0.3);

        if analogies.is_empty() {
            return ThinkingResult::new(
                ThinkingToolType::Analogy,
                format!("可参考类似问题的解决方案"),
                0.4,
                format!("[类比] 未找到精确类比，建议探索相关领域"),
            );
        }

        let best = &analogies[0];
        ThinkingResult::new(
            ThinkingToolType::Analogy,
            format!("类比「{}」", best.source_structure),
            best.confidence,
            format!("[类比] 相似度: {:.2}", best.confidence),
        )
    }

    /// 执行反事实推理
    fn execute_counterfactual(&mut self, question: &str) -> ThinkingResult {
        let constraints: Vec<String> = Vec::new();
        let perturbations = execute_identify_perturbations(question, &constraints);

        if perturbations.is_empty() {
            return ThinkingResult::failed(
                ThinkingToolType::Counterfactual,
                "无法识别可变因素".to_string(),
            );
        }

        let perturbation = &perturbations[0];
        let branch = execute_build_counterfactual(question, perturbation, &self.knowledge_base);

        let conclusion = if branch.consequences.is_empty() {
            format!("如果「{}」改变，可能产生新结果", perturbation)
        } else {
            branch.consequences[0].clone()
        };

        ThinkingResult::new(
            ThinkingToolType::Counterfactual,
            conclusion,
            0.5,
            branch.divergence_point,
        )
    }

    /// 验证所有结果
    pub fn validate_results(&mut self, results: &[ThinkingResult]) -> ValidationReport {
        let best = results.iter().filter(|r| r.success).max_by(|a, b| {
            a.confidence.partial_cmp(&b.confidence).unwrap()
        });

        match best {
            Some(result) => self.verifier.verify(&result.conclusion),
            None => self.verifier.verify("无法得出结论"),
        }
    }

    /// 选择最佳策略结果
    pub fn select_best<'a>(&self, results: &'a [ThinkingResult]) -> Option<&'a ThinkingResult> {
        results.iter()
            .filter(|r| r.success)
            .max_by(|a, b| a.confidence.partial_cmp(&b.confidence).unwrap())
    }

    /// 清除状态
    pub fn clear(&mut self) {
        self.hypothesis_counter = 0;
        self.knowledge_base.clear();
    }
}

impl Default for ThinkingCoordinator {
    fn default() -> Self {
        Self::new()
    }
}

/// 问题类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemType {
    /// 知识缺口（检索事实不足）
    KnowledgeGap,
    /// 因果解释问题
    CausalExplanation,
    /// 未知领域问题
    UnknownDomain,
    /// 过于具体的问题
    TooSpecific,
    /// 通用问题
    General,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_thinking_result_creation() {
        let result = ThinkingResult::new(
            ThinkingToolType::Hypothesis,
            "测试结论".to_string(),
            0.5,
            "[假设] 测试标注".to_string(),
        );

        assert!(result.success);
        assert_eq!(result.tool_type, ThinkingToolType::Hypothesis);
    }

    #[test]
    fn test_thinking_result_failed() {
        let result = ThinkingResult::failed(
            ThinkingToolType::Analogy,
            "测试失败".to_string(),
        );

        assert!(!result.success);
    }

    #[test]
    fn test_coordinator_creation() {
        let coordinator = ThinkingCoordinator::new();
        assert!((coordinator.confidence_threshold - 0.7).abs() < 0.01);
    }

    #[test]
    fn test_should_activate() {
        let coordinator = ThinkingCoordinator::new();

        assert!(coordinator.should_activate(0.5));
        assert!(!coordinator.should_activate(0.8));
    }

    #[test]
    fn test_detect_problem_type() {
        let coordinator = ThinkingCoordinator::new();

        // 知识缺口
        assert_eq!(
            coordinator.detect_problem_type("测试问题", 1),
            ProblemType::KnowledgeGap
        );

        // 因果解释
        assert_eq!(
            coordinator.detect_problem_type("为什么会这样？", 5),
            ProblemType::CausalExplanation
        );

        // 未知领域
        assert_eq!(
            coordinator.detect_problem_type("如何解析文件？", 5),
            ProblemType::UnknownDomain
        );
    }

    #[test]
    fn test_execute_abstraction() {
        let mut coordinator = ThinkingCoordinator::new();

        let result = coordinator.execute_abstraction("如何解析.toml文件？");

        assert!(result.success);
        assert!(result.chain_annotation.contains("[抽象]"));
    }

    #[test]
    fn test_activate_thinking_tools() {
        let mut coordinator = ThinkingCoordinator::new();
        let facts: HashSet<String> = vec!["测试事实".to_string()].into_iter().collect();

        let results = coordinator.activate("如何解析配置文件？", &facts, 1);

        // 应该有多个策略结果
        assert!(!results.is_empty());

        // 至少有一个成功的
        assert!(results.iter().any(|r| r.success));
    }

    #[test]
    fn test_select_best() {
        let coordinator = ThinkingCoordinator::new();

        let results = vec![
            ThinkingResult::new(ThinkingToolType::Hypothesis, "低置信度".to_string(), 0.3, "标注1".to_string()),
            ThinkingResult::new(ThinkingToolType::Analogy, "高置信度".to_string(), 0.7, "标注2".to_string()),
        ];

        let best = coordinator.select_best(&results);
        assert!(best.is_some());
        assert_eq!(best.unwrap().confidence, 0.7);
    }
}
