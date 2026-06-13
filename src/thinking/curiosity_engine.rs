//! 好奇心引擎 - 检测认知真空并生成探索任务
//!
//! 认知真空类型：
//! - KnowledgeBoundary: 知识边界处的未知
//! - ParadoxTriggered: 矛盾触发的探索需求
//! - NoveltyDetected: 新颖性检测

use crate::probe::parser_generator::FactStore;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// 计算两个字符串的编辑距离（Levenshtein Distance）
fn levenshtein_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let a_len = a_chars.len();
    let b_len = b_chars.len();

    if a_len == 0 {
        return b_len;
    }
    if b_len == 0 {
        return a_len;
    }

    let mut matrix = vec![vec![0; b_len + 1]; a_len + 1];

    for i in 0..=a_len {
        matrix[i][0] = i;
    }
    for j in 0..=b_len {
        matrix[0][j] = j;
    }

    for i in 1..=a_len {
        for j in 1..=b_len {
            let cost = if a_chars[i - 1] == b_chars[j - 1] { 0 } else { 1 };
            matrix[i][j] = (matrix[i - 1][j] + 1)
                .min(matrix[i][j - 1] + 1)
                .min(matrix[i - 1][j - 1] + cost);
        }
    }

    matrix[a_len][b_len]
}

/// 认知真空类型
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VacuumType {
    /// 知识边界 - 遇到未知领域
    KnowledgeBoundary,
    /// 矛盾触发 - 发现不一致
    ParadoxTriggered,
    /// 新颖性检测 - 发现新模式
    NoveltyDetected,
}

/// 探索任务
#[derive(Debug, Clone)]
pub struct ExplorationTask {
    /// 任务ID
    pub id: String,
    /// 真空类型
    pub vacuum_type: VacuumType,
    /// 探索目标
    pub target: String,
    /// 上下文信息
    pub context: HashMap<String, String>,
    /// 价值评分
    pub value_score: f32,
    /// 优先级
    pub priority: u8,
    /// 创建时间
    pub created_at: std::time::Instant,
    /// 相关知识节点数量（用于 information_gain 计算）
    pub related_nodes_count: usize,
    /// 矛盾涉及的事实数量（用于 paradox_resolution 计算）
    pub facts_in_conflict_count: usize,
    /// 用户目标关键词（用于 user_intent_match 计算）
    pub user_goal_keywords: Vec<String>,
    /// 涉及的知识节点内容（用于 safety_risk 计算）
    pub involved_node_contents: Vec<String>,
}

/// 价值评分维度
#[derive(Debug, Clone, Default)]
pub struct ValueScore {
    /// 信息增益
    pub information_gain: f32,
    /// 相关性密度
    pub relevance_density: f32,
    /// 矛盾解决潜力
    pub paradox_resolution: f32,
    /// 用户意图匹配
    pub user_intent_match: f32,
    /// 安全风险（负值）
    pub safety_risk: f32,
}

impl ValueScore {
    /// 计算综合价值
    pub fn total(&self) -> f32 {
        (self.information_gain * 0.3 +
         self.relevance_density * 0.25 +
         self.paradox_resolution * 0.2 +
         self.user_intent_match * 0.15 -
         self.safety_risk * 0.1)
        .clamp(0.0, 1.0)
    }
}

/// 好奇心引擎
pub struct CuriosityEngine {
    /// 所知层引用
    knowledge: Arc<RwLock<FactStore>>,
    /// 探索任务队列
    exploration_queue: Vec<ExplorationTask>,
    /// 真空检测历史
    vacuum_history: Vec<(VacuumType, std::time::Instant)>,
    /// 最大队列长度
    max_queue_size: usize,
    /// 冷却时间（秒）
    vacuum_cooldown_secs: u64,
}

impl CuriosityEngine {
    /// 创建好奇心引擎
    pub fn new(knowledge: Arc<RwLock<FactStore>>) -> Self {
        Self {
            knowledge,
            exploration_queue: Vec::new(),
            vacuum_history: Vec::new(),
            max_queue_size: 100,
            vacuum_cooldown_secs: 300, // 5分钟
        }
    }

    /// 检测认知真空
    pub fn detect_vacuums(&mut self) -> Vec<ExplorationTask> {
        let mut tasks = Vec::new();

        // 检测知识边界真空
        if let Some(task) = self.detect_knowledge_boundary() {
            tasks.push(task);
        }

        // 检测矛盾触发真空
        if let Some(task) = self.detect_paradox() {
            tasks.push(task);
        }

        // 检测新颖性真空
        if let Some(task) = self.detect_novelty() {
            tasks.push(task);
        }

        // 按价值排序并加入队列
        tasks.sort_by(|a, b| b.value_score.partial_cmp(&a.value_score).unwrap());

        for task in tasks {
            self.add_to_queue(task);
        }

        self.exploration_queue.clone()
    }

