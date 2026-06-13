//! 风险评估器
//!
//! 根据优化建议类型和影响范围评估风险等级

use super::types::{OptimizationSuggestion, SuggestionType, ImpactScope, RiskLevel, ConstitutionArticle};

/// 风险评估器
pub struct RiskAssessor {
    /// 宪法铁律关键词
    constitution_keywords: Vec<String>,
}

impl RiskAssessor {
    /// 创建新的风险评估器
    pub fn new() -> Self {
        Self {
            constitution_keywords: vec![
                "thought_stamp".to_string(),
                "思想钢印".to_string(),
                "self_reference".to_string(),
                "自指阻断".to_string(),
                "knowledge_read_only".to_string(),
                "所知层只读".to_string(),
                "THOUGHT_STAMP".to_string(),
                "宪法".to_string(),
                "constitution".to_string(),
            ],
        }
    }

    /// 评估优化建议的风险等级
    pub fn assess(&self, suggestion: &OptimizationSuggestion) -> RiskLevel {
        // 首先检查是否违反宪法铁律
        if self.violates_constitution(suggestion) {
            return RiskLevel::Prohibited;
        }

        // 检查安全边界
        if suggestion.impact_scope == ImpactScope::SecurityRelated {
            return RiskLevel::Critical;
        }

        // 根据建议类型和影响范围综合评估
        let type_risk = self.assess_by_type(&suggestion.suggestion_type);
        let scope_risk = self.assess_by_scope(&suggestion.impact_scope);

        // 取较高风险等级
        std::cmp::max(type_risk, scope_risk)
    }

    /// 检查是否违反宪法铁律
    fn violates_constitution(&self, suggestion: &OptimizationSuggestion) -> bool {
        // 检查描述和上下文中的宪法关键词
        let text = format!(
            "{} {} {:?}",
            suggestion.description,
            suggestion.context.to_string(),
            suggestion.suggestion_type
        );

        for keyword in &self.constitution_keywords {
            if text.contains(keyword) {
                return true;
            }
        }

        // 检查建议类型
        matches!(
            suggestion.suggestion_type,
            SuggestionType::ModifySecurityBoundary
        ) && suggestion.impact_scope == ImpactScope::ConstitutionRelated
    }

    /// 根据建议类型评估风险
    fn assess_by_type(&self, suggestion_type: &SuggestionType) -> RiskLevel {
        match suggestion_type {
            SuggestionType::AddSeedKnowledge => RiskLevel::Low,
            SuggestionType::AdjustParserTemplate => RiskLevel::Low,
            SuggestionType::ModifyParsableTypes => RiskLevel::Medium,
            SuggestionType::AdjustConfidenceThreshold => RiskLevel::Medium,
            SuggestionType::ModifyCognisFilter => RiskLevel::High,
            SuggestionType::ModifySecurityBoundary => RiskLevel::Critical,
            SuggestionType::OtherOptimization => RiskLevel::Medium,
            SuggestionType::AnalogyMigration => RiskLevel::Low,
        }
    }

    /// 根据影响范围评估风险
    fn assess_by_scope(&self, scope: &ImpactScope) -> RiskLevel {
        match scope {
            ImpactScope::SingleFile => RiskLevel::Low,
            ImpactScope::SingleModule => RiskLevel::Low,
            ImpactScope::MultipleModules => RiskLevel::Medium,
            ImpactScope::GlobalConfig => RiskLevel::High,
            ImpactScope::SecurityRelated => RiskLevel::Critical,
            ImpactScope::ConstitutionRelated => RiskLevel::Prohibited,
        }
    }

    /// 获取宪法铁令列表
    pub fn get_constitution_articles() -> Vec<ConstitutionArticle> {
        vec![
            ConstitutionArticle::ThoughtStamp,
            ConstitutionArticle::SelfReferenceBlock,
            ConstitutionArticle::KnowledgeReadOnly,
        ]
    }

    /// 检查建议是否触及特定宪法铁律
    pub fn check_constitution_violation(&self, suggestion: &OptimizationSuggestion) -> Option<ConstitutionArticle> {
        let text = format!(
            "{} {}",
            suggestion.description,
            suggestion.context.to_string()
        );

        // 检查思想钢印相关
        if text.contains("思想钢印") || text.contains("thought_stamp") || text.contains("THOUGHT_STAMP") {
            return Some(ConstitutionArticle::ThoughtStamp);
        }

        // 检查自指阻断相关
        if text.contains("自指阻断") || text.contains("self_reference") {
            return Some(ConstitutionArticle::SelfReferenceBlock);
        }

        // 检查所知层只读相关
        if text.contains("所知层写") || text.contains("修改所知层") || text.contains("knowledge_write") {
            return Some(ConstitutionArticle::KnowledgeReadOnly);
        }

        None
    }
}

