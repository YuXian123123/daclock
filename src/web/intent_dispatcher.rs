//! 意图分发器
//!
//! L6.0 语义驱动重构：将编排器中的意图分发逻辑提取为独立模块。
//! 使用策略模式替代硬编码 switch，提高扩展性。

use super::intent_parser::{Intent, IntentType};
use super::response_composer::ResponseComposer;
use std::sync::Mutex;

/// 意图执行策略
pub trait IntentStrategy: Send + Sync {
    /// 执行意图
    fn execute(&self, intent: &Intent, context: &mut SessionContext) -> ExecutionResult;

    /// 获取支持的意图类型
    fn supported_intent(&self) -> IntentType;
}

/// 执行结果
#[derive(Debug, Clone)]
pub struct ExecutionResult {
    /// 是否成功
    pub success: bool,
    /// 执行的动作
    pub action: String,
    /// 结果摘要
    pub summary: String,
    /// 详细信息
    pub details: Option<String>,
    /// 执行时间（毫秒）
    pub duration_ms: u64,
    /// 后续建议
    pub suggestions: Vec<String>,
    /// 会话上下文标识
    pub context_id: Option<String>,
}

/// 会话上下文
#[derive(Debug, Clone, Default)]
pub struct SessionContext {
    /// 最后一次探索路径
    pub last_explore_path: Option<String>,
    /// 最后一次问题
    pub last_question: Option<String>,
    /// 最后一次意图类型
    pub last_intent_type: Option<IntentType>,
    /// 对话轮次
    pub turn_count: u32,
}

impl SessionContext {
    pub fn new() -> Self {
        Self::default()
    }

    /// 增加对话轮次
    pub fn increment_turn(&mut self) {
        self.turn_count += 1;
    }

    /// 记录探索路径
    pub fn record_explore(&mut self, path: &str) {
        self.last_explore_path = Some(path.to_string());
        self.last_intent_type = Some(IntentType::Explore);
    }

    /// 记录问题
    pub fn record_question(&mut self, question: &str) {
        self.last_question = Some(question.to_string());
        self.last_intent_type = Some(IntentType::Reason);
    }
}

// ==================== 具体策略实现 ====================

/// 探索意图策略
pub struct ExploreStrategy;

impl IntentStrategy for ExploreStrategy {
    fn supported_intent(&self) -> IntentType {
        IntentType::Explore
    }

    fn execute(&self, intent: &Intent, context: &mut SessionContext) -> ExecutionResult {
        let path = intent.parameters.get("path");

        if let Some(path) = path {
            context.record_explore(path);

            ExecutionResult {
                success: true,
                action: "explore".to_string(),
                summary: format!("正在探索目录 {}...", path),
                details: Some(format!(
                    "将执行：探索({}) → 闭环建立 → 分层拓扑更新",
                    path
                )),
                duration_ms: 0,
                suggestions: vec![
                    "探索完成后可以问'分析这个项目的架构'".to_string(),
                    "或者问'这个项目有什么特点'".to_string(),
                ],
                context_id: Some(format!("explore_{}", context.turn_count)),
            }
        } else {
            ExecutionResult {
                success: false,
                action: "explore".to_string(),
                summary: "请指定要探索的目录路径".to_string(),
                details: Some("例如：'学习一下D:\\训练数据' 或 '探索当前目录'".to_string()),
                duration_ms: 0,
                suggestions: vec!["提供路径后重试".to_string()],
                context_id: None,
            }
        }
    }
}

/// 推理意图策略
pub struct ReasonStrategy;

impl IntentStrategy for ReasonStrategy {
    fn supported_intent(&self) -> IntentType {
        IntentType::Reason
    }

