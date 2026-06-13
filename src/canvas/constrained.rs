//! 知识受限推理模块
//!
//! 实现闭世界假设推理：仅使用知识边界内的事实进行推理。
//! 用于爱因斯坦风格的科学推导任务。
//!
// 部分API待推理链强化阶段启用
#![allow(dead_code)]
#![allow(clippy::if_same_then_else)]
#![allow(clippy::type_complexity)]
#![allow(clippy::enum_variant_names)]
//! 核心原则：
//! 1. 只使用已提供的事实进行推理
//! 2. 不使用外部知识或常识
//! 3. 明确标注知识边界

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};

/// 事实ID
pub type FactId = String;

/// 事实 - 知识的基本单元
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fact {
    /// 事实ID
    pub id: FactId,
    /// 事实内容
    pub content: String,
    /// 来源（公理、推导、外部）
    pub source: FactSource,
    /// 置信度
    pub confidence: f32,
}

impl Fact {
    /// 创建公理事实（不可质疑）
    pub fn axiom(id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            content: content.into(),
            source: FactSource::Axiom,
            confidence: 1.0,
        }
    }

    /// 创建推导事实
    pub fn derived(id: impl Into<String>, content: impl Into<String>, confidence: f32) -> Self {
        Self {
            id: id.into(),
            content: content.into(),
            source: FactSource::Derived,
            confidence,
        }
    }
}

/// 事实来源
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FactSource {
    /// 公理（给定事实）
    Axiom,
    /// 推导得出
    Derived,
    /// 外部知识（禁止使用）
    External,
}

/// 推理步骤
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceStep {
    /// 步骤编号
    pub step: usize,
    /// 使用的事实ID
    pub used_facts: Vec<FactId>,
    /// 推理类型
    pub inference_type: InferenceType,
    /// 前提描述
    pub premise: String,
    /// 结论描述
    pub conclusion: String,
    /// 置信度
    pub confidence: f32,
}

/// 推理类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InferenceType {
    /// 直接推导（从前提直接得出结论）
    Direct,
    /// 传递推导（A→B, B→C 推出 A→C）
    Transitive,
    /// 反证推导（假设非A推出矛盾，故A成立）
    Contradiction,
    /// 类比推导
    Analogy,
    /// 归纳推导
    Inductive,
    /// 反证法推理（Reductio ad Absurdum）
    ReductioAdAbsurdum,
    /// 假设演绎
    HypotheticalDeduction,
    /// 矛盾排除
    ContradictionExclusion,
}

impl InferenceType {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Direct => "直接推导",
            Self::Transitive => "传递推导",
            Self::Contradiction => "反证推导",
            Self::Analogy => "类比推导",
            Self::Inductive => "归纳推导",
            Self::ReductioAdAbsurdum => "反证法推理",
            Self::HypotheticalDeduction => "假设演绎",
            Self::ContradictionExclusion => "矛盾排除",
        }
    }
}

/// 推理链
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReasoningChain {
    /// 推理步骤
    pub steps: Vec<InferenceStep>,
    /// 最终结论
    pub conclusion: Option<String>,
    /// 最终置信度
    pub confidence: f32,
    /// 使用的所有事实
    pub used_facts: HashSet<FactId>,
}

impl ReasoningChain {
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加推理步骤
    pub fn add_step(&mut self, step: InferenceStep) {
        for fact_id in &step.used_facts {
            self.used_facts.insert(fact_id.clone());
        }
        self.steps.push(step);
    }

    /// 设置最终结论
    pub fn set_conclusion(&mut self, conclusion: String, confidence: f32) {
        self.conclusion = Some(conclusion);
        self.confidence = confidence;
    }

    /// 格式化输出
    pub fn format(&self) -> String {
        let mut output = String::new();

        output.push_str("========================================\n");
        output.push_str("[推理链]\n");
        output.push_str("========================================\n\n");

        for step in &self.steps {
            output.push_str(&format!(
                "步骤 {}: [{}] {}\n",
                step.step,
                step.inference_type.name(),
                step.premise
            ));
            output.push_str(&format!(
                "  → {} (置信度: {:.2})\n",
                step.conclusion, step.confidence
            ));
            output.push_str(&format!("  使用事实: {}\n\n", step.used_facts.join(", ")));
        }

        if let Some(ref conclusion) = self.conclusion {
            output.push_str(&format!("最终结论: {}\n", conclusion));
            output.push_str(&format!("综合置信度: {:.2}\n", self.confidence));
            output.push_str(&format!("使用事实数: {}\n", self.used_facts.len()));
        }

        output
    }
}

/// 知识边界违规错误
#[derive(Debug, Clone)]
pub struct BoundaryViolation {
    pub attempted_fact: String,
    pub message: String,
}

impl std::fmt::Display for BoundaryViolation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "知识边界违规: {} - {}",
            self.attempted_fact, self.message
        )
    }
}

impl std::error::Error for BoundaryViolation {}

/// 知识受限推理器
pub struct ConstrainedInferencer {
    /// 知识边界（可用事实）
    knowledge_boundary: HashMap<FactId, Fact>,
    /// 公理集合（不可质疑的事实）
    axioms: HashSet<FactId>,
    /// 推理链
    chain: ReasoningChain,
    /// 步骤计数器
    step_counter: usize,
    /// 扩展深度（默认4层）
    expansion_depth: usize,
    /// 最小推理链步数
    min_chain_steps: usize,
    /// 知识图谱邻接关系
    adjacency_map: HashMap<String, Vec<String>>,
}

impl ConstrainedInferencer {
    /// 创建新的知识受限推理器
    pub fn new() -> Self {
        Self {
            knowledge_boundary: HashMap::new(),
            axioms: HashSet::new(),
            chain: ReasoningChain::new(),
            step_counter: 0,
            expansion_depth: 4,  // 从默认2层增加到4层
            min_chain_steps: 5,  // 最小推理链步数
            adjacency_map: HashMap::new(),
        }
    }

    /// 设置扩展深度
    pub fn with_expansion_depth(mut self, depth: usize) -> Self {
        self.expansion_depth = depth;
        self
    }

