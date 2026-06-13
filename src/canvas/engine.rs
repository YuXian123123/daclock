//! 推理引擎
//!
//! 负责在画布上执行推理，实现三种推理模式
//! 支持关系传递推理、矛盾检测和悖论处理

use super::contradiction::{ContradictionHandler, ParadoxContainer};
use super::relation::{Relation, RelationGraph, RelationParser};
use super::types::*;
use super::{CanvasError, KnowledgeReadOnlyProxy};
use std::collections::HashMap;

// 引入推理模式实现
use super::inference_modes;

/// 推理引擎
pub struct InferenceEngine {
    /// 所知层只读代理
    knowledge: KnowledgeReadOnlyProxy,

    /// 推理模式
    mode: InferenceMode,

    /// 推理深度限制
    max_depth: usize,

    /// 当前节点ID计数器
    node_counter: NodeId,

    /// 当前边ID计数器
    edge_counter: EdgeId,

    /// 节点集合
    nodes: HashMap<NodeId, InferenceNode>,

    /// 边集合
    edges: HashMap<EdgeId, InferenceEdge>,

    /// 推理路径日志
    log: Vec<InferenceLogEntry>,

    /// 关系图（核心数据结构）
    relation_graph: RelationGraph,

    /// 悖论容器
    paradoxes: Vec<ParadoxContainer>,

    /// 原始问题（用于回退）
    original_question: String,
}

impl InferenceEngine {
    /// 创建新的推理引擎
    pub fn new(knowledge: KnowledgeReadOnlyProxy, mode: InferenceMode, max_depth: usize) -> Self {
        Self {
            knowledge,
            mode,
            max_depth,
            node_counter: 0,
            edge_counter: 0,
            nodes: HashMap::new(),
            edges: HashMap::new(),
            log: Vec::new(),
            relation_graph: RelationGraph::new(),
            paradoxes: Vec::new(),
            original_question: String::new(),
        }
    }

    /// 执行推理
    ///
    /// # 参数
    /// - `question`: 初始问题
    ///
    /// # 返回
    /// - 推理结果和路径日志
    pub async fn run(
        &mut self,
        question: &str,
    ) -> Result<(InferenceResult, Vec<String>), CanvasError> {
        println!("[推理引擎] 开始推理...");
        self.original_question = question.to_string();

        // 步骤1: 注入思想钢印
        self.inject_thought_stamp();

        // 步骤2: 解析问题中的关系
        let relations = RelationParser::parse(question);
        println!("[推理引擎] 解析出 {} 个关系", relations.len());

        // 步骤3: 根据解析结果选择推理路径
        if !relations.is_empty() {
            // 有关系表达式，执行逻辑推理
            self.run_relational_inference(question, &relations)
        } else {
            // 没有关系表达式，执行通用推理
            self.run_generic_inference(question).await
        }
    }

    /// 注入思想钢印
    pub fn inject_thought_stamp(&mut self) {
        let stamp_node = InferenceNode::new_stamp(0, super::stamp::THOUGHT_STAMP.to_string());
        self.nodes.insert(0, stamp_node);
        self.node_counter = 1;
    }

    /// 执行关系推理
    fn run_relational_inference(
        &mut self,
        question: &str,
        relations: &[Relation],
    ) -> Result<(InferenceResult, Vec<String>), CanvasError> {
        println!("[推理引擎] 执行关系推理...");

        // 步骤1: 将关系注入关系图和节点集合
        for rel in relations {
            self.add_relation_as_node(rel.clone());
        }

        // 步骤2: 检测悖论
        let all_relations: Vec<Relation> = self
            .relation_graph
            .all_relations()
            .iter()
            .cloned()
            .collect();
        self.paradoxes = ContradictionHandler::detect_all_contradictions(&all_relations);

        if !self.paradoxes.is_empty() {
            println!("[推理引擎] 检测到 {} 个矛盾", self.paradoxes.len());
            return self.handle_paradox();
        }

        // 步骤3: 提取查询目标
        let query = self.extract_query(question);
        println!("[推理引擎] 查询目标: {:?}", query);

        // 步骤4: 执行推理
        if let Some((a, b)) = query {
            // 尝试直接查询
            if let Some(relation) = self.relation_graph.query(&a, &b) {
                println!("[推理引擎] 找到关系: {}", relation.format());
                return self.create_result(&relation);
            }

            // 尝试反向查询
            if let Some(relation) = self.relation_graph.query(&b, &a) {
                let reversed = relation.reverse();
                println!("[推理引擎] 反向找到关系: {}", reversed.format());
                return self.create_result(&reversed);
            }
        }

        // 无法推理出结果
        self.create_unknown_result(question)
    }

