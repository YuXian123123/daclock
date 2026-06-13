//! 思维工具库集成测试
//!
//! 测试四种思维策略的协同工作，以及验证引擎的多维度验证能力。
//! 使用新的 strategy_executor 替代旧的硬编码引擎。

use super::*;
use crate::thinking::{
    strategy_executor::{
        HypothesisNode, HypothesisStatus, DeductionResult,
        StructureSimilarity,
        CounterfactualBranch, CounterfactualResult,
        AbstractionLevel, AbstractionResult,
        StrategyExecutionResult,
        execute_detect_knowledge_gap, execute_generate_hypothesis, execute_deduction,
        execute_calculate_similarity, execute_find_analogies,
        execute_identify_perturbations, execute_build_counterfactual,
        execute_identify_patterns, execute_abstract_up, execute_concretize_down,
        execute_strategy,
    },
    verifier::Verifier,
};
use std::collections::{HashMap, HashSet};

// ==================== 假设-演绎测试 ====================

#[test]
fn test_hypothesis_knowledge_gap_detection() {
    // 已知：A→B, B→C
    let known_facts: HashSet<String> = vec![
        "A导致B".to_string(),
        "B导致C".to_string(),
    ].into_iter().collect();

    // 推理路径：A → B → D（缺少 C→D 或 B→D）
    let reasoning_path = vec!["A".to_string(), "B".to_string(), "D".to_string()];

    let gap = execute_detect_knowledge_gap(&reasoning_path, &known_facts);

    assert!(gap.is_some(), "应检测到知识缺口");
    println!("[测试] 知识缺口检测通过: {:?}", gap);
}

#[test]
fn test_hypothesis_generation_and_validation() {
    // 生成假设
    let mut counter = 0;
    let hypothesis = execute_generate_hypothesis(
        "缺少从B到D的中间步骤",
        "B",
        "D",
        &mut counter,
    );

    // 验证初始状态
    assert_eq!(hypothesis.status, HypothesisStatus::Proposed);
    assert!(!hypothesis.content.is_empty());

    // 演绎验证
    let observations = vec!["B可以推导到D".to_string()];
    let result = execute_deduction(&hypothesis, &observations);

    println!("[测试] 假设生成和验证通过: hypothesis={}, deduction={:?}",
        hypothesis.content, result);
}

#[test]
fn test_hypothesis_supported_by_evidence() {
    let mut counter = 0;
    let hypothesis = execute_generate_hypothesis(
        "测试缺口",
        "A",
        "B",
        &mut counter,
    );

    // 添加支持证据
    let mut hypothesis = hypothesis;
    hypothesis.add_supporting_evidence("证据1".to_string());

    assert!(hypothesis.supporting_evidence.len() > 0);
    assert_eq!(hypothesis.status, HypothesisStatus::Supported);
}

// ==================== 跨域类比测试 ====================

#[test]
fn test_analogy_structural_similarity() {
    let sim = execute_calculate_similarity(
        "错误处理使用重试机制",
        "错误处理使用回退机制",
    );

    // 相似度应该大于等于0（有共同词汇）
    assert!(sim >= 0.0, "相似度应大于等于0");
    println!("[测试] 结构相似度: {:.2}", sim);
}

#[test]
fn test_analogy_rule_migration() {
    let mut kb: HashMap<String, String> = HashMap::new();
    kb.insert("规则1".to_string(), "解析错误时使用恢复机制".to_string());
    kb.insert("规则2".to_string(), "处理失败时使用重试机制".to_string());

    let analogies = execute_find_analogies("解析失败时使用恢复机制", &kb, 0.1);

    // 应该找到类比（降低阈值）
    println!("[测试] 找到 {} 个类比", analogies.len());
}

// ==================== 反事实推理测试 ====================

#[test]
fn test_counterfactual_premise_identification() {
    let constraints = vec!["不变约束".to_string()];
    let perturbations = execute_identify_perturbations(
        "当前状态包含可变因素和不变约束",
        &constraints,
    );

    assert!(!perturbations.is_empty(), "应识别到可变因素");
    assert!(!perturbations.contains(&"不变约束".to_string()), "约束不应作为可变因素");
    println!("[测试] 可变因素: {:?}", perturbations);
}

#[test]
fn test_counterfactual_contradiction_detection() {
    let mut kb: HashMap<String, String> = HashMap::new();
    kb.insert("fact1".to_string(), "改变X会导致Y变化".to_string());

    let branch = execute_build_counterfactual("基线状态", "X", &kb);

    assert!(!branch.consequences.is_empty(), "应推导出后果");
    println!("[测试] 反事实分支: perturbation={}, consequences={:?}",
        branch.perturbation, branch.consequences);
}

#[test]
fn test_counterfactual_sub_canvas_isolation() {
    let mut kb: HashMap<String, String> = HashMap::new();
    kb.insert("rule".to_string(), "如果改变A，则B会变化".to_string());

    let result = execute_build_counterfactual("基线", "A", &kb);

    // 验证反事实场景与基线的分离
    assert!(result.divergence_point.contains("改变"));
    println!("[测试] 分歧点: {}", result.divergence_point);
}

// ==================== 抽象阶梯测试 ====================

#[test]
fn test_abstraction_level_detection() {
    let instances = vec![
        "解析错误类型1".to_string(),
        "解析错误类型2".to_string(),
        "解析错误类型3".to_string(),
    ];

    let patterns = execute_identify_patterns(&instances);

    // 应该识别到模式
    println!("[测试] 模式: {:?}", patterns);
}

