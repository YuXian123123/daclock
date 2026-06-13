//! 对话状态机
//!
//! L6.1-3: 多轮对话状态机
//!
//! 实现对话状态的显式建模和状态转换，支持：
//! - 状态追踪：跟踪对话的当前状态和期望
//! - 状态转换：基于意图类型和上下文自动转换状态
//! - 上下文继承：新状态继承相关上下文信息
//! - 期望管理：设置和管理用户期望

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::intent_parser::IntentType;

/// 对话状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DialogueState {
    /// 初始状态，等待用户输入
    Idle,
    /// 探索状态，正在探索目录
    Exploring {
        /// 是否等待路径输入
        awaiting_path: bool,
    },
    /// 推理状态，正在分析问题
    Reasoning {
        /// 是否等待进一步的问题
        awaiting_followup: bool,
    },
    /// 归纳状态，正在寻找规律
    Inducting,
    /// 创造状态，正在构思创意
    Creating,
    /// 回顾状态，正在回顾历史
    Reviewing,
    /// 等待澄清，用户输入有歧义
    AwaitingClarification {
        /// 候选意图数量
        candidate_count: usize,
    },
    /// 完成状态，任务已完成
    Completed,
}

impl Default for DialogueState {
    fn default() -> Self {
        DialogueState::Idle
    }
}

impl std::fmt::Display for DialogueState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DialogueState::Idle => write!(f, "空闲"),
            DialogueState::Exploring { awaiting_path } => {
                if *awaiting_path {
                    write!(f, "等待路径")
                } else {
                    write!(f, "探索中")
                }
            }
            DialogueState::Reasoning { awaiting_followup } => {
                if *awaiting_followup {
                    write!(f, "等待追问")
                } else {
                    write!(f, "推理中")
                }
            }
            DialogueState::Inducting => write!(f, "归纳中"),
            DialogueState::Creating => write!(f, "创造中"),
            DialogueState::Reviewing => write!(f, "回顾中"),
            DialogueState::AwaitingClarification { candidate_count } => {
                write!(f, "等待澄清({}个候选)", candidate_count)
            }
            DialogueState::Completed => write!(f, "已完成"),
        }
    }
}

/// 状态转换条件
#[derive(Debug, Clone)]
pub enum TransitionCondition {
    /// 意图类型匹配
    IntentType(IntentType),
    /// 参数存在
    ParameterExists(String),
    /// 上下文存在
    ContextExists(String),
    /// 置信度高于阈值
    ConfidenceAbove(f32),
    /// 组合条件（AND）
    And(Vec<TransitionCondition>),
    /// 组合条件（OR）
    Or(Vec<TransitionCondition>),
}

/// 状态转换结果
#[derive(Debug, Clone)]
pub struct TransitionResult {
    /// 新状态
    pub new_state: DialogueState,
    /// 是否执行了转换
    pub transitioned: bool,
    /// 转换原因
    pub reason: String,
    /// 需要保存的上下文
    pub context_updates: HashMap<String, String>,
}

/// 对话状态机
pub struct DialogueStateMachine {
    /// 当前状态
    current_state: DialogueState,
    /// 状态历史（最近N个状态）
    state_history: Vec<DialogueState>,
    /// 上下文数据
    context: HashMap<String, String>,
    /// 最大历史长度
    max_history: usize,
    /// 对话轮次
    turn_count: u32,
    /// 最后一次意图类型
    last_intent_type: Option<IntentType>,
}

impl Default for DialogueStateMachine {
    fn default() -> Self {
        Self::new()
    }
}

impl DialogueStateMachine {
    /// 创建新的状态机
    pub fn new() -> Self {
        Self {
            current_state: DialogueState::Idle,
            state_history: Vec::new(),
            context: HashMap::new(),
            max_history: 10,
            turn_count: 0,
            last_intent_type: None,
        }
    }

    /// 获取当前状态
    pub fn current_state(&self) -> &DialogueState {
        &self.current_state
    }

    /// 获取上下文
    pub fn context(&self) -> &HashMap<String, String> {
        &self.context
    }