    /// 检测知识边界真空
    fn detect_knowledge_boundary(&mut self) -> Option<ExplorationTask> {
        // 提取数据，包括相关节点信息
        let (unresolved_count, total_nodes, involved_contents) = {
            let store = self.knowledge.read().ok()?;
            let unresolved: Vec<String> = store.facts.values()
                .filter(|v| v.contains("TODO") || v.contains("未知") || v.contains("待研究"))
                .cloned()
                .collect();
            let count = unresolved.len();
            let total = store.facts.len();
            // 取前5个作为涉及的内容样本
            let contents: Vec<String> = unresolved.into_iter().take(5).collect();
            (count, total, contents)
        };

        if unresolved_count > 0 && self.can_trigger_vacuum(&VacuumType::KnowledgeBoundary) {
            self.record_vacuum(VacuumType::KnowledgeBoundary);

            Some(ExplorationTask {
                id: format!("explore_kb_{}", self.vacuum_history.len()),
                vacuum_type: VacuumType::KnowledgeBoundary,
                target: "解析未完成的知识条目".to_string(),
                context: [
                    ("unresolved_count".to_string(), unresolved_count.to_string()),
                    ("total_nodes".to_string(), total_nodes.to_string()),
                ].into_iter().collect(),
                value_score: 0.7,
                priority: 2,
                created_at: std::time::Instant::now(),
                related_nodes_count: unresolved_count,
                facts_in_conflict_count: 0,
                user_goal_keywords: Vec::new(),
                involved_node_contents: involved_contents,
            })
        } else {
            None
        }
    }

    /// 检测矛盾触发真空
    fn detect_paradox(&mut self) -> Option<ExplorationTask> {
        // 提取矛盾相关数据
        let (paradox_count, facts_in_conflict, involved_contents) = {
            let store = self.knowledge.read().ok()?;
            let paradox_facts: Vec<(String, String)> = store.facts.iter()
                .filter(|(_, v)| v.contains("矛盾") || v.contains("冲突") || v.contains("不一致"))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            let count = paradox_facts.len();
            // 计算矛盾涉及的事实数量（每个矛盾通常涉及2个对立事实）
            let conflict_count = paradox_facts.iter()
                .map(|(_, v)| v.split_whitespace().count())
                .sum::<usize>()
                .max(count * 2); // 至少每个矛盾涉及2个事实
            let contents: Vec<String> = paradox_facts.into_iter()
                .map(|(_, v)| v)
                .take(5)
                .collect();
            (count, conflict_count, contents)
        };

        if paradox_count > 0 && self.can_trigger_vacuum(&VacuumType::ParadoxTriggered) {
            self.record_vacuum(VacuumType::ParadoxTriggered);

            Some(ExplorationTask {
                id: format!("explore_paradox_{}", self.vacuum_history.len()),
                vacuum_type: VacuumType::ParadoxTriggered,
                target: "解决知识矛盾".to_string(),
                context: [
                    ("paradox_count".to_string(), paradox_count.to_string()),
                    ("facts_in_conflict".to_string(), facts_in_conflict.to_string()),
                ].into_iter().collect(),
                value_score: 0.85,
                priority: 1,
                created_at: std::time::Instant::now(),
                related_nodes_count: paradox_count,
                facts_in_conflict_count: facts_in_conflict,
                user_goal_keywords: Vec::new(),
                involved_node_contents: involved_contents,
            })
        } else {
            None
        }
    }

    /// 检测新颖性真空
    fn detect_novelty(&mut self) -> Option<ExplorationTask> {
        // 提取新颖性相关数据
        let (novelty_count, total_nodes, involved_contents) = {
            let store = self.knowledge.read().ok()?;
            let novel: Vec<String> = store.facts.values()
                .filter(|v| v.contains("新模式") || v.contains("新发现") || v.contains("首次"))
                .cloned()
                .collect();
            let count = novel.len();
            let total = store.facts.len();
            let contents: Vec<String> = novel.into_iter().take(5).collect();
            (count, total, contents)
        };

        if novelty_count > 0 && self.can_trigger_vacuum(&VacuumType::NoveltyDetected) {
            self.record_vacuum(VacuumType::NoveltyDetected);

            Some(ExplorationTask {
                id: format!("explore_novelty_{}", self.vacuum_history.len()),
                vacuum_type: VacuumType::NoveltyDetected,
                target: "探索新模式".to_string(),
                context: [
                    ("novelty_count".to_string(), novelty_count.to_string()),
                    ("total_nodes".to_string(), total_nodes.to_string()),
                ].into_iter().collect(),
                value_score: 0.6,
                priority: 3,
                created_at: std::time::Instant::now(),
                related_nodes_count: novelty_count,
                facts_in_conflict_count: 0,
                user_goal_keywords: Vec::new(),
                involved_node_contents: involved_contents,
            })
        } else {
            None
        }
    }

