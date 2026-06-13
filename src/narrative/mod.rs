//! 叙事模块
//!
//! 包含百万字小说写作系统等叙事相关功能

pub mod million_word_novel;
pub mod plagiarism;
pub mod novel_learner;
pub mod content_generator;
pub mod coherent_narrative;

pub use million_word_novel::{
    CharacterId, CharacterState, StateChange, CharacterNode, StateTree,
    ConsistencyIssue, ConsistencyChecker,
};

pub use plagiarism::{
    PlagiarismResult, VerdictType, MatchInfo, MatchDetail, MatchType,
    FingerprintGenerator, SimHashDetector, SourceMetadata,
};

pub use novel_learner::{
    NovelLearner, LearningStats, ParseStats, LearnResult, BatchLearnResult,
};

pub use content_generator::NovelContentGenerator;
pub use coherent_narrative::{CoherentNarrativeGenerator, StoryState};