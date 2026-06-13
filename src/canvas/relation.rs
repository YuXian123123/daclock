//! 关系推理模块
//!
//! 从自然语言中提取逻辑关系，并执行传递推理

// 部分API待推理链强化阶段启用
#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};

/// 比较关系类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ComparisonOp {
    /// 大于
    GreaterThan,
    /// 小于
    LessThan,
    /// 等于
    Equal,
    /// 大于等于
    GreaterEqual,
    /// 小于等于
    LessEqual,
}

impl ComparisonOp {
    /// 获取反向操作符
    pub fn reverse(&self) -> Self {
        match self {
            Self::GreaterThan => Self::LessThan,
            Self::LessThan => Self::GreaterThan,
            Self::Equal => Self::Equal,
            Self::GreaterEqual => Self::LessEqual,
            Self::LessEqual => Self::GreaterEqual,
        }
    }

    /// 是否是严格比较（非相等）
    pub fn is_strict(&self) -> bool {
        !matches!(self, Self::Equal)
    }

    /// 转换为中文
    pub fn to_chinese(&self) -> &'static str {
        match self {
            Self::GreaterThan => "大于",
            Self::LessThan => "小于",
            Self::Equal => "等于",
            Self::GreaterEqual => "大于等于",
            Self::LessEqual => "小于等于",
        }
    }

    /// 转换为符号
    pub fn to_symbol(&self) -> &'static str {
        match self {
            Self::GreaterThan => ">",
            Self::LessThan => "<",
            Self::Equal => "=",
            Self::GreaterEqual => ">=",
            Self::LessEqual => "<=",
        }
    }
}

/// 关系表达式
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Relation {
    /// 左侧实体
    pub left: String,
    /// 关系操作符
    pub op: ComparisonOp,
    /// 右侧实体
    pub right: String,
}

impl Relation {
    /// 创建新的关系
    pub fn new(left: &str, op: ComparisonOp, right: &str) -> Self {
        Self {
            left: left.trim().to_uppercase(),
            op,
            right: right.trim().to_uppercase(),
        }
    }

    /// 获取反向关系
    pub fn reverse(&self) -> Self {
        Self {
            left: self.right.clone(),
            op: self.op.reverse(),
            right: self.left.clone(),
        }
    }

    /// 格式化为中文
    pub fn format(&self) -> String {
        format!("{} {} {}", self.left, self.op.to_chinese(), self.right)
    }

    /// 格式化为符号
    pub fn format_symbol(&self) -> String {
        format!("{} {} {}", self.left, self.op.to_symbol(), self.right)
    }
}

/// 关系图 - 存储所有已知关系并支持传递推理
#[derive(Debug, Clone, Default)]
pub struct RelationGraph {
    /// 邻接表：实体 -> [(关系类型, 目标实体)]
    adjacency: HashMap<String, Vec<(ComparisonOp, String)>>,
    /// 所有已知关系（用于快速查找）
    relations: HashSet<Relation>,
    /// 所有已知实体
    entities: HashSet<String>,
}

impl RelationGraph {
    /// 创建新的关系图
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加关系
    pub fn add_relation(&mut self, relation: Relation) {
        self.entities.insert(relation.left.clone());
        self.entities.insert(relation.right.clone());
        self.relations.insert(relation.clone());

        // 正向边
        self.adjacency
            .entry(relation.left.clone())
            .or_default()
            .push((relation.op, relation.right.clone()));

        // 反向边（用于快速查询）
        self.adjacency
            .entry(relation.right.clone())
            .or_default()
            .push((relation.op.reverse(), relation.left.clone()));
    }

    /// 获取所有关系
    pub fn all_relations(&self) -> &HashSet<Relation> {
        &self.relations
    }

    /// 查询两个实体之间的关系
    pub fn query(&self, a: &str, b: &str) -> Option<Relation> {
        let a_upper = a.to_uppercase();
        let b_upper = b.to_uppercase();

        // 直接查询
        if let Some(neighbors) = self.adjacency.get(&a_upper) {
            for (op, target) in neighbors {
                if target == &b_upper {
                    return Some(Relation::new(&a_upper, *op, &b_upper));
                }
            }
        }

        // 传递推理
        self.transitive_query(&a_upper, &b_upper)
    }

