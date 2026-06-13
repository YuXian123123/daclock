//! 表达组装器模块
//!
//! 根据详细度和风格，将推理画布输出组装为自然语言文本。
//! 核心原则：完全外挂、无状态、一次性翻译层。

use super::verbosity::filter_canvas_output;
use super::{CanvasOutput, OutputStyle, VerbosityLevel};
use crate::canvas::types::{InferenceNode, Source};

/// 表达渲染器
///
/// 核心约束：
/// - 绝不回读到推理画布内部
/// - 不影响推理过程
/// - 不产生任何内部状态供自指
/// - 每次渲染后清空所有临时状态
#[derive(Debug, Clone)]
pub struct ExpressionRenderer {
    /// 详细度等级
    pub verbosity: VerbosityLevel,
    /// 输出风格
    pub style: OutputStyle,
}

impl ExpressionRenderer {
    /// 创建新的表达渲染器
    pub fn new(verbosity: VerbosityLevel, style: OutputStyle) -> Self {
        Self { verbosity, style }
    }

    /// 使用默认配置创建渲染器
    pub fn default_renderer() -> Self {
        Self::new(VerbosityLevel::default(), OutputStyle::default())
    }

    /// 设置详细度
    pub fn with_verbosity(mut self, verbosity: VerbosityLevel) -> Self {
        self.verbosity = verbosity;
        self
    }

    /// 设置风格
    pub fn with_style(mut self, style: OutputStyle) -> Self {
        self.style = style;
        self
    }

    /// 渲染画布输出为自然语言文本
    ///
    /// # 流程
    /// 1. [详细度裁剪] 根据 VerbosityLevel 决定保留哪些推理节点和边
    /// 2. [模板选择] 根据 OutputStyle 加载不同的语言模板集
    /// 3. [自然语言组装] 将保留的推理元按模板翻译为人话
    /// 4. [输出] 返回最终文本
    /// 5. [渲染器销毁所有临时状态] 不留任何残留
    pub fn render(&self, output: &CanvasOutput) -> String {
        // Step 1: 详细度裁剪
        let filtered = filter_canvas_output(
            &output.result,
            &output.nodes,
            &output.path_log,
            self.verbosity,
        );

        // Step 2-3: 模板选择和自然语言组装
        let result = self.assemble(&filtered);

        // Step 4: 返回结果
        // Step 5: filtered 在这里被销毁，不留任何残留
        result
    }

    /// 组装裁剪后的输出为自然语言
    fn assemble(&self, filtered: &super::verbosity::FilteredOutput) -> String {
        let mut result = String::new();

        // 始终输出结论
        let conclusion = self.render_conclusion(&filtered.conclusion.content, filtered.confidence);
        result.push_str(&conclusion);

        // L2+：添加关键前提
        if self.verbosity.level() >= 2 && !filtered.premises.is_empty() {
            result.push_str(self.style.separator());
            let premises = self.render_premises(&filtered.premises);
            result.push_str(&premises);
        }

        // L3+：添加推理摘要和置信度
        if self.verbosity.level() >= 3 {
            if self.verbosity.show_confidence() {
                result.push_str(self.style.separator());
                let summary = self.render_summary(&filtered.path_log, filtered.confidence);
                result.push_str(&summary);
            }

            // 显示主推理链
            if !filtered.main_chain.is_empty() {
                result.push_str(self.style.separator());
                let chain = self.render_main_chain(&filtered.main_chain);
                result.push_str(&chain);
            }
        }

        // L4+：添加分支说明
        if self.verbosity.show_branches() && !filtered.branches.is_empty() {
            result.push_str(self.style.separator());
            let branches = self.render_branches(&filtered.branches);
            result.push_str(&branches);
        }

        // L5：添加被剪枝分支和详细信息
        if self.verbosity.show_pruned_branches() && !filtered.pruned_branches.is_empty() {
            result.push_str(self.style.separator());
            let pruned = self.render_pruned_branches(&filtered.pruned_branches);
            result.push_str(&pruned);
        }

        // L5：添加所有节点详情
        if self.verbosity.show_sources() {
            result.push_str(self.style.separator());
            let details = self.render_all_details(&filtered.main_chain);
            result.push_str(&details);
        }

        result
    }