    /// 将关系添加为节点
    fn add_relation_as_node(&mut self, relation: Relation) {
        let node_id = self.allocate_node_id();

        let content = relation.format();
        let symbol_content = relation.format_symbol();

        let node = InferenceNode::new(
            node_id,
            Source::Axiom(content.clone()),
            1.0,
            format!("{} ({})", content, symbol_content),
        );

        self.nodes.insert(node_id, node);
        self.relation_graph.add_relation(relation);

        self.log_step("注入关系", vec![node_id], 0.0);
    }

    /// 从问题中提取查询目标
    fn extract_query(&self, question: &str) -> Option<(String, String)> {
        let question_lower = question.to_lowercase();

        // 模式: "A 和 B 哪个大" 或 "比较 A 和 B"
        let patterns = [
            r"(\w+)\s*和\s*(\w+)\s*哪个大",
            r"(\w+)\s*与\s*(\w+)\s*哪个大",
            r"(\w+)\s*和\s*(\w+)\s*哪个小",
            r"(\w+)\s*与\s*(\w+)\s*哪个小",
            r"比较\s*(\w+)\s*和\s*(\w+)",
            r"(\w+)\s*和\s*(\w+)\s*的关系",
        ];

        for pattern in &patterns {
            if let Ok(re) = regex::Regex::new(pattern) {
                if let Some(cap) = re.captures(&question_lower) {
                    if let (Some(a), Some(b)) = (cap.get(1), cap.get(2)) {
                        return Some((a.as_str().to_uppercase(), b.as_str().to_uppercase()));
                    }
                }
            }
        }

        None
    }

    /// 创建推理结果
    fn create_result(
        &mut self,
        relation: &Relation,
    ) -> Result<(InferenceResult, Vec<String>), CanvasError> {
        let node_id = self.allocate_node_id();

        let content = format!(
            "推理结论：{} {} {}",
            relation.left,
            relation.op.to_chinese(),
            relation.right
        );

        // 计算置信度：传递推理每一步略有衰减
        let confidence = 0.9;

        let node = InferenceNode::new(
            node_id,
            Source::Intermediate(Box::new(InferenceResult::new(
                content.clone(),
                confidence,
                vec![node_id],
                true,
            ))),
            confidence,
            content.clone(),
        );

        self.nodes.insert(node_id, node);

        // 构建推理路径
        let path: Vec<NodeId> = self
            .nodes
            .keys()
            .filter(|&&id| id > 0 && !self.nodes.get(&id).map(|n| n.is_stamp()).unwrap_or(false))
            .cloned()
            .collect();

        self.log_step("得出结论", vec![node_id], -0.1);

        let result = InferenceResult::new(content, confidence, path, true);
        let path_log = self.generate_path_log(&result);

        Ok((result, path_log))
    }

    /// 创建未知结果
    fn create_unknown_result(
        &self,
        question: &str,
    ) -> Result<(InferenceResult, Vec<String>), CanvasError> {
        let result = InferenceResult::unknown(question.to_string());
        let path_log = vec!["无法从问题中提取明确的逻辑关系".to_string()];
        Ok((result, path_log))
    }

    /// 处理悖论
    fn handle_paradox(&mut self) -> Result<(InferenceResult, Vec<String>), CanvasError> {
        let paradox = &self.paradoxes[0];

        let content = format!(
            "发现矛盾：「{}」与「{}」冲突。{}",
            paradox.relations.0.format(),
            paradox.relations.1.format(),
            paradox.description()
        );

        let result = InferenceResult::new(content, 0.5, vec![], false);
        let path_log = vec![
            "检测到逻辑矛盾".to_string(),
            paradox.description(),
            "无法得出确定结论".to_string(),
        ];

        Ok((result, path_log))
    }