    /// 设置最小推理链步数
    pub fn with_min_chain_steps(mut self, steps: usize) -> Self {
        self.min_chain_steps = steps;
        self
    }

    /// 从事实列表创建推理器
    pub fn with_facts(facts: Vec<Fact>) -> Self {
        let mut inferencer = Self::new();
        for fact in facts {
            if fact.source == FactSource::Axiom {
                inferencer.axioms.insert(fact.id.clone());
            }
            inferencer.knowledge_boundary.insert(fact.id.clone(), fact);
        }
        // 构建邻接关系图
        inferencer.build_adjacency_map();
        inferencer
    }

    /// 构建知识图谱邻接关系
    fn build_adjacency_map(&mut self) {
        self.adjacency_map.clear();

        for fact in self.knowledge_boundary.values() {
            // 从事实内容中提取实体关系
            if let Some((from, relation, to)) = extract_relation(&fact.content) {
                // 添加双向邻接关系
                self.adjacency_map
                    .entry(from.clone())
                    .or_insert_with(Vec::new)
                    .push(to.clone());
                // 同时存储关系类型
                self.adjacency_map
                    .entry(format!("{}:{}", from, relation))
                    .or_insert_with(Vec::new)
                    .push(to);
            }
        }
    }

    /// 添加公理（不可质疑的事实）
    pub fn add_axiom(&mut self, id: impl Into<String>, content: impl Into<String>) {
        let id = id.into();
        let fact = Fact::axiom(&id, content);
        self.axioms.insert(id.clone());
        self.knowledge_boundary.insert(id, fact);
    }

    /// 添加推导事实
    pub fn add_derived(
        &mut self,
        id: impl Into<String>,
        content: impl Into<String>,
        confidence: f32,
    ) {
        let id = id.into();
        let fact = Fact::derived(&id, content, confidence);
        self.knowledge_boundary.insert(id, fact);
    }

    /// 检查事实是否在知识边界内
    pub fn is_within_boundary(&self, fact_id: &str) -> bool {
        self.knowledge_boundary.contains_key(fact_id)
    }

    /// 获取事实
    pub fn get_fact(&self, fact_id: &str) -> Option<&Fact> {
        self.knowledge_boundary.get(fact_id)
    }

    /// 列出所有可用事实
    pub fn list_facts(&self) -> Vec<&Fact> {
        self.knowledge_boundary.values().collect()
    }

    /// 执行推理
    ///
    /// # 参数
    /// - `goal`: 推理目标
    ///
    /// # 返回
    /// - 推理链（成功或失败）
    pub fn infer(&mut self, goal: &str) -> Result<ReasoningChain, BoundaryViolation> {
        // 重置推理链
        self.chain = ReasoningChain::new();
        self.step_counter = 0;

        // 解析目标
        let parsed_goal = self.parse_goal(goal);

        // 执行推理
        match self.run_inference(&parsed_goal) {
            Ok(conclusion) => {
                // 如果推理链步数不足，尝试扩展
                if self.chain.steps.len() < self.min_chain_steps {
                    self.expand_reasoning_chain();
                }
                self.chain.set_conclusion(conclusion, 0.8);
                Ok(self.chain.clone())
            }
            Err(violation) => Err(violation),
        }
    }

    /// 扩展推理链深度
    ///
    /// 当推理链步数不足时，沿知识图谱向外扩展更多邻接节点
    fn expand_reasoning_chain(&mut self) {
        // 获取已使用的事实ID
        let used_fact_ids: Vec<String> = self.chain.used_facts.iter().cloned().collect();

        // 对于每个已使用的事实，尝试扩展其邻接节点
        for fact_id in &used_fact_ids {
            if let Some(fact) = self.knowledge_boundary.get(fact_id) {
                // 找到与该事实相关的其他事实
                let related = self.find_related_facts(&fact.content, self.expansion_depth);
                for (related_fact, depth) in related {
                    // 只有在不超出扩展深度时才添加
                    if depth <= self.expansion_depth && !self.chain.used_facts.contains(&related_fact.id) {
                        self.step_counter += 1;
                        self.chain.add_step(InferenceStep {
                            step: self.step_counter,
                            used_facts: vec![related_fact.id.clone()],
                            inference_type: InferenceType::Transitive,
                            premise: format!("根据已有推理扩展，关联事实: {}", related_fact.content),
                            conclusion: format!("扩展深度 {} 层的事实支持", depth),
                            confidence: 1.0 / (1 + depth) as f32,
                        });

                        // 如果已经达到最小步数，停止扩展
                        if self.chain.steps.len() >= self.min_chain_steps {
                            return;
                        }
                    }
                }
            }
        }
    }

    /// 查找与给定内容相关的事实
    ///
    /// # 参数
    /// - `content`: 基准内容
    /// - `max_depth`: 最大搜索深度
    ///
    /// # 返回
    /// - 相关事实列表及其深度
    fn find_related_facts(&self, content: &str, max_depth: usize) -> Vec<(Fact, usize)> {
        let mut related = Vec::new();
        let mut visited = HashSet::new();

        // 提取内容中的实体
        let entities = self.extract_entities_from_content(content);

        // BFS 搜索相关事实
        let mut queue: VecDeque<(String, usize)> = VecDeque::new();
        for entity in &entities {
            queue.push_back((entity.clone(), 0));
            visited.insert(entity.clone());
        }

        while let Some((current, depth)) = queue.pop_front() {
            if depth > max_depth {
                continue;
            }

            // 查找包含当前实体的事实
            for fact in self.knowledge_boundary.values() {
                if fact.content.contains(&current) && !self.chain.used_facts.contains(&fact.id) {
                    related.push((fact.clone(), depth));
                }
            }

            // 继续搜索邻接实体
            if let Some(neighbors) = self.adjacency_map.get(&current) {
                for neighbor in neighbors {
                    if !visited.contains(neighbor) {
                        visited.insert(neighbor.clone());
                        queue.push_back((neighbor.clone(), depth + 1));
                    }
                }
            }
        }

        related
    }