    /// 获取对话轮次
    pub fn turn_count(&self) -> u32 {
        self.turn_count
    }

    /// 获取最后一次意图类型
    pub fn last_intent_type(&self) -> Option<&IntentType> {
        self.last_intent_type.as_ref()
    }

    /// 处理意图并更新状态
    pub fn process_intent(
        &mut self,
        intent_type: &IntentType,
        parameters: &HashMap<String, String>,
        confidence: f32,
    ) -> TransitionResult {
        self.turn_count += 1;
        self.last_intent_type = Some(intent_type.clone());

        // 基于当前状态和意图类型决定转换
        let (new_state, reason, context_updates) = match (&self.current_state, intent_type) {
            // 从空闲状态转换
            (DialogueState::Idle, IntentType::Explore) => {
                let awaiting_path = !parameters.contains_key("path");
                let mut updates = HashMap::new();
                if let Some(path) = parameters.get("path") {
                    updates.insert("explore_path".to_string(), path.clone());
                }
                (DialogueState::Exploring { awaiting_path }, "用户发起探索".to_string(), updates)
            }
            (DialogueState::Idle, IntentType::Reason) => {
                let mut updates = HashMap::new();
                updates.insert("last_question".to_string(), "pending".to_string());
                (DialogueState::Reasoning { awaiting_followup: false }, "用户发起推理".to_string(), updates)
            }
            (DialogueState::Idle, IntentType::Induct) => {
                (DialogueState::Inducting, "用户发起归纳".to_string(), HashMap::new())
            }
            (DialogueState::Idle, IntentType::Create) => {
                (DialogueState::Creating, "用户发起创造".to_string(), HashMap::new())
            }
            (DialogueState::Idle, IntentType::Review) => {
                (DialogueState::Reviewing, "用户发起回顾".to_string(), HashMap::new())
            }
            (DialogueState::Idle, IntentType::Greeting) => {
                (DialogueState::Idle, "问候，保持空闲".to_string(), HashMap::new())
            }
            (DialogueState::Idle, IntentType::Status) => {
                (DialogueState::Idle, "状态查询，保持空闲".to_string(), HashMap::new())
            }
            (DialogueState::Idle, IntentType::Unknown) => {
                (DialogueState::Idle, "无法识别，保持空闲".to_string(), HashMap::new())
            }

            // 从探索状态转换
            (DialogueState::Exploring { .. }, IntentType::Explore) => {
                let awaiting_path = !parameters.contains_key("path");
                let mut updates = HashMap::new();
                if let Some(path) = parameters.get("path") {
                    updates.insert("explore_path".to_string(), path.clone());
                }
                (DialogueState::Exploring { awaiting_path }, "继续探索".to_string(), updates)
            }
            (DialogueState::Exploring { .. }, IntentType::Reason) => {
                let mut updates = HashMap::new();
                if let Some(path) = self.context.get("explore_path") {
                    updates.insert("reason_context_path".to_string(), path.clone());
                }
                (DialogueState::Reasoning { awaiting_followup: false }, "探索后推理".to_string(), updates)
            }
            (DialogueState::Exploring { awaiting_path: true }, IntentType::Unknown) => {
                // 可能是用户提供的路径
                let text = parameters.get("_text").cloned().unwrap_or_default();
                if !text.is_empty() && (text.contains(':') || text.contains('\\') || text.starts_with("./")) {
                    let mut updates = HashMap::new();
                    updates.insert("explore_path".to_string(), text);
                    (DialogueState::Exploring { awaiting_path: false }, "识别到路径".to_string(), updates)
                } else {
                    (DialogueState::Exploring { awaiting_path: true }, "等待路径输入".to_string(), HashMap::new())
                }
            }

            // 从推理状态转换
            (DialogueState::Reasoning { .. }, IntentType::Reason) => {
                (DialogueState::Reasoning { awaiting_followup: false }, "继续推理".to_string(), HashMap::new())
            }
            (DialogueState::Reasoning { .. }, IntentType::Explore) => {
                let awaiting_path = !parameters.contains_key("path");
                let mut updates = HashMap::new();
                if let Some(path) = parameters.get("path") {
                    updates.insert("explore_path".to_string(), path.clone());
                }
                (DialogueState::Exploring { awaiting_path }, "推理后探索".to_string(), updates)
            }

            // 从归纳状态转换
            (DialogueState::Inducting, IntentType::Induct) => {
                (DialogueState::Inducting, "继续归纳".to_string(), HashMap::new())
            }
            (DialogueState::Inducting, IntentType::Reason) => {
                (DialogueState::Reasoning { awaiting_followup: false }, "归纳后推理".to_string(), HashMap::new())
            }

            // 从创造状态转换
            (DialogueState::Creating, IntentType::Create) => {
                (DialogueState::Creating, "继续创造".to_string(), HashMap::new())
            }

            // 从回顾状态转换
            (DialogueState::Reviewing, IntentType::Review) => {
                (DialogueState::Reviewing, "继续回顾".to_string(), HashMap::new())
            }

            // 从等待澄清状态转换
            (DialogueState::AwaitingClarification { .. }, intent) => {
                // 用户澄清后，根据意图类型转换
                match intent {
                    IntentType::Explore => {
                        let awaiting_path = !parameters.contains_key("path");
                        (DialogueState::Exploring { awaiting_path }, "澄清后探索".to_string(), HashMap::new())
                    }
                    IntentType::Reason => {
                        (DialogueState::Reasoning { awaiting_followup: false }, "澄清后推理".to_string(), HashMap::new())
                    }
                    IntentType::Induct => {
                        (DialogueState::Inducting, "澄清后归纳".to_string(), HashMap::new())
                    }
                    IntentType::Create => {
                        (DialogueState::Creating, "澄清后创造".to_string(), HashMap::new())
                    }
                    IntentType::Review => {
                        (DialogueState::Reviewing, "澄清后回顾".to_string(), HashMap::new())
                    }
                    _ => {
                        (DialogueState::Idle, "澄清后返回空闲".to_string(), HashMap::new())
                    }
                }
            }

            // 从完成状态转换
            (DialogueState::Completed, intent) => {
                // 完成后可以开始新任务
                match intent {
                    IntentType::Explore => {
                        let awaiting_path = !parameters.contains_key("path");
                        (DialogueState::Exploring { awaiting_path }, "开始新探索".to_string(), HashMap::new())
                    }
                    IntentType::Reason => {
                        (DialogueState::Reasoning { awaiting_followup: false }, "开始新推理".to_string(), HashMap::new())
                    }
                    IntentType::Induct => {
                        (DialogueState::Inducting, "开始新归纳".to_string(), HashMap::new())
                    }
                    IntentType::Create => {
                        (DialogueState::Creating, "开始新创造".to_string(), HashMap::new())
                    }
                    IntentType::Review => {
                        (DialogueState::Reviewing, "开始新回顾".to_string(), HashMap::new())
                    }
                    _ => (DialogueState::Idle, "返回空闲".to_string(), HashMap::new()),
                }
            }

            // 默认处理：保持当前状态或返回空闲
            _ => {
                // 对于未明确处理的组合，根据意图类型决定新状态
                match intent_type {
                    IntentType::Explore => {
                        let awaiting_path = !parameters.contains_key("path");
                        let mut updates = HashMap::new();
                        if let Some(path) = parameters.get("path") {
                            updates.insert("explore_path".to_string(), path.clone());
                        }
                        (DialogueState::Exploring { awaiting_path }, "默认探索".to_string(), updates)
                    }
                    IntentType::Reason => {
                        (DialogueState::Reasoning { awaiting_followup: false }, "默认推理".to_string(), HashMap::new())
                    }
                    IntentType::Induct => {
                        (DialogueState::Inducting, "默认归纳".to_string(), HashMap::new())
                    }
                    IntentType::Create => {
                        (DialogueState::Creating, "默认创造".to_string(), HashMap::new())
                    }
                    IntentType::Review => {
                        (DialogueState::Reviewing, "默认回顾".to_string(), HashMap::new())
                    }
                    IntentType::Greeting | IntentType::Status => {
                        (DialogueState::Idle, "保持空闲".to_string(), HashMap::new())
                    }
                    IntentType::Unknown => {
                        (self.current_state, "无法识别，保持状态".to_string(), HashMap::new())
                    }
                }
            }
        };

        // 更新上下文
        for (key, value) in &context_updates {
            self.context.insert(key.clone(), value.clone());
        }

        // 判断是否需要转换
        let transitioned = new_state != self.current_state;

        // 保存历史
        if transitioned {
            self.state_history.push(self.current_state);
            if self.state_history.len() > self.max_history {
                self.state_history.remove(0);
            }
        }

        // 更新当前状态
        self.current_state = new_state;

        TransitionResult {
            new_state: self.current_state,
            transitioned,
            reason,
            context_updates,
        }
    }