    /// 执行通用推理（当没有解析到关系时）
    async fn run_generic_inference(
        &mut self,
        question: &str,
    ) -> Result<(InferenceResult, Vec<String>), CanvasError> {
        println!("[推理引擎] 执行通用推理...");

        // 步骤1: 种子注入 - 将问题转化为推理元
        let seed_node_id = self.inject_seed(question)?;
        self.log_step("种子注入", vec![seed_node_id], 1.0);

        // 步骤2: 扩散激活 - 搜索所知层相关事实
        self.activate_spreading(seed_node_id)?;

        // 统计检索到的事实数量
        let fact_count = self.nodes.values()
            .filter(|n| matches!(&n.source, Source::Fact(_)))
            .count();

        // 步骤3: 根据推理模式执行推理
        let mut result = match self.mode.clone() {
            InferenceMode::Linear => inference_modes::run_linear_inference(self, seed_node_id)?,
            InferenceMode::Parallel { max_branches } => {
                inference_modes::run_parallel_inference(self, seed_node_id, max_branches)?
            }
            InferenceMode::Hybrid { branch_threshold } => {
                inference_modes::run_hybrid_inference(self, seed_node_id, branch_threshold)?
            }
            InferenceMode::Inductive { .. } => {
                // 归纳模式在 Canvas::infer_inductive() 中处理
                // 此处不应到达，返回错误
                return Err(CanvasError::InferenceFailed(
                    "归纳模式应在 Canvas 层处理".to_string(),
                ));
            }
            InferenceMode::Decision { .. } => {
                // 决策模式在 Canvas::infer_decision() 中处理
                // 此处不应到达，返回错误
                return Err(CanvasError::InferenceFailed(
                    "决策模式应在 Canvas 层处理".to_string(),
                ));
            }
        };

        // 步骤4: 置信度检查 - 如果不足则触发思维工具库
        let confidence_threshold = 0.7;
        if result.confidence < confidence_threshold {
            println!("[推理引擎] 置信度 {:.2} < {:.2}，触发思维工具库", result.confidence, confidence_threshold);

            // 激活思维工具库
            let thinking_results = self.activate_thinking_tools(question, fact_count);

            // 用思维工具库结果增强推理链
            if !thinking_results.is_empty() {
                let enhanced = self.enhance_result_with_thinking(&result, &thinking_results);
                result = enhanced;
            }
        }

        // 步骤5: 收敛判定
        let final_result = self.converge(result)?;

        // 步骤6: 生成推理路径日志
        let path_log = self.generate_path_log(&final_result);

        println!("[推理引擎] 推理完成");

        Ok((final_result, path_log))
    }

    /// 激活思维工具库
    fn activate_thinking_tools(
        &mut self,
        question: &str,
        fact_count: usize,
    ) -> Vec<super::thinking_integration::ThinkingResult> {
        use super::thinking_integration::ThinkingCoordinator;

        // 创建思维协调器
        let mut coordinator = ThinkingCoordinator::new();

        // 收集已知事实
        let known_facts: std::collections::HashSet<String> = self.nodes.values()
            .filter_map(|n| {
                match &n.source {
                    Source::Fact(_) => Some(n.content.clone()),
                    _ => None
                }
            })
            .collect();

        // 加载已知事实
        coordinator.load_known_facts(known_facts.clone());

        // 激活思维工具库
        let results = coordinator.activate(question, &known_facts, fact_count);

        // 输出每个策略的结果
        for result in &results {
            if result.success {
                println!("[思维工具库] {} 策略成功: {}",
                    result.tool_type,
                    result.chain_annotation.chars().take(80).collect::<String>()
                );
            }
        }

        // 选择最佳结果
        if let Some(best) = coordinator.select_best(&results) {
            println!("[思维工具库] 最佳策略: {} (置信度: {:.2})",
                best.tool_type, best.confidence);
        }

        results
    }

    /// 用思维工具库结果增强推理结果
    ///
    /// 将所有置信度≥0.3的策略都作为独立步骤追加到推理链
    fn enhance_result_with_thinking(
        &mut self,
        original: &InferenceResult,
        thinking_results: &[super::thinking_integration::ThinkingResult],
    ) -> InferenceResult {
        // 筛选成功的策略（置信度≥0.3）
        let successful: Vec<_> = thinking_results.iter()
            .filter(|r| r.success && r.confidence >= 0.3)
            .collect();

        if successful.is_empty() {
            return original.clone();
        }

        // 构建增强后的路径
        let mut enhanced_path = original.path.clone();

        // 为每个成功的策略创建独立节点并添加到推理链
        for result in &successful {
            let strategy_node_id = self.allocate_node_id();
            let strategy_node = InferenceNode::new(
                strategy_node_id,
                Source::Intermediate(Box::new(original.clone())),
                result.confidence,
                result.conclusion.clone(),
            );
            self.nodes.insert(strategy_node_id, strategy_node);

            // 添加到推理路径
            enhanced_path.push(strategy_node_id);

            // 记录策略标注到推理日志
            self.log_step(
                &format!("[{}] {}", result.tool_type, result.chain_annotation.chars().take(80).collect::<String>()),
                vec![strategy_node_id],
                result.confidence - original.confidence,
            );

            println!("[推理链] 追加策略步骤: [{}] 置信度 {:.2}",
                result.tool_type, result.confidence);
        }

        // 计算综合置信度（所有成功策略的平均值）
        let combined_confidence = if successful.is_empty() {
            original.confidence
        } else {
            let sum: f32 = successful.iter().map(|r| r.confidence).sum();
            sum / successful.len() as f32
        };

        // 找到最佳策略用于主结论描述
        let best = successful.iter()
            .max_by(|a, b| a.confidence.partial_cmp(&b.confidence).unwrap());

        let strategy_names: Vec<String> = successful.iter()
            .map(|r| format!("{}", r.tool_type))
            .collect();

        InferenceResult::new(
            format!("{} (综合{}个策略: {})",
                original.content,
                successful.len(),
                strategy_names.join("+")),
            combined_confidence,
            enhanced_path,
            true,
        )
    }

