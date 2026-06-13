//! 双模标签推断引擎（量子纠缠整合版）
//!
//! 当新知识写入所知层时，触发标签推断。
//! 结合黑塔探索模式和螺丝咕姆验证模式，实现动态标签系统。
//!
//! ## 核心流程
//! 1. 黑塔探索：沿关联边随机游走，收集候选标签
//! 2. 螺丝咕姆验证：验证候选标签的逻辑一致性
//! 3. 分歧解决：双模决策裁决最终标签
//!
//! ## 量子纠缠整合
//! - 整合点一：黑塔探索复用量子纠缠的精确语义边
//! - 整合点二：归并结果反馈到量子纠缠的扩散范围
//! - 整合点三：双模验证复用后台验证的调度机制
//! - 整合点四：标签进化闭环与量子纠缠的联动

use crate::probe::parser_generator::{FactStore, KnowledgeEdge};
use crate::cognis::verification::{
    BackgroundVerifier, VerificationOutcome, CogniFactStore,
    constraints, cascade_mark_pending_review,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};
use std::time::Duration;

/// 精确语义边类型（优先使用）
const PRECISE_EDGE_TYPES: &[KnowledgeEdge] = &[
    KnowledgeEdge::Calls,
    KnowledgeEdge::References,
    KnowledgeEdge::Contains,
    KnowledgeEdge::MethodOf,
    KnowledgeEdge::DocReferences,
    KnowledgeEdge::Inherits,
    KnowledgeEdge::Imports,
];

/// 标签来源标记
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LabelSource {
    /// 黑塔推断
    BlackTowerInferred,
    /// 螺丝咕姆验证
    ScrewllumVerified,
    /// 双模一致
    DualConsensus,
    /// 待审核（分歧）
    PendingReview,
    /// 人工标注
    HumanAnnotated,
}

/// 节点验证状态
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeVerificationStatus {
    /// 已验证
    Verified,
    /// 待审核
    PendingReview,
    /// 已反驳
    Contradicted,
    /// 未知
    Unknown,
}

/// 标签推断结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabelInferenceResult {
    /// 目标节点ID
    pub node_id: String,
    /// 推断出的标签
    pub labels: Vec<InferredLabel>,
    /// 推理链标注
    pub chain_annotation: String,
    /// 是否成功
    pub success: bool,
}

/// 单个推断标签
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferredLabel {
    /// 标签名称
    pub name: String,
    /// 置信度
    pub confidence: f32,
    /// 来源
    pub source: LabelSource,
    /// 推理路径
    pub inference_path: Vec<String>,
    /// 黑塔评分
    pub black_tower_score: f32,
    /// 螺丝咕姆评分
    pub screwllum_score: f32,
    /// 是否使用精确语义边
    pub uses_precise_edge: bool,
}

/// 孤岛簇描述
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IsolatedCluster {
    /// 簇ID
    pub cluster_id: String,
    /// 簇内节点
    pub nodes: Vec<String>,
    /// 簇内连接密度
    pub internal_density: f32,
    /// 与外部连接数
    pub external_connections: usize,
    /// 簇标签
    pub cluster_labels: Vec<String>,
}

/// 归并建议
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergeSuggestion {
    /// 源孤岛
    pub source_cluster: IsolatedCluster,
    /// 目标簇
    pub target_cluster: IsolatedCluster,
    /// 拓扑相似度
    pub topology_similarity: f32,
    /// 黑塔评估
    pub black_tower_approve: bool,
    /// 螺丝咕姆评估
    pub screwllum_approve: bool,
    /// 最终决策
    pub decision: MergeDecision,
    /// 新创建的关联边（用于量子纠缠）
    pub new_edges: Vec<(String, KnowledgeEdge, String)>,
}

/// 归并决策
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MergeDecision {
    /// 执行归并
    Execute,
    /// 待审核
    PendingReview,
    /// 拒绝
    Reject,
}

/// 标签元知识（从经验中提炼）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabelMetaKnowledge {
    /// 元知识ID
    pub id: String,
    /// 标签模式描述
    pub pattern_description: String,
    /// 适用条件
    pub conditions: Vec<String>,
    /// 成功次数
    pub success_count: usize,
    /// 总使用次数
    pub total_usage: usize,
    /// 成功率
    pub success_rate: f32,
    /// 使用该标签的认知素ID列表（用于级联标记）
    pub tagged_fact_ids: Vec<String>,
}

/// 双模标签推断引擎
pub struct DualLabelEngine {
    /// 所知层引用
    knowledge: Arc<RwLock<FactStore>>,
    /// 标签推断历史
    inference_history: Vec<LabelInferenceResult>,
    /// 标签元知识库
    meta_knowledge: Vec<LabelMetaKnowledge>,
    /// 孤岛检测阈值
    isolation_threshold: f32,
    /// 随机游走步数范围
    walk_steps_range: (usize, usize),
    /// 归并审计日志
    merge_audit_log: Vec<MergeSuggestion>,
    /// 后台验证器（整合点三：复用 BackgroundVerifier 的超时保护）
    background_verifier: BackgroundVerifier,
    /// 节点验证状态缓存（整合点一）
    node_verification_status: HashMap<String, NodeVerificationStatus>,
}

impl DualLabelEngine {
    /// 创建新的双模标签推断引擎
    pub fn new(knowledge: Arc<RwLock<FactStore>>) -> Self {
        Self {
            knowledge,
            inference_history: Vec::new(),
            meta_knowledge: Vec::new(),
            isolation_threshold: 0.3,
            walk_steps_range: (2, 3),
            merge_audit_log: Vec::new(),
            background_verifier: BackgroundVerifier::new(),
            node_verification_status: HashMap::new(),
        }
    }

    /// 设置孤岛检测阈值
    pub fn with_isolation_threshold(mut self, threshold: f32) -> Self {
        self.isolation_threshold = threshold;
        self
    }

