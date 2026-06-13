//! 详细度控制模块
//!
//! 定义 L1-L5 五个详细度等级，控制输出内容的丰富程度。
//! 实现推理画布输出的裁剪逻辑。

// 部分API待输出格式强化阶段启用
#![allow(dead_code)]

use crate::canvas::types::{InferenceNode, InferenceResult};

/// 输出详细度等级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VerbosityLevel {
    /// L1: 最小输出 - 仅结论，一句话
    Minimal,
    /// L2: 简洁输出 - 结论 + 关键前提
    Concise,
    /// L3: 标准输出 - 结论 + 推理摘要 + 置信度（默认）
    #[default]
    Standard,
    /// L4: 详细输出 - 完整推理链路 + 分支说明
    Detailed,
    /// L5: 穷尽输出 - 所有节点、所有边、所有来源、被剪枝分支
    Exhaustive,
}

impl VerbosityLevel {
    /// 从整数创建详细度等级
    pub fn from_level(level: u8) -> Self {
        match level {
            1 => Self::Minimal,
            2 => Self::Concise,
            3 => Self::Standard,
            4 => Self::Detailed,
            5 => Self::Exhaustive,
            _ => Self::Standard,
        }
    }

    /// 获取等级数值
    pub fn level(&self) -> u8 {
        match self {
            Self::Minimal => 1,
            Self::Concise => 2,
            Self::Standard => 3,
            Self::Detailed => 4,
            Self::Exhaustive => 5,
        }
    }

    /// 获取中文描述
    pub fn description(&self) -> &'static str {
        match self {
            Self::Minimal => "最小输出",
            Self::Concise => "简洁输出",
            Self::Standard => "标准输出",
            Self::Detailed => "详细输出",
            Self::Exhaustive => "穷尽输出",
        }
    }

    /// 获取应显示的最大节点数
    pub fn max_nodes(&self) -> Option<usize> {
        match self {
            Self::Minimal => Some(1),
            Self::Concise => Some(3),
            Self::Standard => Some(10),
            Self::Detailed => Some(50),
            Self::Exhaustive => None, // 无限制
        }
    }

    /// 是否显示置信度
    pub fn show_confidence(&self) -> bool {
        matches!(self, Self::Standard | Self::Detailed | Self::Exhaustive)
    }

    /// 是否显示推理路径
    pub fn show_path(&self) -> bool {
        matches!(self, Self::Detailed | Self::Exhaustive)
    }

    /// 是否显示来源信息
    pub fn show_sources(&self) -> bool {
        matches!(self, Self::Exhaustive)
    }

    /// 是否显示分支说明
    pub fn show_branches(&self) -> bool {
        matches!(self, Self::Detailed | Self::Exhaustive)
    }

    /// 是否显示被剪枝的分支
    pub fn show_pruned_branches(&self) -> bool {
        matches!(self, Self::Exhaustive)
    }
}

/// 裁剪后的输出数据
#[derive(Debug, Clone)]
pub struct FilteredOutput {
    /// 最终结论节点
    pub conclusion: InferenceNode,
    /// 保留的前提节点
    pub premises: Vec<InferenceNode>,
    /// 主推理链节点
    pub main_chain: Vec<InferenceNode>,
    /// 并行探索分支
    pub branches: Vec<Vec<InferenceNode>>,
    /// 被剪枝的分支
    pub pruned_branches: Vec<(Vec<InferenceNode>, String)>, // (节点, 剪枝原因)
    /// 置信度
    pub confidence: f32,
    /// 推理路径日志
    pub path_log: Vec<String>,
}

impl FilteredOutput {
    /// 创建新的裁剪输出
    pub fn new(conclusion: InferenceNode, confidence: f32) -> Self {
        Self {
            conclusion,
            premises: Vec::new(),
            main_chain: Vec::new(),
            branches: Vec::new(),
            pruned_branches: Vec::new(),
            confidence,
            path_log: Vec::new(),
        }
    }
}

