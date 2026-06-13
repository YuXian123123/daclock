//! 交互记忆系统
//!
//! L6.2 实现：记住用户偏好与历史对话，提供个性化服务。
//!
//! 核心功能：
//! 1. 记录对话历史
//! 2. 管理用户偏好
//! 3. 代词消解
//! 4. 个性化建议

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

use crate::web::intent_parser::IntentType;

// ==================== 用户偏好 ====================

/// 用户偏好
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPreference {
    /// 偏好键
    pub key: String,
    /// 偏好值
    pub value: String,
    /// 置信度
    pub confidence: f32,
    /// 最后更新时间
    pub last_updated: u64,
    /// 来源
    pub source: PreferenceSource,
}

/// 偏好来源
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PreferenceSource {
    /// 用户明确告知
    Explicit,
    /// 从行为推断
    Inferred,
    /// 默认值
    Default,
}

// ==================== 对话记忆 ====================

/// 对话记忆
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationMemory {
    /// 会话ID
    pub session_id: String,
    /// 对话时间戳
    pub timestamp: u64,
    /// 用户输入
    pub user_input: String,
    /// 系统响应摘要
    pub response_summary: String,
    /// 意图类型
    pub intent_type: IntentType,
    /// 关键实体
    pub key_entities: Vec<String>,
    /// 用户满意度
    pub satisfaction: Option<f32>,
}

// ==================== 会话记忆 ====================

/// 会话级记忆（短期）
#[derive(Debug, Clone)]
pub struct SessionMemory {
    /// 对话历史
    pub history: VecDeque<ConversationMemory>,
    /// 当前上下文
    pub current_context: HashMap<String, String>,
    /// 最后提到的实体
    pub last_mentioned_entities: Vec<String>,
}

impl Default for SessionMemory {
    fn default() -> Self {
        Self::new()
    }
}

impl SessionMemory {
    /// 创建新的会话记忆
    pub fn new() -> Self {
        Self {
            history: VecDeque::with_capacity(20),
            current_context: HashMap::new(),
            last_mentioned_entities: Vec::new(),
        }
    }

    /// 添加对话
    pub fn add(&mut self, memory: ConversationMemory) {
        // 更新最后提到的实体
        for entity in &memory.key_entities {
            if !self.last_mentioned_entities.contains(entity) {
                self.last_mentioned_entities.push(entity.clone());
            }
        }

        // 保持最近 10 个实体
        if self.last_mentioned_entities.len() > 10 {
            self.last_mentioned_entities.drain(0..self.last_mentioned_entities.len() - 10);
        }

        // 添加到历史
        self.history.push_back(memory);

        // 保持最近 20 轮对话
        if self.history.len() > 20 {
            self.history.pop_front();
        }
    }

    /// 代词消解
    pub fn resolve_pronoun(&self, pronoun: &str) -> Option<&String> {
        match pronoun {
            "它" | "这个" | "那个" | "这" | "那" => {
                self.last_mentioned_entities.last()
            }
            _ => None,
        }
    }

    /// 查找相关历史
    pub fn find_relevant(&self, query: &str) -> Vec<&ConversationMemory> {
        self.history
            .iter()
            .filter(|m| {
                m.user_input.contains(query)
                    || m.key_entities.iter().any(|e| query.contains(e))
            })
            .collect()
    }
}

// ==================== 用户画像 ====================

/// 用户画像
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    /// 用户ID
    pub user_id: String,
    /// 偏好列表
    pub preferences: HashMap<String, UserPreference>,
    /// 常用意图统计
    pub intent_frequency: HashMap<IntentType, u32>,
    /// 常用路径
    pub frequent_paths: Vec<String>,
    /// 创建时间
    pub created_at: u64,
    /// 最后活跃时间
    pub last_active: u64,
}

impl UserProfile {
    /// 创建新用户画像
    pub fn new(user_id: &str) -> Self {
        Self {
            user_id: user_id.to_string(),
            preferences: HashMap::new(),
            intent_frequency: HashMap::new(),
            frequent_paths: Vec::new(),
            created_at: current_timestamp(),
            last_active: current_timestamp(),
        }
    }
}