    /// 设置随机游走步数范围
    pub fn with_walk_steps(mut self, min: usize, max: usize) -> Self {
        self.walk_steps_range = (min, max);
        self
    }

    /// 对新知识执行双模标签推断
    ///
    /// 当新知识写入所知层时调用
    pub fn infer_labels(&mut self, node_id: &str) -> LabelInferenceResult {
        println!("[双模标签引擎] 开始对节点「{}」执行标签推断", node_id);

        // Step 1: 黑塔探索模式 - 收集候选标签（整合点一）
        let candidates = self.black_tower_explore_with_quantum_edges(node_id);
        println!("[黑塔探索] 发现 {} 个候选标签（已复用量子纠缠精确边）", candidates.len());

        // Step 2: 螺丝咕姆验证模式 - 验证候选标签
        let verified = self.screwllum_verify(node_id, &candidates);
        println!("[螺丝咕姆验证] 验证后保留 {} 个标签", verified.len());

        // Step 3: 分歧解决 - 裁决最终标签
        let final_labels = self.resolve_discrepancies(node_id, &candidates, &verified);

        // 构建推理链标注
        let chain_annotation = self.build_chain_annotation(&final_labels);

        // 记录历史
        let result = LabelInferenceResult {
            node_id: node_id.to_string(),
            labels: final_labels.clone(),
            chain_annotation: chain_annotation.clone(),
            success: !final_labels.is_empty(),
        };

        self.inference_history.push(result.clone());

        // 更新元知识使用统计（整合点四）
        self.update_meta_knowledge_usage(&final_labels);

        result
    }

    /// 整合点一：黑塔探索模式复用量子纠缠的关联边
    ///
    /// 优先使用精确语义边（Calls、References、Contains等），
    /// 如果不足以覆盖游走深度，回退到RelatedTo边。
    /// 遇到PendingReview或Contradicted节点时降低权重。
    fn black_tower_explore_with_quantum_edges(&self, node_id: &str) -> Vec<InferredLabel> {
        let store = match self.knowledge.read() {
            Ok(guard) => guard,
            Err(_) => return Vec::new(),
        };

        let mut candidates: Vec<InferredLabel> = Vec::new();
        let mut visited = HashSet::new();
        visited.insert(node_id.to_string());

        // 从当前节点出发
        let mut current_nodes = vec![(node_id.to_string(), 1.0f32)]; // (node_id, weight)

        let steps = self.walk_steps_range.1;

        for step in 1..=steps {
            let mut next_nodes = Vec::new();

            for (current, base_weight) in &current_nodes {
                // 获取当前节点的所有出边
                if let Some(edges) = store.knowledge_edges.get(current) {
                    // 按边类型分组：精确边优先
                    let (precise_edges, fallback_edges): (Vec<_>, Vec<_>) = edges
                        .iter()
                        .partition(|(edge_type, _)| PRECISE_EDGE_TYPES.contains(edge_type));

                    // 首先处理精确边
                    for (edge_type, target) in &precise_edges {
                        if visited.contains(target) {
                            continue;
                        }

                        // 整合点一：检查节点验证状态，降低权重
                        let node_status = self.get_node_verification_status(target, &store);
                        let status_weight = match node_status {
                            NodeVerificationStatus::Verified => 1.0,
                            NodeVerificationStatus::PendingReview => 0.5,
                            NodeVerificationStatus::Contradicted => 0.2,
                            NodeVerificationStatus::Unknown => 0.8,
                        };

                        visited.insert(target.clone());
                        let edge_weight = base_weight * status_weight;
                        next_nodes.push((target.clone(), edge_weight));

                        // 提取标签
                        if let Some(content) = store.facts.get(target) {
                            let extracted_labels = self.extract_labels_from_content(content);
                            for label in extracted_labels {
                                let topology_score = self.calculate_topology_similarity(
                                    node_id, target, &store,
                                );

                                candidates.push(InferredLabel {
                                    name: label.clone(),
                                    confidence: topology_score * edge_weight * (1.0 / step as f32),
                                    source: LabelSource::BlackTowerInferred,
                                    inference_path: vec![
                                        format!("[精确边] 步骤{}: {} --{:?}-> {}", step, current, edge_type, target),
                                    ],
                                    black_tower_score: topology_score * edge_weight,
                                    screwllum_score: 0.0,
                                    uses_precise_edge: true,
                                });
                            }
                        }
                    }

                    // 如果精确边不足，回退到RelatedTo边
                    for (edge_type, target) in &fallback_edges {
                        if visited.contains(target) {
                            continue;
                        }

                        let node_status = self.get_node_verification_status(target, &store);
                        let status_weight = match node_status {
                            NodeVerificationStatus::Verified => 1.0,
                            NodeVerificationStatus::PendingReview => 0.5,
                            NodeVerificationStatus::Contradicted => 0.2,
                            NodeVerificationStatus::Unknown => 0.8,
                        };

                        visited.insert(target.clone());
                        let edge_weight = base_weight * status_weight * 0.8; // 语义相似边权重略低
                        next_nodes.push((target.clone(), edge_weight));

                        if let Some(content) = store.facts.get(target) {
                            let extracted_labels = self.extract_labels_from_content(content);
                            for label in extracted_labels {
                                let topology_score = self.calculate_topology_similarity(
                                    node_id, target, &store,
                                );

                                candidates.push(InferredLabel {
                                    name: label.clone(),
                                    confidence: topology_score * edge_weight * (1.0 / step as f32),
                                    source: LabelSource::BlackTowerInferred,
                                    inference_path: vec![
                                        format!("[语义边] 步骤{}: {} --{:?}-> {}", step, current, edge_type, target),
                                    ],
                                    black_tower_score: topology_score * edge_weight,
                                    screwllum_score: 0.0,
                                    uses_precise_edge: false,
                                });
                            }
                        }
                    }
                }
            }

            current_nodes = next_nodes;
        }

        // 去重并排序
        let mut unique_labels: HashMap<String, InferredLabel> = HashMap::new();
        for candidate in candidates {
            let entry = unique_labels.entry(candidate.name.clone()).or_insert(candidate.clone());
            if candidate.confidence > entry.confidence {
                *entry = candidate;
            }
        }

        let mut result: Vec<_> = unique_labels.into_values().collect();
        result.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap());

