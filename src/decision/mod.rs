//! 决策协调器模块
//!
//! 作为优化闭环和双天才决策中枢的焊接层。
//! 负责接收优化建议清单，调用决策中枢，执行或上报决策，记录审计日志。
//!
//! # 核心原则
//! 1. 决策协调器不修改任何宪法铁律
//! 2. 所有自动执行的优化必须写入审计日志
//! 3. 高风险决策自动上报，不自动执行
//! 4. 触及安全边界的优化直接否决

// 部分API待决策中枢强化阶段启用
#![allow(dead_code)]

mod types;
mod coordinator;
mod audit;
mod risk;
mod detector;
mod logic_loader;
mod parser_evolution;

pub use types::{OptimizationSuggestion, DecisionReport, DecisionAction, RiskLevel, SuggestionType, ImpactScope};
pub use coordinator::{DecisionCoordinator, FeedbackResult, IdleDetector, KnowledgeCapabilityGap};
pub use audit::{AuditLog, AuditEntry};
pub use risk::RiskAssessor;
pub use detector::{OptimizationDetector, DetectorType, DetectorBaseline};
pub use logic_loader::{
    DecisionLogicLoader, DecisionLogicConfig, DecisionLogicError,
    BlackTowerConfig, ScrewllumConfig, DisputeRule,
};
pub use parser_evolution::{
    EvolutionSignal, EvolutionOpportunity, EvolutionEvaluation, EvolutionDecision,
    BlackTowerEvaluation, ScrewllumEvaluation, ParserEvolutionManager,
    ShadowParserEntry, EvolutionLogEntry,
};