    /// 传递推理 - 使用 BFS 查找路径
    fn transitive_query(&self, start: &str, target: &str) -> Option<Relation> {
        if start == target {
            return None;
        }

        let mut visited: HashSet<String> = HashSet::new();
        let mut queue: VecDeque<(String, ComparisonOp, f32)> = VecDeque::new();

        // 初始化队列
        queue.push_back((start.to_string(), ComparisonOp::Equal, 1.0));
        visited.insert(start.to_string());

        while let Some((current, accumulated_op, _confidence)) = queue.pop_front() {
            if current == target && accumulated_op != ComparisonOp::Equal {
                return Some(Relation::new(start, accumulated_op, target));
            }

            if let Some(neighbors) = self.adjacency.get(&current) {
                for (op, neighbor) in neighbors {
                    if visited.contains(neighbor) {
                        continue;
                    }

                    visited.insert(neighbor.clone());

                    // 计算组合关系
                    let new_op = self.combine_ops(&accumulated_op, op);

                    // 只有当组合结果有意义时才继续
                    if new_op != ComparisonOp::Equal || accumulated_op == ComparisonOp::Equal {
                        queue.push_back((neighbor.clone(), new_op, 1.0));
                    }
                }
            }
        }

        None
    }

    /// 组合两个操作符（传递性）
    fn combine_ops(&self, op1: &ComparisonOp, op2: &ComparisonOp) -> ComparisonOp {
        use ComparisonOp::*;

        match (op1, op2) {
            // A = B, B = C => A = C
            (Equal, Equal) => Equal,
            // A > B, B > C => A > C
            (GreaterThan, GreaterThan) => GreaterThan,
            // A > B, B = C => A > C
            (GreaterThan, Equal) => GreaterThan,
            // A = B, B > C => A > C
            (Equal, GreaterThan) => GreaterThan,
            // A < B, B < C => A < C
            (LessThan, LessThan) => LessThan,
            // A < B, B = C => A < C
            (LessThan, Equal) => LessThan,
            // A = B, B < C => A < C
            (Equal, LessThan) => LessThan,
            // >= 和 <= 的组合
            (GreaterEqual, GreaterEqual) => GreaterEqual,
            (GreaterEqual, Equal) => GreaterEqual,
            (Equal, GreaterEqual) => GreaterEqual,
            (LessEqual, LessEqual) => LessEqual,
            (LessEqual, Equal) => LessEqual,
            (Equal, LessEqual) => LessEqual,
            // 混合情况：> 和 >=
            (GreaterThan, GreaterEqual) => GreaterThan,
            (GreaterEqual, GreaterThan) => GreaterThan,
            // 混合情况：< 和 <=
            (LessThan, LessEqual) => LessThan,
            (LessEqual, LessThan) => LessThan,
            // > 和 < 是矛盾的，但如果是不同路径则忽略
            // 这里保守处理，返回 Equal 表示无法确定
            _ => Equal,
        }
    }

    /// 检测矛盾
    pub fn detect_contradiction(&self, relation: &Relation) -> Option<Relation> {
        // 查找是否存在矛盾的已知关系
        if let Some(existing) = self.query(&relation.left, &relation.right) {
            if self.are_contradictory(&existing, relation) {
                return Some(existing);
            }
        }
        None
    }

    /// 判断两个关系是否矛盾
    fn are_contradictory(&self, r1: &Relation, r2: &Relation) -> bool {
        use ComparisonOp::*;

        // 检查是否是同一对实体
        let same_pair_forward = r1.left == r2.left && r1.right == r2.right;
        let same_pair_reverse = r1.left == r2.right && r1.right == r2.left;

        if !same_pair_forward && !same_pair_reverse {
            return false;
        }

        // 如果方向相反，需要反转 r2 的操作符
        let (op1, op2) = if same_pair_forward {
            (r1.op, r2.op)
        } else {
            (r1.op, r2.op.reverse())
        };

        // 矛盾组合
        matches!(
            (op1, op2),
            (GreaterThan, LessThan)
                | (GreaterThan, Equal)
                | (LessThan, GreaterThan)
                | (LessThan, Equal)
                | (GreaterEqual, LessThan)
                | (LessEqual, GreaterThan)
        )
    }

    /// 获取所有可达实体
    pub fn reachable_entities(&self, from: &str) -> Vec<String> {
        let from_upper = from.to_uppercase();
        let mut result = Vec::new();
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();

        queue.push_back(from_upper.clone());
        visited.insert(from_upper.clone());

        while let Some(current) = queue.pop_front() {
            if let Some(neighbors) = self.adjacency.get(&current) {
                for (_, neighbor) in neighbors {
                    if visited.insert(neighbor.clone()) {
                        result.push(neighbor.clone());
                        queue.push_back(neighbor.clone());
                    }
                }
            }
        }

        result
    }

    /// 获取所有实体
    pub fn all_entities(&self) -> &HashSet<String> {
        &self.entities
    }
}

/// 自然语言关系解析器
pub struct RelationParser;

