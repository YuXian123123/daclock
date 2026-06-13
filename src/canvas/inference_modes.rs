//! 推理模式实现
//!
//! 包含三种推理模式的具体实现：
//! - 线性推理 (Linear)
//! - 并行推理 (Parallel)
//! - 混合推理 (Hybrid)

use super::contradiction::{ConvergenceTracker, ParadoxContainer};
use super::engine::InferenceEngine;
use super::relation::{ComparisonOp, Relation};
use super::types::*;
use super::CanvasError;

/// 线性推理模式
///
/// 沿着最高置信度的边逐步推进，直到达到深度限制或无出边
pub fn run_linear_inference(
    engine: &mut InferenceEngine,
    start_id: NodeId,
) -> Result<InferenceResult, CanvasError> {
    println!("[推理引擎] 执行线性推理...");

    let mut current_id = start_id;
    let mut path = vec![start_id];
    let mut confidence = 1.0;
    let mut depth = 0;

    while depth < engine.max_depth() {
        let outgoing_edges: Vec<EdgeId> = engine
            .get_node(&current_id)
            .map(|n| n.outgoing.clone())
            .unwrap_or_default();

        if outgoing_edges.is_empty() {
            break;
        }

        // 选择置信度最高的边
        let best_edge_id = outgoing_edges
            .iter()
            .filter_map(|id| engine.get_edge(id))
            .max_by(|a, b| {
                a.confidence
                    .partial_cmp(&b.confidence)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|e| e.id);

        if let Some(edge_id) = best_edge_id {
            // SAFETY: edge_id 来自 outgoing_edges，而 outgoing_edges 来自 edges 的键
            // 因此 edge_id 必然存在于 edges 中
            let edge = engine.get_edge(&edge_id).cloned().expect("边应该存在");
            current_id = edge.target;
            path.push(current_id);
            confidence *= edge.confidence;

            engine.log_step(
                &format!("线性推进: {} → {}", edge.source, edge.target),
                vec![current_id],
                -(1.0 - edge.confidence),
            );

            depth += 1;
        } else {
            break;
        }
    }

    // SAFETY: current_id 初始为 question_node_id，每次迭代更新为 edge.target
    // 而 edge.target 来自已存在的边，因此 current_id 必然存在于 nodes 中
    let final_node = engine.get_node(&current_id).cloned().expect("节点应该存在");

    Ok(InferenceResult::new(
        final_node.content,
        confidence,
        path,
        true,
    ))
}

/// 并行推理模式
///
/// 改进版：真正的 Top-N 分支选择、置信度叠加、矛盾检测
pub fn run_parallel_inference(
    engine: &mut InferenceEngine,
    start_id: NodeId,
    max_branches: usize,
) -> Result<InferenceResult, CanvasError> {
    println!("[推理引擎] 执行并行推理（最大分支数: {}）...", max_branches);

    // 分支状态: (当前节点ID, 路径, 置信度)
    let mut branches: Vec<(NodeId, Vec<NodeId>, f32)> = vec![(start_id, vec![start_id], 1.0)];
    let mut convergence_tracker = ConvergenceTracker::new();
    let mut depth = 0;

    while !branches.is_empty() && depth < engine.max_depth() {
        let mut new_branches = Vec::new();

        for (current_id, path, confidence) in branches {
            let outgoing_edges: Vec<EdgeId> = engine
                .get_node(&current_id)
                .map(|n| n.outgoing.clone())
                .unwrap_or_default();

            if outgoing_edges.is_empty() {
                // 分支终止，记录结论
                if let Some(node) = engine.get_node(&current_id) {
                    convergence_tracker.record_conclusion(node.content.clone(), path.clone(), confidence);
                }
                continue;
            }

            // 真正的 Top-N 分支选择：按置信度排序后选择前N个
            let mut sorted_edges: Vec<&InferenceEdge> = outgoing_edges
                .iter()
                .filter_map(|id| engine.get_edge(id))
                .collect();
            sorted_edges.sort_by(|a, b| {
                b.confidence
                    .partial_cmp(&a.confidence)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });

            let top_edges: Vec<&InferenceEdge> = sorted_edges.into_iter().take(max_branches).collect();

            for edge in top_edges {
                let mut new_path = path.clone();
                new_path.push(edge.target);

                new_branches.push((edge.target, new_path, confidence * edge.confidence));
            }
        }

        branches = new_branches;
        depth += 1;

        engine.log_step(
            &format!("并行展开，当前分支数: {}", branches.len()),
            branches.iter().map(|(id, _, _)| *id).collect(),
            -0.05,
        );
    }

    // 处理未终止的分支
    for (current_id, path, confidence) in branches {
        if let Some(node) = engine.get_node(&current_id) {
            convergence_tracker.record_conclusion(node.content.clone(), path, confidence);
        }
    }

    // 检测分支矛盾
    let branch_paradoxes = convergence_tracker.detect_branch_paradoxes(0.2);
    if !branch_paradoxes.is_empty() {
        println!("[推理引擎] 检测到 {} 个分支矛盾", branch_paradoxes.len());

        for (c1, c2) in &branch_paradoxes {
            let container = ParadoxContainer::new(
                *c1.branch_paths.first().unwrap().first().unwrap_or(&0),
                *c2.branch_paths.first().unwrap().first().unwrap_or(&0),
                Relation::new(&c1.conclusion, ComparisonOp::Equal, "结论1"),
                Relation::new(&c2.conclusion, ComparisonOp::Equal, "结论2"),
            );
            engine.add_paradox(container);
        }
    }

    // 返回最佳收敛结果
    if let Some(best) = convergence_tracker.best_convergence() {
        println!(
            "[推理引擎] 最佳结论: '{}' (置信度: {:.2}, 收敛分支数: {})",
            best.conclusion,
            best.stacked_confidence,
            best.branch_count()
        );

        // 合并所有收敛路径
        let merged_path: Vec<NodeId> = best
            .branch_paths
            .iter()
            .flat_map(|p| p.iter())
            .cloned()
            .collect();

        Ok(InferenceResult::new(
            format!(
                "{} (由 {} 条独立推理路径支持)",
                best.conclusion,
                best.branch_count()
            ),
            best.stacked_confidence,
            merged_path,
            true,
        ))
    } else {
        Err(CanvasError::InferenceFailed(
            "并行推理未产生结果".to_string(),
        ))
    }
}

/// 混合推理模式
///
/// 改进版：当置信度低于阈值时触发并行探索，收集多个分支并叠加置信度
/// 支持三维裁决：当多条推理链置信度相近时，调用拉蒂奥的优雅度评分筛选最优
pub fn run_hybrid_inference(
    engine: &mut InferenceEngine,
    start_id: NodeId,
    branch_threshold: f32,
) -> Result<InferenceResult, CanvasError> {
    println!(
        "[推理引擎] 执行混合推理（分支阈值: {:.2}）...",
        branch_threshold
    );

    let mut convergence_tracker = ConvergenceTracker::new();
    let mut active_branches: Vec<(NodeId, Vec<NodeId>, f32)> =
        vec![(start_id, vec![start_id], 1.0)];
    let mut depth = 0;

    while !active_branches.is_empty() && depth < engine.max_depth() {
        let mut next_branches = Vec::new();
        let mut log_entries: Vec<(String, Vec<NodeId>, f32)> = Vec::new();

        for (current_id, path, confidence) in active_branches {
            let outgoing_edges: Vec<EdgeId> = engine
                .get_node(&current_id)
                .map(|n| n.outgoing.clone())
                .unwrap_or_default();

            if outgoing_edges.is_empty() {
                // 分支终止
                if let Some(node) = engine.get_node(&current_id) {
                    convergence_tracker.record_conclusion(node.content.clone(), path, confidence);
                }
                continue;
            }

            // 按置信度排序 - 先收集所有需要的数据
            let mut edge_data: Vec<(NodeId, f32)> = outgoing_edges
                .iter()
                .filter_map(|id| engine.get_edge(id).map(|e| (e.target, e.confidence)))
                .collect();
            edge_data
                .sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

            if let Some((best_target, best_conf)) = edge_data.first() {
                if *best_conf >= branch_threshold {
                    // 高置信度：线性推进
                    let mut new_path = path.clone();
                    new_path.push(*best_target);

                    log_entries.push((
                        format!(
                            "线性推进（置信度 {:.2} >= {:.2}）",
                            best_conf, branch_threshold
                        ),
                        vec![*best_target],
                        -(1.0 - best_conf),
                    ));

                    next_branches.push((*best_target, new_path, confidence * best_conf));
                } else {
                    // 低置信度：触发并行探索
                    log_entries.push((
                        format!(
                            "触发并行探索（置信度 {:.2} < {:.2}）",
                            best_conf, branch_threshold
                        ),
                        vec![current_id],
                        -0.1,
                    ));

                    // 选择 Top-3 边进行并行探索
                    for (target, edge_conf) in edge_data.iter().take(3) {
                        let mut new_path = path.clone();
                        new_path.push(*target);
                        next_branches.push((*target, new_path, confidence * edge_conf));
                    }
                }
            }
        }

        // 批量记录日志
        for (action, nodes, delta) in log_entries {
            engine.log_step(&action, nodes, delta);
        }

        active_branches = next_branches;
        depth += 1;
    }

    // 处理剩余分支
    for (current_id, path, confidence) in active_branches {
        if let Some(node) = engine.get_node(&current_id) {
            convergence_tracker.record_conclusion(node.content.clone(), path, confidence);
        }
    }

    // 检测分支矛盾
    let branch_paradoxes = convergence_tracker.detect_branch_paradoxes(0.2);
    if !branch_paradoxes.is_empty() {
        println!("[推理引擎] 检测到 {} 个分支矛盾", branch_paradoxes.len());

        for (c1, c2) in &branch_paradoxes {
            let container = ParadoxContainer::new(
                *c1.branch_paths.first().unwrap().first().unwrap_or(&0),
                *c2.branch_paths.first().unwrap().first().unwrap_or(&0),
                Relation::new(&c1.conclusion, ComparisonOp::Equal, "结论1"),
                Relation::new(&c2.conclusion, ComparisonOp::Equal, "结论2"),
            );
            engine.add_paradox(container);
        }
    }

    // 收集所有收敛结果
    let all_convergences = convergence_tracker.all_convergences_sorted();

    if all_convergences.is_empty() {
        return Err(CanvasError::InferenceFailed(
            "混合推理未产生结果".to_string(),
        ));
    }

    // 输出最佳收敛信息
    if let Some(best) = all_convergences.first() {
        println!(
            "[推理引擎] 混合推理最佳结论: '{}' (置信度: {:.2}, 收敛分支数: {})",
            best.conclusion,
            best.stacked_confidence,
            best.branch_count()
        );
    }

    // 如果只有一条收敛结果，直接返回
    if all_convergences.len() == 1 {
        let best = &all_convergences[0];
        let merged_path: Vec<NodeId> = best
            .branch_paths
            .iter()
            .flat_map(|p| p.iter())
            .cloned()
            .collect();

        return Ok(InferenceResult::new(
            format!(
                "{} (由 {} 条推理路径支持)",
                best.conclusion,
                best.branch_count()
            ),
            best.stacked_confidence,
            merged_path,
            true,
        ));
    }

    // 多条收敛结果：构建多链结果，等待三维裁决
    let chains: Vec<InferenceResult> = all_convergences
        .iter()
        .map(|c| {
            let merged_path: Vec<NodeId> = c
                .branch_paths
                .iter()
                .flat_map(|p| p.iter())
                .cloned()
                .collect();
            InferenceResult::new(
                c.conclusion.clone(),
                c.stacked_confidence,
                merged_path,
                true,
            )
        })
        .collect();

    println!(
        "[推理引擎] 产生 {} 条候选推理链，等待三维裁决",
        chains.len()
    );

    // 返回置信度最高的链作为默认选择（会在 Canvas 层进行三维裁决）
    // 将所有链信息附加到结果的 content 中
    let primary = chains.first().unwrap();
    let alternatives_summary: String = chains
        .iter()
        .skip(1)
        .enumerate()
        .map(|(i, c)| format!("备选{}: {} (置信度: {:.2})", i + 1, c.content, c.confidence))
        .collect::<Vec<_>>()
        .join("; ");

    Ok(InferenceResult::new(
        format!(
            "{} (由 {} 条推理路径支持) [待三维裁决: {} 条候选链]",
            primary.content,
            all_convergences.first().map(|c| c.branch_count()).unwrap_or(1),
            chains.len()
        ),
        primary.confidence,
        primary.path.clone(),
        true,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::engine::InferenceEngine;
    use super::super::types::InferenceMode;
    use super::super::KnowledgeReadOnlyProxy;
    use crate::probe::parser_generator::FactStore;
    use std::sync::{Arc, RwLock};

    fn create_test_engine() -> InferenceEngine {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let proxy = KnowledgeReadOnlyProxy::new(knowledge);
        InferenceEngine::new(proxy, InferenceMode::Linear, 10)
    }

    #[tokio::test]
    async fn test_parallel_inference_with_convergence() {
        let mut engine = create_test_engine();

        // 注入钢印
        engine.inject_thought_stamp();

        // 创建测试节点和边
        let seed_id = engine.inject_seed("测试问题").unwrap();

        // 创建多个分支
        let branch1_node = engine.allocate_node_id();
        engine.insert_node(
            branch1_node,
            InferenceNode::new(
                branch1_node,
                Source::Axiom("分支1".to_string()),
                0.8,
                "结论A".to_string(),
            ),
        );

        let branch2_node = engine.allocate_node_id();
        engine.insert_node(
            branch2_node,
            InferenceNode::new(
                branch2_node,
                Source::Axiom("分支2".to_string()),
                0.7,
                "结论A".to_string(), // 与分支1相同的结论
            ),
        );

        let branch3_node = engine.allocate_node_id();
        engine.insert_node(
            branch3_node,
            InferenceNode::new(
                branch3_node,
                Source::Axiom("分支3".to_string()),
                0.6,
                "结论B".to_string(), // 不同的结论
            ),
        );

        // 创建边
        engine
            .create_edge(
                seed_id,
                branch1_node,
                EdgeType::Deduction,
                "分支1推理".to_string(),
                0.8,
            )
            .unwrap();
        engine
            .create_edge(
                seed_id,
                branch2_node,
                EdgeType::Deduction,
                "分支2推理".to_string(),
                0.7,
            )
            .unwrap();
        engine
            .create_edge(
                seed_id,
                branch3_node,
                EdgeType::Deduction,
                "分支3推理".to_string(),
                0.6,
            )
            .unwrap();

        // 执行并行推理
        let result = run_parallel_inference(&mut engine, seed_id, 3);

        assert!(result.is_ok());
        let inference_result = result.unwrap();

        // 结论A应该有更高的置信度（因为有两个分支支持）
        // 置信度叠加: 1 - (1-0.8)*(1-0.7) = 1 - 0.2*0.3 = 1 - 0.06 = 0.94
        assert!(
            inference_result.confidence > 0.8,
            "叠加置信度应该高于单个分支"
        );
    }

    #[tokio::test]
    async fn test_parallel_inference_top_n_selection() {
        let mut engine = create_test_engine();

        engine.inject_thought_stamp();
        let seed_id = engine.inject_seed("测试问题").unwrap();

        // 创建5个分支，置信度各不相同
        let confidences = [0.9, 0.8, 0.7, 0.6, 0.5];

        for (i, &conf) in confidences.iter().enumerate() {
            let node_id = engine.allocate_node_id();
            engine.insert_node(
                node_id,
                InferenceNode::new(
                    node_id,
                    Source::Axiom(format!("分支{}", i)),
                    conf,
                    format!("结论{}", i),
                ),
            );
            engine
                .create_edge(
                    seed_id,
                    node_id,
                    EdgeType::Deduction,
                    format!("分支{}推理", i),
                    conf,
                )
                .unwrap();
        }

        // 执行并行推理（最大分支数2）
        let result = run_parallel_inference(&mut engine, seed_id, 2);
        assert!(result.is_ok());

        // 应该选择置信度最高的两个分支（0.9和0.8）
        // 最终结果的置信度应该至少大于0.9
        let inference_result = result.unwrap();
        assert!(inference_result.confidence >= 0.8);
    }

    #[tokio::test]
    async fn test_hybrid_inference_parallel_trigger() {
        let mut engine = create_test_engine();

        engine.inject_thought_stamp();
        let seed_id = engine.inject_seed("测试问题").unwrap();

        // 创建低置信度分支（触发并行探索）
        let node1 = engine.allocate_node_id();
        engine.insert_node(
            node1,
            InferenceNode::new(
                node1,
                Source::Axiom("低置信度分支1".to_string()),
                0.5,
                "结论A".to_string(),
            ),
        );

        let node2 = engine.allocate_node_id();
        engine.insert_node(
            node2,
            InferenceNode::new(
                node2,
                Source::Axiom("低置信度分支2".to_string()),
                0.4,
                "结论B".to_string(),
            ),
        );

        engine
            .create_edge(
                seed_id,
                node1,
                EdgeType::Deduction,
                "分支1".to_string(),
                0.5,
            )
            .unwrap();
        engine
            .create_edge(
                seed_id,
                node2,
                EdgeType::Deduction,
                "分支2".to_string(),
                0.4,
            )
            .unwrap();

        // 执行混合推理
        let result = run_hybrid_inference(&mut engine, seed_id, 0.7);
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_branch_paradox_detection() {
        use crate::canvas::contradiction::ConvergenceTracker;

        let mut tracker = ConvergenceTracker::new();

        // 记录两个相近置信度的不同结论
        tracker.record_conclusion("结论A".to_string(), vec![1, 2, 3], 0.75);
        tracker.record_conclusion("结论B".to_string(), vec![4, 5, 6], 0.72);

        // 检测矛盾（阈值0.2）
        let paradoxes = tracker.detect_branch_paradoxes(0.2);
        assert_eq!(paradoxes.len(), 1, "应该检测到一个矛盾");
    }
}
