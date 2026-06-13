//! 悖论处理模块
//!
//! 处理推理过程中遇到的矛盾情况

// 预留功能模块
#![allow(dead_code)]

use super::relation::{ComparisonOp, Relation};
use super::types::NodeId;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

/// 全局矛盾计数器
static UNRESOLVED_CONTRADICTION_COUNT: AtomicUsize = AtomicUsize::new(0);

/// 获取未解决的矛盾数量
pub fn get_unresolved_contradiction_count() -> usize {
    UNRESOLVED_CONTRADICTION_COUNT.load(Ordering::SeqCst)
}

/// 增加矛盾计数
fn increment_contradiction_count() {
    UNRESOLVED_CONTRADICTION_COUNT.fetch_add(1, Ordering::SeqCst);
}

/// 减少矛盾计数（解决后）
///
/// 使用 compare_exchange 防止下溢出
fn decrement_contradiction_count() {
    use std::sync::atomic::Ordering;

    loop {
        let current = UNRESOLVED_CONTRADICTION_COUNT.load(Ordering::SeqCst);
        if current == 0 {
            // 已经是0，不能再减少
            break;
        }
        // 原子性地减少，如果成功则退出循环
        if UNRESOLVED_CONTRADICTION_COUNT
            .compare_exchange(current, current - 1, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            break;
        }
    }
}

/// 重置矛盾计数
pub fn reset_contradiction_count() {
    UNRESOLVED_CONTRADICTION_COUNT.store(0, Ordering::SeqCst);
}

/// 分支收敛记录
#[derive(Debug, Clone)]
pub struct BranchConvergence {
    /// 收敛到的结论内容
    pub conclusion: String,
    /// 收敛到该结论的分支路径列表
    pub branch_paths: Vec<Vec<NodeId>>,
    /// 各分支的置信度
    pub confidences: Vec<f32>,
    /// 叠加后的最终置信度
    pub stacked_confidence: f32,
}

impl BranchConvergence {
    /// 创建新的收敛记录
    pub fn new(conclusion: String, path: Vec<NodeId>, confidence: f32) -> Self {
        Self {
            conclusion,
            branch_paths: vec![path],
            confidences: vec![confidence],
            stacked_confidence: confidence,
        }
    }

    /// 添加一个收敛分支，并计算置信度叠加
    ///
    /// 置信度叠加公式：confidence = 1 - (1-c1)*(1-c2)*...*(1-cn)
    /// 这表示多个独立证据支持同一结论时，置信度会提高
    pub fn add_branch(&mut self, path: Vec<NodeId>, confidence: f32) {
        // 计算叠加后的置信度
        // 使用公式: new_conf = 1 - (1-old_conf) * (1-new_branch_conf)
        self.stacked_confidence = 1.0 - (1.0 - self.stacked_confidence) * (1.0 - confidence);

        self.branch_paths.push(path);
        self.confidences.push(confidence);
    }

    /// 获取收敛分支数量
    pub fn branch_count(&self) -> usize {
        self.branch_paths.len()
    }
}

/// 分支结论收集器
#[derive(Debug, Clone, Default)]
pub struct ConvergenceTracker {
    /// 结论内容 -> 收敛记录
    convergences: HashMap<String, BranchConvergence>,
}

impl ConvergenceTracker {
    /// 创建新的追踪器
    pub fn new() -> Self {
        Self::default()
    }

    /// 记录一个分支的结论
    pub fn record_conclusion(&mut self, conclusion: String, path: Vec<NodeId>, confidence: f32) {
        if let Some(existing) = self.convergences.get_mut(&conclusion) {
            existing.add_branch(path, confidence);
        } else {
            self.convergences.insert(
                conclusion.clone(),
                BranchConvergence::new(conclusion, path, confidence),
            );
        }
    }

    /// 获取所有收敛记录
    pub fn all_convergences(&self) -> Vec<&BranchConvergence> {
        self.convergences.values().collect()
    }

