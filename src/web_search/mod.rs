//! 网络搜索模块
//!
//! 提供多种搜索引擎支持：
//! - 本地知识库搜索（默认）
//! - 百度搜索（百度百科 + 网页搜索）
//! - 浏览器驱动搜索（Playwright，模拟人类行为）
//!
//! ## 研究循环
//! 三维天才裁决驱动的持续搜索，直到找到满意答案：
//! - 黑塔：评估信息突破性
//! - 螺丝咕姆：评估信息可信度
//! - 拉蒂奥：评估信息简洁度
//!
//! ## 好奇心系统
//! 天才自主产生疑问和好奇心：
//! - 从知识空白产生疑问
//! - 从矛盾检测产生疑问
//! - 用户触发问题
//! - 自主探索新领域
//!
//! ## 安全约束
//! - 所有搜索结果必须通过思想钢印审查
//! - 严格遵守冷却时间，避免触发反爬机制
//! - 搜索失败时返回空结果，不影响其他环节

pub mod baidu_engine;
pub mod search_engine;
pub mod trinity_adjudicator;
pub mod research_loop;
pub mod browser_engine;
pub mod curiosity_system;

pub use baidu_engine::{BaiduSearchEngine, BaiduConfig, LocalSearchEngine, SearchResult};
pub use search_engine::{SearchEngine, create_search_engine, SearchConfig};
pub use trinity_adjudicator::{TrinityAdjudicator, TrinityVerdict, GeniusOpinion, LoopDecision};
pub use research_loop::{ResearchLoop, ResearchSession, ResearchReport, KnowledgeEntry};
pub use browser_engine::{
    BrowserResearchEngine, BrowserResearchConfig, BrowserSearchResult,
    ResearchVerdict, ResearchResult, BrowserStep,
    CuriosityTrigger, CuriositySource,
};
pub use curiosity_system::{
    CuriosityQueue, CuriosityItem, QuestionType, ResearchStatus, GeniusSource,
    GeniusThinkingEngine, CuriositySummary,
    get_curiosity_queue, get_thinking_engine,
};
