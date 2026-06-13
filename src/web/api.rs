//! Web API 模块
//!
//! 提供 HTTP API 端点，让用户通过自然语言与大时钟交互。
//!
//! ## 端点列表
//! - POST /chat - 自然语言对话
//! - GET /status - 系统状态
//! - GET /visualize - 推理链可视化
//! - GET /curiosity - 好奇心队列状态
//! - POST /research - 发起研究任务

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};
use warp::{Filter, Reply, Rejection};
use parking_lot::RwLock;

use super::intent_parser::{IntentParser, Intent};
use super::orchestrator::{Orchestrator, ExecutionResult};
use super::visualization::{VisualizableChain, EleganceScores, VisualizableVerdict};
use super::research_executor::{get_executor, ResearchExecution};
use crate::canvas::constrained::ReasoningChain;
use crate::web_search::trinity_adjudicator::TrinityVerdict;
use crate::web_search::browser_engine::{
    BrowserResearchEngine, BrowserResearchConfig, ResearchVerdict,
    BrowserSearchResult,
};
use crate::web_search::curiosity_system::{
    CuriosityItem, QuestionType, ResearchStatus, GeniusSource,
    get_curiosity_queue, get_thinking_engine, CuriositySummary,
};
use crate::thinking::trinity_decision::{TrinityDecisionEngine, DecisionDomain, DecisionContext};

// ==================== 请求/响应结构 ====================

/// 聊天请求
#[derive(Debug, Clone, Deserialize)]
pub struct ChatRequest {
    /// 用户消息
    pub message: String,
    /// 会话ID（可选）
    #[serde(default)]
    pub session_id: Option<String>,
}

/// 聊天响应
#[derive(Debug, Clone, Serialize)]
pub struct ChatResponse {
    /// 大时钟的回复
    pub reply: String,
    /// 执行的动作
    pub action_taken: String,
    /// 结果摘要
    pub result_summary: String,
    /// 会话ID
    pub session_id: String,
    /// 详细信息（可选）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    /// 后续建议
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub suggestions: Vec<String>,
}

/// 状态响应
#[derive(Debug, Clone, Serialize)]
pub struct StatusResponse {
    /// 所知层条目数
    pub knowledge_count: usize,
    /// 话题索引数
    pub topic_count: usize,
    /// 上次探索时间
    pub last_explore_time: Option<String>,
    /// 活跃模块列表
    pub active_modules: Vec<String>,
    /// 系统运行时间（秒）
    pub uptime_seconds: u64,
    /// 会话统计
    pub session_stats: SessionStats,
}

/// 会话统计
#[derive(Debug, Clone, Serialize)]
pub struct SessionStats {
    /// 总消息数
    pub total_messages: usize,
    /// 总会话数
    pub total_sessions: usize,
}

// ==================== 浏览器搜索请求/响应 ====================

/// 浏览器搜索请求
#[derive(Debug, Clone, Deserialize)]
pub struct SearchRequest {
    /// 搜索问题
    pub query: String,
    /// 是否自主好奇心驱动
    #[serde(default)]
    pub curiosity_driven: bool,
    /// 最大循环次数
    #[serde(default = "default_max_loops")]
    pub max_loops: usize,
}

fn default_max_loops() -> usize { 5 }

/// 浏览器搜索响应
#[derive(Debug, Clone, Serialize)]
pub struct SearchResponse {
    /// 原始问题
    pub question: String,
    /// 搜索结果
    pub results: Vec<SearchResultItem>,
    /// 三维天才裁决
    pub verdict: SearchVerdict,
    /// 是否满意
    pub is_satisfied: bool,
    /// 使用的循环次数
    pub loops_used: usize,
    /// 搜索历史
    pub query_history: Vec<String>,
    /// 研究耗时（毫秒）
    pub duration_ms: u64,
}

/// 搜索结果项
#[derive(Debug, Clone, Serialize)]
pub struct SearchResultItem {
    /// 标题
    pub title: String,
    /// URL
    pub url: String,
    /// 摘要
    pub snippet: String,
    /// 来源
    pub source: String,
}