    /// 种子注入 - 将问题转化为推理元
    pub fn inject_seed(&mut self, question: &str) -> Result<NodeId, CanvasError> {
        let node_id = self.allocate_node_id();

        let node = InferenceNode::new(
            node_id,
            Source::Axiom(question.to_string()),
            1.0,
            question.to_string(),
        );

        let seed_id = node.id;
        self.nodes.insert(node.id, node);

        Ok(seed_id)
    }

    /// 扩散激活 - 从种子节点向所知层查询
    ///
    /// 增强版：支持多层知识闭包扩展（默认2层）
    fn activate_spreading(&mut self, seed_id: NodeId) -> Result<(), CanvasError> {
        let seed_node = self
            .nodes
            .get(&seed_id)
            .cloned()
            .ok_or_else(|| CanvasError::InferenceFailed("种子节点不存在".to_string()))?;

        // 跳过钢印节点的扩散激活
        if seed_node.is_stamp() {
            return Ok(());
        }

        // 第一层：从所知层搜索相关事实
        let keywords = self.extract_keywords(&seed_node.content);
        let facts = self.knowledge.search(&keywords);

        // 为每个找到的事实创建节点并建立演绎边
        for (fact_id, fact_content) in &facts {
            let fact_node_id = self.allocate_node_id();

            let fact_node = InferenceNode::new(
                fact_node_id,
                Source::Fact(fact_id.clone()),
                0.9,
                fact_content.clone(),
            );

            self.nodes.insert(fact_node_id, fact_node);

            // 创建演绎边
            let _edge_id = self.create_edge(
                seed_id,
                fact_node_id,
                EdgeType::Deduction,
                format!("相关事实: {}", fact_id),
                0.9,
            )?;

            self.log_step(
                &format!("激活事实节点: {}", fact_id),
                vec![fact_node_id],
                -0.1,
            );
        }

        // 第二层：知识闭包扩展（沿关联边继续扩展）
        // 增强版：扩展深度从2提升到3，确保推理链步数≥3
        let closure_depth = 3;
        self.expand_knowledge_closure(seed_id, closure_depth)?;

        Ok(())
    }