impl RelationParser {
    /// 从文本中提取所有关系
    pub fn parse(text: &str) -> Vec<Relation> {
        let mut relations = Vec::new();

        // 模式1: "A > B" 或 "A 大于 B"
        relations.extend(Self::parse_greater_than(text));

        // 模式2: "A < B" 或 "A 小于 B"
        relations.extend(Self::parse_less_than(text));

        // 模式3: "A = B" 或 "A 等于 B" 或 "A 和 B 相等"
        relations.extend(Self::parse_equal(text));

        relations
    }

    fn parse_greater_than(text: &str) -> Vec<Relation> {
        let mut relations = Vec::new();
        let text_lower = text.to_lowercase();

        // 中文模式: "A 大于 B"
        if let Ok(re) = regex::Regex::new(r"(\w+)\s*大于\s*(\w+)") {
            for cap in re.captures_iter(&text_lower) {
                if let (Some(left), Some(right)) = (cap.get(1), cap.get(2)) {
                    relations.push(Relation::new(
                        left.as_str(),
                        ComparisonOp::GreaterThan,
                        right.as_str(),
                    ));
                }
            }
        }

        // 符号模式: "A > B"
        if let Ok(re) = regex::Regex::new(r"([A-Za-z]+)\s*>\s*([A-Za-z]+)") {
            for cap in re.captures_iter(text) {
                if let (Some(left), Some(right)) = (cap.get(1), cap.get(2)) {
                    relations.push(Relation::new(
                        left.as_str(),
                        ComparisonOp::GreaterThan,
                        right.as_str(),
                    ));
                }
            }
        }

        // "A 比 B 大"
        if let Ok(re) = regex::Regex::new(r"(\w+)\s*比\s*(\w+)\s*大") {
            for cap in re.captures_iter(&text_lower) {
                if let (Some(left), Some(right)) = (cap.get(1), cap.get(2)) {
                    relations.push(Relation::new(
                        left.as_str(),
                        ComparisonOp::GreaterThan,
                        right.as_str(),
                    ));
                }
            }
        }

        relations
    }

    fn parse_less_than(text: &str) -> Vec<Relation> {
        let mut relations = Vec::new();
        let text_lower = text.to_lowercase();

        // 中文模式: "A 小于 B"
        if let Ok(re) = regex::Regex::new(r"(\w+)\s*小于\s*(\w+)") {
            for cap in re.captures_iter(&text_lower) {
                if let (Some(left), Some(right)) = (cap.get(1), cap.get(2)) {
                    relations.push(Relation::new(
                        left.as_str(),
                        ComparisonOp::LessThan,
                        right.as_str(),
                    ));
                }
            }
        }

        // 符号模式: "A < B"
        if let Ok(re) = regex::Regex::new(r"([A-Za-z]+)\s*<\s*([A-Za-z]+)") {
            for cap in re.captures_iter(text) {
                if let (Some(left), Some(right)) = (cap.get(1), cap.get(2)) {
                    relations.push(Relation::new(
                        left.as_str(),
                        ComparisonOp::LessThan,
                        right.as_str(),
                    ));
                }
            }
        }

        // "A 比 B 小"
        if let Ok(re) = regex::Regex::new(r"(\w+)\s*比\s*(\w+)\s*小") {
            for cap in re.captures_iter(&text_lower) {
                if let (Some(left), Some(right)) = (cap.get(1), cap.get(2)) {
                    relations.push(Relation::new(
                        left.as_str(),
                        ComparisonOp::LessThan,
                        right.as_str(),
                    ));
                }
            }
        }

        relations
    }

