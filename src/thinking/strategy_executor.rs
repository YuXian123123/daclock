//! 策略执行器 - 封装四个思维策略的核心执行逻辑
//!
//! 从旧的硬编码引擎迁移而来，现在由 MD 策略文档驱动调度。

use std::collections::{HashMap, HashSet};

// ============================================================================
// 假设-演绎策略执行
// ============================================================================

/// 演绎结果
#[derive(Debug, Clone)]
pub enum DeductionResult {
    /// 与观察一致
    Consistent(String),
    /// 与观察矛盾
    Contradictory(String),
    /// 无法验证
    Inconclusive,
}

/// 假设节点
#[derive(Debug, Clone)]
pub struct HypothesisNode {
    pub id: String,
    pub content: String,
    pub gap_description: String,
    pub status: HypothesisStatus,
    pub supporting_evidence: Vec<String>,
    pub refuting_evidence: Vec<String>,
}

/// 假设状态
#[derive(Debug, Clone, PartialEq)]
pub enum HypothesisStatus {
    Proposed,
    Testing,
    Supported,
    Refuted,
    Confirmed,
}

impl HypothesisNode {
    pub fn new(id: String, content: String, gap_description: String) -> Self {
        Self {
            id,
            content,
            gap_description,
            status: HypothesisStatus::Proposed,
            supporting_evidence: Vec::new(),
            refuting_evidence: Vec::new(),
        }
    }

    pub fn add_supporting_evidence(&mut self, evidence: String) {
        self.supporting_evidence.push(evidence);
        if self.status == HypothesisStatus::Proposed || self.status == HypothesisStatus::Testing {
            self.status = HypothesisStatus::Supported;
        }
    }

    pub fn add_refuting_evidence(&mut self, evidence: String) {
        self.refuting_evidence.push(evidence);
        self.status = HypothesisStatus::Refuted;
    }
}

/// 执行假设-演绎策略：检测知识缺口
pub fn execute_detect_knowledge_gap(
    reasoning_path: &[String],
    known_facts: &HashSet<String>,
) -> Option<String> {
    for i in 0..reasoning_path.len().saturating_sub(1) {
        let current = &reasoning_path[i];
        let next = &reasoning_path[i + 1];

        let has_direct_connection = known_facts.iter().any(|fact| {
            fact.contains(current) && fact.contains(next)
        });

        if !has_direct_connection {
            return Some(format!(
                "无法从「{}」直接推导到「{}」，缺少中间事实",
                current.chars().take(30).collect::<String>(),
                next.chars().take(30).collect::<String>()
            ));
        }
    }
    None
}

/// 执行假设-演绎策略：生成假设
pub fn execute_generate_hypothesis(
    gap_description: &str,
    premise: &str,
    target: &str,
    hypothesis_counter: &mut usize,
) -> HypothesisNode {
    *hypothesis_counter += 1;
    let id = format!("hypothesis_{}", hypothesis_counter);
    let content = format!(
        "假设：从「{}」可以推导到「{}」",
        premise.chars().take(20).collect::<String>(),
        target.chars().take(20).collect::<String>()
    );
    HypothesisNode::new(id, content, gap_description.to_string())
}

/// 执行假设-演绎策略：演绎验证
pub fn execute_deduction(
    hypothesis: &HypothesisNode,
    observations: &[String],
) -> DeductionResult {
    // 简化的演绎验证：检查假设内容是否与观察一致
    let hypothesis_lower = hypothesis.content.to_lowercase();

    for obs in observations {
        let obs_lower = obs.to_lowercase();
        // 如果观察中包含假设的关键词，视为支持
        if hypothesis_lower.split_whitespace()
            .any(|word| obs_lower.contains(word) && word.len() > 2)
        {
            return DeductionResult::Consistent(obs.clone());
        }
        // 如果观察明确否定假设
        if obs_lower.contains("不") && hypothesis_lower.split_whitespace()
            .any(|word| obs_lower.contains(word))
        {
            return DeductionResult::Contradictory(obs.clone());
        }
    }
    DeductionResult::Inconclusive
}

// ============================================================================
// 跨域类比策略执行
// ============================================================================