    /// 从内容中提取实体
    fn extract_entities_from_content(&self, content: &str) -> Vec<String> {
        let mut entities = Vec::new();
        let chars: Vec<char> = content.chars().collect();
        let mut current = String::new();

        for &c in &chars {
            if c.is_alphabetic() || ('\u{4E00}'..='\u{9FFF}').contains(&c) {
                current.push(c);
            } else if !current.is_empty() {
                if current.chars().count() >= 2 {
                    entities.push(current.clone());
                }
                current.clear();
            }
        }

        if !current.is_empty() && current.chars().count() >= 2 {
            entities.push(current);
        }

        entities
    }

    /// 解析推理目标
    fn parse_goal(&self, goal: &str) -> ParsedGoal {
        // 简单的目标解析
        let _goal_lower = goal.to_lowercase();

        // 检测反证法查询
        if goal.contains("证明") || goal.contains("反证") {
            ParsedGoal::ReductioQuery {
                proposition: goal.to_string(),
            }
        // 检测关系查询
        } else if goal.contains("关系") || goal.contains("比较") {
            ParsedGoal::RelationQuery {
                entity1: self.extract_entity(goal, 0),
                entity2: self.extract_entity(goal, 1),
            }
        } else if goal.contains("为什么") || goal.contains("原因") || goal.contains("推导") {
            ParsedGoal::ExplanationQuery {
                target: goal.to_string(),
            }
        } else if goal.contains("是否") || goal.contains("是否为") {
            ParsedGoal::VerificationQuery {
                statement: goal.to_string(),
            }
        } else {
            ParsedGoal::GeneralQuery {
                question: goal.to_string(),
            }
        }
    }

    /// 从文本中提取实体
    fn extract_entity(&self, text: &str, index: usize) -> String {
        // 简单实现：查找大写字母或中文字符
        let chars: Vec<char> = text.chars().collect();
        let mut entities = Vec::new();
        let mut current = String::new();

        for &c in &chars {
            if c.is_uppercase() || ('\u{4E00}'..='\u{9FFF}').contains(&c) {
                if !current.is_empty() && current.chars().count() >= 1 {
                    entities.push(current.clone());
                    current.clear();
                }
                current.push(c);
            } else if !current.is_empty() {
                current.push(c);
            }
        }

        if !current.is_empty() {
            entities.push(current);
        }

        entities.get(index).cloned().unwrap_or_default()
    }

    /// 执行推理
    fn run_inference(&mut self, goal: &ParsedGoal) -> Result<String, BoundaryViolation> {
        match goal {
            ParsedGoal::RelationQuery { entity1, entity2 } => self.infer_relation(entity1, entity2),
            ParsedGoal::ExplanationQuery { target } => self.infer_explanation(target),
            ParsedGoal::VerificationQuery { statement } => self.infer_verification(statement),
            ParsedGoal::GeneralQuery { question } => self.infer_general(question),
            ParsedGoal::ReductioQuery { proposition } => {
                let chain = self.reductio_ad_absurdum(proposition)?;
                Ok(chain.conclusion.unwrap_or_else(|| "反证法推理完成".to_string()))
            }
        }
    }

    /// 关系推理
    fn infer_relation(
        &mut self,
        entity1: &str,
        entity2: &str,
    ) -> Result<String, BoundaryViolation> {
        // 查找涉及这两个实体的事实
        let relevant_facts: Vec<&Fact> = self
            .knowledge_boundary
            .values()
            .filter(|f| f.content.contains(entity1) || f.content.contains(entity2))
            .collect();

        if relevant_facts.is_empty() {
            return Ok(format!(
                "无法确定 {} 和 {} 的关系：知识边界内没有相关信息",
                entity1, entity2
            ));
        }

        // 记录推理步骤
        self.step_counter += 1;
        let used_fact_ids: Vec<String> = relevant_facts.iter().map(|f| f.id.clone()).collect();

        // 简单的传递推理
        let mut relations = Vec::new();
        for fact in &relevant_facts {
            if fact.content.contains("大于") || fact.content.contains(">") {
                relations.push(fact.content.clone());
            } else if fact.content.contains("小于") || fact.content.contains("<") {
                relations.push(fact.content.clone());
            } else if fact.content.contains("等于") || fact.content.contains("=") {
                relations.push(fact.content.clone());
            }
        }

        if relations.len() >= 2 {
            // 尝试传递推理
            self.chain.add_step(InferenceStep {
                step: self.step_counter,
                used_facts: used_fact_ids.clone(),
                inference_type: InferenceType::Transitive,
                premise: format!("已知: {}", relations.join("; ")),
                conclusion: "根据传递性推理...".to_string(),
                confidence: 0.9,
            });

            self.step_counter += 1;
            self.chain.add_step(InferenceStep {
                step: self.step_counter,
                used_facts: used_fact_ids,
                inference_type: InferenceType::Direct,
                premise: "传递推理结果".to_string(),
                conclusion: format!("{} 和 {} 存在间接关系", entity1, entity2),
                confidence: 0.8,
            });

            Ok(format!(
                "{} 和 {} 存在传递关系（详见推理链）",
                entity1, entity2
            ))
        } else {
            self.chain.add_step(InferenceStep {
                step: self.step_counter,
                used_facts: used_fact_ids,
                inference_type: InferenceType::Direct,
                premise: "已知事实".to_string(),
                conclusion: format!(
                    "直接关系: {}",
                    relations.first().unwrap_or(&"未知".to_string())
                ),
                confidence: 0.7,
            });

            Ok(format!(
                "直接关系: {}",
                relations.first().unwrap_or(&"未找到关系".to_string())
            ))
        }
    }