    /// 渲染结论
    fn render_conclusion(&self, content: &str, confidence: f32) -> String {
        let template = self.style.conclusion_template();
        let conclusion = template.replace("{{结论}}", content);

        if self.verbosity.show_confidence() {
            let confidence_pct = (confidence * 100.0) as u8;
            let confidence_text = self
                .style
                .confidence_template()
                .replace("{{置信度}}", &confidence_pct.to_string());
            format!("{} {}", conclusion, confidence_text)
        } else {
            conclusion
        }
    }

    /// 渲染关键前提
    fn render_premises(&self, premises: &[InferenceNode]) -> String {
        if premises.is_empty() {
            return String::new();
        }

        let mut result = self.style.reasoning_prefix().to_string();

        for (i, node) in premises.iter().enumerate() {
            let step = self
                .style
                .step_template()
                .replace("{{序号}}", &(i + 1).to_string())
                .replace("{{内容}}", &node.content);
            result.push_str(&format!("{}\n", step));
        }

        result
    }

    /// 渲染推理摘要
    fn render_summary(&self, path_log: &[String], _confidence: f32) -> String {
        let mut result = String::from("推理摘要：\n");

        // 提取关键步骤
        let key_steps: Vec<_> = path_log
            .iter()
            .filter(|log| log.contains("推理") || log.contains("路径") || log.contains("置信度"))
            .take(5)
            .collect();

        if key_steps.is_empty() {
            result.push_str("• 推理完成\n");
        } else {
            for step in key_steps {
                result.push_str(&format!("• {}\n", step));
            }
        }

        // 添加置信度说明
        if self.verbosity.show_confidence() {
            let uncertainty = self
                .style
                .uncertainty_template()
                .replace("{{原因}}", "推理链路中存在不确定性传递");
            result.push_str(&format!("{}\n", uncertainty));
        }

        result
    }

    /// 渲染主推理链
    fn render_main_chain(&self, nodes: &[InferenceNode]) -> String {
        if nodes.is_empty() {
            return String::new();
        }

        let mut result = String::from("主要推理链：\n");

        // 构建链条字符串
        let chain_str: Vec<String> = nodes
            .iter()
            .filter(|n| !n.is_invisible() && !n.is_stamp())
            .map(|n| n.content.chars().take(30).collect::<String>())
            .collect();

        // 使用风格模板
        let chain_formatted = self
            .style
            .chain_template()
            .replace("{{链条}}", &chain_str.join(" → "));

        result.push_str(&format!("{}\n", chain_formatted));

        // 详细列出每一步
        for (i, node) in nodes.iter().filter(|n| !n.is_invisible()).enumerate() {
            result.push_str(&format!(
                "  {} → {}\n",
                i + 1,
                node.content.chars().take(50).collect::<String>()
            ));
        }

        result
    }

    /// 渲染分支说明
    fn render_branches(&self, branches: &[Vec<InferenceNode>]) -> String {
        if branches.is_empty() {
            return String::new();
        }

        let mut result = String::from("并行探索分支：\n");

        for (i, branch) in branches.iter().enumerate() {
            let branch_content: Vec<String> = branch
                .iter()
                .map(|n| n.content.chars().take(30).collect::<String>())
                .collect();

            let branch_text = self
                .style
                .branch_template()
                .replace("{{序号}}", &(i + 1).to_string())
                .replace("{{内容}}", &branch_content.join(" → "));

            result.push_str(&format!("{}\n", branch_text));
        }

        result
    }

