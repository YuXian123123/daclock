//! 输出风格模块
//!
//! 定义三种输出风格：中性、技术、叙述。
//! 为每种风格提供结论、推理链、不确定性模板。

/// 输出风格
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputStyle {
    /// 中性风格 - 客观、简洁、无情感色彩
    #[default]
    Neutral,
    /// 技术风格 - 专业术语、精确描述、逻辑清晰
    Technical,
    /// 叙述风格 - 自然语言、流畅表达、易于理解
    Narrative,
}

impl OutputStyle {
    /// 获取风格名称
    pub fn name(&self) -> &'static str {
        match self {
            Self::Neutral => "中性",
            Self::Technical => "技术",
            Self::Narrative => "叙述",
        }
    }

    /// 获取结论模板
    ///
    /// 模板变量: {{结论}}
    pub fn conclusion_template(&self) -> &'static str {
        match self {
            Self::Neutral => "{{结论}}",
            Self::Technical => "[结论] {{结论}}",
            Self::Narrative => "答案是：{{结论}}",
        }
    }

    /// 获取置信度模板
    ///
    /// 模板变量: {{置信度}}
    pub fn confidence_template(&self) -> &'static str {
        match self {
            Self::Neutral => "（置信度：{{置信度}}%）",
            Self::Technical => "[置信度={{置信度}}%]",
            Self::Narrative => "我有{{置信度}}%的把握。",
        }
    }

    /// 获取推理步骤模板
    ///
    /// 模板变量: {{序号}}, {{内容}}
    pub fn step_template(&self) -> &'static str {
        match self {
            Self::Neutral => "{{序号}}. {{内容}}",
            Self::Technical => "[步骤{{序号}}] {{内容}}",
            Self::Narrative => "第{{序号}}步：{{内容}}",
        }
    }

    /// 获取来源模板
    ///
    /// 模板变量: {{来源}}
    pub fn source_template(&self) -> &'static str {
        match self {
            Self::Neutral => "来源：{{来源}}",
            Self::Technical => "[来源: {{来源}}]",
            Self::Narrative => "这个信息来自{{来源}}。",
        }
    }

    /// 获取分支模板
    ///
    /// 模板变量: {{序号}}, {{内容}}
    pub fn branch_template(&self) -> &'static str {
        match self {
            Self::Neutral => "分支{{序号}}：{{内容}}",
            Self::Technical => "[分支{{序号}}] {{内容}}",
            Self::Narrative => "另一种可能是{{内容}}。",
        }
    }

    /// 获取分隔符
    pub fn separator(&self) -> &'static str {
        match self {
            Self::Neutral => "\n",
            Self::Technical => "\n",
            Self::Narrative => "\n\n",
        }
    }

    /// 获取推理前缀
    pub fn reasoning_prefix(&self) -> &'static str {
        match self {
            Self::Neutral => "推理过程：",
            Self::Technical => "推理链路：",
            Self::Narrative => "让我来分析一下：",
        }
    }

    /// 获取无结论时的提示
    pub fn no_conclusion_text(&self) -> &'static str {
        match self {
            Self::Neutral => "无法得出结论。",
            Self::Technical => "推理未收敛。",
            Self::Narrative => "抱歉，我无法确定答案。",
        }
    }

    /// 获取不确定性模板
    ///
    /// 模板变量: {{原因}}
    pub fn uncertainty_template(&self) -> &'static str {
        match self {
            Self::Neutral => "不确定性来源：{{原因}}",
            Self::Technical => "[不确定性] {{原因}}",
            Self::Narrative => "不过需要提醒的是，{{原因}}。",
        }
    }

    /// 获取推理链模板
    ///
    /// 模板变量: {{链条}}
    pub fn chain_template(&self) -> &'static str {
        match self {
            Self::Neutral => "推理链：{{链条}}",
            Self::Technical => "[推理链] {{链条}}",
            Self::Narrative => "这主要是因为{{链条}}。",
        }
    }

    /// 获取剪枝分支模板
    ///
    /// 模板变量: {{内容}}, {{原因}}
    pub fn pruned_branch_template(&self) -> &'static str {
        match self {
            Self::Neutral => "已排除分支：{{内容}}（原因：{{原因}}）",
            Self::Technical => "[剪枝] {{内容}} | 原因: {{原因}}",
            Self::Narrative => "我们还考虑过{{内容}}，但因为{{原因}}而被排除。",
        }
    }

    /// 获取统计信息模板
    ///
    /// 模板变量: {{节点数}}, {{边数}}, {{深度}}
    pub fn stats_template(&self) -> &'static str {
        match self {
            Self::Neutral => "统计：节点{{节点数}}个，边{{边数}}条，深度{{深度}}",
            Self::Technical => "[统计] 节点={{节点数}} | 边={{边数}} | 深度={{深度}}",
            Self::Narrative => "整个推理过程涉及{{节点数}}个推理步骤。",
        }
    }

    /// 从字符串解析风格
    pub fn from_str(s: &str) -> Option<Self> {
        let s_lower = s.to_lowercase();
        if s_lower.contains("中性") || s_lower.contains("neutral") {
            Some(Self::Neutral)
        } else if s_lower.contains("技术") || s_lower.contains("technical") {
            Some(Self::Technical)
        } else if s_lower.contains("叙述") || s_lower.contains("narrative") {
            Some(Self::Narrative)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_style_default() {
        let style = OutputStyle::default();
        assert_eq!(style, OutputStyle::Neutral);
    }

    #[test]
    fn test_output_style_templates() {
        let neutral = OutputStyle::Neutral;
        assert!(neutral.conclusion_template().contains("{{结论}}"));

        let technical = OutputStyle::Technical;
        assert!(technical.confidence_template().contains("置信度"));
        assert!(technical.conclusion_template().contains("[结论]"));

        let narrative = OutputStyle::Narrative;
        assert!(narrative.step_template().contains("步"));
        assert!(narrative.conclusion_template().contains("答案是"));
    }

    #[test]
    fn test_output_style_names() {
        assert_eq!(OutputStyle::Neutral.name(), "中性");
        assert_eq!(OutputStyle::Technical.name(), "技术");
        assert_eq!(OutputStyle::Narrative.name(), "叙述");
    }

    #[test]
    fn test_output_style_from_str() {
        assert_eq!(OutputStyle::from_str("中性"), Some(OutputStyle::Neutral));
        assert_eq!(OutputStyle::from_str("neutral"), Some(OutputStyle::Neutral));
        assert_eq!(
            OutputStyle::from_str("技术文档"),
            Some(OutputStyle::Technical)
        );
        assert_eq!(
            OutputStyle::from_str("technical"),
            Some(OutputStyle::Technical)
        );
        assert_eq!(
            OutputStyle::from_str("叙述风格"),
            Some(OutputStyle::Narrative)
        );
        assert_eq!(OutputStyle::from_str("未知"), None);
    }

    #[test]
    fn test_uncertainty_template() {
        let neutral = OutputStyle::Neutral;
        let template = neutral.uncertainty_template();
        assert!(template.contains("不确定性"));

        let narrative = OutputStyle::Narrative;
        let template = narrative.uncertainty_template();
        assert!(template.contains("需要提醒"));
    }

    #[test]
    fn test_chain_template() {
        let technical = OutputStyle::Technical;
        let template = technical.chain_template();
        assert!(template.contains("[推理链]"));

        let narrative = OutputStyle::Narrative;
        let template = narrative.chain_template();
        assert!(template.contains("这主要是因为"));
    }

    #[test]
    fn test_pruned_branch_template() {
        let neutral = OutputStyle::Neutral;
        let template = neutral.pruned_branch_template();
        assert!(template.contains("已排除分支"));

        let technical = OutputStyle::Technical;
        let template = technical.pruned_branch_template();
        assert!(template.contains("[剪枝]"));
    }

    #[test]
    fn test_stats_template() {
        let style = OutputStyle::Technical;
        let template = style.stats_template();
        assert!(template.contains("节点"));
        assert!(template.contains("边"));
        assert!(template.contains("深度"));
    }
}