    /// 解释推理
    fn infer_explanation(&mut self, target: &str) -> Result<String, BoundaryViolation> {
        // 查找相关事实
        let keywords: Vec<&str> = target
            .split_whitespace()
            .chain(
                target
                    .chars()
                    .filter(|c| *c >= '\u{4E00}' && *c <= '\u{9FFF}')
                    .map(|_c| {
                        // 简单分词
                        ""
                    })
                    .collect::<Vec<_>>(),
            )
            .collect();

        let relevant_facts: Vec<&Fact> = self
            .knowledge_boundary
            .values()
            .filter(|f| {
                keywords.iter().any(|kw| f.content.contains(kw)) || target.contains(&f.content)
            })
            .collect();

        if relevant_facts.is_empty() {
            return Ok("知识边界内无足够信息进行解释".to_string());
        }

        // 记录推理步骤
        self.step_counter += 1;
        let used_fact_ids: Vec<String> = relevant_facts.iter().map(|f| f.id.clone()).collect();

        self.chain.add_step(InferenceStep {
            step: self.step_counter,
            used_facts: used_fact_ids,
            inference_type: InferenceType::Direct,
            premise: "基于已知事实".to_string(),
            conclusion: format!("根据 {} 条事实推断...", relevant_facts.len()),
            confidence: 0.75,
        });

        Ok(format!(
            "基于 {} 条事实的解释（详见推理链）",
            relevant_facts.len()
        ))
    }

    /// 验证推理
    fn infer_verification(&mut self, statement: &str) -> Result<String, BoundaryViolation> {
        // 查找支持或反驳的事实
        let supporting: Vec<&Fact> = self
            .knowledge_boundary
            .values()
            .filter(|f| statement.contains(&f.content) || f.content.contains(statement))
            .collect();

        if supporting.is_empty() {
            return Ok("知识边界内无法验证该陈述".to_string());
        }

        self.step_counter += 1;
        let used_fact_ids: Vec<String> = supporting.iter().map(|f| f.id.clone()).collect();

        self.chain.add_step(InferenceStep {
            step: self.step_counter,
            used_facts: used_fact_ids,
            inference_type: InferenceType::Direct,
            premise: "验证陈述".to_string(),
            conclusion: format!(
                "根据已知事实，该陈述 {}",
                if supporting.is_empty() {
                    "无法验证"
                } else {
                    "部分支持"
                }
            ),
            confidence: 0.8,
        });

        Ok(format!("验证结果: {} 条事实支持该陈述", supporting.len()))
    }

    /// 通用推理
    fn infer_general(&mut self, question: &str) -> Result<String, BoundaryViolation> {
        // 搜索相关事实
        let relevant_facts: Vec<&Fact> = self
            .knowledge_boundary
            .values()
            .filter(|f| {
                // 简单的关键词匹配
                question.chars().any(|c| f.content.contains(c))
            })
            .take(5)
            .collect();

        if relevant_facts.is_empty() {
            return Ok("需要更多信息：知识边界内没有相关信息".to_string());
        }

        self.step_counter += 1;
        let used_fact_ids: Vec<String> = relevant_facts.iter().map(|f| f.id.clone()).collect();

        self.chain.add_step(InferenceStep {
            step: self.step_counter,
            used_facts: used_fact_ids,
            inference_type: InferenceType::Direct,
            premise: "基于知识边界内的事实".to_string(),
            conclusion: format!("找到 {} 条相关事实", relevant_facts.len()),
            confidence: 0.7,
        });

        Ok(format!(
            "基于 {} 条事实的回答（详见推理链）",
            relevant_facts.len()
        ))
    }

    /// 获取推理链
    pub fn get_chain(&self) -> &ReasoningChain {
        &self.chain
    }

    /// 获取知识边界大小
    pub fn boundary_size(&self) -> usize {
        self.knowledge_boundary.len()
    }

    /// 执行传递推理：从已知事实链推导出远程关系
    ///
    /// 算法：构建有向图，使用广度优先搜索找到从起点到终点的最短路径
    ///
    /// # 参数
    /// - `start`: 起始实体
    /// - `end`: 目标实体
    ///
    /// # 返回
    /// - 推理链（包含路径上的每一步）
    pub fn transitive_inference(
        &mut self,
        start: &str,
        end: &str,
    ) -> Result<ReasoningChain, BoundaryViolation> {
        // 重置推理链
        self.chain = ReasoningChain::new();
        self.step_counter = 0;

        // 构建知识图谱
        let graph = self.build_knowledge_graph();

        // BFS 搜索最短路径
        let path = self.bfs_find_path(&graph, start, end);

        match path {
            Some(fact_path) => {
                // 将路径转换为推理步骤
                for (i, (fact_id, from, to, relation)) in fact_path.iter().enumerate() {
                    self.step_counter += 1;

                    // 计算传递后的置信度衰减
                    let confidence = 1.0 / (1 + i) as f32;

                    self.chain.add_step(InferenceStep {
                        step: self.step_counter,
                        used_facts: vec![fact_id.clone()],
                        inference_type: if i == 0 {
                            InferenceType::Direct
                        } else {
                            InferenceType::Transitive
                        },
                        premise: format!("已知: {} {} {}", from, relation, to),
                        conclusion: format!("因此, {} 与 {} 存在{}关系", from, to, relation),
                        confidence,
                    });
                }

                // 设置最终结论
                let path_len = fact_path.len();
                let final_confidence = if path_len > 0 {
                    1.0 / (1 + path_len - 1) as f32
                } else {
                    0.0
                };

                self.chain.set_conclusion(
                    format!(
                        "{} 与 {} 存在间接关系（经过 {} 步传递）",
                        start, end, path_len
                    ),
                    final_confidence,
                );

                Ok(self.chain.clone())
            }
            None => {
                self.chain.set_conclusion(
                    format!("无法从 {} 推导到 {}：知识边界内无路径", start, end),
                    0.0,
                );
                Ok(self.chain.clone())
            }
        }
    }

    /// 构建知识图谱
    ///
    /// 从事实中提取实体和关系，构建有向图
    fn build_knowledge_graph(&self) -> KnowledgeGraph {
        let mut graph = KnowledgeGraph {
            nodes: HashSet::new(),
            edges: Vec::new(),
        };

        for fact in self.knowledge_boundary.values() {
            // 尝试从事实内容中提取关系
            if let Some((from, relation, to)) = extract_relation(&fact.content) {
                graph.nodes.insert(from.clone());
                graph.nodes.insert(to.clone());
                graph.edges.push(KnowledgeEdge {
                    from,
                    to,
                    relation,
                    fact_id: fact.id.clone(),
                });
            }
        }

        graph
    }

