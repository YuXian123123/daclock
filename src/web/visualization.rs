//! 推理链可视化模块
//!
//! 将推理链转换为可视化格式，支持 JSON 序列化和 Mermaid 流程图生成。
//! 用于 Web 界面的思维监控面板。

use serde::{Deserialize, Serialize};
use crate::canvas::constrained::{ReasoningChain, InferenceStep, InferenceType};
use crate::web_search::trinity_adjudicator::TrinityVerdict;

// ==================== 可视化数据结构 ====================

/// 可序列化的推理步骤
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisualizableStep {
    /// 步骤编号
    pub step: usize,
    /// 策略名称
    pub strategy: String,
    /// 前提描述
    pub premise: String,
    /// 结论描述
    pub conclusion: String,
    /// 置信度
    pub confidence: f32,
    /// 使用的事实ID
    pub used_facts: Vec<String>,
    /// 代码引用（可选）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_reference: Option<String>,
    /// 优雅度评分
    pub elegance: f32,
}

/// 优雅度评分详情
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EleganceScores {
    /// 简洁性 (0.0-1.0)
    pub simplicity: f32,
    /// 对称性 (0.0-1.0)
    pub symmetry: f32,
    /// 抽象层级 (0.0-1.0)
    pub abstraction_level: f32,
    /// 信息效率 (0.0-1.0)
    pub information_efficiency: f32,
    /// 综合评分 (0.0-1.0)
    pub overall: f32,
}

/// 可序列化的三维裁决记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisualizableVerdict {
    /// 黑塔意见
    pub black_tower: GeniusVote,
    /// 螺丝咕姆意见
    pub screwllum: GeniusVote,
    /// 拉蒂奥意见
    pub latio: GeniusVote,
    /// 最终决策
    pub decision: String,
    /// 裁决轮次
    pub iteration: usize,
}

/// 天才投票记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeniusVote {
    /// 天才名称
    pub name: String,
    /// 是否同意
    pub approve: bool,
    /// 理由
    pub reason: String,
    /// 评分
    pub score: f32,
}

/// 可视化推理链
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VisualizableChain {
    /// 步骤列表
    pub steps: Vec<VisualizableStep>,
    /// 最终结论
    pub conclusion: Option<String>,
    /// 综合置信度
    pub confidence: f32,
    /// 优雅度评分
    pub elegance_score: EleganceScores,
    /// 三维裁决记录
    pub trinity_verdicts: Vec<VisualizableVerdict>,
    /// Mermaid 流程图代码
    pub mermaid_code: String,
}

// ==================== 核心转换方法 ====================

impl VisualizableChain {
    /// 从推理链创建可视化链
    pub fn from_reasoning_chain(chain: &ReasoningChain) -> Self {
        let steps: Vec<VisualizableStep> = chain.steps
            .iter()
            .map(|s| Self::convert_step(s))
            .collect();

        // 计算优雅度评分
        let elegance_score = Self::calculate_elegance(&steps, chain);

        // 生成 Mermaid 流程图
        let mermaid_code = Self::generate_mermaid(&steps, &chain.conclusion);

        Self {
            steps,
            conclusion: chain.conclusion.clone(),
            confidence: chain.confidence,
            elegance_score,
            trinity_verdicts: Vec::new(), // 由外部填充
            mermaid_code,
        }
    }

    /// 从推理链和三维裁决创建可视化链
    pub fn with_verdicts(chain: &ReasoningChain, verdicts: Vec<&TrinityVerdict>) -> Self {
        let mut viz = Self::from_reasoning_chain(chain);

        // 转换三维裁决记录
        viz.trinity_verdicts = verdicts
            .iter()
            .map(|v| Self::convert_verdict(v))
            .collect();

        viz
    }

    /// 转换单个推理步骤
    fn convert_step(step: &InferenceStep) -> VisualizableStep {
        VisualizableStep {
            step: step.step,
            strategy: step.inference_type.name().to_string(),
            premise: step.premise.clone(),
            conclusion: step.conclusion.clone(),
            confidence: step.confidence,
            used_facts: step.used_facts.clone(),
            code_reference: None, // 可在后续扩展
            elegance: Self::step_elegance(step),
        }
    }

    /// 转换三维裁决记录
    fn convert_verdict(verdict: &TrinityVerdict) -> VisualizableVerdict {
        use crate::web_search::trinity_adjudicator::LoopDecision;

        let decision_str = match &verdict.decision {
            LoopDecision::Continue { .. } => "继续研究",
            LoopDecision::Stop { .. } => "停止研究",
            LoopDecision::ChangeDirection { .. } => "切换方向",
        };

        VisualizableVerdict {
            black_tower: GeniusVote {
                name: "黑塔".to_string(),
                approve: verdict.black_tower.approve,
                reason: verdict.black_tower.reason.clone(),
                score: verdict.black_tower.score,
            },
            screwllum: GeniusVote {
                name: "螺丝咕姆".to_string(),
                approve: verdict.screwllum.approve,
                reason: verdict.screwllum.reason.clone(),
                score: verdict.screwllum.score,
            },
            latio: GeniusVote {
                name: "拉蒂奥".to_string(),
                approve: verdict.latio.approve,
                reason: verdict.latio.reason.clone(),
                score: verdict.latio.score,
            },
            decision: decision_str.to_string(),
            iteration: verdict.iteration,
        }
    }