    /// 渲染被剪枝分支
    fn render_pruned_branches(&self, pruned: &[(Vec<InferenceNode>, String)]) -> String {
        if pruned.is_empty() {
            return String::new();
        }

        let mut result = String::from("被排除的分支：\n");

        for (nodes, reason) in pruned {
            let content: String = nodes
                .iter()
                .map(|n| n.content.chars().take(30).collect::<String>())
                .collect::<Vec<_>>()
                .join(" → ");

            let text = self
                .style
                .pruned_branch_template()
                .replace(
                    "{{内容}}",
                    if content.is_empty() {
                        "低置信度路径"
                    } else {
                        &content
                    },
                )
                .replace("{{原因}}", reason);

            result.push_str(&format!("{}\n", text));
        }

        result
    }

    /// 渲染所有节点详情
    fn render_all_details(&self, nodes: &[InferenceNode]) -> String {
        let mut result = String::from("详细节点信息：\n");

        for node in nodes.iter().filter(|n| !n.is_invisible()) {
            let source_desc = match &node.source {
                Source::Axiom(s) => format!("公理: {}", s.chars().take(30).collect::<String>()),
                Source::Fact(s) => format!("事实: {}", s.chars().take(30).collect::<String>()),
                Source::Intermediate(inner) => {
                    format!(
                        "中间结论: {}",
                        inner.content.chars().take(30).collect::<String>()
                    )
                }
            };

            result.push_str(&format!(
                "  [ID:{}] {} (置信度: {:.2})\n    来源: {}\n",
                node.id,
                node.content.chars().take(40).collect::<String>(),
                node.confidence,
                source_desc
            ));
        }

        // 统计信息
        let total = nodes.len();
        let visible = nodes.iter().filter(|n| !n.is_invisible()).count();
        let _immutable = nodes.iter().filter(|n| n.is_immutable()).count();

        let stats = self
            .style
            .stats_template()
            .replace("{{节点数}}", &total.to_string())
            .replace("{{边数}}", &(visible.saturating_sub(1)).to_string())
            .replace("{{深度}}", &visible.to_string());

        result.push_str(&format!("\n{}", stats));

        result
    }
}