/// 搜索裁决（用于 JSON 响应）
#[derive(Debug, Clone, Serialize)]
pub struct SearchVerdict {
    /// 黑塔评分（突破性）
    pub innovation_score: f32,
    /// 螺丝咕姆评分（可信度）
    pub credibility_score: f32,
    /// 拉蒂奥评分（简洁度）
    pub elegance_score: f32,
    /// 综合评分
    pub total_score: f32,
    /// 天才评论
    pub genius_comments: Vec<String>,
}

/// 好奇心项响应
#[derive(Debug, Clone, Serialize)]
pub struct CuriosityItemResponse {
    pub id: String,
    pub question: String,
    pub intensity: f32,
    pub source: String,
    pub status: String,
    pub created_at: u64,
}

/// 好奇心队列响应
#[derive(Debug, Clone, Serialize)]
pub struct CuriosityResponse {
    pub pending_count: usize,
    pub completed_count: usize,
    pub current: Option<String>,
    pub pending: Vec<CuriosityItemResponse>,
    pub completed: Vec<CuriosityItemResponse>,
}

/// 研究请求
#[derive(Debug, Clone, Deserialize)]
pub struct ResearchRequest {
    /// 研究类型: gap, contradiction, explore, question
    pub research_type: String,
    /// 主题
    pub topic: String,
    /// 上下文
    #[serde(default)]
    pub context: Option<String>,
    /// 事实A（用于矛盾检测）
    #[serde(default)]
    pub fact_a: Option<String>,
    /// 事实B（用于矛盾检测）
    #[serde(default)]
    pub fact_b: Option<String>,
    /// 探索深度
    #[serde(default)]
    pub depth: Option<u8>,
}

/// 研究响应
#[derive(Debug, Clone, Serialize)]
pub struct ResearchResponse {
    pub success: bool,
    pub message: String,
    pub queue_status: CuriositySummary,
}

/// 研究详情响应
#[derive(Debug, Clone, Serialize)]
pub struct ResearchDetailResponse {
    /// 执行步骤
    pub steps: Vec<ExecutionStep>,
    /// 工具调用记录
    pub tool_calls: Vec<ToolCallRecord>,
    /// 三天才裁决记录
    pub verdicts: Vec<TrinityVerdictRecord>,
    /// 日志
    pub logs: Vec<LogEntry>,
}

/// 执行步骤
#[derive(Debug, Clone, Serialize)]
pub struct ExecutionStep {
    pub name: String,
    pub description: String,
    pub status: String, // pending, running, completed, failed
}

/// 工具调用记录
#[derive(Debug, Clone, Serialize)]
pub struct ToolCallRecord {
    pub tool: String,
    pub params: serde_json::Value,
    pub result: Option<String>,
    pub error: Option<String>,
    pub time: String,
}

/// 三天才裁决记录
#[derive(Debug, Clone, Serialize)]
pub struct TrinityVerdictRecord {
    pub black_tower_score: f32,
    pub screwllum_score: f32,
    pub latio_score: f32,
    pub total_score: f32,
    pub reason: String,
}

/// 日志条目
#[derive(Debug, Clone, Serialize)]
pub struct LogEntry {
    pub level: String,
    pub message: String,
    pub time: String,
}

/// 议会观点请求
#[derive(Debug, Clone, Deserialize)]
pub struct CouncilOpinionRequest {
    pub genius: String,
    pub topic: String,
}

// ==================== 可视化响应 ====================

/// 可视化响应
#[derive(Debug, Clone, Serialize)]
pub struct VisualizeResponse {
    /// 推理链步骤
    pub steps: Vec<super::visualization::VisualizableStep>,
    /// 优雅度评分
    pub elegance_score: EleganceScores,
    /// 三维裁决记录
    pub trinity_verdicts: Vec<VisualizableVerdict>,
    /// Mermaid 流程图代码
    pub mermaid_code: String,
    /// 会话ID
    pub session_id: String,
    /// 是否有数据
    pub has_data: bool,
}

// ==================== 会话管理 ====================

/// 会话状态
#[derive(Debug, Clone)]
struct Session {
    /// 会话ID
    id: String,
    /// 创建时间
    created_at: u64,
    /// 消息历史
    messages: Vec<(String, String)>, // (user, assistant)
    /// 是否首次连接
    is_first_message: bool,
    /// 最近推理链
    last_reasoning_chain: Option<ReasoningChain>,
    /// 三维裁决历史
    trinity_verdicts: Vec<TrinityVerdict>,
}