/// 结构相似性
#[derive(Debug, Clone)]
pub struct StructureSimilarity {
    pub source_structure: String,
    pub target_structure: String,
    pub mapping: HashMap<String, String>,
    pub confidence: f32,
}

/// 执行跨域类比策略：计算结构相似度
pub fn execute_calculate_similarity(
    source: &str,
    target: &str,
) -> f32 {
    let source_words: HashSet<&str> = source.split_whitespace().collect();
    let target_words: HashSet<&str> = target.split_whitespace().collect();

    let intersection = source_words.intersection(&target_words).count();
    let union = source_words.union(&target_words).count();

    if union == 0 {
        0.0
    } else {
        intersection as f32 / union as f32
    }
}

/// 执行跨域类比策略：查找类比
pub fn execute_find_analogies(
    problem: &str,
    knowledge_base: &HashMap<String, String>,
    threshold: f32,
) -> Vec<StructureSimilarity> {
    let mut analogies = Vec::new();

    for (key, value) in knowledge_base {
        let similarity = execute_calculate_similarity(problem, value);
        if similarity >= threshold {
            let mut mapping = HashMap::new();
            mapping.insert("source".to_string(), key.clone());
            mapping.insert("target".to_string(), problem.to_string());

            analogies.push(StructureSimilarity {
                source_structure: key.clone(),
                target_structure: problem.to_string(),
                mapping,
                confidence: similarity,
            });
        }
    }

    // 按置信度排序
    analogies.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap());
    analogies
}

// ============================================================================
// 反事实推理策略执行
// ============================================================================

/// 反事实分支
#[derive(Debug, Clone)]
pub struct CounterfactualBranch {
    pub perturbation: String,
    pub consequences: Vec<String>,
    pub divergence_point: String,
}

/// 反事实结果
#[derive(Debug, Clone)]
pub struct CounterfactualResult {
    pub baseline: String,
    pub counterfactuals: Vec<CounterfactualBranch>,
    pub insights: Vec<String>,
}

/// 执行反事实推理策略：识别可变因素
pub fn execute_identify_perturbations(
    current_state: &str,
    constraints: &[String],
) -> Vec<String> {
    let mut perturbations = Vec::new();

    // 提取状态中的关键词作为可变因素
    for word in current_state.split_whitespace() {
        // 排除约束中的词
        if !constraints.iter().any(|c| c.contains(word)) {
            perturbations.push(word.to_string());
        }
    }

    // 去重
    perturbations.sort();
    perturbations.dedup();
    perturbations
}

/// 执行反事实推理策略：构建反事实场景
pub fn execute_build_counterfactual(
    baseline: &str,
    perturbation: &str,
    knowledge_base: &HashMap<String, String>,
) -> CounterfactualBranch {
    let mut consequences = Vec::new();

    // 基于知识库推导后果
    for (_, fact) in knowledge_base {
        if fact.contains(perturbation) {
            consequences.push(fact.clone());
        }
    }

    // 找到分歧点
    let divergence_point = format!("改变「{}」", perturbation);

    CounterfactualBranch {
        perturbation: perturbation.to_string(),
        consequences,
        divergence_point,
    }
}

// ============================================================================
// 抽象阶梯策略执行
// ============================================================================

/// 抽象层次
#[derive(Debug, Clone)]
pub struct AbstractionLevel {
    pub level: usize,
    pub description: String,
    pub instances: Vec<String>,
    pub coverage: f32,
}

/// 抽象结果
#[derive(Debug, Clone)]
pub struct AbstractionResult {
    pub levels: Vec<AbstractionLevel>,
    pub optimal_level: usize,
    pub generalization: String,
}

/// 执行抽象阶梯策略：识别模式
pub fn execute_identify_patterns(
    instances: &[String],
) -> Vec<String> {
    let mut patterns = Vec::new();
    let mut word_counts: HashMap<String, usize> = HashMap::new();

    // 统计词频
    for instance in instances {
        for word in instance.split_whitespace() {
            *word_counts.entry(word.to_lowercase()).or_insert(0) += 1;
        }
    }

    // 出现超过一次的词视为模式
    let threshold = (instances.len() as f32 * 0.5).ceil() as usize;
    for (word, count) in word_counts {
        if count >= threshold.max(2) {
            patterns.push(word);
        }
    }

    patterns
}