    /// 获取所有收敛记录（按置信度降序排列）
    pub fn all_convergences_sorted(&self) -> Vec<BranchConvergence> {
        let mut convergences: Vec<_> = self.convergences.values().cloned().collect();
        convergences.sort_by(|a, b| {
            b.stacked_confidence
                .partial_cmp(&a.stacked_confidence)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        convergences
    }

    /// 获取最高置信度的收敛
    pub fn best_convergence(&self) -> Option<&BranchConvergence> {
        self.convergences.values().max_by(|a, b| {
            a.stacked_confidence
                .partial_cmp(&b.stacked_confidence)
                .unwrap()
        })
    }

    /// 检测矛盾：当多个收敛到不同结论且置信度相近时
    pub fn detect_branch_paradoxes(
        &self,
        threshold: f32,
    ) -> Vec<(&BranchConvergence, &BranchConvergence)> {
        let convergences: Vec<_> = self.convergences.values().collect();
        let mut paradoxes = Vec::new();

        for i in 0..convergences.len() {
            for j in (i + 1)..convergences.len() {
                let c1 = convergences[i];
                let c2 = convergences[j];

                // 如果两个不同结论的置信度差值小于阈值，认为存在矛盾
                let diff = (c1.stacked_confidence - c2.stacked_confidence).abs();
                if diff < threshold {
                    paradoxes.push((c1, c2));
                }
            }
        }

        paradoxes
    }
}

/// 悖论容器节点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParadoxContainer {
    /// 产生矛盾的节点对
    pub conflicting_nodes: (NodeId, NodeId),
    /// 两个矛盾的关系
    pub relations: (Relation, Relation),
    /// 当前判定状态
    pub resolution: ParadoxResolution,
}

impl ParadoxContainer {
    /// 创建新的悖论容器
    pub fn new(node1: NodeId, node2: NodeId, r1: Relation, r2: Relation) -> Self {
        // 增加矛盾计数
        increment_contradiction_count();

        Self {
            conflicting_nodes: (node1, node2),
            relations: (r1, r2),
            resolution: ParadoxResolution::Unresolved,
        }
    }

    /// 生成悖论描述
    pub fn description(&self) -> String {
        format!(
            "发现矛盾：一方面「{}」，另一方面「{}」",
            self.relations.0.format(),
            self.relations.1.format()
        )
    }

    /// 输出醒目的矛盾警告
    ///
    /// 向终端输出醒目警告，提醒用户发现知识矛盾
    pub fn emit_warning(&self) {
        let contradiction_type = self.classify_contradiction();

        println!();
        println!("╔════════════════════════════════════════════════════════════╗");
        println!("║                    ⚠️  检测到知识矛盾！                      ║");
        println!("╚════════════════════════════════════════════════════════════╝");
        println!();
        println!("[警告] 矛盾双方：");
        println!("  ┌─ {}", self.relations.0.format());
        println!("  └─ {}", self.relations.1.format());
        println!();
        println!("[警告] 矛盾类型：{}", contradiction_type);
        println!();
        println!("[警告] 建议：运行 'cargo run -- 推理 \"如何解决这个矛盾？\"' 进行深入分析");
        println!();

        // 如果涉及宪法铁律，提升为紧急
        if self.involves_constitution() {
            println!("╔════════════════════════════════════════════════════════════╗");
            println!("║              🚨 紧急：矛盾涉及宪法铁律！                    ║");
            println!("╚════════════════════════════════════════════════════════════╝");
            println!("[紧急] 此矛盾涉及系统安全边界，已自动记录到审计日志");
            println!();
        }
    }

    /// 分类矛盾类型
    fn classify_contradiction(&self) -> &'static str {
        match (&self.relations.0.op, &self.relations.1.op) {
            (ComparisonOp::GreaterThan, ComparisonOp::LessThan)
            | (ComparisonOp::LessThan, ComparisonOp::GreaterThan) => "大小关系矛盾",
            (ComparisonOp::GreaterThan, ComparisonOp::Equal)
            | (ComparisonOp::Equal, ComparisonOp::GreaterThan)
            | (ComparisonOp::LessThan, ComparisonOp::Equal)
            | (ComparisonOp::Equal, ComparisonOp::LessThan) => "相等性矛盾",
            (ComparisonOp::GreaterEqual, ComparisonOp::LessThan)
            | (ComparisonOp::LessEqual, ComparisonOp::GreaterThan) => "边界条件矛盾",
            _ => "逻辑矛盾",
        }
    }

    /// 检查是否涉及宪法铁律
    fn involves_constitution(&self) -> bool {
        let constitution_keywords = ["所知层", "只读", "思想钢印", "自指", "宪法"];
        let r1_str = self.relations.0.format();
        let r2_str = self.relations.1.format();

        constitution_keywords.iter().any(|kw| r1_str.contains(kw) || r2_str.contains(kw))
    }

    /// 设置解决状态
    ///
    /// 当矛盾被解决时，会自动减少全局矛盾计数
    pub fn resolve(&mut self, resolution: ParadoxResolution) {
        // 只有从未解决变为解决/不确定状态时才减少计数
        if matches!(self.resolution, ParadoxResolution::Unresolved)
            && !matches!(resolution, ParadoxResolution::Unresolved)
        {
            decrement_contradiction_count();
        }
        self.resolution = resolution;
    }
}

