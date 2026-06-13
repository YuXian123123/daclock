//! 大时钟持续学习循环
//!
//! 从MDN内容中自动发现更多学习课题，形成持续学习循环

use std::collections::{HashMap, VecDeque};

/// 学习课题
#[derive(Debug, Clone)]
pub struct LearningTopic {
    pub id: String,
    pub title: String,
    pub url: String,
    pub priority: f32,
    pub depth: u8,
    pub parent: Option<String>,
    pub children: Vec<String>,
    pub status: LearningStatus,
    pub summary: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LearningStatus {
    Pending,
    InProgress,
    Completed,
    Deferred,
}

/// 持续学习引擎
pub struct ContinuousLearningEngine {
    /// 学习队列
    queue: VecDeque<LearningTopic>,

    /// 已学习的知识
    learned: HashMap<String, LearningTopic>,

    /// 知识图谱（主题 -> 相关主题）
    knowledge_graph: HashMap<String, Vec<String>>,

    /// 当前深度
    current_depth: u8,

    /// 最大深度
    max_depth: u8,

    /// 学习计数
    learned_count: usize,
}

impl ContinuousLearningEngine {
    pub fn new(max_depth: u8) -> Self {
        Self {
            queue: VecDeque::new(),
            learned: HashMap::new(),
            knowledge_graph: HashMap::new(),
            current_depth: 0,
            max_depth,
            learned_count: 0,
        }
    }