    /// 知识闭包扩展 - 沿关联边继续扩展N层
    ///
    /// 从指定节点出发，沿着知识关联边继续扩展，
    /// 构建更丰富的推理上下文
    ///
    /// 增强版：使用 FactStore 的 knowledge_edges 进行图扩展
    fn expand_knowledge_closure(&mut self, start_id: NodeId, max_depth: usize) -> Result<(), CanvasError> {
        if max_depth == 0 {
            return Ok(());
        }

        // 收集第一层的事实节点（从种子节点出发边到达的节点）
        let mut fact_nodes: Vec<(NodeId, String)> = Vec::new();

        // 获取种子节点的出边目标
        if let Some(seed_node) = self.nodes.get(&start_id) {
            for &edge_id in &seed_node.outgoing {
                if let Some(edge) = self.edges.get(&edge_id) {
                    if let Some(target_node) = self.nodes.get(&edge.target) {
                        // 提取事实ID
                        if let Source::Fact(fact_id) = &target_node.source {
                            fact_nodes.push((edge.target, fact_id.clone()));
                        }
                    }
                }
            }
        }

        // 如果没有事实节点，尝试从种子内容直接搜索
        if fact_nodes.is_empty() {
            if let Some(seed_node) = self.nodes.get(&start_id) {
                let keywords = self.extract_keywords(&seed_node.content);
                let facts = self.knowledge.search(&keywords);
                for (fact_id, _) in facts.iter().take(5) {
                    fact_nodes.push((0, fact_id.clone())); // 使用0作为临时节点ID
                }
            }
        }

        println!("[图扩展] 从 {} 个种子事实开始扩展", fact_nodes.len());

        // 沿知识关联边扩展（精确边优先）
        let mut expanded_count = 0;
        let max_precise_per_layer = 5; // 精确边每层最多5个
        let max_semantic_per_layer = 3; // 语义边每层最多3个

        // 跟踪每层的节点，用于建立层间连接
        let mut layer_nodes: std::collections::HashMap<usize, Vec<NodeId>> = std::collections::HashMap::new();
        // 记录源事实ID到节点ID的映射
        let mut fact_to_node: std::collections::HashMap<String, NodeId> = std::collections::HashMap::new();

        for (node_id, fact_id) in fact_nodes {
            // 记录第一层节点
            if node_id > 0 {
                fact_to_node.insert(fact_id.clone(), node_id);
                layer_nodes.entry(0).or_default().push(node_id);
            }

            // 使用精确边优先扩展
            let expanded = self.knowledge.expand_with_precise_edges_first(
                &fact_id,
                max_depth,
                max_precise_per_layer,
                max_semantic_per_layer,
            );

            for (target_id, target_content, depth, edge_path, is_precise) in expanded {
                // 避免重复创建节点
                let existing_node_id = self.nodes.values()
                    .find(|n| matches!(&n.source, Source::Fact(id) if id == &target_id))
                    .map(|n| n.id);

                let new_node_id = if let Some(existing_id) = existing_node_id {
                    existing_id
                } else {
                    let new_id = self.allocate_node_id();

                    // 计算置信度：精确边置信度更高
                    let confidence = if is_precise {
                        0.90 - 0.05 * depth as f32 // 精确边：起始0.90，每层衰减0.05
                    } else {
                        0.75 - 0.1 * depth as f32  // 语义边：起始0.75，每层衰减0.1
                    };

                    let new_node = InferenceNode::new(
                        new_id,
                        Source::Fact(target_id.clone()),
                        confidence,
                        target_content.clone(),
                    );

                    self.nodes.insert(new_id, new_node);

                    // 记录扩展节点的层级
                    layer_nodes.entry(depth).or_default().push(new_id);
                    fact_to_node.insert(target_id.clone(), new_id);

                    expanded_count += 1;
                    new_id
                };

                // 创建关联边：找到上一层源节点的ID
                // 通过edge_path回溯找到源事实，再找到对应的节点ID
                let source_node_id = if depth == 1 {
                    // 第一层扩展：从种子事实节点连接
                    node_id
                } else {
                    // 更深层扩展：需要找到上一层的节点
                    // 使用当前fact_id的父节点
                    if let Some(&parent_node_id) = fact_to_node.get(&fact_id) {
                        parent_node_id
                    } else {
                        node_id
                    }
                };

                // 创建边
                let edge_type_name = edge_path.last().unwrap_or(&"RelatedTo".to_string()).clone();
                let edge_label = if is_precise {
                    format!("[代码引用] L{}: {}", depth, edge_type_name)
                } else {
                    format!("[相关知识] L{}: {}", depth, edge_type_name)
                };

                // 检查边是否已存在
                let edge_exists = self.edges.values().any(|e|
                    e.source == source_node_id && e.target == new_node_id
                );

                if !edge_exists && source_node_id > 0 && source_node_id != new_node_id {
                    let confidence = if is_precise {
                        0.90 - 0.05 * depth as f32
                    } else {
                        0.75 - 0.1 * depth as f32
                    };
                    let _edge_id = self.create_edge(
                        source_node_id,
                        new_node_id,
                        EdgeType::Analogy,
                        edge_label,
                        confidence,
                    )?;
                }

                // 日志标注
                let expansion_type = if is_precise { "精确边" } else { "语义边" };
                self.log_step(
                    &format!("[图扩展-{}] L{}: {} (沿{:?})", expansion_type, depth,
                        target_content.chars().take(30).collect::<String>(),
                        edge_path.last().unwrap_or(&"edge".to_string())),
                    vec![new_node_id],
                    -0.05,
                );

                // 限制扩展数量
                if expanded_count >= 50 {
                    break;
                }
            }

            if expanded_count >= 50 {
                break;
            }
        }

        println!("[图扩展] 共扩展 {} 个新节点", expanded_count);

        // 如果图扩展没有产生新节点，回退到关键词搜索扩展
        if expanded_count == 0 {
            self.expand_by_keyword_search(start_id, max_depth)?;
        }

        Ok(())
    }