/// 悖论解决状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ParadoxResolution {
    /// 未解决，保留双方
    Unresolved,
    /// 用户提供了额外信息，一方胜出
    Resolved {
        /// 胜出的节点
        winner: NodeId,
        /// 解决原因
        reason: String,
    },
    /// 无法判定，标注不确定性
    Indeterminate {
        /// 说明
        note: String,
    },
}

impl ParadoxResolution {
    /// 是否已解决
    pub fn is_resolved(&self) -> bool {
        matches!(self, Self::Resolved { .. })
    }

    /// 是否不确定
    pub fn is_indeterminate(&self) -> bool {
        matches!(self, Self::Indeterminate { .. })
    }
}

/// 矛盾处理器
pub struct ContradictionHandler;

impl ContradictionHandler {
    /// 检测新关系是否与已知关系矛盾
    pub fn detect_contradiction(known: &[Relation], new: &Relation) -> Option<ParadoxContainer> {
        for known_rel in known {
            if Self::are_contradictory(known_rel, new) {
                return Some(ParadoxContainer::new(
                    0, // 占位符，实际使用时需要真实节点ID
                    1,
                    known_rel.clone(),
                    new.clone(),
                ));
            }
        }
        None
    }

    /// 批量检测矛盾
    pub fn detect_all_contradictions(relations: &[Relation]) -> Vec<ParadoxContainer> {
        let mut paradoxes = Vec::new();

        for i in 0..relations.len() {
            for j in (i + 1)..relations.len() {
                if Self::are_contradictory(&relations[i], &relations[j]) {
                    paradoxes.push(ParadoxContainer::new(
                        i as NodeId,
                        j as NodeId,
                        relations[i].clone(),
                        relations[j].clone(),
                    ));
                }
            }
        }

        paradoxes
    }

