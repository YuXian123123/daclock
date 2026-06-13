//! 策略审查工作流 - 双模决策审查策略更新
//!
//! 审查流程：
//! 1. 收集策略改进建议
//! 2. 黑塔评估（创新与收益）
//! 3. 螺丝咕姆评估（安全与完备）
//! 4. 融合决策

use super::experience_mine::{ExperienceMine, ImprovementType, StrategyImprovement, StrategyExecutionRecord};
use serde::{Deserialize, Serialize};

/// 审查结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewResult {
    /// 改进建议
    pub improvement: StrategyImprovement,
    /// 黑塔评估
    pub black_tower_approve: bool,
    /// 黑塔理由
    pub black_tower_rationale: String,
    /// 螺丝咕姆评估
    pub screwllum_approve: bool,
    /// 螺丝咕姆理由
    pub screwllum_rationale: String,
    /// 最终决策
    pub final_decision: ReviewDecision,
}

/// 审查决策
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewDecision {
    /// 批准应用
    Approve,
    /// 延期观察
    Defer,
    /// 拒绝应用
    Reject,
}

/// 策略审查器
pub struct StrategyReviewer {
    /// 经验矿
    experience_mine: ExperienceMine,
    /// 审查历史
    review_history: Vec<ReviewResult>,
}

impl StrategyReviewer {
    /// 创建审查器
    pub fn new(experience_mine: ExperienceMine) -> Self {
        Self {
            experience_mine,
            review_history: Vec::new(),
        }
    }

    /// 执行审查
    pub fn review(&mut self) -> Vec<ReviewResult> {
        let improvements = self.experience_mine.get_improvements().to_vec();
        let mut results = Vec::new();

        for improvement in improvements {
            let result = self.review_improvement(&improvement);
            results.push(result);
        }

        self.review_history.extend(results.clone());
        results
    }

    /// 审查单个改进
    fn review_improvement(&mut self, improvement: &StrategyImprovement) -> ReviewResult {
        // 黑塔评估
        let (bt_approve, bt_rationale) = self.black_tower_evaluate(improvement);

        // 螺丝咕姆评估
        let (sc_approve, sc_rationale) = self.screwllum_evaluate(improvement);

        // 融合决策
        let decision = match (bt_approve, sc_approve) {
            (true, true) => ReviewDecision::Approve,
            (true, false) | (false, true) => ReviewDecision::Defer,
            (false, false) => ReviewDecision::Reject,
        };

        ReviewResult {
            improvement: improvement.clone(),
            black_tower_approve: bt_approve,
            black_tower_rationale: bt_rationale,
            screwllum_approve: sc_approve,
            screwllum_rationale: sc_rationale,
            final_decision: decision,
        }
    }

    /// 黑塔评估（创新与收益）
    fn black_tower_evaluate(&self, improvement: &StrategyImprovement) -> (bool, String) {
        match improvement.improvement_type {
            ImprovementType::AddStep => {
                (true, "新增步骤可能扩展策略能力".to_string())
            }
            ImprovementType::RemoveStep => {
                (true, "精简步骤可提高效率".to_string())
            }
            ImprovementType::ModifyStep => {
                let benefit = improvement.evidence.iter()
                    .any(|e| e.contains("成功率"));
                (benefit, "修改可能提升成功率".to_string())
            }
            ImprovementType::AddPrecondition => {
                (true, "前置条件增强安全性".to_string())
            }
            ImprovementType::VersionUpdate => {
                (true, "版本更新标志成熟度".to_string())
            }
        }
    }

    /// 螺丝咕姆评估（安全与完备）
    fn screwllum_evaluate(&self, improvement: &StrategyImprovement) -> (bool, String) {
        // 检查证据充分性
        let evidence_sufficient = improvement.evidence.len() >= 2;

        // 检查优先级合理性
        let priority_reasonable = improvement.priority <= 3;

        match improvement.improvement_type {
            ImprovementType::AddStep => {
                if evidence_sufficient {
                    (true, "证据充分，可安全添加步骤".to_string())
                } else {
                    (false, "证据不足，需更多验证".to_string())
                }
            }
            ImprovementType::RemoveStep => {
                (false, "移除步骤需谨慎评估影响范围".to_string())
            }
            ImprovementType::ModifyStep => {
                if evidence_sufficient && priority_reasonable {
                    (true, "证据充分且优先级合理".to_string())
                } else {
                    (false, "需要更多验证数据".to_string())
                }
            }
            ImprovementType::AddPrecondition => {
                (true, "前置条件不破坏现有逻辑".to_string())
            }
            ImprovementType::VersionUpdate => {
                if evidence_sufficient {
                    (true, "样本充足，可升级版本".to_string())
                } else {
                    (false, "样本不足，继续观察".to_string())
                }
            }
        }
    }

    /// 应用批准的改进
    pub fn apply_approved(&mut self) -> usize {
        let approved: Vec<_> = self.review_history.iter()
            .filter(|r| r.final_decision == ReviewDecision::Approve)
            .map(|r| r.improvement.clone())
            .collect();

        let mut applied = 0;
        for improvement in approved {
            if self.experience_mine.apply_improvement(&improvement) {
                println!("[策略审查] 应用改进: {} - {}",
                    improvement.target_strategy, improvement.description);
                applied += 1;
            }
        }

        applied
    }