    fn execute(&self, intent: &Intent, context: &mut SessionContext) -> ExecutionResult {
        context.record_question(&intent.original_text);

        ExecutionResult {
            success: true,
            action: "reason".to_string(),
            summary: "正在推理分析...".to_string(),
            details: Some(format!("问题：{}", intent.original_text)),
            duration_ms: 0,
            suggestions: vec![
                "可以继续追问细节".to_string(),
                "或者问'为什么这样推理'".to_string(),
            ],
            context_id: Some(format!("reason_{}", context.turn_count)),
        }
    }
}

/// 归纳意图策略
pub struct InductStrategy;

impl IntentStrategy for InductStrategy {
    fn supported_intent(&self) -> IntentType {
        IntentType::Induct
    }

    fn execute(&self, intent: &Intent, context: &mut SessionContext) -> ExecutionResult {
        context.last_intent_type = Some(IntentType::Induct);

        ExecutionResult {
            success: true,
            action: "induct".to_string(),
            summary: "正在寻找规律和模式...".to_string(),
            details: Some(format!("归纳目标：{}", intent.original_text)),
            duration_ms: 0,
            suggestions: vec![
                "可以提供更多样本数据".to_string(),
                "或者问'为什么这个规律成立'".to_string(),
            ],
            context_id: Some(format!("induct_{}", context.turn_count)),
        }
    }
}

/// 创造意图策略
pub struct CreateStrategy;

impl IntentStrategy for CreateStrategy {
    fn supported_intent(&self) -> IntentType {
        IntentType::Create
    }

    fn execute(&self, intent: &Intent, context: &mut SessionContext) -> ExecutionResult {
        context.last_intent_type = Some(IntentType::Create);

        ExecutionResult {
            success: true,
            action: "create".to_string(),
            summary: "正在构思创意...".to_string(),
            details: Some(format!("创意方向：{}", intent.original_text)),
            duration_ms: 0,
            suggestions: vec![
                "可以指定更多约束条件".to_string(),
                "或者问'还有什么其他方案'".to_string(),
            ],
            context_id: Some(format!("create_{}", context.turn_count)),
        }
    }
}

/// 回顾意图策略
pub struct ReviewStrategy;

impl IntentStrategy for ReviewStrategy {
    fn supported_intent(&self) -> IntentType {
        IntentType::Review
    }

    fn execute(&self, intent: &Intent, context: &mut SessionContext) -> ExecutionResult {
        context.last_intent_type = Some(IntentType::Review);

        ExecutionResult {
            success: true,
            action: "review".to_string(),
            summary: "正在回顾历史对话...".to_string(),
            details: Some("查找相关历史记录中...".to_string()),
            duration_ms: 0,
            suggestions: vec!["可以指定具体话题".to_string()],
            context_id: Some(format!("review_{}", context.turn_count)),
        }
    }
}

/// 状态查询意图策略
pub struct StatusStrategy {
    response_composer: Mutex<ResponseComposer>,
}

impl StatusStrategy {
    pub fn new() -> Self {
        Self {
            response_composer: Mutex::new(ResponseComposer::new()),
        }
    }
}

impl IntentStrategy for StatusStrategy {
    fn supported_intent(&self) -> IntentType {
        IntentType::Status
    }

    fn execute(&self, _intent: &Intent, context: &mut SessionContext) -> ExecutionResult {
        context.last_intent_type = Some(IntentType::Status);
        let summary = self.response_composer.lock().unwrap().generate_status();

        ExecutionResult {
            success: true,
            action: "status".to_string(),
            summary,
            details: None,
            duration_ms: 0,
            suggestions: vec![],
            context_id: None,
        }
    }
}

/// 问候意图策略
pub struct GreetingStrategy {
    response_composer: Mutex<ResponseComposer>,
}

impl GreetingStrategy {
    pub fn new() -> Self {
        Self {
            response_composer: Mutex::new(ResponseComposer::new()),
        }
    }
}

impl IntentStrategy for GreetingStrategy {
    fn supported_intent(&self) -> IntentType {
        IntentType::Greeting
    }