    /// 从MDN内容中发现学习课题
    pub fn discover_from_mdn(&mut self, content: &str) -> Vec<LearningTopic> {
        let mut topics = Vec::new();

        // MDN JavaScript指南的主题结构
        let mdn_topics = vec![
            ("语法与数据类型", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Grammar_and_types", 0.9),
            ("控制流与错误处理", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Control_flow_and_error_handling", 0.85),
            ("循环与迭代", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Loops_and_iteration", 0.8),
            ("函数", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Functions", 0.9),
            ("表达式和运算符", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Expressions_and_Operators", 0.75),
            ("数字与字符串", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Numbers_and_strings", 0.7),
            ("日期与时间", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Representing_dates_times", 0.6),
            ("正则表达式", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Regular_Expressions", 0.7),
            ("索引集合", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Indexed_collections", 0.65),
            ("带键集合", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Keyed_collections", 0.65),
            ("处理对象", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Working_with_Objects", 0.8),
            ("使用类", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Using_Classes", 0.85),
            ("Promise", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Using_promises", 0.9),
            ("迭代器与生成器", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Iterators_and_Generators", 0.75),
            ("国际化", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Internationalization", 0.5),
            ("元编程", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Meta_programming", 0.6),
            ("JavaScript模块", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Modules", 0.85),
        ];

        for (title, url, priority) in mdn_topics {
            let topic = LearningTopic {
                id: format!("topic_{}", title.chars().take(4).collect::<String>()),
                title: title.to_string(),
                url: url.to_string(),
                priority,
                depth: 0,
                parent: None,
                children: Vec::new(),
                status: LearningStatus::Pending,
                summary: None,
            };
            topics.push(topic);
        }

        topics
    }

    /// 从已学内容中发现子课题
    pub fn discover_subtopics(&mut self, parent_title: &str, content: &str) -> Vec<LearningTopic> {
        let mut subtopics = Vec::new();

        // 根据父主题类型生成子课题
        match parent_title {
            "语法与数据类型" => {
                let children = vec![
                    ("变量声明 (var/let/const)", 0.95),
                    ("数据类型转换", 0.85),
                    ("字面量语法", 0.75),
                ];
                for (title, priority) in children {
                    subtopics.push(self.create_subtopic(title, parent_title, priority));
                }
            }
            "控制流与错误处理" => {
                let children = vec![
                    ("if-else 语句", 0.9),
                    ("switch 语句", 0.8),
                    ("try-catch 异常处理", 0.85),
                    ("throw 语句", 0.75),
                ];
                for (title, priority) in children {
                    subtopics.push(self.create_subtopic(title, parent_title, priority));
                }
            }
            "函数" => {
                let children = vec![
                    ("函数声明与表达式", 0.9),
                    ("箭头函数", 0.85),
                    ("闭包", 0.9),
                    ("this 关键字", 0.8),
                    ("默认参数", 0.7),
                    ("剩余参数", 0.7),
                ];
                for (title, priority) in children {
                    subtopics.push(self.create_subtopic(title, parent_title, priority));
                }
            }
            "Promise" => {
                let children = vec![
                    ("Promise 链式调用", 0.9),
                    ("Promise.all / Promise.race", 0.85),
                    ("async/await", 0.95),
                    ("错误处理最佳实践", 0.8),
                ];
                for (title, priority) in children {
                    subtopics.push(self.create_subtopic(title, parent_title, priority));
                }
            }
            _ => {}
        }

        subtopics
    }

    fn create_subtopic(&self, title: &str, parent: &str, priority: f32) -> LearningTopic {
        LearningTopic {
            id: format!("sub_{}", title.chars().take(6).collect::<String>()),
            title: title.to_string(),
            url: String::new(),
            priority,
            depth: self.current_depth + 1,
            parent: Some(parent.to_string()),
            children: Vec::new(),
            status: LearningStatus::Pending,
            summary: None,
        }
    }

    /// 添加课题到队列
    pub fn enqueue(&mut self, topic: LearningTopic) {
        if topic.depth <= self.max_depth {
            // 按优先级插入
            let pos = self.queue.iter()
                .position(|t| t.priority < topic.priority)
                .unwrap_or(self.queue.len());
            self.queue.insert(pos, topic);
        }
    }

    /// 批量添加课题
    pub fn enqueue_all(&mut self, topics: Vec<LearningTopic>) {
        for topic in topics {
            self.enqueue(topic);
        }
    }

    /// 获取下一个学习课题
    pub fn next_topic(&mut self) -> Option<LearningTopic> {
        self.queue.pop_front()
    }

    /// 标记学习完成
    pub fn complete_topic(&mut self, topic: &LearningTopic, summary: &str) {
        let mut completed = topic.clone();
        completed.status = LearningStatus::Completed;
        completed.summary = Some(summary.to_string());

        self.learned.insert(topic.id.clone(), completed);
        self.learned_count += 1;

        // 更新知识图谱
        if let Some(parent) = &topic.parent {
            self.knowledge_graph.entry(parent.clone())
                .or_default()
                .push(topic.title.clone());
        }
    }

    /// 获取学习统计
    pub fn stats(&self) -> LearningStats {
        LearningStats {
            pending_count: self.queue.len(),
            learned_count: self.learned_count,
            total_topics: self.learned.len(),
            max_depth_reached: self.learned.values().map(|t| t.depth).max().unwrap_or(0),
            knowledge_graph_size: self.knowledge_graph.len(),
        }
    }

    /// 获取待学习队列预览
    pub fn queue_preview(&self, n: usize) -> Vec<&LearningTopic> {
        self.queue.iter().take(n).collect()
    }
}

#[derive(Debug)]
pub struct LearningStats {
    pub pending_count: usize,
    pub learned_count: usize,
    pub total_topics: usize,
    pub max_depth_reached: u8,
    pub knowledge_graph_size: usize,
}

fn main() {
    println!("=== 大时钟持续学习循环 ===\n");

    let mut engine = ContinuousLearningEngine::new(3);

    // 1. 从MDN发现初始学习课题
    println!("【第一阶段：发现学习课题】");
    let initial_topics = engine.discover_from_mdn("JavaScript 指南");
    println!("发现 {} 个初始学习课题", initial_topics.len());

    engine.enqueue_all(initial_topics);
    println!("已加入学习队列\n");

    // 2. 显示待学习队列
    println!("【学习队列 (前10个)】");
    for (i, topic) in engine.queue_preview(10).iter().enumerate() {
        println!("  {}. {} (优先级: {:.2})", i + 1, topic.title, topic.priority);
    }
    println!();

    // 3. 模拟学习循环
    println!("【学习循环开始】");
    let mut round = 0;

    while let Some(mut topic) = engine.next_topic() {
        round += 1;
        topic.status = LearningStatus::InProgress;

        println!("\n--- 第 {} 轮学习 ---", round);
        println!("课题: {}", topic.title);
        println!("深度: {}", topic.depth);
        println!("优先级: {:.2}", topic.priority);

        // 模拟学习过程
        let summary = format!("已学习 {} 的核心概念", topic.title);

        // 发现子课题
        if topic.depth < 2 {
            let subtopics = engine.discover_subtopics(&topic.title, "");
            if !subtopics.is_empty() {
                println!("发现 {} 个子课题:", subtopics.len());
                for st in &subtopics {
                    println!("  + {}", st.title);
                }
                engine.enqueue_all(subtopics);
            }
        }

        // 完成学习
        engine.complete_topic(&topic, &summary);
        println!("✓ 完成: {}", summary);

        // 显示当前统计
        let stats = engine.stats();
        println!("队列剩余: {} | 已学习: {}", stats.pending_count, stats.learned_count);

        // 防止无限循环，这里限制轮次
        if round >= 15 {
            println!("\n达到学习轮次上限，暂停学习循环");
            break;
        }
    }

    // 4. 最终统计
    println!("\n=== 学习完成统计 ===");
    let stats = engine.stats();
    println!("待学习: {}", stats.pending_count);
    println!("已学习: {}", stats.learned_count);
    println!("最大深度: {}", stats.max_depth_reached);
    println!("知识图谱节点: {}", stats.knowledge_graph_size);

    println!("\n=== 持续学习循环结束 ===");
}
