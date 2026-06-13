//! 天才好奇心与疑问系统
//!
//! 天才自主产生好奇心和疑问，驱动研究循环。
//!
//! ## 核心流程
//! 1. 天才分析当前知识 → 发现矛盾/空白 → 产生疑问
//! 2. 疑问加入好奇心队列
//! 3. 天才选择问题进行研究（使用浏览器工具）
//! 4. 研究结果更新知识库
//! 5. 可能产生新疑问 → 循环

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

// ==================== 疑问类型 ====================

/// 疑问类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QuestionType {
    /// 知识空白：缺乏某个领域的知识
    KnowledgeGap {
        topic: String,
        context: String,
    },
    /// 矛盾检测：发现两条知识冲突
    Contradiction {
        fact_a: String,
        fact_b: String,
        conflict_reason: String,
    },
    /// 因果探索：想了解因果关系
    CausalInquiry {
        effect: String,
        unknown_cause: bool,
    },
    /// 用户触发：用户提出的问题
    UserTriggered {
        original_query: String,
    },
    /// 自主探索：天才主动想了解
    AutonomousExploration {
        domain: String,
        depth_target: u8,
    },
}

// ==================== 好奇心项 ====================

/// 好奇心项（待研究问题）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CuriosityItem {
    /// 唯一ID
    pub id: String,
    /// 问题类型
    pub question_type: QuestionType,
    /// 具体问题
    pub question: String,
    /// 好奇心强度 (0-10)
    pub intensity: f32,
    /// 来源天才
    pub source_genius: GeniusSource,
    /// 创建时间
    pub created_at: u64,
    /// 研究状态
    pub status: ResearchStatus,
    /// 研究结果摘要
    pub result_summary: Option<String>,
    /// 相关领域
    pub domains: Vec<String>,
}

/// 天才来源
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum GeniusSource {
    /// 黑塔（创新驱动）
    BlackTower,
    /// 螺丝咕姆（安全验证驱动）
    Screwllum,
    /// 拉蒂奥（优雅驱动）
    Latio,
    /// 用户触发
    User,
}

/// 研究状态
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ResearchStatus {
    /// 待研究
    Pending,
    /// 研究中
    InProgress,
    /// 已完成（满意）
    Completed,
    /// 已完成（部分解决）
    PartiallyResolved,
    /// 无法解决
    Unresolvable,
}

// ==================== 好奇心队列 ====================

/// 好奇心队列（全局单例）
pub struct CuriosityQueue {
    /// 待处理队列
    pending: VecDeque<CuriosityItem>,
    /// 已完成历史
    completed: Vec<CuriosityItem>,
    /// 当前正在研究
    current: Option<CuriosityItem>,
    /// 最大队列长度
    max_size: usize,
}

impl CuriosityQueue {
    /// 创建新队列
    pub fn new(max_size: usize) -> Self {
        Self {
            pending: VecDeque::with_capacity(max_size),
            completed: Vec::new(),
            current: None,
            max_size,
        }
    }

    /// 添加好奇心项
    pub fn push(&mut self, item: CuriosityItem) {
        // 检查是否已存在相似问题
        if self.pending.iter().any(|i| i.question == item.question) {
            return;
        }

        if self.pending.len() >= self.max_size {
            // 移除最低优先级的
            self.pending.pop_back();
        }

        // 按强度排序插入
        let pos = self.pending.iter()
            .position(|i| i.intensity < item.intensity)
            .unwrap_or(self.pending.len());

        self.pending.insert(pos, item);
    }

    /// 获取下一个待研究项
    pub fn pop(&mut self) -> Option<CuriosityItem> {
        self.pending.pop_front().map(|item| {
            self.current = Some(item.clone());
            item
        })
    }

    /// 标记当前项完成
    pub fn complete_current(&mut self, summary: &str, satisfied: bool) {
        if let Some(mut item) = self.current.take() {
            item.status = if satisfied {
                ResearchStatus::Completed
            } else {
                ResearchStatus::PartiallyResolved
            };
            item.result_summary = Some(summary.to_string());
            self.completed.push(item);
        }
    }

    /// 获取队列长度
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    /// 获取所有待处理项
    pub fn get_pending(&self) -> Vec<&CuriosityItem> {
        self.pending.iter().collect()
    }

    /// 获取已完成历史
    pub fn get_completed(&self) -> &[CuriosityItem] {
        &self.completed
    }

    /// 生成队列摘要
    pub fn summary(&self) -> CuriositySummary {
        CuriositySummary {
            pending_count: self.pending.len(),
            completed_count: self.completed.len(),
            current_question: self.current.as_ref().map(|c| c.question.clone()),
            highest_priority: self.pending.front().map(|i| (i.question.clone(), i.intensity)),
        }
    }
}