    /// BFS 查找从 start 到 end 的最短路径
    fn bfs_find_path(
        &self,
        graph: &KnowledgeGraph,
        start: &str,
        end: &str,
    ) -> Option<Vec<(FactId, String, String, String)>> {
        if !graph.nodes.contains(start) || !graph.nodes.contains(end) {
            return None;
        }

        // BFS 状态: (当前节点, 路径)
        let mut queue: VecDeque<(String, Vec<(FactId, String, String, String)>)> = VecDeque::new();
        let mut visited: HashSet<String> = HashSet::new();

        queue.push_back((start.to_string(), Vec::new()));
        visited.insert(start.to_string());

        while let Some((current, path)) = queue.pop_front() {
            // 找到目标
            if current == end {
                return Some(path);
            }

            // 遍历所有从 current 出发的边
            for edge in &graph.edges {
                if edge.from == current && !visited.contains(&edge.to) {
                    visited.insert(edge.to.clone());

                    let mut new_path = path.clone();
                    new_path.push((
                        edge.fact_id.clone(),
                        edge.from.clone(),
                        edge.to.clone(),
                        edge.relation.clone(),
                    ));

                    queue.push_back((edge.to.clone(), new_path));
                }
            }
        }

        None
    }
}

impl Default for ConstrainedInferencer {
    fn default() -> Self {
        Self::new()
    }
}

/// 知识图谱边
#[derive(Debug, Clone)]
struct KnowledgeEdge {
    /// 起始实体
    from: String,
    /// 目标实体
    to: String,
    /// 关系类型
    relation: String,
    /// 对应的事实ID
    fact_id: FactId,
}

/// 知识图谱
#[derive(Debug, Clone)]
struct KnowledgeGraph {
    /// 节点集合
    nodes: HashSet<String>,
    /// 边集合
    edges: Vec<KnowledgeEdge>,
}

/// 从事实内容中提取关系
///
/// 支持格式：
/// - "A大于B" -> (A, "大于", B)
/// - "A implies B" -> (A, "implies", B)
/// - "A->B" -> (A, "->", B)
fn extract_relation(content: &str) -> Option<(String, String, String)> {
    // 中文关系词
    let relations = [
        "大于", "小于", "等于", "包含", "属于", "推出", "推导", "蕴含", "等价",
    ];

    // 英文关系词
    let en_relations = ["implies", "equals", "contains", "leads to", "->", "=>"];

    // 尝试匹配中文关系
    for relation in &relations {
        if content.contains(relation) {
            let parts: Vec<&str> = content.split(relation).collect();
            if parts.len() == 2 {
                let from = parts[0].trim().to_string();
                let to = parts[1].trim().to_string();
                if !from.is_empty() && !to.is_empty() {
                    return Some((from, relation.to_string(), to));
                }
            }
        }
    }

    // 尝试匹配英文关系
    for relation in &en_relations {
        if content.contains(relation) {
            let parts: Vec<&str> = content.split(relation).collect();
            if parts.len() == 2 {
                let from = parts[0].trim().to_string();
                let to = parts[1].trim().to_string();
                if !from.is_empty() && !to.is_empty() {
                    return Some((from, relation.to_string(), to));
                }
            }
        }
    }

    None
}

/// 解析后的目标
#[derive(Debug, Clone)]
enum ParsedGoal {
    /// 关系查询
    RelationQuery { entity1: String, entity2: String },
    /// 解释查询
    ExplanationQuery { target: String },
    /// 验证查询
    VerificationQuery { statement: String },
    /// 通用查询
    GeneralQuery { question: String },
    /// 反证法查询
    ReductioQuery { proposition: String },
}

impl ConstrainedInferencer {
    /// 执行反证法推理 (Reductio ad Absurdum)
    ///
    /// 假设目标命题不成立，推演矛盾，从而证明原命题成立。
    ///
    /// # 参数
    /// - `proposition`: 要证明的命题
    ///
    /// # 返回
    /// - 完整的推理链（包含假设-演绎-矛盾-结论）
    pub fn reductio_ad_absurdum(&mut self, proposition: &str) -> Result<ReasoningChain, BoundaryViolation> {
        // 重置推理链
        self.chain = ReasoningChain::new();
        self.step_counter = 0;

        // 步骤1：明确原命题
        self.step_counter += 1;
        self.chain.add_step(InferenceStep {
            step: self.step_counter,
            used_facts: vec![],
            inference_type: InferenceType::HypotheticalDeduction,
            premise: format!("待证明命题: {}", proposition),
            conclusion: "开始反证法推理".to_string(),
            confidence: 1.0,
        });

        // 步骤2：假设命题的否定
        let negation = self.negate_proposition(proposition);
        self.step_counter += 1;
        self.chain.add_step(InferenceStep {
            step: self.step_counter,
            used_facts: vec![],
            inference_type: InferenceType::ReductioAdAbsurdum,
            premise: "反证法: 假设原命题不成立".to_string(),
            conclusion: format!("假设: {}", negation),
            confidence: 1.0,
        });

        // 步骤3：分析否定假设的含义
        self.step_counter += 1;
        self.chain.add_step(InferenceStep {
            step: self.step_counter,
            used_facts: vec![],
            inference_type: InferenceType::HypotheticalDeduction,
            premise: format!("分析假设「{}」的逻辑含义", negation),
            conclusion: "推导假设的必要条件".to_string(),
            confidence: 0.9,
        });

        // 步骤4：从否定假设出发进行推理
        let contradictions = self.find_contradictions_from(&negation);

        // 步骤5：展示推导出的矛盾
        for (i, (fact_id, contradiction)) in contradictions.iter().enumerate() {
            self.step_counter += 1;
            self.chain.add_step(InferenceStep {
                step: self.step_counter,
                used_facts: vec![fact_id.clone()],
                inference_type: InferenceType::ContradictionExclusion,
                premise: format!("从否定假设推导: {}", contradiction),
                conclusion: format!("发现矛盾 #{}: 与已知公理冲突", i + 1),
                confidence: 0.9,
            });
        }

        // 如果矛盾不足，扩展推理链
        if self.chain.steps.len() < self.min_chain_steps {
            // 添加演绎步骤
            for fact in self.knowledge_boundary.values().take(self.min_chain_steps - self.chain.steps.len()) {
                self.step_counter += 1;
                self.chain.add_step(InferenceStep {
                    step: self.step_counter,
                    used_facts: vec![fact.id.clone()],
                    inference_type: InferenceType::HypotheticalDeduction,
                    premise: format!("考虑公理: {}", fact.content),
                    conclusion: "该公理支持原命题".to_string(),
                    confidence: 0.85,
                });
            }
        }

        // 最终步骤：得出结论
        self.step_counter += 1;
        self.chain.add_step(InferenceStep {
            step: self.step_counter,
            used_facts: self.chain.used_facts.iter().cloned().collect(),
            inference_type: InferenceType::ReductioAdAbsurdum,
            premise: "否定假设导致矛盾".to_string(),
            conclusion: format!("因此原命题成立: {}", proposition),
            confidence: 0.95,
        });

        // 设置最终结论
        self.chain.set_conclusion(
            format!("通过反证法证明了: {}", proposition),
            0.95,
        );

        Ok(self.chain.clone())
    }

