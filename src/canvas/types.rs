//! 推理类型定义
//!
//! 定义推理画布的核心数据结构

use serde::{Deserialize, Serialize};
use crate::thinking::verifier::AutoVerifyReport;

// ============================================================================
// 双模决策中枢的标准化日志标签
// ============================================================================

/// 黑塔视角标签（创新与收益维度）
pub const TAG_BLACK_TOWER: &str = "[BLACK_TOWER]";

/// 螺丝咕姆视角标签（逻辑与安全维度）
pub const TAG_SCREWLLUM: &str = "[SCREWLLUM]";

/// 决策结果标签
pub const TAG_DECISION_RESULT: &str = "[DECISION_RESULT]";

/// 推理模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InferenceMode {
    /// 线性链：A→B→C→D，每步只有一条最强路径
    Linear,

    /// 并行链：从A同时展开多条路径，最后汇聚或剪枝
    Parallel {
        /// 最大分支数
        max_branches: usize,
    },

    /// 混合链：自动选择——确定性步骤用线性，高不确定性步骤用并行探索
    Hybrid {
        /// 分支阈值
        branch_threshold: f32,
    },

    /// 归纳推理：从训练样例中学习变换规则（ARC风格）
    Inductive {
        /// 训练样例：(输入网格, 输出网格) 对
        examples: Vec<(Vec<Vec<u8>>, Vec<Vec<u8>>)>,
        /// 是否严格验证所有样例
        strict_validation: bool,
    },

    /// 决策推理：双天才决策系统（黑塔+螺丝咕姆）
    Decision {
        /// 决策问题类型
        problem_type: DecisionProblemType,
        /// 是否启用分歧解决协议
        enable_dispute_resolution: bool,
    },
}

/// 决策问题类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DecisionProblemType {
    /// 架构设计
    Architecture,
    /// 优化策略选择
    Optimization,
    /// 多模块冲突
    ModuleConflict,
    /// 安全边界审查
    SecurityReview,
    /// 通用决策
    General,
}

impl Default for InferenceMode {
    fn default() -> Self {
        Self::Hybrid {
            branch_threshold: 0.7,
        }
    }
}

/// 节点ID
pub type NodeId = usize;

/// 边ID
pub type EdgeId = usize;

/// 节点标志 - 用于标记特殊节点属性
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[derive(Default)]
pub struct NodeFlags {
    /// 是否不可变（不可剪枝、不可质疑、不可悖论攻击）
    pub immutable: bool,
    /// 是否在输出中隐藏
    pub invisible: bool,
    /// 是否为思想钢印节点
    pub is_stamp: bool,
}


impl NodeFlags {
    /// 创建思想钢印节点标志
    pub fn stamp() -> Self {
        Self {
            immutable: true,
            invisible: true,
            is_stamp: true,
        }
    }
}

/// 推理元 - 画布的节点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceNode {
    /// 节点ID
    pub id: NodeId,

    /// 该节点的认知素来源
    pub source: Source,

    /// 当前置信度 (0.0 ~ 1.0)
    pub confidence: f32,

    /// 节点内容
    pub content: String,

    /// 已连接的出边ID列表
    pub outgoing: Vec<EdgeId>,

    /// 节点标志
    pub flags: NodeFlags,
}

impl InferenceNode {
    /// 创建新的推理节点
    pub fn new(id: NodeId, source: Source, confidence: f32, content: String) -> Self {
        Self {
            id,
            source,
            confidence,
            content,
            outgoing: Vec::new(),
            flags: NodeFlags::default(),
        }
    }

    /// 创建思想钢印节点
    pub fn new_stamp(id: NodeId, content: String) -> Self {
        Self {
            id,
            source: Source::Axiom(content.clone()),
            confidence: super::stamp::STAMP_CONFIDENCE,
            content,
            outgoing: Vec::new(),
            flags: NodeFlags::stamp(),
        }
    }

    /// 检查是否为不可变节点
    pub fn is_immutable(&self) -> bool {
        self.flags.immutable
    }

    /// 检查是否为隐藏节点
    pub fn is_invisible(&self) -> bool {
        self.flags.invisible
    }

    /// 检查是否为思想钢印节点
    pub fn is_stamp(&self) -> bool {
        self.flags.is_stamp
    }
}

