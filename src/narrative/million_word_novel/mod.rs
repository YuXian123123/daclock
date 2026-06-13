//! 百万字小说写作系统
//!
//! 集成技能模块的状态树和读者Agent机制到时钟系统

pub mod state_tree;
pub mod creative_engine;

pub use state_tree::{
    CharacterId, CharacterState, StateChange, CharacterNode, StateTree,
    ConsistencyIssue, ConsistencyChecker,
    ForeshadowingId, ForeshadowingStatus, ForeshadowingNode,
    RelationType, RelationNode, RelationChange, RelationNetwork,
    EventId, EventNode, TimelineManager,
    RuleId, WorldRule, RuleConstraint, RuleViolation, WorldRuleManager,
};

pub use creative_engine::{
    CreativeSeed, PlotTwistGenerator, CharacterDevelopmentGenerator,
    InnovationExplorer, CreativeEngine, DiversityTracker, ChapterContent,
};