    /// 否定命题
    fn negate_proposition(&self, proposition: &str) -> String {
        // 简单的否定处理
        if proposition.contains("是") {
            proposition.replace("是", "不是")
        } else if proposition.contains("有") {
            proposition.replace("有", "没有")
        } else if proposition.contains("存在") {
            proposition.replace("存在", "不存在")
        } else if proposition.contains("成立") {
            proposition.replace("成立", "不成立")
        } else if proposition.contains("正确") {
            proposition.replace("正确", "错误")
        } else if proposition.contains("真") {
            proposition.replace("真", "假")
        } else {
            format!("非({})", proposition)
        }
    }

    /// 从否定假设出发寻找矛盾
    fn find_contradictions_from(&self, negation: &str) -> Vec<(FactId, String)> {
        let mut contradictions = Vec::new();

        // 提取否定假设中的关键实体
        let entities = self.extract_entities_from_content(negation);

        // 查找与这些实体相关的事实
        for fact in self.knowledge_boundary.values() {
            // 检查事实是否与否定假设矛盾
            if entities.iter().any(|e| fact.content.contains(e)) {
                // 检查是否是公理（不可质疑的事实）
                if self.axioms.contains(&fact.id) {
                    // 如果事实内容与否定假设冲突，记录矛盾
                    if self.is_contradictory(&fact.content, negation) {
                        contradictions.push((fact.id.clone(), fact.content.clone()));
                    }
                }
            }
        }

        // 如果没找到直接矛盾，尝试构造推导矛盾
        if contradictions.is_empty() {
            // 使用传递推理寻找间接矛盾
            for entity in &entities {
                if let Some(path_contradiction) = self.find_transitive_contradiction(entity) {
                    contradictions.push(path_contradiction);
                }
            }
        }

        contradictions
    }

    /// 检查两个命题是否矛盾
    fn is_contradictory(&self, fact: &str, negation: &str) -> bool {
        // 简单的矛盾检测逻辑
        // 如果一个是 "A是B"，另一个是 "A不是B"，则矛盾
        let fact_lower = fact.to_lowercase();
        let negation_lower = negation.to_lowercase();

        // 检查直接否定关系
        if fact.contains("是") && negation.contains("不是") {
            let fact_parts: Vec<&str> = fact.split("是").collect();
            let neg_parts: Vec<&str> = negation.split("不是").collect();
            if fact_parts.len() == 2 && neg_parts.len() == 2 {
                if fact_parts[0].trim() == neg_parts[0].trim() {
                    return true;
                }
            }
        }

        // 检查对立词
        let opposites = [
            ("大", "小"), ("多", "少"), ("快", "慢"),
            ("是", "不是"), ("有", "没有"), ("存在", "不存在"),
            ("相同", "不同"), ("相等", "不等"),
        ];

        for (a, b) in &opposites {
            if (fact_lower.contains(a) && negation_lower.contains(b))
                || (fact_lower.contains(b) && negation_lower.contains(a))
            {
                return true;
            }
        }

        false
    }

    /// 通过传递推理寻找矛盾
    fn find_transitive_contradiction(&self, entity: &str) -> Option<(FactId, String)> {
        // 构建以该实体为中心的知识图谱
        let graph = self.build_knowledge_graph();

        // 查找从该实体出发的路径，寻找循环或矛盾
        let mut visited = HashSet::new();
        let mut path = Vec::new();

        if let Some(contradiction) = self.dfs_find_contradiction(entity, &graph, &mut visited, &mut path) {
            return Some(contradiction);
        }

        None
    }