/// 执行抽象阶梯策略：提升抽象层次
pub fn execute_abstract_up(
    instances: &[String],
    current_level: usize,
) -> AbstractionLevel {
    let patterns = execute_identify_patterns(instances);

    let description = if patterns.is_empty() {
        format!("第{}层抽象：无明显模式", current_level + 1)
    } else {
        format!("第{}层抽象：{}", current_level + 1, patterns.join(", "))
    };

    // 计算覆盖率
    let coverage = if instances.is_empty() {
        0.0
    } else {
        let covered = instances.iter()
            .filter(|inst| patterns.iter().any(|p| inst.to_lowercase().contains(p)))
            .count();
        covered as f32 / instances.len() as f32
    };

    AbstractionLevel {
        level: current_level + 1,
        description,
        instances: instances.to_vec(),
        coverage,
    }
}

/// 执行抽象阶梯策略：下降到具体
pub fn execute_concretize_down(
    abstraction: &AbstractionLevel,
    target_instance: &str,
) -> Vec<String> {
    let mut concrete = Vec::new();

    // 从抽象层提取与目标实例相关的具体内容
    for instance in &abstraction.instances {
        if instance.contains(target_instance) || target_instance.contains(instance) {
            concrete.push(instance.clone());
        }
    }

    concrete
}

// ============================================================================
// 统一策略执行接口
// ============================================================================

/// 策略执行结果
#[derive(Debug, Clone)]
pub enum StrategyExecutionResult {
    Hypothesis(HypothesisNode, DeductionResult),
    Analogy(Vec<StructureSimilarity>),
    Counterfactual(CounterfactualResult),
    Abstraction(AbstractionResult),
}