    /// 设置歧义等待澄清状态
    pub fn set_awaiting_clarification(&mut self, candidate_count: usize) {
        self.state_history.push(self.current_state);
        if self.state_history.len() > self.max_history {
            self.state_history.remove(0);
        }
        self.current_state = DialogueState::AwaitingClarification { candidate_count };
    }

    /// 标记任务完成
    pub fn complete(&mut self) {
        self.state_history.push(self.current_state);
        if self.state_history.len() > self.max_history {
            self.state_history.remove(0);
        }
        self.current_state = DialogueState::Completed;
    }

    /// 重置到空闲状态
    pub fn reset(&mut self) {
        self.state_history.push(self.current_state);
        if self.state_history.len() > self.max_history {
            self.state_history.remove(0);
        }
        self.current_state = DialogueState::Idle;
        self.context.clear();
        self.turn_count = 0;
        self.last_intent_type = None;
    }

    /// 获取状态历史
    pub fn history(&self) -> &[DialogueState] {
        &self.state_history
    }

    /// 获取特定上下文值
    pub fn get_context(&self, key: &str) -> Option<&String> {
        self.context.get(key)
    }

    /// 设置上下文值
    pub fn set_context(&mut self, key: String, value: String) {
        self.context.insert(key, value);
    }

    /// 生成基于当前状态的提示
    pub fn generate_prompt(&self) -> String {
        match &self.current_state {
            DialogueState::Idle => "您可以输入任何指令，如'学习一下D:\\训练数据'或'为什么天空是蓝色的'".to_string(),
            DialogueState::Exploring { awaiting_path } => {
                if *awaiting_path {
                    "请提供要探索的目录路径".to_string()
                } else {
                    "正在探索中，您可以询问项目结构或分析架构".to_string()
                }
            }
            DialogueState::Reasoning { awaiting_followup } => {
                if *awaiting_followup {
                    "您可以继续追问或提供更多信息".to_string()
                } else {
                    "正在推理中，您可以继续提问".to_string()
                }
            }
            DialogueState::Inducting => "正在寻找规律，您可以提供更多样本数据".to_string(),
            DialogueState::Creating => "正在构思创意，您可以提供更多约束条件".to_string(),
            DialogueState::Reviewing => "正在回顾历史，您可以指定具体话题".to_string(),
            DialogueState::AwaitingClarification { candidate_count } => {
                format!("您的输入有{}种可能的解释，请澄清您的意图", candidate_count)
            }
            DialogueState::Completed => "任务已完成，您可以开始新的对话".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_machine_creation() {
        let sm = DialogueStateMachine::new();
        assert_eq!(sm.current_state(), &DialogueState::Idle);
        assert_eq!(sm.turn_count(), 0);
    }

    #[test]
    fn test_idle_to_exploring() {
        let mut sm = DialogueStateMachine::new();
        let mut params = HashMap::new();
        params.insert("path".to_string(), "D:\\test".to_string());

        let result = sm.process_intent(&IntentType::Explore, &params, 1.0);

        assert!(result.transitioned);
        assert!(matches!(result.new_state, DialogueState::Exploring { awaiting_path: false }));
        assert_eq!(sm.get_context("explore_path"), Some(&"D:\\test".to_string()));
    }

    #[test]
    fn test_idle_to_exploring_awaiting_path() {
        let mut sm = DialogueStateMachine::new();
        let params = HashMap::new();

        let result = sm.process_intent(&IntentType::Explore, &params, 1.0);

        assert!(result.transitioned);
        assert!(matches!(result.new_state, DialogueState::Exploring { awaiting_path: true }));
    }

    #[test]
    fn test_idle_to_reasoning() {
        let mut sm = DialogueStateMachine::new();
        let params = HashMap::new();

        let result = sm.process_intent(&IntentType::Reason, &params, 1.0);

        assert!(result.transitioned);
        assert!(matches!(result.new_state, DialogueState::Reasoning { awaiting_followup: false }));
    }

    #[test]
    fn test_exploring_to_reasoning() {
        let mut sm = DialogueStateMachine::new();
        let mut params = HashMap::new();
        params.insert("path".to_string(), "D:\\test".to_string());

        sm.process_intent(&IntentType::Explore, &params, 1.0);

        let result = sm.process_intent(&IntentType::Reason, &HashMap::new(), 1.0);

        assert!(result.transitioned);
        assert!(matches!(result.new_state, DialogueState::Reasoning { .. }));
        // 上下文应该继承探索路径
        assert_eq!(sm.get_context("reason_context_path"), Some(&"D:\\test".to_string()));
    }

    #[test]
    fn test_awaiting_clarification() {
        let mut sm = DialogueStateMachine::new();

        sm.set_awaiting_clarification(3);

        assert!(matches!(sm.current_state(), DialogueState::AwaitingClarification { candidate_count: 3 }));

        // 澄清后应该转换到正确的状态
        let result = sm.process_intent(&IntentType::Explore, &HashMap::new(), 1.0);
        assert!(matches!(result.new_state, DialogueState::Exploring { .. }));
    }

    #[test]
    fn test_complete_and_reset() {
        let mut sm = DialogueStateMachine::new();
        let mut params = HashMap::new();
        params.insert("path".to_string(), "D:\\test".to_string());

        sm.process_intent(&IntentType::Explore, &params, 1.0);
        sm.complete();

        assert_eq!(sm.current_state(), &DialogueState::Completed);

        sm.reset();

        assert_eq!(sm.current_state(), &DialogueState::Idle);
        assert_eq!(sm.turn_count(), 0);
    }

    #[test]
    fn test_turn_count_increment() {
        let mut sm = DialogueStateMachine::new();

        sm.process_intent(&IntentType::Greeting, &HashMap::new(), 1.0);
        assert_eq!(sm.turn_count(), 1);

        sm.process_intent(&IntentType::Status, &HashMap::new(), 1.0);
        assert_eq!(sm.turn_count(), 2);
    }

    #[test]
    fn test_state_history() {
        let mut sm = DialogueStateMachine::new();
        let mut params = HashMap::new();
        params.insert("path".to_string(), "D:\\test".to_string());

        sm.process_intent(&IntentType::Explore, &params, 1.0);
        sm.process_intent(&IntentType::Reason, &HashMap::new(), 1.0);
        sm.complete();

        let history = sm.history();
        assert!(history.contains(&DialogueState::Idle));
        assert!(history.contains(&DialogueState::Exploring { awaiting_path: false }));
        assert!(history.contains(&DialogueState::Reasoning { awaiting_followup: false }));
    }

    #[test]
    fn test_generate_prompt() {
        let sm = DialogueStateMachine::new();
        let prompt = sm.generate_prompt();
        assert!(prompt.contains("输入"));

        let mut sm2 = DialogueStateMachine::new();
        sm2.set_awaiting_clarification(3);
        let prompt2 = sm2.generate_prompt();
        assert!(prompt2.contains("澄清"));
    }

    #[test]
    fn test_state_display() {
        assert_eq!(format!("{}", DialogueState::Idle), "空闲");
        assert_eq!(format!("{}", DialogueState::Exploring { awaiting_path: true }), "等待路径");
        assert_eq!(format!("{}", DialogueState::Exploring { awaiting_path: false }), "探索中");
        assert_eq!(format!("{}", DialogueState::AwaitingClarification { candidate_count: 2 }), "等待澄清(2个候选)");
    }
}
