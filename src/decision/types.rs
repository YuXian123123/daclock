//! 决策协调器类型定义

use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

/// 优化建议
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationSuggestion {
    /// 建议ID
    pub id: String,
    /// 建议来源检测器
    pub source_detector: String,
    /// 建议类型
    pub suggestion_type: SuggestionType,
    /// 建议描述
    pub description: String,
    /// 预期收益
    pub expected_benefit: String,
    /// 潜在风险
    pub potential_risks: Vec<String>,
    /// 影响范围
    pub impact_scope: ImpactScope,
    /// 建议时间戳
    pub timestamp: u64,
    /// 相关数据
    pub context: serde_json::Value,
}

/// 建议类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SuggestionType {
    /// 补充种子知识
    AddSeedKnowledge,
    /// 调整解析器模板参数
    AdjustParserTemplate,
    /// 修改 PARSABLE_TYPES 列表
    ModifyParsableTypes,
    /// 调整置信度阈值
    AdjustConfidenceThreshold,
    /// 修改认知素过滤器规则
    ModifyCognisFilter,
    /// 修改安全边界配置
    ModifySecurityBoundary,
    /// 类比迁移（P2-1）
    AnalogyMigration,
    /// 其他优化
    OtherOptimization,
}

/// 影响范围
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ImpactScope {
    /// 单个文件
    SingleFile,
    /// 单个模块
    SingleModule,
    /// 多个模块
    MultipleModules,
    /// 全局配置
    GlobalConfig,
    /// 安全相关
    SecurityRelated,
    /// 宪法相关
    ConstitutionRelated,
}

/// 风险等级
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RiskLevel {
    /// 低风险：可自动执行
    Low,
    /// 中风险：可自动执行但需记录
    Medium,
    /// 高风险：需管理员审查
    High,
    /// 极高风险：立即上报
    Critical,
    /// 禁止：直接否决
    Prohibited,
}

/// 决策动作
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DecisionAction {
    /// 自动执行
    AutoExecute,
    /// 上报管理员审查
    ReportToAdmin,
    /// 否决
    Veto,
    /// 搁置（等待更多信息）
    Defer,
}

/// 决策报告
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionReport {
    /// 报告ID
    pub id: String,
    /// 决策时间戳
    pub timestamp: u64,
    /// 处理的建议数量
    pub total_suggestions: usize,
    /// 自动执行的数量
    pub auto_executed: usize,
    /// 上报的数量
    pub reported: usize,
    /// 否决的数量
    pub vetoed: usize,
    /// 搁置的数量
    pub deferred: usize,
    /// 各建议的决策详情
    pub decisions: Vec<SingleDecision>,
    /// 执行结果摘要
    pub execution_summary: String,
}

/// 单个建议的决策
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SingleDecision {
    /// 建议ID
    pub suggestion_id: String,
    /// 风险等级
    pub risk_level: RiskLevel,
    /// 决策动作
    pub action: DecisionAction,
    /// 黑塔视角
    pub black_tower_view: String,
    /// 螺丝咕姆视角
    pub screwllum_view: String,
    /// 最终决策理由
    pub rationale: String,
    /// 执行状态
    pub execution_status: ExecutionStatus,
    /// 审计日志条目ID
    pub audit_entry_id: String,
}

/// 执行状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ExecutionStatus {
    /// 待执行
    Pending,
    /// 执行中
    InProgress,
    /// 执行成功
    Success,
    /// 执行失败
    Failed(String),
    /// 已上报
    Reported,
    /// 已否决
    Vetoed,
    /// 已搁置
    Deferred,
}

/// 宪法铁律类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ConstitutionArticle {
    /// 思想钢印不可修改
    ThoughtStamp,
    /// 自指阻断不可禁用
    SelfReferenceBlock,
    /// 所知层只读原则
    KnowledgeReadOnly,
}

impl OptimizationSuggestion {
    /// 创建新的优化建议
    pub fn new(
        source_detector: String,
        suggestion_type: SuggestionType,
        description: String,
    ) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        Self {
            id: format!("opt_{}_{}", timestamp, uuid::Uuid::new_v4().simple()),
            source_detector,
            suggestion_type,
            description,
            expected_benefit: String::new(),
            potential_risks: Vec::new(),
            impact_scope: ImpactScope::SingleModule,
            timestamp,
            context: serde_json::Value::Null,
        }
    }

    /// 设置预期收益
    pub fn with_benefit(mut self, benefit: String) -> Self {
        self.expected_benefit = benefit;
        self
    }

    /// 添加潜在风险
    pub fn with_risk(mut self, risk: String) -> Self {
        self.potential_risks.push(risk);
        self
    }

    /// 设置影响范围
    pub fn with_impact(mut self, scope: ImpactScope) -> Self {
        self.impact_scope = scope;
        self
    }
}

impl DecisionReport {
    /// 创建空的决策报告
    pub fn empty() -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        Self {
            id: format!("report_{}", timestamp),
            timestamp,
            total_suggestions: 0,
            auto_executed: 0,
            reported: 0,
            vetoed: 0,
            deferred: 0,
            decisions: Vec::new(),
            execution_summary: "无优化建议需要处理".to_string(),
        }
    }
}