    fn execute(&self, _intent: &Intent, context: &mut SessionContext) -> ExecutionResult {
        context.last_intent_type = Some(IntentType::Greeting);
        let summary = self.response_composer.lock().unwrap().generate_introduction();

        ExecutionResult {
            success: true,
            action: "greeting".to_string(),
            summary,
            details: None,
            duration_ms: 0,
            suggestions: vec![
                "试试说'学习一下D:\\训练数据'".to_string(),
                "或者'帮我分析这个问题'".to_string(),
            ],
            context_id: None,
        }
    }
}

/// 未知意图策略
pub struct UnknownStrategy;

impl IntentStrategy for UnknownStrategy {
    fn supported_intent(&self) -> IntentType {
        IntentType::Unknown
    }

    fn execute(&self, intent: &Intent, _context: &mut SessionContext) -> ExecutionResult {
        ExecutionResult {
            success: false,
            action: "unknown".to_string(),
            summary: "我不太确定你的意思，可以换个方式描述吗？".to_string(),
            details: Some(format!("原始输入：{}", intent.original_text)),
            duration_ms: 0,
            suggestions: vec![
                "尝试说'学习一下[目录路径]'".to_string(),
                "或者'分析一下[问题]'".to_string(),
                "或者'设计一个[创意]'".to_string(),
            ],
            context_id: None,
        }
    }
}

// ==================== 意图分发器 ====================

use std::collections::HashMap;
use std::sync::Arc;

/// 意图分发器
///
/// 使用策略模式管理不同意图类型的执行策略
pub struct IntentDispatcher {
    /// 策略映射
    strategies: HashMap<IntentType, Arc<dyn IntentStrategy>>,
    /// 会话上下文
    context: SessionContext,
}

impl Default for IntentDispatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl IntentDispatcher {
    /// 创建新的分发器
    pub fn new() -> Self {
        let mut dispatcher = Self {
            strategies: HashMap::new(),
            context: SessionContext::new(),
        };

        // 注册默认策略
        dispatcher.register_strategy(Arc::new(ExploreStrategy));
        dispatcher.register_strategy(Arc::new(ReasonStrategy));
        dispatcher.register_strategy(Arc::new(InductStrategy));
        dispatcher.register_strategy(Arc::new(CreateStrategy));
        dispatcher.register_strategy(Arc::new(ReviewStrategy));
        dispatcher.register_strategy(Arc::new(StatusStrategy::new()));
        dispatcher.register_strategy(Arc::new(GreetingStrategy::new()));
        dispatcher.register_strategy(Arc::new(UnknownStrategy));

        dispatcher
    }

    /// 注册策略
    pub fn register_strategy(&mut self, strategy: Arc<dyn IntentStrategy>) {
        self.strategies.insert(strategy.supported_intent(), strategy);
    }

    /// 分发意图
    pub fn dispatch(&mut self, intent: &Intent) -> ExecutionResult {
        // 增加对话轮次
        self.context.increment_turn();

        // 查找策略
        let intent_type = &intent.intent_type;
        if let Some(strategy) = self.strategies.get(intent_type) {
            strategy.execute(intent, &mut self.context)
        } else {
            // 回退到未知策略
            if let Some(unknown_strategy) = self.strategies.get(&IntentType::Unknown) {
                unknown_strategy.execute(intent, &mut self.context)
            } else {
                ExecutionResult {
                    success: false,
                    action: "error".to_string(),
                    summary: "无法处理的意图类型".to_string(),
                    details: None,
                    duration_ms: 0,
                    suggestions: vec![],
                    context_id: None,
                }
            }
        }
    }

    /// 获取会话上下文引用
    pub fn context(&self) -> &SessionContext {
        &self.context
    }

    /// 获取会话上下文可变引用
    pub fn context_mut(&mut self) -> &mut SessionContext {
        &mut self.context
    }

    /// 重置会话上下文
    pub fn reset_context(&mut self) {
        self.context = SessionContext::new();
    }