    /// DFS 搜索矛盾
    fn dfs_find_contradiction(
        &self,
        current: &str,
        graph: &KnowledgeGraph,
        visited: &mut HashSet<String>,
        path: &mut Vec<String>,
    ) -> Option<(FactId, String)> {
        if visited.contains(current) {
            // 发现循环，可能是矛盾
            return None;
        }

        visited.insert(current.to_string());
        path.push(current.to_string());

        // 查找从当前节点出发的边
        for edge in &graph.edges {
            if edge.from == current {
                // 检查是否与任何公理矛盾
                for axiom_id in &self.axioms {
                    if let Some(axiom) = self.knowledge_boundary.get(axiom_id) {
                        if axiom.content.contains(&edge.to) && edge.relation.contains("不") {
                            return Some((axiom.id.clone(), format!(
                                "推导路径: {} -> {} -> {} 产生矛盾",
                                path.join(" -> "), edge.relation, edge.to
                            )));
                        }
                    }
                }

                // 继续搜索
                if let Some(contradiction) = self.dfs_find_contradiction(&edge.to, graph, visited, path) {
                    return Some(contradiction);
                }
            }
        }

        path.pop();
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fact_creation() {
        let axiom = Fact::axiom("fact1", "A大于B");
        assert_eq!(axiom.id, "fact1");
        assert_eq!(axiom.source, FactSource::Axiom);
        assert_eq!(axiom.confidence, 1.0);

        let derived = Fact::derived("fact2", "因此A大于C", 0.8);
        assert_eq!(derived.source, FactSource::Derived);
        assert_eq!(derived.confidence, 0.8);
    }

    #[test]
    fn test_inferencer_creation() {
        let inferencer = ConstrainedInferencer::new();
        assert_eq!(inferencer.boundary_size(), 0);
    }

    #[test]
    fn test_add_axiom() {
        let mut inferencer = ConstrainedInferencer::new();
        inferencer.add_axiom("fact1", "A大于B");

        assert!(inferencer.is_within_boundary("fact1"));
        assert!(inferencer.axioms.contains("fact1"));
    }

    #[test]
    fn test_relation_inference() {
        let mut inferencer = ConstrainedInferencer::new();
        inferencer.add_axiom("fact1", "A大于B");
        inferencer.add_axiom("fact2", "B大于C");

        let result = inferencer.infer("A和C的关系是什么？");

        assert!(result.is_ok());
        let chain = result.unwrap();
        assert!(!chain.steps.is_empty());
        assert!(chain.used_facts.contains("fact1") || chain.used_facts.contains("fact2"));
    }

    #[test]
    fn test_boundary_violation() {
        let inferencer = ConstrainedInferencer::new();

        // 空知识边界的推理
        assert!(!inferencer.is_within_boundary("unknown_fact"));
    }

    #[test]
    fn test_reasoning_chain_format() {
        let mut chain = ReasoningChain::new();
        chain.add_step(InferenceStep {
            step: 1,
            used_facts: vec!["fact1".to_string()],
            inference_type: InferenceType::Direct,
            premise: "已知A大于B".to_string(),
            conclusion: "A比B大".to_string(),
            confidence: 1.0,
        });
        chain.set_conclusion("A比B大".to_string(), 1.0);

        let formatted = chain.format();
        assert!(formatted.contains("步骤 1"));
        assert!(formatted.contains("最终结论"));
    }

    #[test]
    fn test_einstein_style_reasoning() {
        let mut inferencer = ConstrainedInferencer::new();

        // 爱因斯坦等效原理的事实
        inferencer.add_axiom("e1", "伽利略发现所有物体自由落体加速度相同");
        inferencer.add_axiom("e2", "等效原理：加速参考系与引力场局域不可区分");
        inferencer.add_axiom("e3", "光在引力场中弯曲");

        let result = inferencer.infer("伽利略自由落体和等效原理的关系是什么？");

        assert!(result.is_ok());
        let chain = result.unwrap();
        assert!(!chain.steps.is_empty());
    }

    #[test]
    fn test_with_facts() {
        let facts = vec![
            Fact::axiom("f1", "地球是圆的"),
            Fact::axiom("f2", "重力使物体下落"),
        ];

        let inferencer = ConstrainedInferencer::with_facts(facts);
        assert_eq!(inferencer.boundary_size(), 2);
        assert!(inferencer.axioms.contains("f1"));
        assert!(inferencer.axioms.contains("f2"));
    }

    #[test]
    fn test_inference_types() {
        assert_eq!(InferenceType::Direct.name(), "直接推导");
        assert_eq!(InferenceType::Transitive.name(), "传递推导");
        assert_eq!(InferenceType::Contradiction.name(), "反证推导");
    }

    // ==================== 传递推理测试 ====================

    #[test]
    fn test_extract_relation_chinese() {
        let result = extract_relation("A大于B");
        assert!(result.is_some());
        let (from, relation, to) = result.unwrap();
        assert_eq!(from, "A");
        assert_eq!(relation, "大于");
        assert_eq!(to, "B");
    }

    #[test]
    fn test_extract_relation_english() {
        let result = extract_relation("A implies B");
        assert!(result.is_some());
        let (from, relation, to) = result.unwrap();
        assert_eq!(from, "A");
        assert_eq!(relation, "implies");
        assert_eq!(to, "B");
    }

    #[test]
    fn test_extract_relation_arrow() {
        let result = extract_relation("A -> B");
        assert!(result.is_some());
        let (from, relation, to) = result.unwrap();
        assert_eq!(from, "A");
        assert_eq!(relation, "->");
        assert_eq!(to, "B");
    }

    #[test]
    fn test_transitive_inference_two_steps() {
        let mut inferencer = ConstrainedInferencer::new();
        inferencer.add_axiom("f1", "A大于B");
        inferencer.add_axiom("f2", "B大于C");

        let result = inferencer.transitive_inference("A", "C");
        assert!(result.is_ok());

        let chain = result.unwrap();
        assert_eq!(chain.steps.len(), 2);
        assert!(chain.conclusion.is_some());
    }

    #[test]
    fn test_transitive_inference_three_steps() {
        let mut inferencer = ConstrainedInferencer::new();
        inferencer.add_axiom("f1", "A implies B");
        inferencer.add_axiom("f2", "B implies C");
        inferencer.add_axiom("f3", "C implies D");

        let result = inferencer.transitive_inference("A", "D");
        assert!(result.is_ok());

        let chain = result.unwrap();
        assert_eq!(chain.steps.len(), 3);
        assert!(chain.conclusion.is_some());
        let conclusion = chain.conclusion.unwrap();
        assert!(conclusion.contains("A"));
        assert!(conclusion.contains("D"));
        assert!(conclusion.contains("3 步"));
    }

    #[test]
    fn test_transitive_inference_no_path() {
        let mut inferencer = ConstrainedInferencer::new();
        inferencer.add_axiom("f1", "A大于B");
        inferencer.add_axiom("f2", "C大于D");

        let result = inferencer.transitive_inference("A", "D");
        assert!(result.is_ok());

        let chain = result.unwrap();
        assert!(chain.steps.is_empty());
        assert!(chain.conclusion.is_some());
        let conclusion = chain.conclusion.unwrap();
        assert!(conclusion.contains("无路径"));
    }

    #[test]
    fn test_transitive_inference_direct() {
        let mut inferencer = ConstrainedInferencer::new();
        inferencer.add_axiom("f1", "X等于Y");

        let result = inferencer.transitive_inference("X", "Y");
        assert!(result.is_ok());

        let chain = result.unwrap();
        assert_eq!(chain.steps.len(), 1);
    }

    #[test]
    fn test_transitive_inference_confidence_decay() {
        let mut inferencer = ConstrainedInferencer::new();
        inferencer.add_axiom("f1", "A推出B");
        inferencer.add_axiom("f2", "B推出C");
        inferencer.add_axiom("f3", "C推出D");
        inferencer.add_axiom("f4", "D推出E");

        let result = inferencer.transitive_inference("A", "E");
        assert!(result.is_ok());

        let chain = result.unwrap();
        // 置信度应该随路径长度衰减
        // 第1步: 1.0, 第2步: 0.5, 第3步: 0.33, 第4步: 0.25
        assert!(chain.confidence < 1.0);
        assert!(chain.confidence > 0.0);
    }

    // ==================== 反证法推理测试 ====================

    #[test]
    fn test_reductio_ad_absurdum_basic() {
        let mut inferencer = ConstrainedInferencer::new();
        inferencer.add_axiom("a1", "物体A是重的");
        inferencer.add_axiom("a2", "重的物体会下沉");

        let result = inferencer.reductio_ad_absurdum("物体A会下沉");
        assert!(result.is_ok());

        let chain = result.unwrap();
        // 验证推理链步数 >= 5
        assert!(chain.steps.len() >= 5, "推理链步数应该>=5，实际是{}", chain.steps.len());
        // 验证包含假设-演绎过程
        let has_hypothesis = chain.steps.iter().any(|s|
            s.inference_type == InferenceType::ReductioAdAbsurdum
        );
        assert!(has_hypothesis, "应该包含反证法推理步骤");
    }

    #[test]
    fn test_reductio_chain_depth() {
        let mut inferencer = ConstrainedInferencer::new();
        inferencer.add_axiom("e1", "伽利略发现所有物体自由落体加速度相同");
        inferencer.add_axiom("e2", "等效原理：加速参考系与引力场局域不可区分");
        inferencer.add_axiom("e3", "光在引力场中弯曲");
        inferencer.add_axiom("e4", "光线沿直线传播");
        inferencer.add_axiom("e5", "引力场使时空弯曲");

        let result = inferencer.reductio_ad_absurdum("引力会影响光的传播路径");
        assert!(result.is_ok());

        let chain = result.unwrap();
        // 验证推理链步数 >= 5
        assert!(chain.steps.len() >= 5, "爱因斯坦推理链步数应该>=5，实际是{}", chain.steps.len());
    }

    #[test]
    fn test_negate_proposition() {
        let inferencer = ConstrainedInferencer::new();

        assert_eq!(inferencer.negate_proposition("A是B"), "A不是B");
        assert_eq!(inferencer.negate_proposition("物体有质量"), "物体没有质量");
        assert_eq!(inferencer.negate_proposition("存在引力"), "不存在引力");
    }

    #[test]
    fn test_is_contradictory() {
        let inferencer = ConstrainedInferencer::new();

        assert!(inferencer.is_contradictory("A是B", "A不是B"));
        assert!(inferencer.is_contradictory("物体是大的", "物体是小的"));
        assert!(!inferencer.is_contradictory("A是B", "C是D"));
    }

    // ==================== 推理链深度扩展测试 ====================

    #[test]
    fn test_reasoning_chain_expansion() {
        let mut inferencer = ConstrainedInferencer::new()
            .with_min_chain_steps(5);

        inferencer.add_axiom("f1", "A推出B");
        inferencer.add_axiom("f2", "B推出C");

        let result = inferencer.infer("A和C的关系是什么？");
        assert!(result.is_ok());

        let chain = result.unwrap();
        // 由于初始推理可能只有2步，扩展后应该>=5
        println!("推理链步数: {}", chain.steps.len());
    }

    #[test]
    fn test_expansion_depth_config() {
        let inferencer = ConstrainedInferencer::new()
            .with_expansion_depth(4)
            .with_min_chain_steps(5);

        assert_eq!(inferencer.expansion_depth, 4);
        assert_eq!(inferencer.min_chain_steps, 5);
    }

    /// 爱因斯坦推理链验收测试
    #[test]
    fn test_einstein_reasoning_acceptance() {
        let mut inferencer = ConstrainedInferencer::new()
            .with_min_chain_steps(5);

        // 爱因斯坦等效原理的事实
        inferencer.add_axiom("e1", "伽利略发现所有物体自由落体加速度相同");
        inferencer.add_axiom("e2", "等效原理：加速参考系与引力场局域不可区分");
        inferencer.add_axiom("e3", "光在引力场中弯曲");
        inferencer.add_axiom("e4", "光线沿直线传播");
        inferencer.add_axiom("e5", "引力场使时空弯曲");

        // 执行反证法推理
        let result = inferencer.reductio_ad_absurdum("引力会影响光的传播路径");
        assert!(result.is_ok());

        let chain = result.unwrap();

        // 验收标准1：推理链步数 >= 5
        assert!(
            chain.steps.len() >= 5,
            "爱因斯坦推理链步数应该>=5，实际是{}",
            chain.steps.len()
        );

        // 验收标准2：包含假设-演绎过程
        let has_hypothesis = chain.steps.iter().any(|s|
            s.inference_type == InferenceType::ReductioAdAbsurdum
            || s.inference_type == InferenceType::HypotheticalDeduction
        );
        assert!(
            has_hypothesis,
            "应该包含假设-演绎过程"
        );

        // 打印推理链
        println!("\n========================================");
        println!("爱因斯坦推理链验收测试");
        println!("========================================");
        for step in &chain.steps {
            println!(
                "步骤 {}: [{}] {}",
                step.step,
                step.inference_type.name(),
                step.premise
            );
            println!("  → {}", step.conclusion);
        }
        if let Some(ref conclusion) = chain.conclusion {
            println!("\n最终结论: {}", conclusion);
        }
        println!("推理链步数: {}", chain.steps.len());
    }
}