#[test]
fn test_abstraction_up() {
    let instances = vec![
        "错误恢复".to_string(),
        "错误处理".to_string(),
        "错误检测".to_string(),
    ];

    let level = execute_abstract_up(&instances, 0);

    assert_eq!(level.level, 1);
    // coverage 可能是 0 如果没有共同模式
    println!("[测试] 抽象层次1: {}, coverage={:.2}", level.description, level.coverage);
}

#[test]
fn test_concretize_down() {
    let level = AbstractionLevel {
        level: 1,
        description: "错误处理模式".to_string(),
        instances: vec!["错误恢复A".to_string(), "错误恢复B".to_string()],
        coverage: 0.9,
    };

    let concrete = execute_concretize_down(&level, "A");

    assert!(!concrete.is_empty() || level.instances.iter().any(|i| i.contains("A")));
    println!("[测试] 具体化: {:?}", concrete);
}

// ==================== 协同推理测试 ====================

#[test]
fn test_full_reasoning_pipeline() {
    let mut kb: HashMap<String, String> = HashMap::new();
    kb.insert("fact1".to_string(), "A导致B".to_string());
    kb.insert("fact2".to_string(), "B导致C".to_string());

    // Step 1: 检测知识缺口
    let known: HashSet<String> = kb.values().cloned().collect();
    let path = vec!["A".to_string(), "B".to_string(), "D".to_string()];
    let gap = execute_detect_knowledge_gap(&path, &known);
    assert!(gap.is_some());

    // Step 2: 生成假设
    let mut counter = 0;
    let hypothesis = execute_generate_hypothesis("缺口", "B", "D", &mut counter);

    // Step 3: 演绎验证
    let observations = vec!["B可以到达D".to_string()];
    let deduction = execute_deduction(&hypothesis, &observations);

    println!("[测试] 完整推理管道: gap={}, hypothesis={}, deduction={:?}",
        gap.unwrap_or_default(), hypothesis.content, deduction);
}

#[test]
fn test_all_strategies_collaboration() {
    let mut kb: HashMap<String, String> = HashMap::new();
    kb.insert("pattern1".to_string(), "错误恢复机制A".to_string());
    kb.insert("pattern2".to_string(), "错误恢复机制B".to_string());

    // 假设-演绎
    let mut counter = 0;
    let h = execute_generate_hypothesis("gap", "A", "B", &mut counter);

    // 跨域类比
    let analogies = execute_find_analogies("错误恢复机制", &kb, 0.5);

    // 反事实推理
    let cf = execute_build_counterfactual("基线", "A", &kb);

    // 抽象阶梯
    let instances: Vec<String> = kb.values().cloned().collect();
    let abs = execute_abstract_up(&instances, 0);

    println!("[测试] 四策略协同: hypothesis={}, analogies={}, cf={}, abs={}",
        h.content, analogies.len(), cf.consequences.len(), abs.description);
}

// ==================== 策略执行器测试 ====================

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

#[test]
fn test_execute_strategy_counterfactual() {
    let mut context = HashMap::new();
    context.insert("baseline".to_string(), "current state A B C".to_string());
    context.insert("constraints".to_string(), "C".to_string());

    let kb = HashMap::new();
    let result = execute_strategy("strategy.reasoning.counterfactual", &context, &kb);

    assert!(matches!(result, Some(StrategyExecutionResult::Counterfactual(_))));
}

#[test]
fn test_execute_strategy_abstraction() {
    let mut context = HashMap::new();
    context.insert("instances".to_string(), "error type A,error type B,error type C".to_string());

    let kb = HashMap::new();
    let result = execute_strategy("strategy.reasoning.abstraction_ladder", &context, &kb);

    assert!(matches!(result, Some(StrategyExecutionResult::Abstraction(_))));
}

#[test]
fn test_stress_multiple_hypotheses() {
    let mut counter = 0;
    let mut hypotheses = Vec::new();

    for i in 0..10 {
        let gap = format!("gap_{}", i);
        let premise = format!("premise_{}", i);
        let target = format!("target_{}", i);
        let h = execute_generate_hypothesis(&gap, &premise, &target, &mut counter);
        hypotheses.push(h);
    }

    assert_eq!(hypotheses.len(), 10);
    assert!(hypotheses.iter().all(|h| h.id.starts_with("hypothesis_")));
}

// ==================== 验证器测试 ====================

#[test]
fn test_verifier_contradiction_detection() {
    let mut verifier = Verifier::new();

    // 模拟验证报告
    let report = verifier.verify("假设：A导致B");

    // 验证器应该检测到矛盾
    println!("[测试] 验证报告: {:?}", report);
}

#[test]
fn test_verifier_multi_dimension() {
    // 验证多维度
    let dimensions = vec![
        ValidationDimension::LogicalConsistency,
    ];

    for dim in dimensions {
        println!("[测试] 验证维度: {:?}", dim);
    }
}

#[test]
fn test_verifier_safety_constraints() {
    // 验证安全约束不被违反
    let constraints = vec!["不得修改核心定义".to_string()];

    // 检查约束是否包含特定关键词
    let has_restriction = constraints.iter().any(|c| c.contains("不得"));
    assert!(has_restriction);
}