    /// 计算步骤优雅度
    fn step_elegance(step: &InferenceStep) -> f32 {
        // 策略权重
        let strategy_weight = match step.inference_type {
            InferenceType::Direct => 0.9,
            InferenceType::Transitive => 0.85,
            InferenceType::Contradiction => 0.75,
            InferenceType::Analogy => 0.8,
            InferenceType::Inductive => 0.7,
            InferenceType::ReductioAdAbsurdum => 0.95, // 反证法更优雅
            InferenceType::HypotheticalDeduction => 0.88,
            InferenceType::ContradictionExclusion => 0.82,
        };

        // 事实效率（使用更少事实更优雅）
        let fact_efficiency = 1.0 / (1.0 + step.used_facts.len() as f32 * 0.1);

        // 置信度贡献
        let confidence_factor = step.confidence;

        // 综合优雅度
        (strategy_weight * 0.4 + fact_efficiency * 0.3 + confidence_factor * 0.3)
    }

    /// 计算整体优雅度评分
    fn calculate_elegance(steps: &[VisualizableStep], chain: &ReasoningChain) -> EleganceScores {
        if steps.is_empty() {
            return EleganceScores::default();
        }

        // 简洁性：步骤数越少越简洁
        let simplicity = 1.0 / (1.0 + steps.len() as f32 * 0.1);

        // 对称性：策略多样性
        let mut strategy_counts = std::collections::HashMap::new();
        for step in steps {
            *strategy_counts.entry(step.strategy.clone()).or_insert(0) += 1;
        }
        let strategy_diversity = strategy_counts.len() as f32 / steps.len().max(1) as f32;
        let symmetry = 0.5 + strategy_diversity * 0.5;

        // 抽象层级：高级推理类型比例
        let advanced_count = steps.iter().filter(|s| {
            matches!(s.strategy.as_str(), "反证法推理" | "假设演绎" | "矛盾排除")
        }).count();
        let abstraction_level = advanced_count as f32 / steps.len() as f32;

        // 信息效率：置信度均值
        let information_efficiency = steps.iter()
            .map(|s| s.confidence)
            .sum::<f32>() / steps.len() as f32;

        // 综合评分
        let overall = (simplicity + symmetry + abstraction_level + information_efficiency) / 4.0;

        EleganceScores {
            simplicity,
            symmetry,
            abstraction_level,
            information_efficiency,
            overall,
        }
    }

    /// 生成 Mermaid 流程图代码
    fn generate_mermaid(steps: &[VisualizableStep], conclusion: &Option<String>) -> String {
        let mut code = String::new();
        code.push_str("graph TD\n");

        // 起点
        code.push_str("  A[问题] --> B[推理开始]\n");

        // 推理步骤
        for (i, step) in steps.iter().enumerate() {
            let current = if i == 0 {
                'B'
            } else {
                (b'B' + i as u8) as char
            };
            let next = (b'B' + i as u8 + 1) as char;

            // 步骤节点
            let label = format!("{}: {}", step.step, step.strategy);
            code.push_str(&format!(
                "  {}[\"{}\"] --> {}[\"{}\"]\n",
                current,
                if i == 0 { "推理开始" } else { &steps[i-1].conclusion },
                next,
                label
            ));

            // 添加策略标注
            code.push_str(&format!(
                "  style {} fill:{},stroke:#333,stroke-width:2px\n",
                next,
                Self::strategy_color(&step.strategy)
            ));
        }

        // 结论节点
        if let Some(concl) = conclusion {
            let last = (b'B' + steps.len() as u8) as char;
            code.push_str(&format!(
                "  {}[\"结论: {}\"]\n",
                last,
                concl.chars().take(50).collect::<String>()
            ));
            code.push_str(&format!(
                "  style {} fill:#90EE90,stroke:#333,stroke-width:2px\n",
                last
            ));
        }

        code
    }