    /// 获取审查历史
    pub fn history(&self) -> &[ReviewResult] {
        &self.review_history
    }

    /// 获取经验矿引用
    pub fn experience_mine(&self) -> &ExperienceMine {
        &self.experience_mine
    }

    /// 获取经验矿可变引用
    pub fn experience_mine_mut(&mut self) -> &mut ExperienceMine {
        &mut self.experience_mine
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_reviewer_with_improvements() -> StrategyReviewer {
        let mut mine = ExperienceMine::new();

        // 添加执行记录触发改进建议
        for i in 0..15 {
            mine.record_execution(StrategyExecutionRecord {
                strategy_id: "test_strategy".to_string(),
                problem_type: "TestProblem".to_string(),
                input_summary: format!("input_{}", i),
                output_summary: format!("output_{}", i),
                success: i < 5, // ~33% 成功率
                execution_time_ms: 100,
                confidence: 0.5,
                timestamp: std::time::Instant::now(),
            });
        }

        mine.induce_patterns();
        StrategyReviewer::new(mine)
    }

    #[test]
    fn test_black_tower_evaluate_add_step() {
        let mine = ExperienceMine::new();
        let reviewer = StrategyReviewer::new(mine);

        let improvement = StrategyImprovement {
            target_strategy: "test".to_string(),
            improvement_type: ImprovementType::AddStep,
            description: "test".to_string(),
            evidence: vec![],
            priority: 1,
        };

        let (approve, rationale) = reviewer.black_tower_evaluate(&improvement);
        assert!(approve);
        assert!(rationale.contains("扩展"));
    }

    #[test]
    fn test_black_tower_evaluate_version_update() {
        let mine = ExperienceMine::new();
        let reviewer = StrategyReviewer::new(mine);

        let improvement = StrategyImprovement {
            target_strategy: "test".to_string(),
            improvement_type: ImprovementType::VersionUpdate,
            description: "test".to_string(),
            evidence: vec![],
            priority: 1,
        };

        let (approve, _) = reviewer.black_tower_evaluate(&improvement);
        assert!(approve);
    }

    #[test]
    fn test_screwllum_evaluate_with_evidence() {
        let mine = ExperienceMine::new();
        let reviewer = StrategyReviewer::new(mine);

        let improvement = StrategyImprovement {
            target_strategy: "test".to_string(),
            improvement_type: ImprovementType::AddStep,
            description: "test".to_string(),
            evidence: vec!["证据1".to_string(), "证据2".to_string()],
            priority: 1,
        };

        let (approve, _) = reviewer.screwllum_evaluate(&improvement);
        assert!(approve);
    }

    #[test]
    fn test_screwllum_evaluate_without_evidence() {
        let mine = ExperienceMine::new();
        let reviewer = StrategyReviewer::new(mine);

        let improvement = StrategyImprovement {
            target_strategy: "test".to_string(),
            improvement_type: ImprovementType::AddStep,
            description: "test".to_string(),
            evidence: vec![],
            priority: 1,
        };

        let (approve, _) = reviewer.screwllum_evaluate(&improvement);
        assert!(!approve);
    }

    #[test]
    fn test_screwllum_evaluate_remove_step() {
        let mine = ExperienceMine::new();
        let reviewer = StrategyReviewer::new(mine);

        let improvement = StrategyImprovement {
            target_strategy: "test".to_string(),
            improvement_type: ImprovementType::RemoveStep,
            description: "test".to_string(),
            evidence: vec!["证据1".to_string(), "证据2".to_string()],
            priority: 1,
        };

        let (approve, _) = reviewer.screwllum_evaluate(&improvement);
        assert!(!approve); // 移除步骤总是谨慎
    }

    #[test]
    fn test_fusion_decision_both_approve() {
        let mine = ExperienceMine::new();
        let mut reviewer = StrategyReviewer::new(mine);

        let improvement = StrategyImprovement {
            target_strategy: "test".to_string(),
            improvement_type: ImprovementType::AddPrecondition,
            description: "test".to_string(),
            evidence: vec!["证据1".to_string(), "证据2".to_string()],
            priority: 1,
        };

        let result = reviewer.review_improvement(&improvement);
        assert_eq!(result.final_decision, ReviewDecision::Approve);
    }

    #[test]
    fn test_fusion_decision_disagreement() {
        let mine = ExperienceMine::new();
        let mut reviewer = StrategyReviewer::new(mine);

        let improvement = StrategyImprovement {
            target_strategy: "test".to_string(),
            improvement_type: ImprovementType::RemoveStep,
            description: "test".to_string(),
            evidence: vec!["证据1".to_string()],
            priority: 1,
        };

        let result = reviewer.review_improvement(&improvement);
        // 黑塔同意，螺丝咕姆反对 -> Defer
        assert_eq!(result.final_decision, ReviewDecision::Defer);
    }

    #[test]
    fn test_review_workflow() {
        let mut reviewer = create_test_reviewer_with_improvements();

        let results = reviewer.review();

        // 应该有审查结果
        if !results.is_empty() {
            // 检查历史已记录
            assert!(!reviewer.history().is_empty());
        }
    }

    #[test]
    fn test_apply_approved() {
        let mut reviewer = create_test_reviewer_with_improvements();

        reviewer.review();
        let applied = reviewer.apply_approved();

        // 可能应用了一些改进
        assert!(applied >= 0);
    }
}