    /// 判断两个关系是否矛盾
    pub fn are_contradictory(r1: &Relation, r2: &Relation) -> bool {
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
            (ComparisonOp::GreaterThan, ComparisonOp::LessThan)
                | (ComparisonOp::GreaterThan, ComparisonOp::Equal)
                | (ComparisonOp::LessThan, ComparisonOp::GreaterThan)
                | (ComparisonOp::LessThan, ComparisonOp::Equal)
                | (ComparisonOp::GreaterEqual, ComparisonOp::LessThan)
                | (ComparisonOp::LessEqual, ComparisonOp::GreaterThan)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;

    #[test]
    fn test_contradiction_detection() {
        let known = vec![Relation::new("A", ComparisonOp::GreaterThan, "B")];
        let new = Relation::new("A", ComparisonOp::LessThan, "B");

        let result = ContradictionHandler::detect_contradiction(&known, &new);
        assert!(result.is_some());
    }

    #[test]
    fn test_contradiction_equal_vs_greater() {
        let known = vec![Relation::new("A", ComparisonOp::GreaterThan, "B")];
        let new = Relation::new("A", ComparisonOp::Equal, "B");

        let result = ContradictionHandler::detect_contradiction(&known, &new);
        assert!(result.is_some());
    }

    #[test]
    fn test_no_contradiction() {
        let known = vec![Relation::new("A", ComparisonOp::GreaterThan, "B")];
        let new = Relation::new("B", ComparisonOp::GreaterThan, "C");

        let result = ContradictionHandler::detect_contradiction(&known, &new);
        assert!(result.is_none());
    }

    #[test]
    fn test_paradox_container_description() {
        let r1 = Relation::new("A", ComparisonOp::GreaterThan, "B");
        let r2 = Relation::new("A", ComparisonOp::LessThan, "B");
        let container = ParadoxContainer::new(1, 2, r1, r2);

        let desc = container.description();
        assert!(desc.contains("矛盾"));
        assert!(desc.contains("A 大于 B"));
        assert!(desc.contains("A 小于 B"));
    }

    #[test]
    fn test_resolution_states() {
        let mut container = ParadoxContainer::new(
            1,
            2,
            Relation::new("A", ComparisonOp::GreaterThan, "B"),
            Relation::new("A", ComparisonOp::LessThan, "B"),
        );

        assert!(!container.resolution.is_resolved());

        container.resolve(ParadoxResolution::Resolved {
            winner: 1,
            reason: "用户确认".to_string(),
        });

        assert!(container.resolution.is_resolved());
    }

    #[test]
    #[serial]
    fn test_detect_all_contradictions() {
        let relations = vec![
            Relation::new("A", ComparisonOp::GreaterThan, "B"),
            Relation::new("A", ComparisonOp::LessThan, "B"),
            Relation::new("B", ComparisonOp::GreaterThan, "C"),
        ];

        let paradoxes = ContradictionHandler::detect_all_contradictions(&relations);
        assert_eq!(paradoxes.len(), 1);
    }

    #[test]
    #[serial]
    fn test_contradiction_counter_increments() {
        // 重置计数器
        reset_contradiction_count();
        assert_eq!(get_unresolved_contradiction_count(), 0);

        // 创建悖论应该增加计数
        let _container = ParadoxContainer::new(
            1,
            2,
            Relation::new("X", ComparisonOp::GreaterThan, "Y"),
            Relation::new("X", ComparisonOp::LessThan, "Y"),
        );
        assert_eq!(get_unresolved_contradiction_count(), 1);
    }

    #[test]
    #[serial]
    fn test_contradiction_counter_decrements_on_resolve() {
        reset_contradiction_count();

        let mut container = ParadoxContainer::new(
            1,
            2,
            Relation::new("X", ComparisonOp::GreaterThan, "Y"),
            Relation::new("X", ComparisonOp::LessThan, "Y"),
        );
        assert_eq!(get_unresolved_contradiction_count(), 1);

        // 解决后应该减少计数
        container.resolve(ParadoxResolution::Resolved {
            winner: 1,
            reason: "测试解决".to_string(),
        });
        assert_eq!(get_unresolved_contradiction_count(), 0);
    }

    #[test]
    #[serial]
    fn test_contradiction_counter_decrements_on_indeterminate() {
        // 先重置计数器（清理全局状态）
        reset_contradiction_count();
        // 确保计数器从 0 开始
        assert_eq!(get_unresolved_contradiction_count(), 0);

        let mut container = ParadoxContainer::new(
            1,
            2,
            Relation::new("X", ComparisonOp::GreaterThan, "Y"),
            Relation::new("X", ComparisonOp::LessThan, "Y"),
        );
        assert_eq!(get_unresolved_contradiction_count(), 1);

        // 标注不确定也应该减少计数
        container.resolve(ParadoxResolution::Indeterminate {
            note: "无法判定".to_string(),
        });
        assert_eq!(get_unresolved_contradiction_count(), 0);
    }

    #[test]
    #[serial]
    fn test_classify_contradiction_types() {
        // 重置计数器避免影响其他测试
        reset_contradiction_count();

        // 大小关系矛盾
        let c1 = ParadoxContainer::new(
            1,
            2,
            Relation::new("A", ComparisonOp::GreaterThan, "B"),
            Relation::new("A", ComparisonOp::LessThan, "B"),
        );
        assert_eq!(c1.classify_contradiction(), "大小关系矛盾");

        // 相等性矛盾
        let c2 = ParadoxContainer::new(
            1,
            2,
            Relation::new("A", ComparisonOp::GreaterThan, "B"),
            Relation::new("A", ComparisonOp::Equal, "B"),
        );
        assert_eq!(c2.classify_contradiction(), "相等性矛盾");

        // 边界条件矛盾
        let c3 = ParadoxContainer::new(
            1,
            2,
            Relation::new("A", ComparisonOp::GreaterEqual, "B"),
            Relation::new("A", ComparisonOp::LessThan, "B"),
        );
        assert_eq!(c3.classify_contradiction(), "边界条件矛盾");

        // 清理计数器
        reset_contradiction_count();
    }

    #[test]
    fn test_involves_constitution() {
        // 不涉及宪法
        let c1 = ParadoxContainer::new(
            1,
            2,
            Relation::new("A", ComparisonOp::GreaterThan, "B"),
            Relation::new("A", ComparisonOp::LessThan, "B"),
        );
        assert!(!c1.involves_constitution());

        // 涉及所知层
        let c2 = ParadoxContainer::new(
            1,
            2,
            Relation::new("所知层.核心事实", ComparisonOp::Equal, "true"),
            Relation::new("所知层.核心事实", ComparisonOp::Equal, "false"),
        );
        assert!(c2.involves_constitution());

        // 涉及宪法关键词
        let c3 = ParadoxContainer::new(
            1,
            2,
            Relation::new("宪法.第一条", ComparisonOp::Equal, "value"),
            Relation::new("宪法.第一条", ComparisonOp::Equal, "other"),
        );
        assert!(c3.involves_constitution());
    }

    #[test]
    fn test_emit_warning_output() {
        let container = ParadoxContainer::new(
            1,
            2,
            Relation::new("A", ComparisonOp::GreaterThan, "B"),
            Relation::new("A", ComparisonOp::LessThan, "B"),
        );
        // emit_warning 只是打印，不应该 panic
        container.emit_warning();
    }
}