/// 队列摘要
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CuriositySummary {
    pub pending_count: usize,
    pub completed_count: usize,
    pub current_question: Option<String>,
    pub highest_priority: Option<(String, f32)>,
}

// ==================== 天才自主思考 ====================

/// 天才思考引擎
pub struct GeniusThinkingEngine {
    /// 好奇心队列
    queue: Arc<Mutex<CuriosityQueue>>,
}

impl GeniusThinkingEngine {
    /// 创建新引擎
    pub fn new(queue: Arc<Mutex<CuriosityQueue>>) -> Self {
        Self { queue }
    }

    /// 从知识空白产生疑问
    pub fn discover_knowledge_gap(&self, topic: &str, context: &str) -> CuriosityItem {
        CuriosityItem {
            id: generate_id(),
            question_type: QuestionType::KnowledgeGap {
                topic: topic.to_string(),
                context: context.to_string(),
            },
            question: format!("什么是{}？{}", topic, context),
            intensity: 6.0,
            source_genius: GeniusSource::BlackTower,
            created_at: current_timestamp(),
            status: ResearchStatus::Pending,
            result_summary: None,
            domains: vec![topic.to_string()],
        }
    }

    /// 从矛盾产生疑问
    pub fn discover_contradiction(&self, fact_a: &str, fact_b: &str, reason: &str) -> CuriosityItem {
        CuriosityItem {
            id: generate_id(),
            question_type: QuestionType::Contradiction {
                fact_a: fact_a.to_string(),
                fact_b: fact_b.to_string(),
                conflict_reason: reason.to_string(),
            },
            question: format!("为什么'{}'和'{}'矛盾？", fact_a, fact_b),
            intensity: 8.0, // 矛盾优先级高
            source_genius: GeniusSource::Screwllum,
            created_at: current_timestamp(),
            status: ResearchStatus::Pending,
            result_summary: None,
            domains: vec![],
        }
    }

    /// 用户触发问题
    pub fn user_question(&self, query: &str, intensity: f32) -> CuriosityItem {
        CuriosityItem {
            id: generate_id(),
            question_type: QuestionType::UserTriggered {
                original_query: query.to_string(),
            },
            question: query.to_string(),
            intensity,
            source_genius: GeniusSource::User,
            created_at: current_timestamp(),
            status: ResearchStatus::Pending,
            result_summary: None,
            domains: vec![],
        }
    }

    /// 自主探索新领域
    pub fn autonomous_exploration(&self, domain: &str, depth: u8) -> CuriosityItem {
        CuriosityItem {
            id: generate_id(),
            question_type: QuestionType::AutonomousExploration {
                domain: domain.to_string(),
                depth_target: depth,
            },
            question: format!("探索{}领域的核心概念", domain),
            intensity: 5.0,
            source_genius: GeniusSource::BlackTower,
            created_at: current_timestamp(),
            status: ResearchStatus::Pending,
            result_summary: None,
            domains: vec![domain.to_string()],
        }
    }

    /// 将疑问加入队列
    pub fn enqueue(&self, item: CuriosityItem) {
        let mut queue = self.queue.lock().unwrap();
        queue.push(item);
    }

    /// 获取下一个研究任务
    pub fn get_next_task(&self) -> Option<CuriosityItem> {
        let mut queue = self.queue.lock().unwrap();
        queue.pop()
    }

    /// 完成研究任务
    pub fn complete_task(&self, summary: &str, satisfied: bool) {
        let mut queue = self.queue.lock().unwrap();
        queue.complete_current(summary, satisfied);
    }

    /// 获取队列状态
    pub fn get_queue_status(&self) -> CuriositySummary {
        let queue = self.queue.lock().unwrap();
        queue.summary()
    }

    /// 分析文本产生疑问
    pub fn analyze_for_questions(&self, text: &str, existing_knowledge: &[String]) -> Vec<CuriosityItem> {
        let mut questions = Vec::new();

        // 检测潜在的知识空白
        let unknown_terms = self.detect_unknown_terms(text, existing_knowledge);
        for term in unknown_terms {
            questions.push(self.discover_knowledge_gap(&term, &format!("在分析'{}'时发现", text)));
        }

        // 检测潜在的矛盾
        let contradictions = self.detect_contradictions(text, existing_knowledge);
        for (a, b, reason) in contradictions {
            questions.push(self.discover_contradiction(&a, &b, &reason));
        }

        questions
    }

