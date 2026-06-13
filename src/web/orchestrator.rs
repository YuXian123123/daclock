//! 能力编排器
//!
//! 接收意图解析结果，自动编排需要调用的能力组合。
//!
//! L6.0 语义驱动：使用 ResponseComposer 动态生成回复
//! 支持多轮对话上下文感知

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use std::time::Instant;

use super::intent_parser::{Intent, IntentType};
use super::response_composer::ResponseComposer;

/// 执行结果
#[derive(Debug, Clone, Serialize, Deserialize)]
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
    /// 会话上下文标识（用于多轮对话关联）
    pub context_id: Option<String>,
}

/// 会话上下文
#[derive(Debug, Clone)]
pub struct SessionContext {
    /// 最后一次探索路径
    pub last_explore_path: Option<String>,
    /// 最后一次问题
    pub last_question: Option<String>,
    /// 最后一次意图类型
    pub last_intent_type: Option<IntentType>,
    /// 对话轮次
    pub turn_count: u32,
    /// 上下文相关建议
    pub context_suggestions: Vec<String>,
}

impl Default for SessionContext {
    fn default() -> Self {
        Self::new()
    }
}

impl SessionContext {
    pub fn new() -> Self {
        Self {
            last_explore_path: None,
            last_question: None,
            last_intent_type: None,
            turn_count: 0,
            context_suggestions: Vec::new(),
        }
    }
}

/// 能力编排器
pub struct Orchestrator {
    /// 最近执行历史
    execution_history: Vec<ExecutionResult>,
    /// 会话状态
    session_state: HashMap<String, String>,
    /// 动态回复生成器
    response_composer: ResponseComposer,
    /// 会话上下文（用于多轮对话）
    session_context: SessionContext,
}

impl Default for Orchestrator {
    fn default() -> Self {
        Self::new()
    }
}

impl Orchestrator {
    /// 创建新的编排器
    pub fn new() -> Self {
        Self {
            execution_history: Vec::new(),
            session_state: HashMap::new(),
            response_composer: ResponseComposer::new(),
            session_context: SessionContext::new(),
        }
    }

    /// 编排并执行意图
    pub fn execute(&mut self, intent: &Intent) -> ExecutionResult {
        let start = Instant::now();

        // 更新对话轮次
        self.session_context.turn_count += 1;
        self.session_context.last_intent_type = Some(intent.intent_type.clone());

        // 基于上下文生成建议
        let context_suggestions = self.generate_context_suggestions(&intent.intent_type);

        let result = match intent.intent_type {
            IntentType::Explore => self.execute_explore(intent),
            IntentType::Reason => self.execute_reason(intent),
            IntentType::Induct => self.execute_induct(intent),
            IntentType::Create => self.execute_create(intent),
            IntentType::Review => self.execute_review(intent),
            IntentType::Status => self.execute_status(intent),
            IntentType::Greeting => self.execute_greeting(intent),
            IntentType::Unknown => self.execute_unknown(intent),
        };

        // 记录执行历史
        let mut result_with_time = result;
        result_with_time.duration_ms = start.elapsed().as_millis() as u64;

        // 添加上下文相关建议
        if !context_suggestions.is_empty() {
            result_with_time.suggestions.extend(context_suggestions);
        }

        self.execution_history.push(result_with_time.clone());

        result_with_time
    }

    /// 基于上下文生成建议
    fn generate_context_suggestions(&self, current_intent: &IntentType) -> Vec<String> {
        let mut suggestions = Vec::new();

        // 如果之前有探索，现在可以推理
        if let Some(ref path) = self.session_context.last_explore_path {
            if current_intent != &IntentType::Explore {
                suggestions.push(format!("可以分析一下 {} 的架构", path));
            }
        }

        // 如果之前有问题，可以继续追问
        if self.session_context.last_question.is_some() {
            if current_intent == &IntentType::Reason {
                suggestions.push("可以继续追问细节".to_string());
            }
        }

        // 基于对话轮次的建议
        if self.session_context.turn_count == 1 {
            suggestions.push("试试说'学习一下D:\\训练数据'".to_string());
        }

        suggestions
    }