impl Default for ExpressionRenderer {
    fn default() -> Self {
        Self::default_renderer()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::types::InferenceResult;

    fn create_test_output() -> CanvasOutput {
        let result = InferenceResult::new(
            "蓝色钥匙放入凹槽后，铁门会打开".to_string(),
            0.85,
            vec![0, 1, 2, 3],
            true,
        );

        let nodes = vec![
            InferenceNode::new_stamp(0, "钢印内容".to_string()),
            InferenceNode::new(
                1,
                Source::Axiom("蓝色钥匙".to_string()),
                1.0,
                "蓝色钥匙是一个实体".to_string(),
            ),
            InferenceNode::new(
                2,
                Source::Axiom("凹槽".to_string()),
                1.0,
                "凹槽是一个容器".to_string(),
            ),
            InferenceNode::new(
                3,
                Source::Fact("推理结果".to_string()),
                0.85,
                "蓝色钥匙放入凹槽后，铁门会打开".to_string(),
            ),
        ];

        let path_log = vec![
            "推理路径: 1 → 2 → 3".to_string(),
            "最终置信度: 0.85".to_string(),
        ];

        CanvasOutput::new(result, nodes, path_log)
    }

    #[test]
    fn test_renderer_creation() {
        let renderer = ExpressionRenderer::default_renderer();
        assert_eq!(renderer.verbosity, VerbosityLevel::Standard);
        assert_eq!(renderer.style, OutputStyle::Neutral);
    }

    #[test]
    fn test_render_l1_minimal() {
        let renderer = ExpressionRenderer::new(VerbosityLevel::Minimal, OutputStyle::Neutral);
        let output = create_test_output();
        let result = renderer.render(&output);

        // L1 应该只包含结论
        assert!(result.contains("蓝色钥匙放入凹槽"));
        assert!(!result.contains("置信度")); // L1 不显示置信度
    }

    #[test]
    fn test_render_l3_standard() {
        let renderer = ExpressionRenderer::new(VerbosityLevel::Standard, OutputStyle::Neutral);
        let output = create_test_output();
        let result = renderer.render(&output);

        // L3 应该包含置信度
        assert!(result.contains("置信度"));
    }

    #[test]
    fn test_render_levels_increasing() {
        let output = create_test_output();

        let l1 =
            ExpressionRenderer::new(VerbosityLevel::Minimal, OutputStyle::Neutral).render(&output);
        let l2 =
            ExpressionRenderer::new(VerbosityLevel::Concise, OutputStyle::Neutral).render(&output);
        let l3 =
            ExpressionRenderer::new(VerbosityLevel::Standard, OutputStyle::Neutral).render(&output);
        let l4 =
            ExpressionRenderer::new(VerbosityLevel::Detailed, OutputStyle::Neutral).render(&output);
        let l5 = ExpressionRenderer::new(VerbosityLevel::Exhaustive, OutputStyle::Neutral)
            .render(&output);

        // 验证长度递增
        assert!(l1.len() <= l2.len(), "L1 should be shorter or equal to L2");
        assert!(l2.len() <= l3.len(), "L2 should be shorter or equal to L3");
        assert!(l3.len() <= l4.len(), "L3 should be shorter or equal to L4");
        assert!(l4.len() <= l5.len(), "L4 should be shorter or equal to L5");
    }

    #[test]
    fn test_render_styles_differ() {
        let output = create_test_output();

        let neutral =
            ExpressionRenderer::new(VerbosityLevel::Standard, OutputStyle::Neutral).render(&output);
        let technical = ExpressionRenderer::new(VerbosityLevel::Standard, OutputStyle::Technical)
            .render(&output);
        let narrative = ExpressionRenderer::new(VerbosityLevel::Standard, OutputStyle::Narrative)
            .render(&output);

        // 不同风格应该产生不同输出
        assert_ne!(neutral, technical);
        assert_ne!(neutral, narrative);
        assert_ne!(technical, narrative);
    }

    #[test]
    fn test_no_stamp_in_output() {
        let renderer = ExpressionRenderer::new(VerbosityLevel::Exhaustive, OutputStyle::Neutral);
        let output = create_test_output();
        let result = renderer.render(&output);

        // 钢印内容不应该出现在输出中
        assert!(!result.contains("钢印内容"));
        assert!(!result.contains("[系统锚定"));
    }

    #[test]
    fn test_technical_style_format() {
        let renderer = ExpressionRenderer::new(VerbosityLevel::Standard, OutputStyle::Technical);
        let output = create_test_output();
        let result = renderer.render(&output);

        // Technical 风格应该包含特定标签
        assert!(result.contains("[结论]") || result.contains("[置信度"));
    }

    #[test]
    fn test_narrative_style_format() {
        let renderer = ExpressionRenderer::new(VerbosityLevel::Standard, OutputStyle::Narrative);
        let output = create_test_output();
        let result = renderer.render(&output);

        // Narrative 风格应该更流畅
        assert!(result.contains("答案是") || result.contains("把握"));
    }

    #[test]
    fn test_renderer_is_stateless() {
        // 验证渲染器是无状态的
        let renderer = ExpressionRenderer::default_renderer();
        let output = create_test_output();

        // 多次渲染应该产生相同结果
        let result1 = renderer.render(&output);
        let result2 = renderer.render(&output);

        assert_eq!(result1, result2, "渲染器应该是无状态的");
    }

    #[test]
    fn test_l1_no_confidence() {
        let renderer = ExpressionRenderer::new(VerbosityLevel::Minimal, OutputStyle::Neutral);
        let output = create_test_output();
        let result = renderer.render(&output);

        // L1 不应该包含任何数字形式的置信度
        assert!(!result.contains("85%"));
        assert!(!result.contains("0.85"));
    }

    #[test]
    fn test_l3_includes_confidence() {
        let renderer = ExpressionRenderer::new(VerbosityLevel::Standard, OutputStyle::Neutral);
        let output = create_test_output();
        let result = renderer.render(&output);

        // L3 应该包含置信度
        assert!(result.contains("85%") || result.contains("置信度"));
    }
}