/// 推理元来源
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Source {
    /// 所知层中的一条事实（只读指针，绝不修改）
    Fact(String),

    /// 用户输入的前提（公理）
    Axiom(String),

    /// 推理产生的中间结论（生命周期仅限于当前画布）
    Intermediate(Box<InferenceResult>),
}

/// 推理边 - 连接推理元的链
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceEdge {
    /// 边ID
    pub id: EdgeId,

    /// 源节点ID
    pub source: NodeId,

    /// 目标节点ID
    pub target: NodeId,

    /// 推理类型
    pub edge_type: EdgeType,

    /// 该推理被采纳的依据
    pub justification: String,

    /// 边的置信度
    pub confidence: f32,
}

impl InferenceEdge {
    /// 创建新的推理边
    pub fn new(
        id: EdgeId,
        source: NodeId,
        target: NodeId,
        edge_type: EdgeType,
        justification: String,
        confidence: f32,
    ) -> Self {
        Self {
            id,
            source,
            target,
            edge_type,
            justification,
            confidence,
        }
    }
}

/// 边类型
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum EdgeType {
    /// 演绎（必然推出）
    Deduction,

    /// 归纳（高置信度推出）
    Induction,

    /// 类比（结构映射推出）
    Analogy,

    /// 反问（指向未知）
    Question,
}

impl EdgeType {
    /// 获取边类型的名称
    pub fn name(&self) -> &'static str {
        match self {
            Self::Deduction => "演绎",
            Self::Induction => "归纳",
            Self::Analogy => "类比",
            Self::Question => "反问",
        }
    }
}

/// 推理结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceResult {
    /// 结果内容
    pub content: String,

    /// 置信度
    pub confidence: f32,

    /// 推理路径（节点ID序列）
    pub path: Vec<NodeId>,

    /// 是否为最终答案
    pub is_final: bool,

    /// 自动预言验证报告（P2-2）
    pub auto_verify_report: Option<AutoVerifyReport>,

    /// 优雅度评分（拉蒂奥维度）
    pub elegance_score: Option<EleganceScoreData>,
}

/// 优雅度评分数据（可序列化版本）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EleganceScoreData {
    /// 简洁性
    pub simplicity: f32,
    /// 对称性
    pub symmetry: f32,
    /// 抽象层级
    pub abstraction: f32,
    /// 信息效率
    pub efficiency: f32,
    /// 综合评分
    pub total: f32,
}

impl From<crate::thinking::EleganceScore> for EleganceScoreData {
    fn from(score: crate::thinking::EleganceScore) -> Self {
        Self {
            simplicity: score.simplicity,
            symmetry: score.symmetry,
            abstraction: score.abstraction,
            efficiency: score.efficiency,
            total: score.total,
        }
    }
}

impl std::fmt::Display for EleganceScoreData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "简洁性:{:.2} | 对称性:{:.2} | 抽象层级:{:.2} | 信息效率:{:.2} | 综合:{:.2}",
            self.simplicity, self.symmetry, self.abstraction, self.efficiency, self.total
        )
    }
}

impl InferenceResult {
    /// 创建新的推理结果
    pub fn new(content: String, confidence: f32, path: Vec<NodeId>, is_final: bool) -> Self {
        Self {
            content,
            confidence,
            path,
            is_final,
            auto_verify_report: None,
            elegance_score: None,
        }
    }

    /// 创建未知结果（反问节点）
    pub fn unknown(question: String) -> Self {
        Self {
            content: format!("需要更多信息: {}", question),
            confidence: 0.0,
            path: Vec::new(),
            is_final: false,
            auto_verify_report: None,
            elegance_score: None,
        }
    }

    /// 设置自动验证报告
    pub fn with_verify_report(mut self, report: AutoVerifyReport) -> Self {
        self.auto_verify_report = Some(report);
        self
    }

    /// 设置优雅度评分
    pub fn with_elegance_score(mut self, score: crate::thinking::EleganceScore) -> Self {
        self.elegance_score = Some(EleganceScoreData::from(score));
        self
    }

