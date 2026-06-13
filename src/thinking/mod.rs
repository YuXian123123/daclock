//! 思维工具库模块
//!
//! 提供四种高级推理策略，由 MD 策略文档驱动：
//! - 假设-演绎推理 (Hypothesis-Deduction)
//! - 跨域类比 (Cross-Domain Analogy)
//! - 反事实推理 (Counterfactual Reasoning)
//! - 抽象阶梯 (Abstraction Ladder)
//!
//! 验证引擎对思维工具库产出的所有结论进行多维度验证。
//!
//! 优雅度评分引擎（拉蒂奥）：
//! - 从多条正确的推理链中选择最优雅的那一条
//! - 评分维度：简洁性、对称性、抽象层级、信息效率
//!
//! 三天才决策系统（核心）：
//! - 🏰 黑塔：创新天才，评估学习价值
//! - 🔧 螺丝咕姆：安全天才，评估风险
//! - 📐 拉蒂奥：优雅天才，评估结构质量
//!
//! 液态神经网络系统：
//! - 连续性思考：状态在时间上连续演化
//! - 记忆形成：保留历史信息，形成思考习惯
//! - 涌现洞察：三天才耦合产生涌现性洞察
//!
//! 信息素系统：
//! - 环境反馈：标记成功/失败路径
//! - 注意力引导：聚焦高价值区域
//! - 螺旋升天：与神经网络、规则形成正反馈循环
//!
//! 模块结构：
//! - 策略加载器 (strategy_loader): 从 Markdown 加载策略
//! - 策略执行器 (strategy_executor): 执行四个策略的核心逻辑
//! - 好奇心引擎 (curiosity_engine): 检测认知真空
//! - 动态调度器 (dynamic_scheduler): 螺旋推进调度
//! - 经验矿 (experience_mine): 策略归纳进化
//! - 策略审查 (strategy_review): 双模决策审查
//! - 验证器 (verifier): 多维度验证
//! - 优雅度评分 (elegance_scorer): 拉蒂奥审美决策
//! - 问题池 (problem_pool): 空闲时发现研究问题
//! - 三天才决策 (trinity_decision): 系统核心决策框架
//! - 液态神经网络 (liquid_neural): 连续性思考基础
//! - 信息素 (pheromone): 环境反馈与注意力引导

// 验证模块（保留）
pub mod verifier;

// 策略库模块
pub mod strategy_loader;
pub mod strategy_executor;
pub mod curiosity_engine;
pub mod dynamic_scheduler;
pub mod experience_mine;
pub mod strategy_review;

// 优雅度评分模块（拉蒂奥）
pub mod elegance_scorer;

// 问题池模块
pub mod problem_pool;

// 三天才决策模块（核心）
pub mod trinity_decision;

// 液态神经网络模块（连续性思考）
pub mod liquid_neural;

// 信息素模块（环境反馈）
pub mod pheromone;

// 自进化监控模块
pub mod self_evolution;

// 跨时空天才议会
pub mod cross_universe_council;

// 三层博弈架构（冯诺依曼设计）
pub mod trinity_game_engine;

// 权重博弈市场（纳什均衡）
pub mod weight_market;

// 哥德尔自指层（不完备性检测）
pub mod godel_layer;

// 认知度规张量（认知相对论）
pub mod cognitive_metric;

// 认知进化机制（达尔文进化论）
pub mod cognitive_evolution;

#[cfg(test)]
mod integration_tests;

// 重导出策略执行器类型（替代旧引擎）
pub use strategy_executor::{
    HypothesisNode, HypothesisStatus, DeductionResult,
    StructureSimilarity,
    CounterfactualBranch, CounterfactualResult,
    AbstractionLevel, AbstractionResult,
    StrategyExecutionResult,
    execute_detect_knowledge_gap, execute_generate_hypothesis, execute_deduction,
    execute_calculate_similarity, execute_find_analogies,
    execute_identify_perturbations, execute_build_counterfactual,
    execute_identify_patterns, execute_abstract_up, execute_concretize_down,
    execute_strategy,
};

// 重导出验证器类型
pub use verifier::{ValidationReport, ValidationDimension, Verifier};

