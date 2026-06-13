//! 表达渲染器模块
//!
//! 将推理画布的输出转换为自然语言文本。
//! 支持五种详细度等级和三种输出风格。
//!
//! # 核心原则
//!
//! 这个模块绝触碰大时钟内部：
//! - 不回读到推理画布
//! - 不影响推理过程
//! - 不产生任何内部状态供自指
//! - 完全外挂的、无状态的、一次性的翻译层

// 部分模板API待扩展阶段启用
#![allow(dead_code)]

pub mod assembler;
pub mod command_parser;
pub mod style;
pub mod verbosity;

use crate::canvas::types::{InferenceNode, InferenceResult};

pub use assembler::ExpressionRenderer;
pub use command_parser::{parse_command, UserCommand};
pub use style::OutputStyle;
pub use verbosity::VerbosityLevel;

/// 推理画布输出结构
///
/// 这是从推理画布传递到渲染器的数据结构，
/// 包含渲染所需的所有信息，但不包含对画布内部的引用。
#[derive(Debug, Clone)]
pub struct CanvasOutput {
    /// 推理结果
    pub result: InferenceResult,
    /// 所有推理节点
    pub nodes: Vec<InferenceNode>,
    /// 推理路径日志
    pub path_log: Vec<String>,
}

impl CanvasOutput {
    /// 创建新的画布输出
    pub fn new(result: InferenceResult, nodes: Vec<InferenceNode>, path_log: Vec<String>) -> Self {
        Self {
            result,
            nodes,
            path_log,
        }
    }

    /// 从推理结果创建输出
    pub fn from_result(result: InferenceResult) -> Self {
        let nodes = vec![InferenceNode::new(
            0,
            crate::canvas::types::Source::Fact(result.content.clone()),
            result.confidence,
            result.content.clone(),
        )];
        Self::new(result, nodes, vec![])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_canvas_output_creation() {
        let result = InferenceResult::new("测试结论".to_string(), 0.85, vec![0, 1, 2], true);
        let output = CanvasOutput::new(result, vec![], vec![]);

        assert_eq!(output.result.content, "测试结论");
    }

    #[test]
    fn test_canvas_output_from_result() {
        let result = InferenceResult::new("简单结论".to_string(), 0.9, vec![0], true);
        let output = CanvasOutput::from_result(result);

        assert_eq!(output.result.content, "简单结论");
        assert_eq!(output.nodes.len(), 1);
    }

    #[test]
    fn test_render_pipeline() {
        // 完整渲染流水线测试
        let result = InferenceResult::new("全球经济将重塑".to_string(), 0.82, vec![0, 1, 2], true);

        let nodes = vec![
            InferenceNode::new(
                0,
                crate::canvas::types::Source::Axiom("前提".to_string()),
                1.0,
                "室温超导实现".to_string(),
            ),
            InferenceNode::new(
                1,
                crate::canvas::types::Source::Fact("事实".to_string()),
                0.9,
                "电力传输零损耗".to_string(),
            ),
            InferenceNode::new(
                2,
                crate::canvas::types::Source::Intermediate(Box::new(InferenceResult::new(
                    "结论".to_string(),
                    0.82,
                    vec![0, 1],
                    true,
                ))),
                0.82,
                "全球经济将重塑".to_string(),
            ),
        ];

        let path_log = vec![
            "推理路径: 0 → 1 → 2".to_string(),
            "置信度变化: 1.0 → 0.9 → 0.82".to_string(),
        ];

        let output = CanvasOutput::new(result, nodes, path_log);

        // 测试不同详细度的渲染
        let l1 =
            ExpressionRenderer::new(VerbosityLevel::Minimal, OutputStyle::Neutral).render(&output);
        let l3 =
            ExpressionRenderer::new(VerbosityLevel::Standard, OutputStyle::Neutral).render(&output);
        let l5 = ExpressionRenderer::new(VerbosityLevel::Exhaustive, OutputStyle::Neutral)
            .render(&output);

        // L1 应该最短
        assert!(l1.len() <= l3.len());
        assert!(l3.len() <= l5.len());

        // L1 不包含置信度
        assert!(!l1.contains("置信度") || !l1.contains("82%"));

        // L3 包含置信度
        assert!(l3.contains("置信度") || l3.contains("82%"));

        // L5 包含详细信息
        assert!(l5.contains("详细") || l5.contains("统计"));
    }

    #[test]
    fn test_command_parsing_integration() {
        // 测试指令解析与渲染器的集成
        let mut verbosity = VerbosityLevel::Standard;
        let mut style = OutputStyle::Neutral;

        // 模拟用户指令
        let cmd1 = parse_command("详细度设为2");
        if let UserCommand::SetVerbosity(level) = cmd1 {
            verbosity = VerbosityLevel::from_level(level);
        }
        assert_eq!(verbosity, VerbosityLevel::Concise);

        let cmd2 = parse_command("切换为技术风格");
        if let UserCommand::SetStyle(s) = cmd2 {
            style = OutputStyle::from_str(&s).unwrap_or(style);
        }
        assert_eq!(style, OutputStyle::Technical);

        // 创建渲染器并验证设置
        let renderer = ExpressionRenderer::new(verbosity, style);
        assert_eq!(renderer.verbosity, VerbosityLevel::Concise);
        assert_eq!(renderer.style, OutputStyle::Technical);
    }

    #[test]
    fn test_style_templates_are_used() {
        let result = InferenceResult::new("结论内容".to_string(), 0.85, vec![0], true);
        let output = CanvasOutput::from_result(result);

        // Technical 风格
        let technical = ExpressionRenderer::new(VerbosityLevel::Standard, OutputStyle::Technical)
            .render(&output);
        assert!(technical.contains("[结论]"));

        // Narrative 风格
        let narrative = ExpressionRenderer::new(VerbosityLevel::Standard, OutputStyle::Narrative)
            .render(&output);
        assert!(narrative.contains("答案是"));
    }

    #[test]
    fn test_no_write_back_to_canvas() {
        // 验证渲染器不会修改输入数据
        let result = InferenceResult::new("原始结论".to_string(), 0.85, vec![0], true);
        let original_content = result.content.clone();

        let output = CanvasOutput::from_result(result);
        let renderer = ExpressionRenderer::default_renderer();
        let _ = renderer.render(&output);

        // 原始内容应该不变
        assert_eq!(output.result.content, original_content);
    }
}