/// 会话管理器
struct SessionManager {
    sessions: HashMap<String, Session>,
    total_sessions: usize,
    total_messages: usize,
}

impl SessionManager {
    fn new() -> Self {
        Self {
            sessions: HashMap::new(),
            total_sessions: 0,
            total_messages: 0,
        }
    }

    fn get_or_create(&mut self, session_id: Option<&str>) -> Session {
        if let Some(id) = session_id {
            if let Some(session) = self.sessions.get(id) {
                return session.clone();
            }
        }

        // 创建新会话
        let new_id = format!("session-{}", uuid::Uuid::new_v4().to_string()[..8].to_string());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let session = Session {
            id: new_id.clone(),
            created_at: now,
            messages: Vec::new(),
            is_first_message: true,
            last_reasoning_chain: None,
            trinity_verdicts: Vec::new(),
        };

        self.sessions.insert(new_id, session.clone());
        self.total_sessions += 1;

        session
    }

    fn record_message(&mut self, session_id: &str, user_msg: &str, assistant_msg: &str) {
        if let Some(session) = self.sessions.get_mut(session_id) {
            session.messages.push((user_msg.to_string(), assistant_msg.to_string()));
            session.is_first_message = false;
            self.total_messages += 1;
        }
    }

    fn is_first_message(&self, session_id: &str) -> bool {
        self.sessions.get(session_id).map(|s| s.is_first_message).unwrap_or(true)
    }
}

// ==================== API 服务器 ====================