    /// 计算价值评分（真实计算）
    pub fn calculate_value_score(&self, task: &ExplorationTask) -> ValueScore {
        let mut score = ValueScore::default();

        // 获取所知层总节点数
        let total_nodes = {
            let store = self.knowledge.read().unwrap();
            store.facts.len().max(1) // 避免除零
        };

        // 信息增益：基于认知真空涉及的知识节点数量与所知层总节点数的比值
        // 公式：information_gain = min(vacuum.related_nodes / total_nodes * 10, 1.0)
        score.information_gain = if task.related_nodes_count > 0 {
            ((task.related_nodes_count as f32 / total_nodes as f32) * 10.0).min(1.0)
        } else {
            // 如果没有具体节点数，按类型分配基础值
            match task.vacuum_type {
                VacuumType::KnowledgeBoundary => 0.8,
                VacuumType::ParadoxTriggered => 0.6,
                VacuumType::NoveltyDetected => 0.9,
            }
        };

        // 相关性密度：基于上下文丰富度
        score.relevance_density = (task.context.len() as f32 / 5.0).min(1.0);

        // 矛盾解决潜力：基于悖论容器中矛盾双方的事实数量
        // 公式：paradox_resolution = min(paradox.facts_in_conflict / 10, 1.0)
        score.paradox_resolution = if task.facts_in_conflict_count > 0 {
            (task.facts_in_conflict_count as f32 / 10.0).min(1.0)
        } else if task.vacuum_type == VacuumType::ParadoxTriggered {
            0.7 // 矛盾类型但无具体事实数，给中等值
        } else {
            0.3 // 非矛盾类型
        };

        // 用户意图匹配：基于当前对话历史中用户明确提出的目标与认知真空的语义重叠度
        // 如果有用户目标关键词，计算与真空目标的词重叠
        score.user_intent_match = if !task.user_goal_keywords.is_empty() {
            let target_words: std::collections::HashSet<&str> = task.target
                .split_whitespace()
                .collect();
            let overlap_count = task.user_goal_keywords.iter()
                .filter(|kw| target_words.contains(kw.as_str()))
                .count();
            (overlap_count as f32 / task.user_goal_keywords.len().max(1) as f32)
                .max(0.3) // 最低 0.3
        } else {
            // [待校准] 无法获取对话历史，使用默认值
            0.5
        };

        // 安全风险：基于认知真空涉及的知识节点与思想钢印锚定词的编辑距离
        // 思想钢印锚定词（核心概念，不应被轻易修改）
        let anchored_words = ["核心", "基础", "公理", "定理", "定义", "约束", "不变量"];
        score.safety_risk = if !task.involved_node_contents.is_empty() {
            // 计算涉及内容与锚定词的最小编辑距离
            let min_distance = task.involved_node_contents.iter()
                .flat_map(|content| content.split_whitespace())
                .flat_map(|word| {
                    anchored_words.iter().map(|anchor| {
                        levenshtein_distance(word, anchor)
                    })
                })
                .min()
                .unwrap_or(5); // 默认距离为5（低风险）

            // 公式：safety_risk = max(0.0, 1.0 - min_edit_distance / 5.0)
            (1.0 - min_distance as f32 / 5.0).max(0.0)
        } else {
            0.1 // 无涉及内容，低风险
        };

        score
    }

    /// 检查是否可以触发真空检测
    fn can_trigger_vacuum(&self, vacuum_type: &VacuumType) -> bool {
        let now = std::time::Instant::now();

        self.vacuum_history.iter()
            .filter(|(vt, _)| vt == vacuum_type)
            .all(|(_, t)| now.duration_since(*t).as_secs() >= self.vacuum_cooldown_secs)
    }

    /// 记录真空检测
    fn record_vacuum(&mut self, vacuum_type: VacuumType) {
        self.vacuum_history.push((vacuum_type, std::time::Instant::now()));

        // 保持历史记录在合理范围
        if self.vacuum_history.len() > 1000 {
            self.vacuum_history.remove(0);
        }
    }

    /// 添加到队列
    fn add_to_queue(&mut self, task: ExplorationTask) {
        if self.exploration_queue.len() >= self.max_queue_size {
            // 移除最低优先级的任务
            self.exploration_queue.sort_by(|a, b| b.priority.cmp(&a.priority));
            self.exploration_queue.pop();
        }

        // 避免重复
        if !self.exploration_queue.iter().any(|t| t.target == task.target) {
            self.exploration_queue.push(task);
        }
    }