// ==================== 交互记忆管理器 ====================

/// 交互记忆管理器
pub struct InteractionMemory {
    /// 用户画像
    profile: UserProfile,
    /// 短期记忆（当前会话）
    short_term: SessionMemory,
}

impl InteractionMemory {
    /// 创建新的交互记忆
    pub fn new(user_id: &str) -> Self {
        Self {
            profile: UserProfile::new(user_id),
            short_term: SessionMemory::new(),
        }
    }

    /// 记录对话
    pub fn record_conversation(
        &mut self,
        input: &str,
        response: &str,
        intent: IntentType,
    ) {
        // 提取关键实体
        let entities = self.extract_entities(input);

        // 创建记忆条目
        let memory = ConversationMemory {
            session_id: self.profile.user_id.clone(),
            timestamp: current_timestamp(),
            user_input: input.to_string(),
            response_summary: summarize_response(response),
            intent_type: intent.clone(),
            key_entities: entities,
            satisfaction: None,
        };

        // 更新短期记忆
        self.short_term.add(memory);

        // 更新意图频率
        *self
            .profile
            .intent_frequency
            .entry(intent)
            .or_insert(0) += 1;

        // 更新最后活跃时间
        self.profile.last_active = current_timestamp();

        // 推断偏好
        self.infer_preferences(input);
    }

    /// 设置用户偏好
    pub fn set_preference(&mut self, key: &str, value: &str) {
        self.profile.preferences.insert(
            key.to_string(),
            UserPreference {
                key: key.to_string(),
                value: value.to_string(),
                confidence: 1.0,
                last_updated: current_timestamp(),
                source: PreferenceSource::Explicit,
            },
        );
    }

    /// 获取用户偏好
    pub fn get_preference(&self, key: &str) -> Option<&UserPreference> {
        self.profile.preferences.get(key)
    }

    /// 代词消解
    pub fn resolve_pronoun(&self, pronoun: &str) -> Option<&String> {
        self.short_term.resolve_pronoun(pronoun)
    }

    /// 获取最常使用的意图
    pub fn get_most_frequent_intent(&self) -> Option<(&IntentType, &u32)> {
        self.profile
            .intent_frequency
            .iter()
            .max_by_key(|(_, &count)| count)
    }

    /// 获取个性化建议
    pub fn get_personalized_suggestions(&self) -> Vec<String> {
        let mut suggestions = Vec::new();

        // 基于常用意图
        if let Some((most_common, count)) = self.get_most_frequent_intent() {
            if *count >= 3 {
                suggestions.push(format!(
                    "您经常进行{}操作，需要继续吗？",
                    intent_to_action(most_common)
                ));
            }
        }

        // 基于常用路径
        if !self.profile.frequent_paths.is_empty() {
            suggestions.push(format!(
                "上次探索的是{}，要继续吗？",
                self.profile.frequent_paths[0]
            ));
        }

        suggestions
    }

    /// 提取实体
    fn extract_entities(&self, input: &str) -> Vec<String> {
        let mut entities = Vec::new();

        // 提取路径
        for word in input.split_whitespace() {
            if (word.contains(':') && word.contains('\\'))
                || word.starts_with("./")
                || word.starts_with("~/")
            {
                entities.push(word.to_string());
            }
        }

        entities
    }

    /// 推断偏好
    fn infer_preferences(&mut self, input: &str) {
        // 提取路径并添加到常用路径
        for word in input.split_whitespace() {
            if (word.contains(':') && word.contains('\\'))
                || word.starts_with("./")
                || word.starts_with("~/")
            {
                if !self.profile.frequent_paths.contains(&word.to_string()) {
                    self.profile.frequent_paths.push(word.to_string());
                }
            }
        }
    }
}

// ==================== 辅助函数 ====================