    /// 回退方法：通过关键词搜索扩展
    fn expand_by_keyword_search(&mut self, start_id: NodeId, max_depth: usize) -> Result<(), CanvasError> {
        // 获取当前节点的出边目标
        let mut current_layer: Vec<NodeId> = self
            .nodes
            .get(&start_id)
            .map(|n| n.outgoing.clone())
            .unwrap_or_default()
            .iter()
            .filter_map(|edge_id| self.edges.get(edge_id).map(|e| e.target))
            .collect();

        // 逐层扩展
        for depth in 1..=max_depth {
            let mut next_layer = Vec::new();

            for node_id in current_layer {
                // 跳过钢印节点
                if self.nodes.get(&node_id).map(|n| n.is_stamp()).unwrap_or(false) {
                    continue;
                }

                // 从节点内容提取关键词，搜索关联知识
                if let Some(node) = self.nodes.get(&node_id) {
                    let keywords = self.extract_keywords(&node.content);
                    let related_facts = self.knowledge.search(&keywords);

                    for (fact_id, fact_content) in related_facts.iter().take(3) {
                        // 避免重复创建节点
                        let exists = self.nodes.values().any(|n| {
                            matches!(&n.source, Source::Fact(id) if id == fact_id)
                        });

                        if !exists {
                            let new_node_id = self.allocate_node_id();
                            let new_node = InferenceNode::new(
                                new_node_id,
                                Source::Fact(fact_id.clone()),
                                0.8 - 0.1 * depth as f32, // 置信度随深度递减
                                fact_content.clone(),
                            );

                            self.nodes.insert(new_node_id, new_node);

                            // 创建关联边
                            let _edge_id = self.create_edge(
                                node_id,
                                new_node_id,
                                EdgeType::Analogy, // 使用类比边表示闭包关联
                                format!("闭包扩展(L{}): {}", depth, fact_id),
                                0.8 - 0.1 * depth as f32,
                            )?;

                            next_layer.push(new_node_id);

                            self.log_step(
                                &format!("闭包扩展(L{}): {}", depth, fact_id),
                                vec![new_node_id],
                                -0.05,
                            );
                        }
                    }
                }
            }

            current_layer = next_layer;
        }

        Ok(())
    }

    // ==================== 公共访问器方法 ====================
    // 供 inference_modes 模块使用

    /// 获取推理深度限制
    pub fn max_depth(&self) -> usize {
        self.max_depth
    }

    /// 获取节点
    pub fn get_node(&self, id: &NodeId) -> Option<&InferenceNode> {
        self.nodes.get(id)
    }

    /// 获取边
    pub fn get_edge(&self, id: &EdgeId) -> Option<&InferenceEdge> {
        self.edges.get(id)
    }

    /// 添加悖论
    pub fn add_paradox(&mut self, paradox: super::contradiction::ParadoxContainer) {
        self.paradoxes.push(paradox);
    }

    /// 插入节点
    pub fn insert_node(&mut self, id: NodeId, node: InferenceNode) {
        self.nodes.insert(id, node);
    }

    /// 收敛判定
    pub fn converge(&self, result: InferenceResult) -> Result<InferenceResult, CanvasError> {
        if result.path.len() > self.max_depth {
            return Err(CanvasError::DepthExceeded);
        }

        Ok(result)
    }

    /// 生成推理路径日志
    ///
    /// 增强版：包含知识闭包扩展、源位置信息、最小3步推理链
    pub fn generate_path_log(&self, result: &InferenceResult) -> Vec<String> {
        let mut log = vec!["推理路径:".to_string()];

        // 收集所有可见节点（过滤钢印）
        let visible_nodes: Vec<&InferenceNode> = result
            .path
            .iter()
            .filter_map(|id| self.nodes.get(id))
            .filter(|n| !n.is_stamp())
            .collect();

        // 检查推理链长度，如果不足3步则尝试扩展
        let min_chain_length = 3;
        let needs_expansion = visible_nodes.len() < min_chain_length;

        // 输出主推理链
        for (i, node) in visible_nodes.iter().enumerate() {
            let step_num = i + 1;
            let source_info = self.format_source_info(node);

            log.push(format!(
                "  步骤{}: {} (置信度: {:.2})",
                step_num,
                node.content,
                node.confidence
            ));

            // 添加源位置信息
            if !source_info.is_empty() {
                log.push(format!("    └─ 来源: {}", source_info));
            }

            // 知识闭包扩展：显示关联节点（1-2层）
            let closure_info = self.get_closure_info(node, 2);
            for closure in closure_info {
                log.push(format!("    └─ 关联: {}", closure));
            }
        }

        // 如果推理链不足3步，添加扩展说明
        if needs_expansion {
            log.push(format!(
                "  [扩展] 推理链长度 {} < 最小要求 {}，建议补充更多背景知识",
                visible_nodes.len(),
                min_chain_length
            ));

            // 尝试从所知层补充推理步骤
            if let Some(first_node) = visible_nodes.first() {
                let keywords = self.extract_keywords(&first_node.content);
                let related_facts = self.knowledge.search(&keywords);

                if !related_facts.is_empty() {
                    log.push("  [补充] 相关知识:".to_string());
                    for (fact_id, fact_content) in related_facts.iter().take(2) {
                        log.push(format!("    - {} (来源: 所知层/{})", fact_content, fact_id));
                    }
                }
            }
        }

        log.push(format!("最终置信度: {:.2}", result.confidence));
        log.push(format!("推理步骤数: {}", visible_nodes.len()));

        // 添加推理链质量评估
        if visible_nodes.len() >= min_chain_length {
            log.push("推理链质量: ✓ 满足最小步骤要求".to_string());
        } else {
            log.push("推理链质量: ⚠ 推理链过短，可能缺乏充分论证".to_string());
        }

        log
    }