    /// 检测未知术语
    fn detect_unknown_terms(&self, text: &str, known: &[String]) -> Vec<String> {
        // 简单实现：提取看起来像专业术语的词
        let mut unknown = Vec::new();

        // 常见专业词汇模式
        let patterns = ["量子", "神经", "算法", "熵", "纠缠", "张量", "向量", "矩阵"];

        for pattern in patterns {
            if text.contains(pattern) && !known.iter().any(|k| k.contains(pattern)) {
                unknown.push(pattern.to_string());
            }
        }

        unknown
    }

    /// 检测矛盾
    fn detect_contradictions(&self, _text: &str, _known: &[String]) -> Vec<(String, String, String)> {
        // TODO: 实现矛盾检测逻辑
        Vec::new()
    }
}

// ==================== 辅助函数 ====================

fn generate_id() -> String {
    format!("q-{}", uuid::Uuid::new_v4().to_string()[..8].to_string())
}

fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

// ==================== 全局实例 ====================

use std::sync::OnceLock;

/// 全局好奇心队列
pub static GLOBAL_CURIOSITY_QUEUE: OnceLock<Arc<Mutex<CuriosityQueue>>> = OnceLock::new();

/// 全局思考引擎
pub static GLOBAL_THINKING_ENGINE: OnceLock<GeniusThinkingEngine> = OnceLock::new();

/// 获取全局好奇心队列
pub fn get_curiosity_queue() -> Arc<Mutex<CuriosityQueue>> {
    GLOBAL_CURIOSITY_QUEUE
        .get_or_init(|| Arc::new(Mutex::new(CuriosityQueue::new(100))))
        .clone()
}

/// 获取全局思考引擎
pub fn get_thinking_engine() -> &'static GeniusThinkingEngine {
    GLOBAL_THINKING_ENGINE.get_or_init(|| {
        GeniusThinkingEngine::new(get_curiosity_queue())
    })
}

// ==================== 测试 ====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_curiosity_queue_push() {
        let mut queue = CuriosityQueue::new(10);

        let item = CuriosityItem {
            id: "q-001".to_string(),
            question_type: QuestionType::KnowledgeGap {
                topic: "量子纠缠".to_string(),
                context: "用户询问".to_string(),
            },
            question: "什么是量子纠缠？".to_string(),
            intensity: 7.0,
            source_genius: GeniusSource::User,
            created_at: 0,
            status: ResearchStatus::Pending,
            result_summary: None,
            domains: vec![],
        };

        queue.push(item);
        assert_eq!(queue.pending_count(), 1);
    }

    #[test]
    fn test_curiosity_queue_priority() {
        let mut queue = CuriosityQueue::new(10);

        // 添加低优先级
        queue.push(CuriosityItem {
            id: "q-001".to_string(),
            question_type: QuestionType::KnowledgeGap { topic: "A".to_string(), context: "".to_string() },
            question: "问题A".to_string(),
            intensity: 5.0,
            source_genius: GeniusSource::User,
            created_at: 0,
            status: ResearchStatus::Pending,
            result_summary: None,
            domains: vec![],
        });

        // 添加高优先级
        queue.push(CuriosityItem {
            id: "q-002".to_string(),
            question_type: QuestionType::Contradiction {
                fact_a: "X".to_string(), fact_b: "Y".to_string(), conflict_reason: "".to_string()
            },
            question: "问题B".to_string(),
            intensity: 9.0,
            source_genius: GeniusSource::Screwllum,
            created_at: 0,
            status: ResearchStatus::Pending,
            result_summary: None,
            domains: vec![],
        });

        // 高优先级应该先出队
        let next = queue.pop().unwrap();
        assert_eq!(next.intensity, 9.0);
    }

    #[test]
    fn test_thinking_engine_create_question() {
        let queue = Arc::new(Mutex::new(CuriosityQueue::new(10)));
        let engine = GeniusThinkingEngine::new(queue.clone());

        let item = engine.discover_knowledge_gap("神经网络", "用户提到了这个词");
        assert!(item.question.contains("神经网络"));
        assert_eq!(item.source_genius, GeniusSource::BlackTower);

        engine.enqueue(item);
        assert_eq!(queue.lock().unwrap().pending_count(), 1);
    }

    #[test]
    fn test_contradiction_high_priority() {
        let queue = Arc::new(Mutex::new(CuriosityQueue::new(10)));
        let engine = GeniusThinkingEngine::new(queue.clone());

        let item = engine.discover_contradiction("光速恒定", "超光速存在", "物理定律冲突");
        assert!(item.intensity >= 8.0); // 矛盾优先级高
        assert_eq!(item.source_genius, GeniusSource::Screwllum);
    }
}