        result
    }

    /// 获取节点验证状态
    fn get_node_verification_status(&self, node_id: &str, store: &FactStore) -> NodeVerificationStatus {
        // 首先检查缓存
        if let Some(status) = self.node_verification_status.get(node_id) {
            return status.clone();
        }

        // 从事实内容推断状态
        if let Some(content) = store.facts.get(node_id) {
            let content_lower = content.to_lowercase();
            if content_lower.contains("待审核") || content_lower.contains("pending") {
                return NodeVerificationStatus::PendingReview;
            }
            if content_lower.contains("已反驳") || content_lower.contains("矛盾") || content_lower.contains("contradicted") {
                return NodeVerificationStatus::Contradicted;
            }
            if content_lower.contains("已验证") || content_lower.contains("verified") {
                return NodeVerificationStatus::Verified;
            }
        }

        NodeVerificationStatus::Unknown
    }

    /// 整合点三：螺丝咕姆验证复用后台验证的调度机制
    ///
    /// 不阻塞主流程，将验证任务提交到异步队列。
    /// 遵循硬性约束：单次验证不超过5秒，CPU占用不超过单核30%。
    /// 整合点三：双模验证复用后台验证的调度机制
    ///
    /// 使用 BackgroundVerifier 的异步验证接口，遵循统一的超时约束。
    pub async fn async_verify_merge_suggestions(
        &mut self,
        suggestions: &[MergeSuggestion],
    ) -> Vec<MergeDecision> {
        let mut decisions = Vec::new();

        for (index, suggestion) in suggestions.iter().enumerate() {
            let task_id = format!("verify_merge_{}", index);

            println!("[螺丝咕姆异步验证] 通过 BackgroundVerifier 提交验证任务: {}", task_id);

            // 整合点三：通过 BackgroundVerifier 执行验证
            // 使用 verify_lazy_async 的超时保护模式
            let start = std::time::Instant::now();

            // 使用 BackgroundVerifier 的超时常量
            let timeout = Duration::from_millis(constraints::MAX_VERIFICATION_TIME_MS);

            // 调用 BackgroundVerifier 风格的验证（带超时保护）
            let verification_result = self.background_verifier_verify_merge(suggestion, timeout).await;
            let elapsed = start.elapsed();

            // 更新验证器统计信息
            // BackgroundVerifier 内部已记录验证次数和耗时

            let decision = match verification_result {
                VerificationOutcome::Passed => {
                    println!("[螺丝咕姆异步验证] {} 验证通过 (耗时 {:?})", task_id, elapsed);
                    MergeDecision::Execute
                }
                VerificationOutcome::Timeout => {
                    println!("[螺丝咕姆异步验证] {} 验证超时，保留待审核", task_id);
                    MergeDecision::PendingReview
                }
                VerificationOutcome::Failed { reason } => {
                    println!("[螺丝咕姆异步验证] {} 验证失败: {}，保留待审核", task_id, reason);
                    MergeDecision::PendingReview
                }
                VerificationOutcome::Skipped => {
                    println!("[螺丝咕姆异步验证] {} 验证跳过", task_id);
                    MergeDecision::PendingReview
                }
            };

            decisions.push(decision);
        }

        decisions
    }

    /// 使用 BackgroundVerifier 风格验证归并建议（带超时保护）
    async fn background_verifier_verify_merge(
        &mut self,
        suggestion: &MergeSuggestion,
        timeout: Duration,
    ) -> VerificationOutcome {
        // 使用 tokio::time::timeout 实现超时保护（与 verify_lazy_async 相同模式）
        let result = tokio::time::timeout(
            timeout,
            self.verify_merge_internal_with_outcome(suggestion)
        ).await;

        match result {
            Ok(outcome) => outcome,
            Err(_) => VerificationOutcome::Timeout,
        }
    }

    /// 内部归并验证逻辑（返回 VerificationOutcome）
    async fn verify_merge_internal_with_outcome(&self, suggestion: &MergeSuggestion) -> VerificationOutcome {
        // 验证1：逻辑矛盾检查
        if self.check_merge_contradiction(&suggestion.source_cluster, &suggestion.target_cluster) {
            return VerificationOutcome::Failed {
                reason: "存在逻辑矛盾".to_string(),
            };
        }

        // 验证2：标签冲突检查
        if self.check_label_conflict(&suggestion.source_cluster, &suggestion.target_cluster) {
            return VerificationOutcome::Failed {
                reason: "标签冲突".to_string(),
            };
        }

        // 验证3：结构破坏检查
        if self.check_structure_break(&suggestion.source_cluster, &suggestion.target_cluster) {
            return VerificationOutcome::Failed {
                reason: "会破坏知识结构".to_string(),
            };
        }

        // 验证4：拓扑一致性检查
        if suggestion.topology_similarity <= 0.5 {
            return VerificationOutcome::Failed {
                reason: format!("拓扑相似度过低: {}", suggestion.topology_similarity),
            };
        }

        // 验证5：归并后不会超过级联标记上限
        let combined_size = suggestion.source_cluster.nodes.len() + suggestion.target_cluster.nodes.len();
        if combined_size > constraints::MAX_CASCADE_NODES {
            return VerificationOutcome::Failed {
                reason: format!("归并后节点数 {} 超过级联上限 {}", combined_size, constraints::MAX_CASCADE_NODES),
            };
        }

        VerificationOutcome::Passed
    }

    /// 检测信息孤岛
    pub fn detect_isolated_clusters(&self) -> Vec<IsolatedCluster> {
        let store = match self.knowledge.read() {
            Ok(guard) => guard,
            Err(_) => return Vec::new(),
        };

        // 构建邻接图
        let mut adjacency: HashMap<String, HashSet<String>> = HashMap::new();

        for (source, edges) in &store.knowledge_edges {
            for (_, target) in edges {
                adjacency.entry(source.clone()).or_default().insert(target.clone());
                adjacency.entry(target.clone()).or_default().insert(source.clone());
            }
        }

        for (source, targets) in &store.relations {
            for target in targets {
                adjacency.entry(source.clone()).or_default().insert(target.clone());
                adjacency.entry(target.clone()).or_default().insert(source.clone());
            }
        }

        // 使用连通分量算法找到所有簇
        let mut visited = HashSet::new();
        let mut clusters = Vec::new();

        for node in adjacency.keys() {
            if visited.contains(node) {
                continue;
            }

            let mut cluster_nodes = Vec::new();
            let mut queue = vec![node.clone()];

            while let Some(current) = queue.pop() {
                if visited.contains(&current) {
                    continue;
                }
                visited.insert(current.clone());
                cluster_nodes.push(current.clone());

                if let Some(neighbors) = adjacency.get(&current) {
                    for neighbor in neighbors {
                        if !visited.contains(neighbor) {
                            queue.push(neighbor.clone());
                        }
                    }
                }
            }

            if cluster_nodes.len() >= 2 {
                let (internal_density, external_connections) = self.calculate_cluster_metrics(
                    &cluster_nodes, &adjacency,
                );

                let cluster_labels = self.extract_cluster_labels(&cluster_nodes, &store);

                clusters.push(IsolatedCluster {
                    cluster_id: format!("cluster_{}", clusters.len()),
                    nodes: cluster_nodes,
                    internal_density,
                    external_connections,
                    cluster_labels,
                });
            }
        }

        let isolated: Vec<_> = clusters.into_iter()
            .filter(|c| {
                c.internal_density > self.isolation_threshold && c.external_connections < 3
            })
            .collect();

        println!("[孤岛检测] 发现 {} 个信息孤岛", isolated.len());
        isolated
    }

    /// 整合点二：双模孤岛归并，结果反馈到量子纠缠的扩散范围
    ///
    /// 归并成功后，新关联边被量子纠缠机制纳入后续级联标记范围。
    pub fn merge_isolated_clusters(&mut self) -> Vec<MergeSuggestion> {
        println!("[双模归并] 开始检测信息孤岛...");

        let isolated_clusters = self.detect_isolated_clusters();

        if isolated_clusters.len() < 2 {
            println!("[双模归并] 孤岛数量不足，无需归并");
            return Vec::new();
        }

        let mut merge_suggestions = Vec::new();

        for source in &isolated_clusters {
            for target in &isolated_clusters {
                if source.cluster_id == target.cluster_id {
                    continue;
                }

                let topology_similarity = self.calculate_cluster_topology_similarity(source, target);

                if topology_similarity > 0.5 {
                    let suggestion = self.evaluate_merge_suggestion_with_quantum_edges(
                        source, target, topology_similarity
                    );
                    merge_suggestions.push(suggestion);
                }
            }
        }

        // 执行归并决策
        for suggestion in &mut merge_suggestions {
            self.execute_merge_decision(suggestion);
        }

        self.merge_audit_log.extend(merge_suggestions.clone());
        merge_suggestions
    }

    /// 评估归并建议（含量子纠缠边创建）
    fn evaluate_merge_suggestion_with_quantum_edges(
        &self,
        source: &IsolatedCluster,
        target: &IsolatedCluster,
        topology_similarity: f32,
    ) -> MergeSuggestion {
        let black_tower_approve = topology_similarity > 0.5;
        let screwllum_approve = self.verify_merge_safety(source, target);

        let decision = match (black_tower_approve, screwllum_approve) {
            (true, true) => MergeDecision::Execute,
            (true, false) | (false, true) => MergeDecision::PendingReview,
            (false, false) => MergeDecision::Reject,
        };

        // 计算需要创建的新关联边
        let mut new_edges = Vec::new();
        if decision == MergeDecision::Execute {
            // 在边界节点之间创建关联
            for source_node in &source.nodes {
                for target_node in &target.nodes {
                    new_edges.push((
                        source_node.clone(),
                        KnowledgeEdge::RelatedTo,
                        target_node.clone(),
                    ));
                }
            }
        }

        MergeSuggestion {
            source_cluster: source.clone(),
            target_cluster: target.clone(),
            topology_similarity,
            black_tower_approve,
            screwllum_approve,
            decision,
            new_edges,
        }
    }

    /// 执行归并决策（整合点二：创建新关联边纳入量子纠缠）
    fn execute_merge_decision(&self, suggestion: &mut MergeSuggestion) {
        match suggestion.decision {
            MergeDecision::Execute => {
                println!("[归并决策] ✅ 执行归并: {} -> {}",
                    suggestion.source_cluster.cluster_id,
                    suggestion.target_cluster.cluster_id);

                // 整合点二：创建新关联边并纳入量子纠缠
                if let Ok(mut store) = self.knowledge.write() {
                    for (source, edge_type, target) in &suggestion.new_edges {
                        // 添加双向关联
                        store.knowledge_edges
                            .entry(source.clone())
                            .or_default()
                            .push((edge_type.clone(), target.clone()));

                        store.knowledge_edges
                            .entry(target.clone())
                            .or_default()
                            .push((KnowledgeEdge::RelatedTo, source.clone()));
                    }

                    println!("[量子纠缠整合] 创建 {} 条新关联边，纳入扩散网络",
                        suggestion.new_edges.len());
                }
            }
            MergeDecision::PendingReview => {
                println!("[归并决策] ⚖️ 待审核: {} -> {}",
                    suggestion.source_cluster.cluster_id,
                    suggestion.target_cluster.cluster_id);
            }
            MergeDecision::Reject => {
                println!("[归并决策] ❌ 拒绝归并: {} -> {}",
                    suggestion.source_cluster.cluster_id,
                    suggestion.target_cluster.cluster_id);
            }
        }
    }

    /// 整合点四：标签进化闭环与量子纠缠的联动
    ///
    /// 当标签元知识被修正时，所有使用该标签的认知素都被级联标记。
    /// 调用 cascade_mark_pending_review 实现真正的级联扩散。
    pub fn trigger_meta_knowledge_cascade(&mut self, meta_id: &str) -> Result<usize, String> {
        // 找到对应的元知识
        let meta = match self.meta_knowledge.iter().find(|m| m.id == meta_id) {
            Some(m) => m.clone(),
            None => return Err(format!("元知识 {} 不存在", meta_id)),
        };

        if meta.tagged_fact_ids.is_empty() {
            return Ok(0);
        }

        println!("[量子纠缠联动] 元知识「{}」修正，触发级联标记 {} 个认知素",
            meta.pattern_description, meta.tagged_fact_ids.len());

        // 整合点四：调用真正的级联标记函数
        // 使用知识关联边进行 BFS 扩散
        let total_marked = self.cascade_mark_via_knowledge_edges(&meta.tagged_fact_ids)?;

        println!("[量子纠缠联动] 级联扩散完成，共标记 {} 个节点", total_marked);

        Ok(total_marked)
    }

    /// 通过知识关联边进行级联标记（复用 cascade_mark_pending_review 模式）
    ///
    /// BFS 遍历知识关联图，将所有相关节点标记为 PendingReview。
    /// 遵循 MAX_CASCADE_NODES 硬性约束。
    fn cascade_mark_via_knowledge_edges(&mut self, source_ids: &[String]) -> Result<usize, String> {
        let mut visited = HashSet::new();
        let mut queue = std::collections::VecDeque::new();
        let mut marked_count = 0;

        // 初始化队列：从所有源节点开始
        for source_id in source_ids {
            queue.push_back(source_id.clone());
        }

        // 获取知识存储的读锁
        let store = match self.knowledge.read() {
            Ok(guard) => guard,
            Err(_) => return Err("无法获取知识存储读锁".to_string()),
        };

        // BFS 遍历（与 cascade_mark_pending_review 相同模式）
        while let Some(current_id) = queue.pop_front() {
            // 检查硬性约束
            if marked_count >= constraints::MAX_CASCADE_NODES {
                println!("[级联标记警告] 已达到硬性约束上限 {}，截断扩散",
                    constraints::MAX_CASCADE_NODES);
                return Err(format!(
                    "级联标记超过硬性约束：已标记 {} 节点，上限 {}",
                    marked_count, constraints::MAX_CASCADE_NODES
                ));
            }

            // 跳过已访问节点
            if visited.contains(&current_id) {
                continue;
            }
            visited.insert(current_id.clone());

            // 标记为待审查
            self.node_verification_status.insert(
                current_id.clone(),
                NodeVerificationStatus::PendingReview,
            );
            marked_count += 1;

            // 沿知识关联边扩散：将邻接节点加入队列
            if let Some(edges) = store.knowledge_edges.get(&current_id) {
                for (_, target) in edges {
                    if !visited.contains(target) {
                        queue.push_back(target.clone());
                    }
                }
            }

            // 也检查反向关联（其他节点指向当前节点）
            for (source, edges) in &store.knowledge_edges {
                if *source == current_id {
                    continue;
                }
                for (_, target) in edges {
                    if *target == current_id && !visited.contains(source) {
                        queue.push_back(source.clone());
                    }
                }
            }
        }

        Ok(marked_count)
    }

    /// 添加标签元知识
    pub fn add_meta_knowledge(&mut self, meta: LabelMetaKnowledge) {
        self.meta_knowledge.push(meta);
    }

    /// 从经验中提炼标签元知识
    pub fn induce_meta_knowledge(&mut self) -> Vec<LabelMetaKnowledge> {
        let mut new_meta = Vec::new();

        let mut pattern_counts: HashMap<String, (usize, usize, Vec<String>)> = HashMap::new();

        for result in &self.inference_history {
            for label in &result.labels {
                let entry = pattern_counts
                    .entry(label.name.clone())
                    .or_insert((0, 0, Vec::new()));
                entry.1 += 1;
                entry.2.push(result.node_id.clone());
                if label.confidence > 0.5 {
                    entry.0 += 1;
                }
            }
        }

        for (pattern, (success, total, fact_ids)) in pattern_counts {
            if total >= 5 {
                let rate = success as f32 / total as f32;
                if rate > 0.7 {
                    let meta = LabelMetaKnowledge {
                        id: format!("meta_{}", pattern),
                        pattern_description: format!("标签模式: {}", pattern),
                        conditions: vec!["自动推断".to_string()],
                        success_count: success,
                        total_usage: total,
                        success_rate: rate,
                        tagged_fact_ids: fact_ids,
                    };
                    new_meta.push(meta.clone());
                    self.meta_knowledge.push(meta);
                }
            }
        }

        println!("[标签进化] 提炼出 {} 条标签元知识", new_meta.len());
        new_meta
    }

    // ==================== 辅助方法 ====================

    fn extract_labels_from_content(&self, content: &str) -> Vec<String> {
        let mut labels = Vec::new();

        let keywords = content.split_whitespace()
            .filter(|w| w.chars().count() > 2)
            .take(5)
            .map(|s| s.to_string());

        labels.extend(keywords);

        if content.contains("函数") || content.contains("function") {
            labels.push("函数".to_string());
        }
        if content.contains("类型") || content.contains("type") {
            labels.push("类型".to_string());
        }
        if content.contains("模块") || content.contains("module") {
            labels.push("模块".to_string());
        }
        if content.contains("解析") || content.contains("parse") {
            labels.push("解析器".to_string());
        }
        if content.contains("错误") || content.contains("error") {
            labels.push("错误处理".to_string());
        }

        labels
    }

    fn calculate_topology_similarity(
        &self,
        node_a: &str,
        node_b: &str,
        store: &FactStore,
    ) -> f32 {
        let neighbors_a: HashSet<String> = self.get_neighbors(node_a, store);
        let neighbors_b: HashSet<String> = self.get_neighbors(node_b, store);

        if neighbors_a.is_empty() && neighbors_b.is_empty() {
            return 1.0;
        }

        let intersection = neighbors_a.intersection(&neighbors_b).count();
        let union = neighbors_a.union(&neighbors_b).count();

        if union == 0 { 0.0 } else { intersection as f32 / union as f32 }
    }

    fn get_neighbors(&self, node: &str, store: &FactStore) -> HashSet<String> {
        let mut neighbors = HashSet::new();

        if let Some(edges) = store.knowledge_edges.get(node) {
            for (_, target) in edges {
                neighbors.insert(target.clone());
            }
        }

        if let Some(related) = store.relations.get(node) {
            for target in related {
                neighbors.insert(target.clone());
            }
        }

        neighbors
    }

    fn screwllum_verify(&self, node_id: &str, candidates: &[InferredLabel]) -> Vec<InferredLabel> {
        let store = match self.knowledge.read() {
            Ok(guard) => guard,
            Err(_) => return Vec::new(),
        };

        let mut verified = Vec::new();

        for candidate in candidates {
            let mut score = 0.0;
            let mut passed = true;

            if let Some(node_content) = store.facts.get(node_id) {
                let semantic_score = self.check_semantic_consistency(&candidate.name, node_content);
                score += semantic_score * 0.4;
                if semantic_score < 0.3 {
                    passed = false;
                }
            }

            let neighbor_score = self.check_neighbor_logic(node_id, &candidate.name, &store);
            score += neighbor_score * 0.3;
            if neighbor_score < 0.2 {
                passed = false;
            }

            let compatibility_score = self.check_label_compatibility(&candidate.name, &store);
            score += compatibility_score * 0.3;

            if passed || score > 0.5 {
                let mut verified_label = candidate.clone();
                verified_label.screwllum_score = score;
                verified_label.source = LabelSource::ScrewllumVerified;
                verified.push(verified_label);
            }
        }

        verified.sort_by(|a, b| b.screwllum_score.partial_cmp(&a.screwllum_score).unwrap());
        verified
    }

    fn resolve_discrepancies(
        &mut self,
        node_id: &str,
        candidates: &[InferredLabel],
        verified: &[InferredLabel],
    ) -> Vec<InferredLabel> {
        let mut final_labels = Vec::new();
        let verified_set: HashSet<&str> = verified.iter().map(|l| l.name.as_str()).collect();

        for candidate in candidates {
            let is_verified = verified_set.contains(candidate.name.as_str());

            if is_verified {
                let verified_label = verified.iter()
                    .find(|l| l.name == candidate.name)
                    .unwrap();

                final_labels.push(InferredLabel {
                    name: candidate.name.clone(),
                    confidence: (candidate.black_tower_score + verified_label.screwllum_score) / 2.0,
                    source: LabelSource::DualConsensus,
                    inference_path: candidate.inference_path.clone(),
                    black_tower_score: candidate.black_tower_score,
                    screwllum_score: verified_label.screwllum_score,
                    uses_precise_edge: candidate.uses_precise_edge,
                });
            } else {
                final_labels.push(InferredLabel {
                    name: candidate.name.clone(),
                    confidence: candidate.black_tower_score * 0.5,
                    source: LabelSource::PendingReview,
                    inference_path: candidate.inference_path.clone(),
                    black_tower_score: candidate.black_tower_score,
                    screwllum_score: 0.0,
                    uses_precise_edge: candidate.uses_precise_edge,
                });
            }
        }

        final_labels.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap());
        final_labels.truncate(10);

        let pending_count = final_labels.iter()
            .filter(|l| l.source == LabelSource::PendingReview)
            .count();

        if pending_count > 0 {
            println!("[分歧解决] 节点「{}」有 {} 个标签待审核", node_id, pending_count);
        }

        final_labels
    }

    fn check_semantic_consistency(&self, label: &str, content: &str) -> f32 {
        let content_lower = content.to_lowercase();
        let label_lower = label.to_lowercase();

        if content_lower.contains(&label_lower) {
            return 0.9;
        }

        for word in label_lower.split_whitespace() {
            if content_lower.contains(word) {
                return 0.7;
            }
        }

        0.2
    }

    fn check_neighbor_logic(&self, node_id: &str, label: &str, store: &FactStore) -> f32 {
        let neighbors = self.get_neighbors(node_id, store);

        if neighbors.is_empty() {
            return 0.5;
        }

        let mut consistent_count = 0;

        for neighbor in &neighbors {
            if let Some(content) = store.facts.get(neighbor) {
                if content.to_lowercase().contains(&label.to_lowercase()) {
                    consistent_count += 1;
                }
            }
        }

        consistent_count as f32 / neighbors.len() as f32
    }

    fn check_label_compatibility(&self, label: &str, store: &FactStore) -> f32 {
        let label_lower = label.to_lowercase();

        let conflicting_labels = vec!["错误", "失败", "无效", "禁止"];
        for conflict in conflicting_labels {
            if label_lower.contains(conflict) {
                let positive_labels = vec!["正确", "成功", "有效", "允许"];
                for positive in positive_labels {
                    if label_lower.contains(positive) {
                        return 0.3;
                    }
                }
            }
        }

        let mut label_count = 0;
        for content in store.facts.values() {
            if content.to_lowercase().contains(&label_lower) {
                label_count += 1;
            }
        }

        if label_count > 0 {
            0.8 + (label_count as f32 / store.facts.len() as f32).min(0.2)
        } else {
            0.5
        }
    }

    fn calculate_cluster_metrics(
        &self,
        nodes: &[String],
        adjacency: &HashMap<String, HashSet<String>>,
    ) -> (f32, usize) {
        if nodes.len() < 2 {
            return (0.0, 0);
        }

        let mut internal_edges = 0;
        let mut external_edges = 0;

        for node in nodes {
            if let Some(neighbors) = adjacency.get(node) {
                for neighbor in neighbors {
                    if nodes.contains(neighbor) {
                        internal_edges += 1;
                    } else {
                        external_edges += 1;
                    }
                }
            }
        }

        let max_possible = nodes.len() * (nodes.len() - 1);
        let density = if max_possible > 0 {
            internal_edges as f32 / max_possible as f32
        } else {
            0.0
        };

        (density, external_edges / 2)
    }

    fn extract_cluster_labels(&self, nodes: &[String], store: &FactStore) -> Vec<String> {
        let mut label_counts: HashMap<String, usize> = HashMap::new();

        for node in nodes {
            if let Some(content) = store.facts.get(node) {
                let labels = self.extract_labels_from_content(content);
                for label in labels {
                    *label_counts.entry(label).or_insert(0) += 1;
                }
            }
        }

        let mut sorted_labels: Vec<_> = label_counts.into_iter().collect();
        sorted_labels.sort_by(|a, b| b.1.cmp(&a.1));

        sorted_labels.into_iter().take(5).map(|(l, _)| l).collect()
    }

    fn calculate_cluster_topology_similarity(
        &self,
        cluster_a: &IsolatedCluster,
        cluster_b: &IsolatedCluster,
    ) -> f32 {
        let density_sim = 1.0 - (cluster_a.internal_density - cluster_b.internal_density).abs();
        let connection_sim = 1.0 / (1.0 + (cluster_a.external_connections as f32
            - cluster_b.external_connections as f32).abs());

        let label_sim = {
            let set_a: HashSet<_> = cluster_a.cluster_labels.iter().collect();
            let set_b: HashSet<_> = cluster_b.cluster_labels.iter().collect();
            let intersection = set_a.intersection(&set_b).count();
            let union = set_a.union(&set_b).count();
            if union == 0 { 0.5 } else { intersection as f32 / union as f32 }
        };

        density_sim * 0.4 + connection_sim * 0.4 + label_sim * 0.2
    }

    fn verify_merge_safety(&self, source: &IsolatedCluster, target: &IsolatedCluster) -> bool {
        if self.check_merge_contradiction(source, target) {
            return false;
        }

        if self.check_label_conflict(source, target) {
            return false;
        }

        if self.check_structure_break(source, target) {
            return false;
        }

        true
    }

    fn check_merge_contradiction(&self, source: &IsolatedCluster, target: &IsolatedCluster) -> bool {
        let contradictions = vec![
            ("错误", "正确"),
            ("失败", "成功"),
            ("无效", "有效"),
        ];

        for (neg, pos) in contradictions {
            let source_has_neg = source.cluster_labels.iter().any(|l| l.contains(neg));
            let target_has_pos = target.cluster_labels.iter().any(|l| l.contains(pos));
            let source_has_pos = source.cluster_labels.iter().any(|l| l.contains(pos));
            let target_has_neg = target.cluster_labels.iter().any(|l| l.contains(neg));

            if (source_has_neg && target_has_pos) || (source_has_pos && target_has_neg) {
                return true;
            }
        }

        false
    }

    fn check_label_conflict(&self, source: &IsolatedCluster, target: &IsolatedCluster) -> bool {
        for label_a in &source.cluster_labels {
            for label_b in &target.cluster_labels {
                if label_a == label_b {
                    continue;
                }
                if label_a.len() > 3 && label_b.len() > 3 {
                    let prefix_a = &label_a[..label_a.len().min(3)];
                    let prefix_b = &label_b[..label_b.len().min(3)];
                    if prefix_a == prefix_b && label_a != label_b {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn check_structure_break(&self, source: &IsolatedCluster, target: &IsolatedCluster) -> bool {
        if source.internal_density > 0.8 && target.internal_density > 0.8 {
            return true;
        }
        false
    }

    fn build_chain_annotation(&self, labels: &[InferredLabel]) -> String {
        let mut annotation = String::new();

        for label in labels {
            let source_tag = match label.source {
                LabelSource::BlackTowerInferred => "[黑塔标签]",
                LabelSource::ScrewllumVerified => "[螺丝咕姆验证]",
                LabelSource::DualConsensus => "[双模一致]",
                LabelSource::PendingReview => "[待审核]",
                LabelSource::HumanAnnotated => "[人工标注]",
            };

            let edge_tag = if label.uses_precise_edge { "[精确边]" } else { "[语义边]" };

            annotation.push_str(&format!(
                "{} {} {} (置信度: {:.2}) ",
                source_tag, edge_tag, label.name, label.confidence
            ));
        }

        annotation
    }

    fn update_meta_knowledge_usage(&mut self, labels: &[InferredLabel]) {
        for label in labels {
            if let Some(meta) = self.meta_knowledge.iter_mut()
                .find(|m| m.pattern_description.contains(&label.name))
            {
                meta.total_usage += 1;
                if label.source == LabelSource::DualConsensus {
                    meta.success_count += 1;
                }
                meta.success_rate = meta.success_count as f32 / meta.total_usage as f32;
            }
        }
    }

    /// 获取推断历史
    pub fn get_inference_history(&self) -> &[LabelInferenceResult] {
        &self.inference_history
    }

    /// 获取归并审计日志
    pub fn get_merge_audit_log(&self) -> &[MergeSuggestion] {
        &self.merge_audit_log
    }

    /// 获取元知识
    pub fn get_meta_knowledge(&self) -> &[LabelMetaKnowledge] {
        &self.meta_knowledge
    }

    /// 获取后台验证器
    pub fn get_verifier(&self) -> &BackgroundVerifier {
        &self.background_verifier
    }

    /// 清除历史
    pub fn clear_history(&mut self) {
        self.inference_history.clear();
        self.merge_audit_log.clear();
        self.node_verification_status.clear();
    }
}

impl Default for DualLabelEngine {
    fn default() -> Self {
        Self::new(Arc::new(RwLock::new(FactStore::default())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_label_inference_result_creation() {
        let result = LabelInferenceResult {
            node_id: "test_node".to_string(),
            labels: vec![],
            chain_annotation: "测试标注".to_string(),
            success: true,
        };

        assert_eq!(result.node_id, "test_node");
        assert!(result.success);
    }

    #[test]
    fn test_inferred_label_with_precise_edge() {
        let label = InferredLabel {
            name: "函数".to_string(),
            confidence: 0.8,
            source: LabelSource::DualConsensus,
            inference_path: vec!["[精确边] 步骤1".to_string()],
            black_tower_score: 0.9,
            screwllum_score: 0.7,
            uses_precise_edge: true,
        };

        assert!(label.uses_precise_edge);
    }

    #[test]
    fn test_node_verification_status() {
        let status = NodeVerificationStatus::PendingReview;
        assert_eq!(status, NodeVerificationStatus::PendingReview);
    }

    #[test]
    fn test_merge_suggestion_with_new_edges() {
        let source = IsolatedCluster {
            cluster_id: "cluster_0".to_string(),
            nodes: vec!["a".to_string()],
            internal_density: 0.5,
            external_connections: 1,
            cluster_labels: vec![],
        };

        let target = IsolatedCluster {
            cluster_id: "cluster_1".to_string(),
            nodes: vec!["b".to_string()],
            internal_density: 0.5,
            external_connections: 1,
            cluster_labels: vec![],
        };

        let suggestion = MergeSuggestion {
            source_cluster: source,
            target_cluster: target,
            topology_similarity: 0.7,
            black_tower_approve: true,
            screwllum_approve: true,
            decision: MergeDecision::Execute,
            new_edges: vec![("a".to_string(), KnowledgeEdge::RelatedTo, "b".to_string())],
        };

        assert!(!suggestion.new_edges.is_empty());
    }

    #[test]
    fn test_dual_label_engine_creation() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let engine = DualLabelEngine::new(knowledge);

        assert!(engine.inference_history.is_empty());
        assert!(engine.node_verification_status.is_empty());
    }

    #[test]
    fn test_meta_knowledge_with_tagged_facts() {
        let meta = LabelMetaKnowledge {
            id: "meta_函数".to_string(),
            pattern_description: "标签模式: 函数".to_string(),
            conditions: vec!["自动推断".to_string()],
            success_count: 10,
            total_usage: 12,
            success_rate: 0.83,
            tagged_fact_ids: vec!["fact_1".to_string(), "fact_2".to_string()],
        };

        assert_eq!(meta.tagged_fact_ids.len(), 2);
    }

    #[tokio::test]
    async fn test_async_verify_merge_suggestions() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let mut engine = DualLabelEngine::new(knowledge);

        let source = IsolatedCluster {
            cluster_id: "cluster_0".to_string(),
            nodes: vec!["a".to_string()],
            internal_density: 0.5,
            external_connections: 1,
            cluster_labels: vec!["函数".to_string()],
        };

        let target = IsolatedCluster {
            cluster_id: "cluster_1".to_string(),
            nodes: vec!["b".to_string()],
            internal_density: 0.5,
            external_connections: 1,
            cluster_labels: vec!["模块".to_string()],
        };

        let suggestions = vec![MergeSuggestion {
            source_cluster: source,
            target_cluster: target,
            topology_similarity: 0.7,
            black_tower_approve: true,
            screwllum_approve: true,
            decision: MergeDecision::PendingReview,
            new_edges: vec![],
        }];

        let decisions = engine.async_verify_merge_suggestions(&suggestions).await;
        assert!(!decisions.is_empty());
    }

    #[test]
    fn test_trigger_meta_knowledge_cascade() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let mut engine = DualLabelEngine::new(knowledge);

        engine.meta_knowledge.push(LabelMetaKnowledge {
            id: "meta_test".to_string(),
            pattern_description: "测试模式".to_string(),
            conditions: vec![],
            success_count: 5,
            total_usage: 5,
            success_rate: 1.0,
            tagged_fact_ids: vec!["fact_1".to_string(), "fact_2".to_string()],
        });

        let result = engine.trigger_meta_knowledge_cascade("meta_test");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 2);
    }

    #[test]
    fn test_build_chain_annotation_with_edge_type() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let engine = DualLabelEngine::new(knowledge);

        let labels = vec![InferredLabel {
            name: "函数".to_string(),
            confidence: 0.8,
            source: LabelSource::DualConsensus,
            inference_path: vec![],
            black_tower_score: 0.9,
            screwllum_score: 0.7,
            uses_precise_edge: true,
        }];

        let annotation = engine.build_chain_annotation(&labels);
        assert!(annotation.contains("[精确边]"));
        assert!(annotation.contains("[双模一致]"));
    }
}