/// 启动 Web 服务器
pub async fn start_server(port: u16) {
    println!("[Web API] 启动服务器，监听 127.0.0.1:{}", port);

    let session_manager = Arc::new(RwLock::new(SessionManager::new()));
    let intent_parser = Arc::new(RwLock::new(IntentParser::new()));
    let orchestrator = Arc::new(RwLock::new(Orchestrator::new()));
    let start_time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    // POST /chat 端点
    let chat_sessions = session_manager.clone();
    let chat_parser = intent_parser.clone();
    let chat_orchestrator = orchestrator.clone();

    let chat_route = warp::path("chat")
        .and(warp::post())
        .and(warp::body::json())
        .map(move |req: ChatRequest| {
            let mut sessions = chat_sessions.write();
            let parser = chat_parser.read();
            let mut orch = chat_orchestrator.write();

            // 获取或创建会话
            let session = sessions.get_or_create(req.session_id.as_deref());
            let is_first = sessions.is_first_message(&session.id);

            // 解析意图
            let intent = parser.parse(&req.message);

            // 如果是首次消息，返回自我介绍
            if is_first && intent.intent_type == super::intent_parser::IntentType::Status {
                let intro = generate_self_introduction();
                sessions.record_message(&session.id, &req.message, &intro);

                return warp::reply::json(&ChatResponse {
                    reply: intro,
                    action_taken: "introduction".to_string(),
                    result_summary: "动态自我介绍".to_string(),
                    session_id: session.id,
                    details: None,
                    suggestions: vec![
                        "可以说'学习一下[目录路径]'来探索文件".to_string(),
                        "或者问'为什么...'来启动推理".to_string(),
                    ],
                });
            }

            // 使用智能调度解析计划
            let plan = parser.parse_to_plan(&req.message);

            // 检查是否需要追问
            if let Some(follow_up) = plan.get_follow_up() {
                sessions.record_message(&session.id, &req.message, follow_up);

                return warp::reply::json(&ChatResponse {
                    reply: follow_up.to_string(),
                    action_taken: "follow_up".to_string(),
                    result_summary: "需要更多信息".to_string(),
                    session_id: session.id,
                    details: None,
                    suggestions: vec![
                        "提供具体的目录路径".to_string(),
                        "说'当前目录'使用当前位置".to_string(),
                    ],
                });
            }

            // 执行编排
            let result = orch.execute(&intent);

            // 构建响应
            let reply = format_reply(&result, &intent);
            sessions.record_message(&session.id, &req.message, &reply);

            warp::reply::json(&ChatResponse {
                reply,
                action_taken: result.action,
                result_summary: result.summary,
                session_id: session.id,
                details: result.details,
                suggestions: result.suggestions,
            })
        });

    // GET /status 端点
    let status_sessions = session_manager.clone();

    let status_route = warp::path("status")
        .and(warp::get())
        .map(move || {
            let sessions = status_sessions.read();
            let uptime = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs() - start_time;

            warp::reply::json(&StatusResponse {
                knowledge_count: get_knowledge_count(),
                topic_count: get_topic_count(),
                last_explore_time: get_last_explore_time(),
                active_modules: get_active_modules(),
                uptime_seconds: uptime,
                session_stats: SessionStats {
                    total_messages: sessions.total_messages,
                    total_sessions: sessions.total_sessions,
                },
            })
        });

    // GET /visualize 端点
    let viz_sessions = session_manager.clone();

    let visualize_route = warp::path("visualize")
        .and(warp::get())
        .and(warp::query::<HashMap<String, String>>())
        .map(move |params: HashMap<String, String>| {
            let sessions = viz_sessions.read();

            // 获取会话ID
            let session_id = params.get("session_id").cloned().unwrap_or_default();

            // 查找会话
            if let Some(session) = sessions.sessions.get(&session_id) {
                // 检查是否有推理链
                if let Some(ref chain) = session.last_reasoning_chain {
                    // 转换为可视化格式
                    let viz_chain = VisualizableChain::with_verdicts(
                        chain,
                        session.trinity_verdicts.iter().collect()
                    );

                    return warp::reply::json(&VisualizeResponse {
                        steps: viz_chain.steps,
                        elegance_score: viz_chain.elegance_score,
                        trinity_verdicts: viz_chain.trinity_verdicts,
                        mermaid_code: viz_chain.mermaid_code,
                        session_id: session_id.clone(),
                        has_data: true,
                    });
                }
            }

            // 返回空响应
            warp::reply::json(&VisualizeResponse {
                steps: Vec::new(),
                elegance_score: EleganceScores::default(),
                trinity_verdicts: Vec::new(),
                mermaid_code: String::new(),
                session_id,
                has_data: false,
            })
        });

    // POST /search 端点（浏览器驱动搜索）
    let search_route = warp::path("search")
        .and(warp::post())
        .and(warp::body::json())
        .map(|req: SearchRequest| {
            // 获取思考引擎
            let engine = get_thinking_engine();

            // 将用户问题加入好奇心队列
            let item = engine.user_question(&req.query, 8.0);
            engine.enqueue(item);

            // 创建浏览器研究引擎
            let config = BrowserResearchConfig {
                max_loops: req.max_loops,
                ..Default::default()
            };
            let mut browser_engine = BrowserResearchEngine::new(config);

            // 执行搜索（同步包装异步）
            let result = tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    browser_engine.research(&req.query).await
                })
            });

            // 标记任务完成
            engine.complete_task(
                &result.findings.iter().map(|r| r.title.clone()).collect::<Vec<_>>().join(", "),
                result.final_verdict.is_satisfied
            );

            // 转换结果
            let results: Vec<SearchResultItem> = result.findings.iter()
                .map(|r| SearchResultItem {
                    title: r.title.clone(),
                    url: r.url.clone(),
                    snippet: r.snippet.clone(),
                    source: r.source.clone(),
                })
                .collect();

            let verdict = SearchVerdict {
                innovation_score: result.final_verdict.innovation_score,
                credibility_score: result.final_verdict.credibility_score,
                elegance_score: result.final_verdict.elegance_score,
                total_score: result.final_verdict.total_score,
                genius_comments: result.final_verdict.genius_comments.clone(),
            };

            warp::reply::json(&SearchResponse {
                question: result.question,
                results,
                verdict,
                is_satisfied: result.final_verdict.is_satisfied,
                loops_used: result.loops_used,
                query_history: result.query_history,
                duration_ms: result.duration_ms,
            })
        });

    // GET /curiosity 端点（好奇心队列状态）
    let curiosity_route = warp::path("curiosity")
        .and(warp::get())
        .map(|| {
            let queue = get_curiosity_queue();
            let queue_guard = queue.lock().unwrap();

            let pending: Vec<CuriosityItemResponse> = queue_guard.get_pending()
                .iter()
                .map(|item| CuriosityItemResponse {
                    id: item.id.clone(),
                    question: item.question.clone(),
                    intensity: item.intensity,
                    source: format!("{:?}", item.source_genius),
                    status: format!("{:?}", item.status),
                    created_at: item.created_at,
                })
                .collect();

            let completed: Vec<CuriosityItemResponse> = queue_guard.get_completed()
                .iter()
                .map(|item| CuriosityItemResponse {
                    id: item.id.clone(),
                    question: item.question.clone(),
                    intensity: item.intensity,
                    source: format!("{:?}", item.source_genius),
                    status: format!("{:?}", item.status),
                    created_at: item.created_at,
                })
                .collect();

            warp::reply::json(&CuriosityResponse {
                pending_count: pending.len(),
                completed_count: completed.len(),
                current: queue_guard.summary().current_question,
                pending,
                completed,
            })
        });

    // POST /research 端点（发起研究课题）
    let research_route = warp::path("research")
        .and(warp::post())
        .and(warp::body::json())
        .map(|req: ResearchRequest| {
            let engine = get_thinking_engine();

            // 根据请求类型创建好奇心项
            let item = match req.research_type.as_str() {
                "gap" => engine.discover_knowledge_gap(&req.topic, &req.context.unwrap_or_default()),
                "contradiction" => engine.discover_contradiction(
                    &req.fact_a.clone().unwrap_or_default(),
                    &req.fact_b.clone().unwrap_or_default(),
                    &req.context.unwrap_or_default()
                ),
                "explore" => engine.autonomous_exploration(
                    &req.topic,
                    req.depth.unwrap_or(3)
                ),
                _ => engine.user_question(&req.topic, 7.0),
            };

            engine.enqueue(item);

            // 生成执行ID
            let execution_id = format!("research_{}", chrono::Local::now().format("%Y%m%d_%H%M%S"));
            let topic = req.topic.clone();

            // 执行研究（同步执行，立即返回状态）
            let executor = get_executor();
            {
                let mut exec = executor.write();
                // 同步执行研究
                exec.execute_sync(&execution_id, &topic);
            }

            warp::reply::json(&ResearchResponse {
                success: true,
                message: format!("研究课题已执行完成: {} (ID: {})", req.topic, execution_id),
                queue_status: engine.get_queue_status(),
            })
        });

    // GET /research/detail 端点（获取研究执行详情）
    let research_detail_route = warp::path("research")
        .and(warp::path("detail"))
        .and(warp::get())
        .and(warp::query::<HashMap<String, String>>())
        .map(|params: HashMap<String, String>| {
            let id = params.get("id").cloned().unwrap_or_default();

            // 获取真实执行状态
            let executor = get_executor();
            let exec = executor.read();

            if let Some(execution) = exec.get_execution(&id) {
                // 返回真实执行详情
                let detail = ResearchDetailResponse {
                    steps: execution.steps.iter().map(|s| ExecutionStep {
                        name: s.name.clone(),
                        description: s.description.clone(),
                        status: format!("{:?}", s.status).to_lowercase(),
                    }).collect(),
                    tool_calls: execution.tool_calls.iter().map(|t| ToolCallRecord {
                        tool: t.tool.clone(),
                        params: t.params.clone(),
                        result: t.result.clone(),
                        error: t.error.clone(),
                        time: t.time.clone(),
                    }).collect(),
                    verdicts: execution.verdicts.iter().map(|v| TrinityVerdictRecord {
                        black_tower_score: v.black_tower_score,
                        screwllum_score: v.screwllum_score,
                        latio_score: v.latio_score,
                        total_score: v.total_score,
                        reason: v.reason.clone(),
                    }).collect(),
                    logs: execution.logs.iter().map(|l| LogEntry {
                        level: l.level.clone(),
                        message: l.message.clone(),
                        time: l.time.clone(),
                    }).collect(),
                };
                warp::reply::json(&detail)
            } else {
                // 返回所有执行列表
                let all_executions = exec.get_all_executions();
                let detail = ResearchDetailResponse {
                    steps: all_executions.iter().flat_map(|e| e.steps.iter().map(|s| ExecutionStep {
                        name: s.name.clone(),
                        description: s.description.clone(),
                        status: format!("{:?}", s.status).to_lowercase(),
                    })).collect(),
                    tool_calls: all_executions.iter().flat_map(|e| e.tool_calls.iter().map(|t| ToolCallRecord {
                        tool: t.tool.clone(),
                        params: t.params.clone(),
                        result: t.result.clone(),
                        error: t.error.clone(),
                        time: t.time.clone(),
                    })).collect(),
                    verdicts: all_executions.iter().flat_map(|e| e.verdicts.iter().map(|v| TrinityVerdictRecord {
                        black_tower_score: v.black_tower_score,
                        screwllum_score: v.screwllum_score,
                        latio_score: v.latio_score,
                        total_score: v.total_score,
                        reason: v.reason.clone(),
                    })).collect(),
                    logs: all_executions.iter().flat_map(|e| e.logs.iter().map(|l| LogEntry {
                        level: l.level.clone(),
                        message: l.message.clone(),
                        time: l.time.clone(),
                    })).collect(),
                };
                warp::reply::json(&detail)
            }
        });

    // GET /council 页面
    let council_route = warp::path("council")
        .and(warp::get())
        .and(warp::fs::file("web/council.html"));

    // POST /council/opinion 端点（获取天才观点）
    let council_opinion_route = warp::path("council")
        .and(warp::path("opinion"))
        .and(warp::post())
        .and(warp::body::json())
        .map(|req: CouncilOpinionRequest| {
            use crate::thinking::cross_universe_council::get_council;

            let council = get_council();
            let mut council_guard = council.write();
            // 使用空字符串作为 dialogue_id（表示新建对话）
            let opinion = council_guard.express_opinion("", &req.genius, &req.topic);

            warp::reply::json(&serde_json::json!({
                "genius": opinion.genius,
                "symbol": council_guard.get_member(&opinion.genius)
                    .map(|g| g.symbol.clone())
                    .unwrap_or_else(|| "?".into()),
                "name": council_guard.get_member(&opinion.genius)
                    .map(|g| g.name.clone())
                    .unwrap_or_else(|| opinion.genius.clone()),
                "name_cn": council_guard.get_member(&opinion.genius)
                    .map(|g| g.name_cn.clone())
                    .unwrap_or_else(|| opinion.genius.clone()),
                "universe": format!("{:?}", opinion.universe).to_lowercase(),
                "opinion": opinion.opinion,
                "stance": format!("{:?}", opinion.stance).to_lowercase(),
                "confidence": opinion.confidence
            }))
        });

    // GET /council/members 端点（获取所有天才成员）
    let council_members_route = warp::path("council")
        .and(warp::path("members"))
        .and(warp::get())
        .map(|| {
            use crate::thinking::cross_universe_council::get_council;

            let council = get_council();
            let council_guard = council.read();
            let members: Vec<_> = council_guard.get_members().iter().map(|m| {
                serde_json::json!({
                    "id": m.name.to_lowercase().replace(' ', "_"),
                    "name": m.name,
                    "name_cn": m.name_cn,
                    "universe": format!("{:?}", m.universe).to_lowercase(),
                    "era": m.era,
                    "symbol": m.symbol,
                    "quote": m.famous_quote
                })
            }).collect();

            warp::reply::json(&members)
        });

    // 静态文件服务（前端页面）
    let index_route = warp::path::end()
        .and(warp::get())
        .and(warp::fs::file("web/index.html"));

    let monitor_route = warp::path("monitor")
        .and(warp::get())
        .and(warp::fs::file("web/monitor.html"));

    let static_route = warp::path("static")
        .and(warp::fs::dir("web/static"));

    // 组合路由
    let routes = chat_route
        .or(status_route)
        .or(visualize_route)
        .or(search_route)
        .or(curiosity_route)
        .or(research_route)
        .or(research_detail_route)
        .or(council_route)
        .or(council_opinion_route)
        .or(council_members_route)
        .or(index_route)
        .or(monitor_route)
        .or(static_route)
        .with(warp::cors().allow_any_origin());

    // 启动服务器
    let address = ([127, 0, 0, 1], port);
    println!("[Web API] 访问 http://127.0.0.1:{}/ 开始对话", port);
    println!("[Web API] 研究监控: http://127.0.0.1:{}/monitor", port);
    println!("[Web API] 天才议会: http://127.0.0.1:{}/council", port);

    warp::serve(routes).run(address).await;
}