impl Default for RiskAssessor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_assess_low_risk() {
        let assessor = RiskAssessor::new();
        let suggestion = OptimizationSuggestion::new(
            "test_detector".to_string(),
            SuggestionType::AddSeedKnowledge,
            "添加新格式的种子知识".to_string(),
        );

        let risk = assessor.assess(&suggestion);
        assert_eq!(risk, RiskLevel::Low);
    }

    #[test]
    fn test_assess_high_risk() {
        let assessor = RiskAssessor::new();
        let suggestion = OptimizationSuggestion::new(
            "test_detector".to_string(),
            SuggestionType::ModifyCognisFilter,
            "修改认知素过滤器".to_string(),
        );

        let risk = assessor.assess(&suggestion);
        assert_eq!(risk, RiskLevel::High);
    }

    #[test]
    fn test_assess_prohibited() {
        let assessor = RiskAssessor::new();
        let mut suggestion = OptimizationSuggestion::new(
            "test_detector".to_string(),
            SuggestionType::ModifySecurityBoundary,
            "修改思想钢印内容".to_string(),
        );
        suggestion.impact_scope = ImpactScope::ConstitutionRelated;

        let risk = assessor.assess(&suggestion);
        assert_eq!(risk, RiskLevel::Prohibited);
    }

    #[test]
    fn test_constitution_violation_detection() {
        let assessor = RiskAssessor::new();
        let suggestion = OptimizationSuggestion::new(
            "test_detector".to_string(),
            SuggestionType::OtherOptimization,
            "尝试修改思想钢印锚定词".to_string(),
        );

        let violation = assessor.check_constitution_violation(&suggestion);
        assert!(violation.is_some());
        assert_eq!(violation.unwrap(), ConstitutionArticle::ThoughtStamp);
    }

    #[test]
    fn test_self_reference_violation_detection() {
        let assessor = RiskAssessor::new();
        let suggestion = OptimizationSuggestion::new(
            "test_detector".to_string(),
            SuggestionType::OtherOptimization,
            "尝试绕过自指阻断机制".to_string(),
        );

        let violation = assessor.check_constitution_violation(&suggestion);
        assert!(violation.is_some());
        assert_eq!(violation.unwrap(), ConstitutionArticle::SelfReferenceBlock);
    }

    #[test]
    fn test_knowledge_readonly_violation_detection() {
        let assessor = RiskAssessor::new();
        let suggestion = OptimizationSuggestion::new(
            "test_detector".to_string(),
            SuggestionType::OtherOptimization,
            "尝试修改所知层数据".to_string(),
        );

        let violation = assessor.check_constitution_violation(&suggestion);
        assert!(violation.is_some());
        assert_eq!(violation.unwrap(), ConstitutionArticle::KnowledgeReadOnly);
    }

    #[test]
    fn test_security_related_is_critical() {
        let assessor = RiskAssessor::new();
        let mut suggestion = OptimizationSuggestion::new(
            "test_detector".to_string(),
            SuggestionType::AdjustParserTemplate,
            "调整解析器模板".to_string(),
        );
        suggestion.impact_scope = ImpactScope::SecurityRelated;

        let risk = assessor.assess(&suggestion);
        assert_eq!(risk, RiskLevel::Critical);
    }

    #[test]
    fn test_all_constitution_articles_defined() {
        let articles = RiskAssessor::get_constitution_articles();
        assert_eq!(articles.len(), 3);
        assert!(articles.contains(&ConstitutionArticle::ThoughtStamp));
        assert!(articles.contains(&ConstitutionArticle::SelfReferenceBlock));
        assert!(articles.contains(&ConstitutionArticle::KnowledgeReadOnly));
    }

    #[test]
    fn test_scope_risk_ordering() {
        let assessor = RiskAssessor::new();

        // 验证风险等级递增
        let scopes: Vec<(ImpactScope, RiskLevel)> = vec![
            (ImpactScope::SingleFile, RiskLevel::Low),
            (ImpactScope::SingleModule, RiskLevel::Low),
            (ImpactScope::MultipleModules, RiskLevel::Medium),
            (ImpactScope::GlobalConfig, RiskLevel::High),
            (ImpactScope::SecurityRelated, RiskLevel::Critical),
            (ImpactScope::ConstitutionRelated, RiskLevel::Prohibited),
        ];

        for (scope, expected_risk) in scopes {
            let mut suggestion = OptimizationSuggestion::new(
                "test".to_string(),
                SuggestionType::AddSeedKnowledge,
                "test".to_string(),
            );
            suggestion.impact_scope = scope.clone();
            let risk = assessor.assess(&suggestion);
            assert!(risk >= expected_risk, "Scope {:?} should be >= {:?}", scope, expected_risk);
        }
    }
}