/// 获取当前时间戳
fn current_timestamp() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// 摘要响应
fn summarize_response(response: &str) -> String {
    if response.len() > 100 {
        format!("{}...", &response[..100])
    } else {
        response.to_string()
    }
}

/// 意图转动作描述
fn intent_to_action(intent: &IntentType) -> &'static str {
    match intent {
        IntentType::Explore => "探索",
        IntentType::Reason => "推理分析",
        IntentType::Induct => "归纳总结",
        IntentType::Create => "创造",
        IntentType::Review => "回顾",
        IntentType::Status => "状态查询",
        IntentType::Greeting => "问候",
        IntentType::Unknown => "未知操作",
    }
}

// ==================== 测试 ====================

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试1: 记录对话并更新意图频率
    #[test]
    fn test_record_conversation_updates_frequency() {
        let mut memory = InteractionMemory::new("test_user");

        // 记录三次探索意图
        memory.record_conversation("探索 D:\\project", "好的", IntentType::Explore);
        memory.record_conversation("探索 D:\\code", "好的", IntentType::Explore);
        memory.record_conversation("为什么这样？", "因为...", IntentType::Reason);

        // 验证意图频率
        let freq = memory.profile.intent_frequency.get(&IntentType::Explore);
        assert!(freq.is_some());
        assert_eq!(*freq.unwrap(), 2);

        let freq = memory.profile.intent_frequency.get(&IntentType::Reason);
        assert!(freq.is_some());
        assert_eq!(*freq.unwrap(), 1);
    }

    /// 测试2: 设置和获取偏好
    #[test]
    fn test_set_and_get_preference() {
        let mut memory = InteractionMemory::new("test_user");

        memory.set_preference("verbosity", "concise");

        let pref = memory.get_preference("verbosity");
        assert!(pref.is_some());
        assert_eq!(pref.unwrap().value, "concise");
        assert_eq!(pref.unwrap().source, PreferenceSource::Explicit);
    }

    /// 测试3: 代词消解
    #[test]
    fn test_pronoun_resolution() {
        let mut memory = InteractionMemory::new("test_user");

        // 记录包含实体的对话
        memory.record_conversation(
            "分析 D:\\project",
            "正在分析...",
            IntentType::Explore,
        );

        // 消解代词
        let resolved = memory.resolve_pronoun("它");
        assert!(resolved.is_some());
        assert!(resolved.unwrap().contains("D:\\project"));
    }

    /// 测试4: 获取个性化建议
    #[test]
    fn test_personalized_suggestions() {
        let mut memory = InteractionMemory::new("test_user");

        // 记录多次相同意图
        for _ in 0..3 {
            memory.record_conversation("探索目录", "好的", IntentType::Explore);
        }

        let suggestions = memory.get_personalized_suggestions();
        assert!(!suggestions.is_empty());
        assert!(suggestions[0].contains("探索"));
    }

    /// 测试5: 会话记忆添加
    #[test]
    fn test_session_memory_add() {
        let mut session = SessionMemory::new();

        let memory = ConversationMemory {
            session_id: "test".to_string(),
            timestamp: 0,
            user_input: "测试输入".to_string(),
            response_summary: "测试响应".to_string(),
            intent_type: IntentType::Explore,
            key_entities: vec!["实体1".to_string()],
            satisfaction: None,
        };

        session.add(memory);

        assert_eq!(session.history.len(), 1);
        assert!(session.last_mentioned_entities.contains(&"实体1".to_string()));
    }

    /// 测试6: 会话记忆限制
    #[test]
    fn test_session_memory_limit() {
        let mut session = SessionMemory::new();

        // 添加 25 条记录
        for i in 0..25 {
            let memory = ConversationMemory {
                session_id: "test".to_string(),
                timestamp: i,
                user_input: format!("输入{}", i),
                response_summary: format!("响应{}", i),
                intent_type: IntentType::Explore,
                key_entities: vec![],
                satisfaction: None,
            };
            session.add(memory);
        }

        // 应该只保留 20 条
        assert_eq!(session.history.len(), 20);
    }
}