// 重导出策略库类型
pub use strategy_loader::{StrategyLoader, StrategyDocument, StrategyMeta, StrategyStep, ComplexityLevel, SecurityConstraints};
pub use curiosity_engine::{CuriosityEngine, ExplorationTask, VacuumType, ValueScore};
pub use dynamic_scheduler::{DynamicScheduler, SchedulingDecision, ProgressionPhase};
pub use experience_mine::{ExperienceMine, StrategyExecutionRecord, SuccessPattern, StrategyImprovement, ImprovementType};
pub use strategy_review::{StrategyReviewer, ReviewResult, ReviewDecision};

// 重导出优雅度评分类型（拉蒂奥）
pub use elegance_scorer::{EleganceScore, EleganceScorer, EleganceReport, ReasoningChain, ReasoningStep};

// 重导出问题池类型
pub use problem_pool::{
    ProblemPool, DiscoveredProblem, ProblemSource, ProblemStatus,
    TrinityVerdict, GeniusOpinion,
};

// 重导出三天才决策类型（核心决策框架）
pub use trinity_decision::{
    TrinityDecisionEngine, DecisionDomain, DecisionContext,
    TrinityVerdict as CoreVerdict, GeniusOpinion as CoreOpinion, Genius,
};

// 重导出自进化系统类型
pub use self_evolution::{
    SelfEvolutionEngine, Capability, CapabilityCategory, SystemSnapshot,
    AnalysisFinding, AnalysisType, ResearchTopic, TopicStatus,
    EvolutionDashboard, EvolutionStats,
};

// 重导出跨时空天才议会类型
pub use cross_universe_council::{
    CrossUniverseCouncil, GeniusIdentity, GeniusUniverse, GeniusOpinion as CouncilOpinion,
    Stance, CrossUniverseDialogue, DebateRecord, Consensus, get_council,
};

// 重导出三层博弈架构类型
pub use trinity_game_engine::{
    TrinityGameEngine, ExecutionGenius, ExecutionVerdict, StrategyTransform,
    TransformType, TransformOutput, MetaOutput, EngineStatistics,
};

// 重导出权重博弈市场类型
pub use weight_market::{
    WeightMarket, MarketAccount, WeightTransaction, WeightAdjustment,
    NashEquilibrium, MarketSummary,
};

// 重导出哥德尔自指层类型
pub use godel_layer::{
    GodelSelfReference, GodelWarning, WarningType, EscapeRoute,
    MetaCognitiveMonitor, MetaInsight, InsightType,
};

// 重导出认知度规张量类型
pub use cognitive_metric::{
    CognitiveMetric, CognitiveState, IntervalType, CognitiveCurvature,
    GeodesicSolver, Singularity,
};

// 重导出认知进化机制类型
pub use cognitive_evolution::{
    CognitiveEvolution, CognitiveGene, StrategyGene, EvolutionRecord,
    EvolutionStatistics, EvolutionTrend,
};

// 重导出信息素类型
pub use pheromone::{
    Pheromone, PheromoneField, PheromoneType, PheromoneRelease,
    PheromoneGradient, PheromoneStats,
};

// 小说学习模块
pub mod novel_learning;

// 重导出小说学习类型
pub use novel_learning::{
    NovelLearningEngine, WritingStyle, CharacterProfile, SceneTemplate,
    PlotStructure, NovelKnowledge, LearningStats, LearningResult, LearningReport,
};

/// 思维策略类型
#[derive(Debug, Clone, PartialEq)]
pub enum ThinkingStrategy {
    /// 假设-演绎推理
    HypothesisDeduction,
    /// 跨域类比
    CrossDomainAnalogy,
    /// 反事实推理
    CounterfactualReasoning,
    /// 抽象阶梯
    AbstractionLadder,
}

impl std::fmt::Display for ThinkingStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ThinkingStrategy::HypothesisDeduction => write!(f, "假设-演绎"),
            ThinkingStrategy::CrossDomainAnalogy => write!(f, "跨域类比"),
            ThinkingStrategy::CounterfactualReasoning => write!(f, "反事实推理"),
            ThinkingStrategy::AbstractionLadder => write!(f, "抽象阶梯"),
        }
    }
}

/// 思维工具输出结果
#[derive(Debug, Clone)]
pub struct ThinkingOutput {
    /// 使用的策略
    pub strategy: ThinkingStrategy,
    /// 生成的内容
    pub content: String,
    /// 置信度
    pub confidence: f32,
    /// 是否可写入所知层
    pub can_persist: bool,
    /// 推理链标注
    pub chain_annotation: String,
    /// 验证报告（可选）
    pub validation: Option<ValidationReport>,
}