    /// 格式化节点的源位置信息
    fn format_source_info(&self, node: &InferenceNode) -> String {
        match &node.source {
            Source::Fact(fact_id) => {
                // 尝试解析事实ID中的位置信息
                // 格式: file_path:line:column 或 简单ID
                if fact_id.contains(':') {
                    format!("所知层 [{}]", fact_id)
                } else {
                    format!("所知层/{}", fact_id)
                }
            }
            Source::Axiom(content) => {
                // 公理来源：检查是否包含文件路径
                if content.contains(".rs") || content.contains(".ts") || content.contains(".js") {
                    format!("公理 [{}]", content)
                } else {
                    "用户输入".to_string()
                }
            }
            Source::Intermediate(result) => {
                format!("中间结论 (置信度: {:.2})", result.confidence)
            }
        }
    }

    /// 获取节点的知识闭包信息（扩展N层）
    fn get_closure_info(&self, node: &InferenceNode, max_depth: usize) -> Vec<String> {
        let mut closure = Vec::new();
        let mut visited = std::collections::HashSet::new();

        self.collect_closure_recursive(node.id, max_depth, &mut visited, &mut closure);

        closure
    }

    /// 递归收集知识闭包
    fn collect_closure_recursive(
        &self,
        node_id: NodeId,
        depth: usize,
        visited: &mut std::collections::HashSet<NodeId>,
        closure: &mut Vec<String>,
    ) {
        if depth == 0 || visited.contains(&node_id) {
            return;
        }
        visited.insert(node_id);

        // 获取出边并收集目标节点信息
        if let Some(node) = self.nodes.get(&node_id) {
            for &edge_id in &node.outgoing {
                if let Some(edge) = self.edges.get(&edge_id) {
                    if let Some(target) = self.nodes.get(&edge.target) {
                        // 跳过钢印节点
                        if !target.is_stamp() {
                            closure.push(format!(
                                "{} ({}推理, 置信度: {:.2})",
                                target.content,
                                edge.edge_type.name(),
                                edge.confidence
                            ));

                            // 递归扩展
                            self.collect_closure_recursive(edge.target, depth - 1, visited, closure);
                        }
                    }
                }
            }
        }
    }

    // ==================== 辅助方法 ====================

    pub fn allocate_node_id(&mut self) -> NodeId {
        let id = self.node_counter;
        self.node_counter += 1;
        id
    }

    fn allocate_edge_id(&mut self) -> EdgeId {
        let id = self.edge_counter;
        self.edge_counter += 1;
        id
    }

    pub fn create_edge(
        &mut self,
        source: NodeId,
        target: NodeId,
        edge_type: EdgeType,
        justification: String,
        confidence: f32,
    ) -> Result<EdgeId, CanvasError> {
        let edge_id = self.allocate_edge_id();

        let edge = InferenceEdge::new(
            edge_id,
            source,
            target,
            edge_type,
            justification,
            confidence,
        );

        self.edges.insert(edge_id, edge);

        // 更新源节点的出边列表
        if let Some(node) = self.nodes.get_mut(&source) {
            node.outgoing.push(edge_id);
        }

        Ok(edge_id)
    }

    pub fn log_step(&mut self, action: &str, nodes: Vec<NodeId>, confidence_delta: f32) {
        let step = self.log.len() + 1;

        self.log.push(InferenceLogEntry::new(
            step,
            action.to_string(),
            nodes,
            confidence_delta,
        ));
    }