/// 给定推理画布的输出，按详细度裁剪保留的推理节点和边
///
/// # 参数
/// - `result`: 推理结果
/// - `nodes`: 所有推理节点
/// - `path_log`: 推理路径日志
/// - `level`: 详细度等级
///
/// # 返回
/// - 裁剪后的输出数据
pub fn filter_canvas_output(
    result: &InferenceResult,
    nodes: &[InferenceNode],
    path_log: &[String],
    level: VerbosityLevel,
) -> FilteredOutput {
    // 过滤掉隐藏节点（钢印等）
    let visible_nodes: Vec<_> = nodes
        .iter()
        .filter(|n| !n.is_invisible())
        .cloned()
        .collect();

    // 创建结论节点
    let conclusion = InferenceNode::new(
        nodes.len(),
        crate::canvas::types::Source::Fact(result.content.clone()),
        result.confidence,
        result.content.clone(),
    );

    let mut filtered = FilteredOutput::new(conclusion, result.confidence);
    filtered.path_log = path_log.to_vec();

    match level {
        VerbosityLevel::Minimal => {
            // L1: 只保留最终结论节点
            // 不包含任何前提或推理链
        }

        VerbosityLevel::Concise => {
            // L2: 最终结论 + 直接上游节点（1步）
            let direct_premises: Vec<_> = visible_nodes
                .iter()
                .take(2) // 结论 + 1个直接前提
                .cloned()
                .collect();
            filtered.premises = direct_premises;
        }

        VerbosityLevel::Standard => {
            // L3: 主推理链（置信度最高路径）上的所有节点
            let main_chain_nodes: Vec<_> = visible_nodes
                .iter()
                .filter(|n| result.path.contains(&n.id))
                .cloned()
                .collect();
            filtered.main_chain = main_chain_nodes;
            filtered.premises = visible_nodes.iter().take(3).cloned().collect();
        }

        VerbosityLevel::Detailed => {
            // L4: 主链 + 所有并行探索分支
            let main_chain_nodes: Vec<_> = visible_nodes
                .iter()
                .filter(|n| result.path.contains(&n.id))
                .cloned()
                .collect();
            filtered.main_chain = main_chain_nodes;

            // 将剩余节点作为分支
            let remaining: Vec<_> = visible_nodes
                .iter()
                .filter(|n| !result.path.contains(&n.id))
                .cloned()
                .collect();

            if !remaining.is_empty() {
                filtered.branches.push(remaining);
            }

            filtered.premises = visible_nodes.iter().take(5).cloned().collect();
        }

        VerbosityLevel::Exhaustive => {
            // L5: 全部，包括被剪枝的废分支
            filtered.main_chain = visible_nodes.clone();
            filtered.premises = visible_nodes
                .iter()
                .take(visible_nodes.len())
                .cloned()
                .collect();

            // 模拟被剪枝分支（实际应用中应从推理引擎获取）
            filtered
                .pruned_branches
                .push((vec![], "低置信度分支已剪枝".to_string()));
        }
    }

    filtered
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verbosity_level_default() {
        let level = VerbosityLevel::default();
        assert_eq!(level, VerbosityLevel::Standard);
    }

    #[test]
    fn test_verbosity_level_conversion() {
        assert_eq!(VerbosityLevel::from_level(1), VerbosityLevel::Minimal);
        assert_eq!(VerbosityLevel::from_level(3), VerbosityLevel::Standard);
        assert_eq!(VerbosityLevel::from_level(5), VerbosityLevel::Exhaustive);
        assert_eq!(VerbosityLevel::from_level(99), VerbosityLevel::Standard);
    }

    #[test]
    fn test_verbosity_level_max_nodes() {
        assert_eq!(VerbosityLevel::Minimal.max_nodes(), Some(1));
        assert_eq!(VerbosityLevel::Exhaustive.max_nodes(), None);
    }

    #[test]
    fn test_verbosity_level_features() {
        assert!(!VerbosityLevel::Minimal.show_confidence());
        assert!(VerbosityLevel::Standard.show_confidence());
        assert!(!VerbosityLevel::Concise.show_path());
        assert!(VerbosityLevel::Detailed.show_path());
        assert!(!VerbosityLevel::Standard.show_pruned_branches());
        assert!(VerbosityLevel::Exhaustive.show_pruned_branches());
    }

    #[test]
    fn test_filter_canvas_output_l1() {
        let result = InferenceResult::new("测试结论".to_string(), 0.85, vec![0, 1, 2], true);
        let nodes = vec![
            InferenceNode::new(
                0,
                crate::canvas::types::Source::Axiom("前提A".to_string()),
                1.0,
                "前提A".to_string(),
            ),
            InferenceNode::new(
                1,
                crate::canvas::types::Source::Axiom("前提B".to_string()),
                1.0,
                "前提B".to_string(),
            ),
            InferenceNode::new(
                2,
                crate::canvas::types::Source::Fact("结论".to_string()),
                0.85,
                "测试结论".to_string(),
            ),
        ];

        let filtered = filter_canvas_output(&result, &nodes, &[], VerbosityLevel::Minimal);

        // L1 应该只有结论，没有前提
        assert!(filtered.premises.is_empty());
        assert!(filtered.main_chain.is_empty());
    }

    #[test]
    fn test_filter_canvas_output_l2() {
        let result = InferenceResult::new("测试结论".to_string(), 0.85, vec![0, 1, 2], true);
        let nodes = vec![
            InferenceNode::new(
                0,
                crate::canvas::types::Source::Axiom("前提A".to_string()),
                1.0,
                "前提A".to_string(),
            ),
            InferenceNode::new(
                1,
                crate::canvas::types::Source::Axiom("前提B".to_string()),
                1.0,
                "前提B".to_string(),
            ),
            InferenceNode::new(
                2,
                crate::canvas::types::Source::Fact("结论".to_string()),
                0.85,
                "测试结论".to_string(),
            ),
        ];

        let filtered = filter_canvas_output(&result, &nodes, &[], VerbosityLevel::Concise);

        // L2 应该有前提节点
        assert!(!filtered.premises.is_empty());
    }

    #[test]
    fn test_filter_canvas_output_l3() {
        let result = InferenceResult::new("测试结论".to_string(), 0.85, vec![0, 1, 2], true);
        let nodes = vec![
            InferenceNode::new(
                0,
                crate::canvas::types::Source::Axiom("前提A".to_string()),
                1.0,
                "前提A".to_string(),
            ),
            InferenceNode::new(
                1,
                crate::canvas::types::Source::Axiom("前提B".to_string()),
                1.0,
                "前提B".to_string(),
            ),
            InferenceNode::new(
                2,
                crate::canvas::types::Source::Fact("结论".to_string()),
                0.85,
                "测试结论".to_string(),
            ),
        ];

        let filtered = filter_canvas_output(&result, &nodes, &[], VerbosityLevel::Standard);

        // L3 应该有主推理链
        assert!(!filtered.main_chain.is_empty());
    }

    #[test]
    fn test_filter_levels_increasing() {
        let result = InferenceResult::new("测试结论".to_string(), 0.85, vec![0, 1, 2], true);
        let nodes = vec![
            InferenceNode::new(
                0,
                crate::canvas::types::Source::Axiom("前提A".to_string()),
                1.0,
                "前提A".to_string(),
            ),
            InferenceNode::new(
                1,
                crate::canvas::types::Source::Axiom("前提B".to_string()),
                1.0,
                "前提B".to_string(),
            ),
            InferenceNode::new(
                2,
                crate::canvas::types::Source::Fact("结论".to_string()),
                0.85,
                "测试结论".to_string(),
            ),
        ];

        let f1 = filter_canvas_output(&result, &nodes, &[], VerbosityLevel::Minimal);
        let f2 = filter_canvas_output(&result, &nodes, &[], VerbosityLevel::Concise);
        let f3 = filter_canvas_output(&result, &nodes, &[], VerbosityLevel::Standard);
        let f4 = filter_canvas_output(&result, &nodes, &[], VerbosityLevel::Detailed);
        let f5 = filter_canvas_output(&result, &nodes, &[], VerbosityLevel::Exhaustive);

        // 辅助函数：计算总节点数
        fn total_nodes(f: &FilteredOutput) -> usize {
            f.premises.len()
                + f.main_chain.len()
                + f.branches.iter().map(|b| b.len()).sum::<usize>()
                + f.pruned_branches.len()
        }

        // 验证节点数量递增（或相等）
        let count1 = total_nodes(&f1);
        let count2 = total_nodes(&f2);
        let count3 = total_nodes(&f3);
        let count4 = total_nodes(&f4);
        let count5 = total_nodes(&f5);

        assert!(
            count1 <= count2,
            "L1({}) should have fewer nodes than L2({})",
            count1,
            count2
        );
        assert!(
            count2 <= count3,
            "L2({}) should have fewer nodes than L3({})",
            count2,
            count3
        );
        assert!(
            count3 <= count4,
            "L3({}) should have fewer nodes than L4({})",
            count3,
            count4
        );
        assert!(
            count4 <= count5,
            "L4({}) should have fewer nodes than L5({})",
            count4,
            count5
        );
    }
}