    /// 执行探索意图
    fn execute_explore(&mut self, intent: &Intent) -> ExecutionResult {
        let path = intent.parameters.get("path");

        // 更新会话上下文
        if let Some(path) = path {
            self.session_context.last_explore_path = Some(path.clone());
            self.session_state.insert("last_explore_path".to_string(), path.clone());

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
                context_id: Some(format!("explore_{}", self.session_context.turn_count)),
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

    /// 执行推理意图
    fn execute_reason(&mut self, intent: &Intent) -> ExecutionResult {
        // 更新会话上下文
        self.session_context.last_question = Some(intent.original_text.clone());
        self.session_state.insert("last_question".to_string(), intent.original_text.clone());

        ExecutionResult {
            success: true,
            action: "reason".to_string(),
            summary: "正在推理分析...".to_string(),
            details: Some(format!(
                "问题：{}",
                intent.original_text
            )),
            duration_ms: 0,
            suggestions: vec![
                "可以继续追问细节".to_string(),
                "或者问'为什么这样推理'".to_string(),
            ],
            context_id: Some(format!("reason_{}", self.session_context.turn_count)),
        }
    }

    /// 执行创造意图
    fn execute_create(&mut self, intent: &Intent) -> ExecutionResult {
        ExecutionResult {
            success: true,
            action: "create".to_string(),
            summary: "正在构思创意...".to_string(),
            details: Some(format!(
                "创意方向：{}",
                intent.original_text
            )),
            duration_ms: 0,
            suggestions: vec![
                "可以指定更多约束条件".to_string(),
                "或者问'还有什么其他方案'".to_string(),
            ],
            context_id: Some(format!("create_{}", self.session_context.turn_count)),
        }
    }

    /// 执行回顾意图
    fn execute_review(&mut self, _intent: &Intent) -> ExecutionResult {
        ExecutionResult {
            success: true,
            action: "review".to_string(),
            summary: "正在回顾历史对话...".to_string(),
            details: Some("查找相关历史记录中...".to_string()),
            duration_ms: 0,
            suggestions: vec![
                "可以指定具体话题".to_string(),
            ],
            context_id: Some(format!("review_{}", self.session_context.turn_count)),
        }
    }

    /// 执行归纳意图
    fn execute_induct(&mut self, intent: &Intent) -> ExecutionResult {
        ExecutionResult {
            success: true,
            action: "induct".to_string(),
            summary: "正在寻找规律和模式...".to_string(),
            details: Some(format!(
                "归纳目标：{}",
                intent.original_text
            )),
            duration_ms: 0,
            suggestions: vec![
                "可以提供更多样本数据".to_string(),
                "或者问'为什么这个规律成立'".to_string(),
            ],
            context_id: Some(format!("induct_{}", self.session_context.turn_count)),
        }
    }

    /// 执行问候意图
    fn execute_greeting(&mut self, _intent: &Intent) -> ExecutionResult {
        // 使用 ResponseComposer 动态生成问候回复
        let summary = self.response_composer.generate_introduction();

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

    /// 执行状态查询意图
    fn execute_status(&mut self, _intent: &Intent) -> ExecutionResult {
        // 使用 ResponseComposer 动态生成状态回复
        let summary = self.response_composer.generate_status();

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

    /// 执行未知意图
    fn execute_unknown(&mut self, intent: &Intent) -> ExecutionResult {
        ExecutionResult {
            success: false,
            action: "unknown".to_string(),
            summary: "我不太确定你的意思，可以换个方式描述吗？".to_string(),
            details: Some(format!(
                "原始输入：{}",
                intent.original_text
            )),
            duration_ms: 0,
            suggestions: vec![
                "尝试说'学习一下[目录路径]'".to_string(),
                "或者'分析一下[问题]'".to_string(),
                "或者'设计一个[创意]'".to_string(),
            ],
            context_id: None,
        }
    }

    /// 获取执行历史
    pub fn history(&self) -> &[ExecutionResult] {
        &self.execution_history
    }

    /// 获取会话状态
    pub fn session_state(&self) -> &HashMap<String, String> {
        &self.session_state
    }

    /// 清空历史
    pub fn clear_history(&mut self) {
        self.execution_history.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_execute_explore() {
        let mut orchestrator = Orchestrator::new();
        let intent = Intent {
            intent_type: IntentType::Explore,
            confidence: 1.0,
            parameters: [("path".to_string(), "D:\\test".to_string())].into_iter().collect(),
            original_text: "学习D:\\test".to_string(),
            matched_rule_id: None,
            cogni_particles: Vec::new(),
            ambiguity: None,
        };

        let result = orchestrator.execute(&intent);
        assert!(result.success);
        assert_eq!(result.action, "explore");
    }

    #[test]
    fn test_execute_reason() {
        let mut orchestrator = Orchestrator::new();
        let intent = Intent {
            intent_type: IntentType::Reason,
            confidence: 1.0,
            parameters: HashMap::new(),
            original_text: "为什么天空是蓝的？".to_string(),
            matched_rule_id: None,
            cogni_particles: Vec::new(),
            ambiguity: None,
        };

        let result = orchestrator.execute(&intent);
        assert!(result.success);
        assert_eq!(result.action, "reason");
    }

    #[test]
    fn test_execute_status() {
        let mut orchestrator = Orchestrator::new();
        let intent = Intent {
            intent_type: IntentType::Status,
            confidence: 1.0,
            parameters: HashMap::new(),
            original_text: "你能做什么？".to_string(),
            matched_rule_id: None,
            cogni_particles: Vec::new(),
            ambiguity: None,
        };

        let result = orchestrator.execute(&intent);
        assert!(result.success);
        assert_eq!(result.action, "status");
    }

    #[test]
    fn test_execute_greeting() {
        let mut orchestrator = Orchestrator::new();
        let intent = Intent {
            intent_type: IntentType::Greeting,
            confidence: 1.0,
            parameters: HashMap::new(),
            original_text: "你好".to_string(),
            matched_rule_id: None,
            cogni_particles: Vec::new(),
            ambiguity: None,
        };

        let result = orchestrator.execute(&intent);
        assert!(result.success);
        assert_eq!(result.action, "greeting");
    }

    #[test]
    fn test_execute_induct() {
        let mut orchestrator = Orchestrator::new();
        let intent = Intent {
            intent_type: IntentType::Induct,
            confidence: 1.0,
            parameters: HashMap::new(),
            original_text: "找一下规律".to_string(),
            matched_rule_id: None,
            cogni_particles: Vec::new(),
            ambiguity: None,
        };

        let result = orchestrator.execute(&intent);
        assert!(result.success);
        assert_eq!(result.action, "induct");
    }
}