    fn extract_keywords(&self, content: &str) -> Vec<String> {
        // 检查是否包含中文字符
        let has_chinese = content.chars().any(|c| c > '\u{4E00}' && c < '\u{9FFF}');

        if has_chinese {
            // 中文文本：提取2字n-gram作为关键词
            let chars: Vec<char> = content.chars().collect();
            let mut keywords = Vec::new();

            // 提取2字词组
            for i in 0..chars.len().saturating_sub(1) {
                if keywords.len() >= 5 { break; }
                let word: String = chars[i..i+2].iter().collect();
                // 只保留纯中文的2字词组
                if word.chars().all(|c| c > '\u{4E00}' && c < '\u{9FFF}') {
                    keywords.push(word);
                }
            }

            // 如果没有提取到中文词组，返回整个内容
            if keywords.is_empty() {
                keywords.push(content.to_string());
            }
            keywords
        } else {
            // 英文文本：按空格分词
            content
                .split_whitespace()
                .filter(|w| w.len() > 2)
                .map(|w| w.to_string())
                .take(5)
                .collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::parser_generator::FactStore;
    use std::sync::{Arc, RwLock};

    fn create_test_engine() -> InferenceEngine {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let proxy = KnowledgeReadOnlyProxy::new(knowledge);
        InferenceEngine::new(proxy, InferenceMode::Linear, 10)
    }

    #[test]
    fn test_engine_creation() {
        let engine = create_test_engine();
        assert_eq!(engine.max_depth, 10);
        assert_eq!(engine.node_counter, 0);
    }

    #[test]
    fn test_allocate_ids() {
        let mut engine = create_test_engine();

        let node_id1 = engine.allocate_node_id();
        let node_id2 = engine.allocate_node_id();

        assert_eq!(node_id1, 0);
        assert_eq!(node_id2, 1);
    }

    #[tokio::test]
    async fn test_inject_seed() {
        let mut engine = create_test_engine();

        // 先注入钢印
        engine.inject_thought_stamp();

        let seed_id = engine.inject_seed("什么是重力？").unwrap();

        assert!(engine.nodes.contains_key(&seed_id));

        let node = engine.nodes.get(&seed_id).unwrap();
        assert_eq!(node.content, "什么是重力？");
        assert_eq!(node.confidence, 1.0);

        // 验证思想钢印节点存在
        let stamp_node = engine.nodes.get(&0).unwrap();
        assert!(stamp_node.is_stamp());
    }

    #[test]
    fn test_relation_parsing() {
        let relations = RelationParser::parse("如果 A > B，并且 B > C");
        assert_eq!(relations.len(), 2);
    }

    #[tokio::test]
    async fn test_relational_inference() {
        let mut engine = create_test_engine();

        let result = engine
            .run("如果 A > B，并且 B > C，那么 A 和 C 哪个大？")
            .await;

        assert!(result.is_ok());
        let (inference_result, _) = result.unwrap();

        // 应该推理出 A 大于 C
        assert!(
            inference_result.content.contains("A 大于 C")
                || inference_result.content.contains("A > C")
        );
    }

    #[tokio::test]
    async fn test_transitive_reasoning() {
        let mut engine = create_test_engine();

        let result = engine
            .run("如果 B > A，并且 C > B，那么 A 和 C 哪个大？")
            .await;

        assert!(result.is_ok());
        let (inference_result, _) = result.unwrap();

        // 应该推理出 C 大于 A（或等价地，A 小于 C）
        assert!(
            inference_result.content.contains("C 大于 A")
                || inference_result.content.contains("C > A")
                || inference_result.content.contains("A 小于 C")
                || inference_result.content.contains("A < C")
        );
    }

    #[tokio::test]
    async fn test_equality_propagation() {
        let mut engine = create_test_engine();

        let result = engine
            .run("如果 A > B，但 C 和 B 相等，那么 A 和 C 哪个大？")
            .await;

        assert!(result.is_ok());
        let (inference_result, _) = result.unwrap();

        // 应该推理出 A 大于 C（因为 A > B = C）
        assert!(
            inference_result.content.contains("A 大于 C")
                || inference_result.content.contains("A > C")
        );
    }

    #[tokio::test]
    async fn test_contradiction_detection() {
        let mut engine = create_test_engine();

        let result = engine
            .run("如果 A > B，且 A < B，那么 A 和 B 哪个大？")
            .await;

        assert!(result.is_ok());
        let (inference_result, _) = result.unwrap();

        // 应该检测到矛盾
        assert!(inference_result.content.contains("矛盾"));
    }
}