    /// 根据策略返回颜色
    fn strategy_color(strategy: &str) -> &'static str {
        match strategy {
            "直接推导" => "#E6F3FF",
            "传递推导" => "#FFF0E6",
            "反证推导" | "反证法推理" => "#FFE6E6",
            "类比推导" => "#E6FFE6",
            "归纳推导" => "#F0E6FF",
            "假设演绎" => "#FFFFE6",
            "矛盾排除" => "#E6FFFF",
            _ => "#F5F5F5",
        }
    }

    /// 序列化为 JSON
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|e| {
            format!("{{\"error\": \"{}\"}}", e)
        })
    }

    /// 仅获取 Mermaid 代码
    pub fn mermaid_only(&self) -> String {
        self.mermaid_code.clone()
    }
}

// ==================== 测试 ====================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::constrained::{Fact, InferenceType};

    #[test]
    fn test_visualizable_chain_creation() {
        let mut chain = ReasoningChain::new();

        chain.add_step(InferenceStep {
            step: 1,
            used_facts: vec!["fact1".to_string()],
            inference_type: InferenceType::Direct,
            premise: "前提A".to_string(),
            conclusion: "结论B".to_string(),
            confidence: 0.9,
        });

        let viz = VisualizableChain::from_reasoning_chain(&chain);

        assert_eq!(viz.steps.len(), 1);
        assert_eq!(viz.steps[0].strategy, "直接推导");
        assert!(viz.mermaid_code.contains("graph TD"));
    }

    #[test]
    fn test_elegance_calculation() {
        let mut chain = ReasoningChain::new();

        chain.add_step(InferenceStep {
            step: 1,
            used_facts: vec!["fact1".to_string()],
            inference_type: InferenceType::ReductioAdAbsurdum,
            premise: "假设前提".to_string(),
            conclusion: "矛盾推出".to_string(),
            confidence: 0.95,
        });

        let viz = VisualizableChain::from_reasoning_chain(&chain);

        // 反证法应该有较高的优雅度
        assert!(viz.steps[0].elegance > 0.8);
        assert!(viz.elegance_score.overall > 0.0);
    }

    #[test]
    fn test_mermaid_generation() {
        let mut chain = ReasoningChain::new();

        chain.add_step(InferenceStep {
            step: 1,
            used_facts: vec!["f1".to_string()],
            inference_type: InferenceType::Direct,
            premise: "P1".to_string(),
            conclusion: "C1".to_string(),
            confidence: 0.9,
        });

        chain.add_step(InferenceStep {
            step: 2,
            used_facts: vec!["f2".to_string()],
            inference_type: InferenceType::Analogy,
            premise: "P2".to_string(),
            conclusion: "C2".to_string(),
            confidence: 0.8,
        });

        chain.set_conclusion("最终结论".to_string(), 0.85);

        let viz = VisualizableChain::from_reasoning_chain(&chain);
        let mermaid = viz.mermaid_code;

        assert!(mermaid.contains("graph TD"));
        assert!(mermaid.contains("问题"));
        assert!(mermaid.contains("style"));
    }

    #[test]
    fn test_json_serialization() {
        let mut chain = ReasoningChain::new();

        chain.add_step(InferenceStep {
            step: 1,
            used_facts: vec!["fact1".to_string()],
            inference_type: InferenceType::Direct,
            premise: "前提".to_string(),
            conclusion: "结论".to_string(),
            confidence: 0.9,
        });

        let viz = VisualizableChain::from_reasoning_chain(&chain);
        let json = viz.to_json();

        assert!(json.contains("\"steps\""));
        assert!(json.contains("\"elegance_score\""));
        assert!(json.contains("\"mermaid_code\""));
    }

    #[test]
    fn test_strategy_colors() {
        assert_eq!(VisualizableChain::strategy_color("直接推导"), "#E6F3FF");
        assert_eq!(VisualizableChain::strategy_color("反证法推理"), "#FFE6E6");
        assert_eq!(VisualizableChain::strategy_color("类比推导"), "#E6FFE6");
    }

    #[test]
    fn test_multiple_steps_elegance() {
        let mut chain = ReasoningChain::new();

        // 添加多个不同类型的步骤
        for i in 1..=5 {
            chain.add_step(InferenceStep {
                step: i,
                used_facts: vec![format!("fact{}", i)],
                inference_type: match i {
                    1 => InferenceType::Direct,
                    2 => InferenceType::Analogy,
                    3 => InferenceType::ReductioAdAbsurdum,
                    4 => InferenceType::HypotheticalDeduction,
                    _ => InferenceType::Transitive,
                },
                premise: format!("前提{}", i),
                conclusion: format!("结论{}", i),
                confidence: 0.8 + i as f32 * 0.02,
            });
        }

        let viz = VisualizableChain::from_reasoning_chain(&chain);

        // 验证优雅度评分各维度
        assert!(viz.elegance_score.simplicity > 0.0);
        assert!(viz.elegance_score.symmetry > 0.0);
        assert!(viz.elegance_score.abstraction_level > 0.0);
        assert!(viz.elegance_score.information_efficiency > 0.0);
        assert!(viz.elegance_score.overall > 0.0);
    }
}