/// 生成动态自我介绍
fn generate_self_introduction() -> String {
    let knowledge_count = get_knowledge_count();
    let topic_count = get_topic_count();
    let last_explore = get_last_explore_time().unwrap_or_else(|| "未知".to_string());

    format!(
        r#"我是大时钟，一个运行在本地的通用认知引擎。目前我可以帮你：

- 学习文件和目录（支持递归扫描，自动识别格式）
- 推理和分析问题（多步逻辑推演，可追溯每一步依据）
- 从多条正确的推理路径中选择最优雅的方案
- 优化知识结构，让信息传递更高效
- 创造新颖的设计方案（如游戏设计、算法创新）
- 回顾我们之前的讨论（跨对话上下文记忆）
- 自我优化（空闲时自动修复知识矛盾，生成新的解析器）

当前状态：所知层包含 {} 条知识，{} 个话题索引。最近一次探索在 {}。

你想让我做什么？"#,
        knowledge_count, topic_count, last_explore
    )
}

/// 格式化回复
fn format_reply(result: &ExecutionResult, _intent: &Intent) -> String {
    if result.success {
        format!("{}\n\n{}", result.summary, result.details.as_deref().unwrap_or(""))
    } else {
        format!("{}\n\n{}", result.summary, result.details.as_deref().unwrap_or(""))
    }
}