    /// 基于上下文生成建议
    pub fn generate_context_suggestions(&self) -> Vec<String> {
        let mut suggestions = Vec::new();

        if let Some(ref path) = self.context.last_explore_path {
            suggestions.push(format!("可以分析一下 {} 的架构", path));
        }

        if self.context.last_question.is_some() {
            suggestions.push("可以继续追问细节".to_string());
        }

        if self.context.turn_count == 1 {
            suggestions.push("试试说'学习一下D:\\训练数据'".to_string());
        }

        suggestions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn create_test_intent(intent_type: IntentType, text: &str) -> Intent {
        Intent {
            intent_type,
            confidence: 1.0,
            parameters: HashMap::new(),
            original_text: text.to_string(),
            matched_rule_id: None,
            cogni_particles: Vec::new(),
            ambiguity: None,
        }
    }

    #[test]
    fn test_dispatch_greeting() {
        let mut dispatcher = IntentDispatcher::new();
        let intent = create_test_intent(IntentType::Greeting, "你好");

        let result = dispatcher.dispatch(&intent);

        assert!(result.success);
        assert_eq!(result.action, "greeting");
    }

    #[test]
    fn test_dispatch_explore() {
        let mut dispatcher = IntentDispatcher::new();
        let mut intent = create_test_intent(IntentType::Explore, "学习D:\\test");
        intent.parameters.insert("path".to_string(), "D:\\test".to_string());

        let result = dispatcher.dispatch(&intent);

        assert!(result.success);
        assert_eq!(result.action, "explore");
        assert!(dispatcher.context().last_explore_path.is_some());
    }

    #[test]
    fn test_dispatch_reason() {
        let mut dispatcher = IntentDispatcher::new();
        let intent = create_test_intent(IntentType::Reason, "为什么天空是蓝色的？");

        let result = dispatcher.dispatch(&intent);

        assert!(result.success);
        assert_eq!(result.action, "reason");
        assert!(dispatcher.context().last_question.is_some());
    }

    #[test]
    fn test_dispatch_unknown() {
        let mut dispatcher = IntentDispatcher::new();
        let intent = create_test_intent(IntentType::Unknown, "随机文本");

        let result = dispatcher.dispatch(&intent);

        assert!(!result.success);
        assert_eq!(result.action, "unknown");
    }

    #[test]
    fn test_context_increment() {
        let mut dispatcher = IntentDispatcher::new();
        assert_eq!(dispatcher.context().turn_count, 0);

        let intent = create_test_intent(IntentType::Greeting, "你好");
        dispatcher.dispatch(&intent);
        assert_eq!(dispatcher.context().turn_count, 1);

        dispatcher.dispatch(&intent);
        assert_eq!(dispatcher.context().turn_count, 2);
    }

    #[test]
    fn test_context_suggestions() {
        let mut dispatcher = IntentDispatcher::new();

        // 第一次对话
        let intent = create_test_intent(IntentType::Greeting, "你好");
        dispatcher.dispatch(&intent);

        let suggestions = dispatcher.generate_context_suggestions();
        assert!(suggestions.iter().any(|s| s.contains("试试说")));
    }

    #[test]
    fn test_strategy_registration() {
        let mut dispatcher = IntentDispatcher::new();

        // 验证所有策略已注册
        assert!(dispatcher.strategies.contains_key(&IntentType::Explore));
        assert!(dispatcher.strategies.contains_key(&IntentType::Reason));
        assert!(dispatcher.strategies.contains_key(&IntentType::Induct));
        assert!(dispatcher.strategies.contains_key(&IntentType::Create));
        assert!(dispatcher.strategies.contains_key(&IntentType::Review));
        assert!(dispatcher.strategies.contains_key(&IntentType::Status));
        assert!(dispatcher.strategies.contains_key(&IntentType::Greeting));
        assert!(dispatcher.strategies.contains_key(&IntentType::Unknown));
    }
}