/// 根据策略 ID 执行对应策略
pub fn execute_strategy(
    strategy_id: &str,
    context: &HashMap<String, String>,
    knowledge_base: &HashMap<String, String>,
) -> Option<StrategyExecutionResult> {
    match strategy_id {
        "strategy.reasoning.hypothesis_deduction" => {
            // 从上下文提取参数
            let premise = context.get("premise").cloned().unwrap_or_default();
            let target = context.get("target").cloned().unwrap_or_default();
            let gap = context.get("gap").cloned().unwrap_or_default();

            let mut counter = 0;
            let hypothesis = execute_generate_hypothesis(&gap, &premise, &target, &mut counter);

            let observations: Vec<String> = context.get("observations")
                .map(|s| s.split(',').map(|o| o.trim().to_string()).collect())
                .unwrap_or_default();

            let deduction = execute_deduction(&hypothesis, &observations);

            Some(StrategyExecutionResult::Hypothesis(hypothesis, deduction))
        }

        "strategy.reasoning.cross_domain_analogy" => {
            let problem = context.get("problem").cloned().unwrap_or_default();
            let threshold = context.get("threshold")
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or(0.3);

            let analogies = execute_find_analogies(&problem, knowledge_base, threshold);
            Some(StrategyExecutionResult::Analogy(analogies))
        }

        "strategy.reasoning.counterfactual" => {
            let baseline = context.get("baseline").cloned().unwrap_or_default();
            let constraints: Vec<String> = context.get("constraints")
                .map(|s| s.split(',').map(|c| c.trim().to_string()).collect())
                .unwrap_or_default();

            let perturbations = execute_identify_perturbations(&baseline, &constraints);

            let counterfactuals: Vec<CounterfactualBranch> = perturbations.iter()
                .take(3) // 最多3个反事实场景
                .map(|p| execute_build_counterfactual(&baseline, p, knowledge_base))
                .collect();

            let insights = counterfactuals.iter()
                .flat_map(|cf| cf.consequences.clone())
                .take(5)
                .collect();

            Some(StrategyExecutionResult::Counterfactual(CounterfactualResult {
                baseline,
                counterfactuals,
                insights,
            }))
        }

        "strategy.reasoning.abstraction_ladder" => {
            let instances: Vec<String> = context.get("instances")
                .map(|s| s.split(',').map(|i| i.trim().to_string()).collect())
                .unwrap_or_default();

            let mut levels = Vec::new();
            let mut current_instances = instances.clone();

            // 构建抽象阶梯（最多3层）
            for level in 0..3 {
                let abstraction = execute_abstract_up(&current_instances, level);
                current_instances = vec![abstraction.description.clone()];
                levels.push(abstraction);
            }

            // 选择覆盖率最高的层次作为最优
            let optimal_level = levels.iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| a.coverage.partial_cmp(&b.coverage).unwrap())
                .map(|(i, _)| i)
                .unwrap_or(0);

            let generalization = levels.get(optimal_level)
                .map(|l| l.description.clone())
                .unwrap_or_default();

            Some(StrategyExecutionResult::Abstraction(AbstractionResult {
                levels,
                optimal_level,
                generalization,
            }))
        }

        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_knowledge_gap() {
        let reasoning_path = vec!["A".to_string(), "B".to_string(), "C".to_string()];
        let known_facts: HashSet<String> = ["A implies B".to_string()].into_iter().collect();

        let gap = execute_detect_knowledge_gap(&reasoning_path, &known_facts);
        assert!(gap.is_some()); // B -> C 缺少连接
    }

    #[test]
    fn test_generate_hypothesis() {
        let mut counter = 0;
        let hypothesis = execute_generate_hypothesis(
            "缺少中间步骤",
            "A",
            "C",
            &mut counter
        );

        assert_eq!(hypothesis.id, "hypothesis_1");
        assert!(hypothesis.content.contains("A"));
        assert!(hypothesis.content.contains("C"));
    }

    #[test]
    fn test_calculate_similarity() {
        let sim = execute_calculate_similarity("hello world", "hello rust");
        assert!(sim > 0.0 && sim < 1.0);

        let sim_same = execute_calculate_similarity("hello", "hello");
        assert_eq!(sim_same, 1.0);
    }

    #[test]
    fn test_find_analogies() {
        let mut kb = HashMap::new();
        kb.insert("pattern1".to_string(), "error handling with retry".to_string());
        kb.insert("pattern2".to_string(), "error handling with fallback".to_string());

        let analogies = execute_find_analogies("error handling with retry", &kb, 0.5);
        assert!(!analogies.is_empty());
    }

    #[test]
    fn test_identify_perturbations() {
        let constraints = vec!["immutable".to_string()];
        let perturbations = execute_identify_perturbations("change value immutable", &constraints);

        assert!(!perturbations.contains(&"immutable".to_string()));
    }

    #[test]
    fn test_identify_patterns() {
        let instances = vec![
            "error type A".to_string(),
            "error type B".to_string(),
            "error type C".to_string(),
        ];

        let patterns = execute_identify_patterns(&instances);
        assert!(patterns.contains(&"error".to_string()) || patterns.contains(&"type".to_string()));
    }

    #[test]
    fn test_abstract_up() {
        let instances = vec![
            "parse error".to_string(),
            "parse success".to_string(),
        ];

        let level = execute_abstract_up(&instances, 0);
        assert_eq!(level.level, 1);
        assert!(level.coverage > 0.0);
    }

    #[test]
    fn test_execute_strategy_hypothesis() {
        let mut context = HashMap::new();
        context.insert("premise".to_string(), "A".to_string());
        context.insert("target".to_string(), "B".to_string());
        context.insert("gap".to_string(), "missing step".to_string());

        let kb = HashMap::new();
        let result = execute_strategy("strategy.reasoning.hypothesis_deduction", &context, &kb);

        assert!(matches!(result, Some(StrategyExecutionResult::Hypothesis(_, _))));
    }

    #[test]
    fn test_execute_strategy_analogy() {
        let mut context = HashMap::new();
        context.insert("problem".to_string(), "error handling".to_string());

        let mut kb = HashMap::new();
        kb.insert("pattern".to_string(), "error handling pattern".to_string());

        let result = execute_strategy("strategy.reasoning.cross_domain_analogy", &context, &kb);

        assert!(matches!(result, Some(StrategyExecutionResult::Analogy(_))));
    }
}
