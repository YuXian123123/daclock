//! Web API 模块
//!
//! 提供轻量级 Web 服务，让用户通过自然语言与大时钟交互。
//!
//! ## 架构
//! ```text
//! 用户浏览器（网页）
//!     │
//!     ▼
//! HTTP API（warp）
//!     │
//!     ▼
//! 意图理解引擎（复用语法公式+推理画布）
//!     │
//!     ▼
//! 能力编排器（将意图映射到能力组合）
//!     │
//!     ▼
//! 大时钟核心引擎
//! ```

pub mod api;
pub mod intent_parser;
pub mod orchestrator;
pub mod visualization;
pub mod logical_clarifier;
pub mod dynamic_clarification;
pub mod response_composer;
pub mod intent_dispatcher;
pub mod dialogue_state_machine;
pub mod reasoning_bridge;
pub mod interaction_memory;
pub mod research_executor;

pub use api::{start_server, ChatRequest, ChatResponse, StatusResponse};
pub use intent_parser::{IntentParser, Intent, IntentType};
pub use orchestrator::{Orchestrator, ExecutionResult};
pub use visualization::{
    VisualizableChain, VisualizableStep, VisualizableVerdict,
    EleganceScores, GeniusVote,
};
pub use logical_clarifier::{
    LogicalClarifier, ClarificationCandidate, ClarificationContext,
    ClarificationType, LogicalRole, UserPreference,
    ClarificationSecurityValidator, SecurityValidation,
};
pub use dynamic_clarification::{
    ClarificationEngine, ClarificationMetrics, ClarificationResult,
    ExperienceRecord, ContextManager, TrinityDecision,
};
pub use response_composer::{
    ResponseComposer, ReplyIntent, ReplyCandidate, ReplyContext,
    ReplyFactSet, SystemStateSnapshot, UserReplyPreference, ReplyEleganceScorer,
};
pub use intent_dispatcher::{
    IntentDispatcher, IntentStrategy, ExecutionResult as DispatcherResult,
    SessionContext, ExploreStrategy, ReasonStrategy, InductStrategy,
    CreateStrategy, ReviewStrategy, StatusStrategy, GreetingStrategy, UnknownStrategy,
};
pub use dialogue_state_machine::{
    DialogueStateMachine, DialogueState, TransitionResult,
};
pub use reasoning_bridge::{
    ReasoningIntent, ReasoningResult, ReasoningParameterExtractor,
};
pub use interaction_memory::{
    InteractionMemory, UserPreference as MemoryUserPreference, PreferenceSource,
    ConversationMemory, SessionMemory, UserProfile,
};
pub use research_executor::{
    ResearchExecutor, ResearchExecution, ExecutionStep, StepStatus,
    ToolCallRecord, TrinityVerdictRecord, LogEntry, get_executor,
};