// ==================== 辅助函数 ====================

fn get_knowledge_count() -> usize {
    // 尝试从全局所知层获取
    if let Ok(topology) = crate::knowledge::hierarchical_topology::HIERARCHICAL_TOPOLOGY.read() {
        topology.instance_count()
    } else {
        0
    }
}

fn get_topic_count() -> usize {
    // 从分层拓扑获取类别数量
    if let Ok(topology) = crate::knowledge::hierarchical_topology::HIERARCHICAL_TOPOLOGY.read() {
        topology.categories().len()
    } else {
        0
    }
}

fn get_last_explore_time() -> Option<String> {
    // TODO: 从探索历史获取
    Some("3 分钟前".to_string())
}

fn get_active_modules() -> Vec<String> {
    vec![
        "探索引擎".to_string(),
        "推理画布".to_string(),
        "创造引擎".to_string(),
        "话题回顾".to_string(),
        "语法公式库".to_string(),
        "分层拓扑".to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chat_request_deserialize() {
        let json = r#"{"message": "测试消息", "session_id": "test-123"}"#;
        let req: ChatRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.message, "测试消息");
        assert_eq!(req.session_id, Some("test-123".to_string()));
    }

    #[test]
    fn test_chat_response_serialize() {
        let resp = ChatResponse {
            reply: "测试回复".to_string(),
            action_taken: "explore".to_string(),
            result_summary: "探索完成".to_string(),
            session_id: "session-1".to_string(),
            details: Some("详细信息".to_string()),
            suggestions: vec!["建议1".to_string()],
        };

        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("测试回复"));
    }

    #[test]
    fn test_status_response_serialize() {
        let resp = StatusResponse {
            knowledge_count: 1000,
            topic_count: 50,
            last_explore_time: Some("刚刚".to_string()),
            active_modules: vec!["模块1".to_string()],
            uptime_seconds: 3600,
            session_stats: SessionStats {
                total_messages: 10,
                total_sessions: 2,
            },
        };

        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("1000"));
    }

    #[test]
    fn test_generate_self_introduction() {
        let intro = generate_self_introduction();
        assert!(intro.contains("大时钟"));
        assert!(intro.contains("所知层"));
    }

    #[test]
    fn test_visualize_response_serialize() {
        let resp = VisualizeResponse {
            steps: Vec::new(),
            elegance_score: EleganceScores {
                simplicity: 0.8,
                symmetry: 0.9,
                abstraction_level: 0.7,
                information_efficiency: 0.85,
                overall: 0.8125,
            },
            trinity_verdicts: Vec::new(),
            mermaid_code: "graph TD\n  A --> B".to_string(),
            session_id: "session-1".to_string(),
            has_data: true,
        };

        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("elegance_score"));
        assert!(json.contains("mermaid_code"));
    }

    #[test]
    fn test_visualize_response_empty() {
        let resp = VisualizeResponse {
            steps: Vec::new(),
            elegance_score: EleganceScores::default(),
            trinity_verdicts: Vec::new(),
            mermaid_code: String::new(),
            session_id: "unknown".to_string(),
            has_data: false,
        };

        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("\"has_data\":false"));
    }
}