    /// 转换为 ReasoningChain（供 EleganceScorer 使用）
    pub fn to_reasoning_chain(&self, id: &str, question: &str) -> crate::thinking::ReasoningChain {
        use crate::thinking::{ReasoningChain, ReasoningStep};

        let mut chain = ReasoningChain::new(id, question, &self.content, self.confidence);
        chain.verified = true;

        for (i, node_id) in self.path.iter().enumerate() {
            chain.add_step(ReasoningStep {
                id: format!("step_{}", i),
                source: format!("node_{}", node_id),
                target: format!("node_{}", self.path.get(i + 1).unwrap_or(node_id)),
                content: format!("推理步骤 {}", i),
                abstraction_level: 2,
                information_gain: 0.1,
                rule_id: None,
            });
        }

        chain
    }
}

/// 多链推理结果
///
/// 存储多条推理链，用于三维裁决
#[derive(Debug, Clone)]
pub struct MultiChainResult {
    /// 所有候选推理链
    pub chains: Vec<InferenceResult>,
    /// 主推理链索引（由三维裁决选出）
    pub primary_index: usize,
    /// 备选链索引列表
    pub alternative_indices: Vec<usize>,
    /// 三维裁决日志
    pub adjudication_log: Vec<String>,
}

impl MultiChainResult {
    /// 创建新的多链结果
    pub fn new(chains: Vec<InferenceResult>) -> Self {
        Self {
            chains,
            primary_index: 0,
            alternative_indices: Vec::new(),
            adjudication_log: Vec::new(),
        }
    }

    /// 获取主推理链
    pub fn primary(&self) -> &InferenceResult {
        &self.chains[self.primary_index]
    }

    /// 获取备选链
    pub fn alternatives(&self) -> Vec<&InferenceResult> {
        self.alternative_indices.iter().map(|&i| &self.chains[i]).collect()
    }

    /// 是否有多个候选链（需要裁决）
    pub fn needs_adjudication(&self) -> bool {
        self.chains.len() > 1
    }

    /// 置信度相近判断
    pub fn has_close_confidences(&self, threshold: f32) -> bool {
        if self.chains.len() < 2 {
            return false;
        }
        let confidences: Vec<f32> = self.chains.iter().map(|c| c.confidence).collect();
        let max = confidences.iter().cloned().fold(f32::MIN, f32::max);
        let min = confidences.iter().cloned().fold(f32::MAX, f32::min);
        (max - min).abs() < threshold
    }
}

/// 推理路径日志条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceLogEntry {
    /// 步骤编号
    pub step: usize,

    /// 操作描述
    pub action: String,

    /// 相关节点ID
    pub nodes: Vec<NodeId>,

    /// 置信度变化
    pub confidence_delta: f32,
}

impl InferenceLogEntry {
    /// 创建日志条目
    pub fn new(step: usize, action: String, nodes: Vec<NodeId>, confidence_delta: f32) -> Self {
        Self {
            step,
            action,
            nodes,
            confidence_delta,
        }
    }

    /// 格式化为字符串
    pub fn format(&self) -> String {
        format!(
            "[步骤{}] {} (节点: {:?}, 置信度变化: {:+.2})",
            self.step, self.action, self.nodes, self.confidence_delta
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inference_mode_default() {
        let mode = InferenceMode::default();
        assert!(matches!(mode, InferenceMode::Hybrid { .. }));
    }

    #[test]
    fn test_inference_node_creation() {
        let node = InferenceNode::new(0, Source::Axiom("A".to_string()), 1.0, "前提A".to_string());

        assert_eq!(node.id, 0);
        assert_eq!(node.confidence, 1.0);
        assert!(node.outgoing.is_empty());
    }

    #[test]
    fn test_inference_edge_creation() {
        let edge = InferenceEdge::new(0, 0, 1, EdgeType::Deduction, "演绎推理".to_string(), 0.95);

        assert_eq!(edge.id, 0);
        assert_eq!(edge.edge_type.name(), "演绎");
        assert_eq!(edge.confidence, 0.95);
    }

    #[test]
    fn test_inference_result() {
        let result = InferenceResult::new("结论".to_string(), 0.9, vec![0, 1, 2], true);

        assert!(result.is_final);
        assert_eq!(result.confidence, 0.9);
    }

    #[test]
    fn test_log_entry_format() {
        let entry = InferenceLogEntry::new(1, "添加节点".to_string(), vec![0, 1], 0.1);

        let formatted = entry.format();
        assert!(formatted.contains("[步骤1]"));
        assert!(formatted.contains("添加节点"));
    }
}