    fn parse_equal(text: &str) -> Vec<Relation> {
        let mut relations = Vec::new();
        let text_lower = text.to_lowercase();

        // 中文模式: "A 等于 B"
        if let Ok(re) = regex::Regex::new(r"(\w+)\s*等于\s*(\w+)") {
            for cap in re.captures_iter(&text_lower) {
                if let (Some(left), Some(right)) = (cap.get(1), cap.get(2)) {
                    relations.push(Relation::new(
                        left.as_str(),
                        ComparisonOp::Equal,
                        right.as_str(),
                    ));
                }
            }
        }

        // 符号模式: "A = B" (注意避免匹配 "A > B" 或 "A < B")
        if let Ok(re) = regex::Regex::new(r"([A-Za-z]+)\s*=\s*([A-Za-z]+)") {
            for cap in re.captures_iter(text) {
                if let (Some(left), Some(right)) = (cap.get(1), cap.get(2)) {
                    relations.push(Relation::new(
                        left.as_str(),
                        ComparisonOp::Equal,
                        right.as_str(),
                    ));
                }
            }
        }

        // "A 和 B 相等"
        if let Ok(re) = regex::Regex::new(r"(\w+)\s*和\s*(\w+)\s*相等") {
            for cap in re.captures_iter(&text_lower) {
                if let (Some(left), Some(right)) = (cap.get(1), cap.get(2)) {
                    relations.push(Relation::new(
                        left.as_str(),
                        ComparisonOp::Equal,
                        right.as_str(),
                    ));
                }
            }
        }

        // "A 与 B 相等"
        if let Ok(re) = regex::Regex::new(r"(\w+)\s*与\s*(\w+)\s*相等") {
            for cap in re.captures_iter(&text_lower) {
                if let (Some(left), Some(right)) = (cap.get(1), cap.get(2)) {
                    relations.push(Relation::new(
                        left.as_str(),
                        ComparisonOp::Equal,
                        right.as_str(),
                    ));
                }
            }
        }

        // "A 和 B 相同"
        if let Ok(re) = regex::Regex::new(r"(\w+)\s*和\s*(\w+)\s*相同") {
            for cap in re.captures_iter(&text_lower) {
                if let (Some(left), Some(right)) = (cap.get(1), cap.get(2)) {
                    relations.push(Relation::new(
                        left.as_str(),
                        ComparisonOp::Equal,
                        right.as_str(),
                    ));
                }
            }
        }

        relations
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_relation_parsing() {
        let relations = RelationParser::parse("如果 A > B，并且 B > C");
        assert_eq!(relations.len(), 2);
        assert_eq!(
            relations[0],
            Relation::new("A", ComparisonOp::GreaterThan, "B")
        );
        assert_eq!(
            relations[1],
            Relation::new("B", ComparisonOp::GreaterThan, "C")
        );
    }

    #[test]
    fn test_relation_parsing_chinese() {
        let relations = RelationParser::parse("如果 A 大于 B，并且 B 大于 C");
        assert_eq!(relations.len(), 2);
    }

    #[test]
    fn test_transitive_reasoning() {
        let mut graph = RelationGraph::new();
        graph.add_relation(Relation::new("A", ComparisonOp::GreaterThan, "B"));
        graph.add_relation(Relation::new("B", ComparisonOp::GreaterThan, "C"));

        let result = graph.query("A", "C");
        assert!(result.is_some());
        assert_eq!(result.unwrap().op, ComparisonOp::GreaterThan);
    }

    #[test]
    fn test_reverse_transitive_reasoning() {
        let mut graph = RelationGraph::new();
        graph.add_relation(Relation::new("B", ComparisonOp::GreaterThan, "A"));
        graph.add_relation(Relation::new("C", ComparisonOp::GreaterThan, "B"));

        // C > B > A，所以 C > A
        let result = graph.query("C", "A");
        assert!(result.is_some());
        assert_eq!(result.unwrap().op, ComparisonOp::GreaterThan);

        // 反过来：A < C
        let result = graph.query("A", "C");
        assert!(result.is_some());
        assert_eq!(result.unwrap().op, ComparisonOp::LessThan);
    }

    #[test]
    fn test_equality_propagation() {
        let mut graph = RelationGraph::new();
        graph.add_relation(Relation::new("A", ComparisonOp::GreaterThan, "B"));
        graph.add_relation(Relation::new("C", ComparisonOp::Equal, "B"));

        // A > B = C，所以 A > C
        let result = graph.query("A", "C");
        assert!(result.is_some());
        assert_eq!(result.unwrap().op, ComparisonOp::GreaterThan);
    }

    #[test]
    fn test_contradiction_detection() {
        let mut graph = RelationGraph::new();
        graph.add_relation(Relation::new("A", ComparisonOp::GreaterThan, "B"));

        let new_relation = Relation::new("A", ComparisonOp::LessThan, "B");
        let contradiction = graph.detect_contradiction(&new_relation);

        assert!(contradiction.is_some());
    }

    #[test]
    fn test_no_contradiction() {
        let mut graph = RelationGraph::new();
        graph.add_relation(Relation::new("A", ComparisonOp::GreaterThan, "B"));

        let new_relation = Relation::new("B", ComparisonOp::GreaterThan, "C");
        let contradiction = graph.detect_contradiction(&new_relation);

        assert!(contradiction.is_none());
    }

    #[test]
    fn test_comparison_op_reverse() {
        assert_eq!(ComparisonOp::GreaterThan.reverse(), ComparisonOp::LessThan);
        assert_eq!(ComparisonOp::LessThan.reverse(), ComparisonOp::GreaterThan);
        assert_eq!(ComparisonOp::Equal.reverse(), ComparisonOp::Equal);
    }

    #[test]
    fn test_relation_format() {
        let rel = Relation::new("A", ComparisonOp::GreaterThan, "B");
        assert_eq!(rel.format(), "A 大于 B");
        assert_eq!(rel.format_symbol(), "A > B");
    }
}