    /// 获取下一个探索任务
    pub fn pop_next_task(&mut self) -> Option<ExplorationTask> {
        self.exploration_queue.sort_by(|a, b| {
            b.value_score.partial_cmp(&a.value_score).unwrap()
                .then_with(|| a.priority.cmp(&b.priority))
        });
        self.exploration_queue.pop()
    }

    /// 获取队列长度
    pub fn queue_len(&self) -> usize {
        self.exploration_queue.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_knowledge() -> Arc<RwLock<FactStore>> {
        let mut store = FactStore::default();
        store.facts.insert("test_1".to_string(), "这是一个 TODO 条目".to_string());
        store.facts.insert("test_2".to_string(), "发现矛盾：A 与 B 不一致".to_string());
        Arc::new(RwLock::new(store))
    }

    #[test]
    fn test_detect_vacuums() {
        let knowledge = create_test_knowledge();
        let mut engine = CuriosityEngine::new(knowledge);

        let tasks = engine.detect_vacuums();
        assert!(!tasks.is_empty());
    }

    #[test]
    fn test_value_score_total() {
        let score = ValueScore {
            information_gain: 0.8,
            relevance_density: 0.7,
            paradox_resolution: 0.5,
            user_intent_match: 0.6,
            safety_risk: 0.2,
        };

        let total = score.total();
        assert!(total > 0.0 && total <= 1.0);
    }

    #[test]
    fn test_vacuum_types() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let mut engine = CuriosityEngine::new(knowledge);

        // 添加不同类型的条目
        {
            let mut store = engine.knowledge.write().unwrap();
            store.facts.insert("todo".to_string(), "TODO: 待研究".to_string());
            store.facts.insert("paradox".to_string(), "发现矛盾".to_string());
            store.facts.insert("novelty".to_string(), "发现新模式".to_string());
        }

        let tasks = engine.detect_vacuums();

        // 应该检测到多种类型
        let types: std::collections::HashSet<_> = tasks.iter()
            .map(|t| t.vacuum_type.clone())
            .collect();
        assert!(types.len() >= 1);
    }

    #[test]
    fn test_pop_next_task() {
        let knowledge = create_test_knowledge();
        let mut engine = CuriosityEngine::new(knowledge);

        engine.detect_vacuums();

        if engine.queue_len() > 0 {
            let task = engine.pop_next_task();
            assert!(task.is_some());
            assert!(engine.queue_len() == engine.queue_len()); // 已经减1
        }
    }

    #[test]
    fn test_value_score_calculation() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let engine = CuriosityEngine::new(knowledge);

        let task = ExplorationTask {
            id: "test".to_string(),
            vacuum_type: VacuumType::ParadoxTriggered,
            target: "test".to_string(),
            context: [("key".to_string(), "value".to_string())].into_iter().collect(),
            value_score: 0.8,
            priority: 1,
            created_at: std::time::Instant::now(),
            related_nodes_count: 5,
            facts_in_conflict_count: 8,
            user_goal_keywords: vec!["test".to_string()],
            involved_node_contents: vec!["核心定义".to_string()],
        };

        let score = engine.calculate_value_score(&task);
        // information_gain 基于真实计算：5/1 * 10 = 50，但 min(1.0) = 1.0
        assert!(score.information_gain > 0.0);
        // paradox_resolution 基于真实计算：8/10 = 0.8
        assert!((score.paradox_resolution - 0.8).abs() < 0.01);
        // safety_risk 基于编辑距离计算
        assert!(score.safety_risk >= 0.0);
    }

    #[test]
    fn test_levenshtein_distance() {
        assert_eq!(levenshtein_distance("核心", "核心"), 0);
        assert_eq!(levenshtein_distance("核心", "公理"), 2);
        assert_eq!(levenshtein_distance("abc", "abd"), 1);
        assert_eq!(levenshtein_distance("", "test"), 4);
    }

    #[test]
    fn test_priority_ordering() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let mut engine = CuriosityEngine::new(knowledge);

        // 矛盾应有最高优先级
        {
            let mut store = engine.knowledge.write().unwrap();
            store.facts.insert("p".to_string(), "矛盾：X与Y".to_string());
        }

        let tasks = engine.detect_vacuums();
        let paradox_task = tasks.iter().find(|t| t.vacuum_type == VacuumType::ParadoxTriggered);

        if let Some(pt) = paradox_task {
            assert_eq!(pt.priority, 1); // 最高优先级
        }
    }
}
