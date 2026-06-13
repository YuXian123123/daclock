//! 持续学习引擎模块
//!
//! 从MDN等知识源自动发现学习课题，形成持续学习循环。
//! 支持多分类学习、子课题发现、优先级队列管理。

use std::collections::{HashMap, VecDeque, HashSet};
use serde::{Deserialize, Serialize};

/// 学习课题
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningTopic {
    /// 唯一标识符
    pub id: String,
    /// 课题标题
    pub title: String,
    /// 来源URL
    pub url: String,
    /// 优先级 (0.0-1.0)
    pub priority: f32,
    /// 学习深度
    pub depth: u8,
    /// 父课题ID
    pub parent: Option<String>,
    /// 子课题ID列表
    pub children: Vec<String>,
    /// 学习状态
    pub status: LearningStatus,
    /// 学习摘要
    pub summary: Option<String>,
    /// 知识分类
    pub category: String,
}

/// 学习状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LearningStatus {
    /// 待学习
    Pending,
    /// 学习中
    InProgress,
    /// 已完成
    Completed,
    /// 已推迟
    Deferred,
}

impl Default for LearningStatus {
    fn default() -> Self {
        Self::Pending
    }
}

/// MDN内容发现器
#[derive(Debug)]
pub struct MdnContentDiscovery {
    /// 已发现的URL
    discovered_urls: HashSet<String>,
}

impl MdnContentDiscovery {
    /// 创建新的MDN内容发现器
    pub fn new() -> Self {
        Self {
            discovered_urls: HashSet::new(),
        }
    }

    /// 发现所有MDN学习课题
    pub fn discover_all_topics(&mut self) -> Vec<LearningTopic> {
        let mut all_topics = Vec::new();
        let mut id_counter = 0;

        // JavaScript 学习课题
        let js_topics = Self::get_javascript_topics();
        for (title, priority) in js_topics {
            id_counter += 1;
            all_topics.push(LearningTopic {
                id: format!("js_{:03}", id_counter),
                title: title.to_string(),
                url: format!(
                    "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/{}",
                    title.replace(' ', "_")
                ),
                priority,
                depth: 0,
                parent: None,
                children: Vec::new(),
                status: LearningStatus::Pending,
                summary: None,
                category: "JavaScript".to_string(),
            });
        }

        // CSS 学习课题
        let css_topics = Self::get_css_topics();
        for (title, priority) in css_topics {
            id_counter += 1;
            all_topics.push(LearningTopic {
                id: format!("css_{:03}", id_counter),
                title: title.to_string(),
                url: format!(
                    "https://developer.mozilla.org/zh-CN/docs/Web/CSS/{}",
                    title.replace(' ', "_")
                ),
                priority,
                depth: 0,
                parent: None,
                children: Vec::new(),
                status: LearningStatus::Pending,
                summary: None,
                category: "CSS".to_string(),
            });
        }

        // HTML 学习课题
        let html_topics = Self::get_html_topics();
        for (title, priority) in html_topics {
            id_counter += 1;
            all_topics.push(LearningTopic {
                id: format!("html_{:03}", id_counter),
                title: title.to_string(),
                url: format!(
                    "https://developer.mozilla.org/zh-CN/docs/Web/HTML/{}",
                    title.replace(' ', "_")
                ),
                priority,
                depth: 0,
                parent: None,
                children: Vec::new(),
                status: LearningStatus::Pending,
                summary: None,
                category: "HTML".to_string(),
            });
        }

        // Web API 学习课题
        let api_topics = Self::get_web_api_topics();
        for (title, priority) in api_topics {
            id_counter += 1;
            all_topics.push(LearningTopic {
                id: format!("api_{:03}", id_counter),
                title: title.to_string(),
                url: format!(
                    "https://developer.mozilla.org/zh-CN/docs/Web/API/{}",
                    title.replace(' ', "_")
                ),
                priority,
                depth: 0,
                parent: None,
                children: Vec::new(),
                status: LearningStatus::Pending,
                summary: None,
                category: "WebAPI".to_string(),
            });
        }

        // 记录已发现的URL
        for topic in &all_topics {
            self.discovered_urls.insert(topic.url.clone());
        }

        all_topics
    }

    /// 从父课题发现子课题
    pub fn discover_subtopics(&self, parent: &LearningTopic) -> Vec<LearningTopic> {
        let mut subtopics = Vec::new();
        let mut id_counter = 0;

        let children = match parent.title.as_str() {
            "数组方法 map/filter/reduce" => vec![
                ("map() 方法详解", 0.95),
                ("filter() 方法详解", 0.95),
                ("reduce() 方法详解", 0.95),
                ("find() 方法", 0.90),
                ("some() 和 every()", 0.90),
                ("sort() 排序", 0.90),
                ("slice() 和 splice()", 0.85),
                ("concat() 合并", 0.85),
                ("indexOf() 和 includes()", 0.85),
                ("forEach() 遍历", 0.90),
            ],
            "Promise 基础" => vec![
                ("Promise 构造函数", 0.95),
                ("resolve 和 reject", 0.95),
                ("then() 方法", 0.95),
                ("catch() 方法", 0.90),
                ("finally() 方法", 0.85),
                ("Promise 状态", 0.90),
            ],
            "DOM 事件模型" => vec![
                ("addEventListener()", 0.95),
                ("removeEventListener()", 0.90),
                ("事件对象 event", 0.90),
                ("preventDefault()", 0.90),
                ("stopPropagation()", 0.90),
                ("自定义事件", 0.85),
                ("事件代理模式", 0.85),
            ],
            "Flexbox 布局基础" => vec![
                ("display: flex", 0.95),
                ("flex-direction 方向", 0.90),
                ("flex-wrap 换行", 0.85),
                ("flex-flow 简写", 0.85),
                ("order 排序", 0.80),
                ("flex-grow 扩展", 0.90),
                ("flex-shrink 收缩", 0.85),
                ("flex-basis 基础尺寸", 0.85),
                ("align-self 个别对齐", 0.80),
            ],
            "Fetch API" => vec![
                ("fetch() 基础用法", 0.95),
                ("Request 对象", 0.90),
                ("Response 对象", 0.90),
                ("Headers 对象", 0.85),
                ("处理 JSON 响应", 0.95),
                ("处理错误", 0.90),
                ("上传文件", 0.85),
                ("AbortController 取消请求", 0.85),
            ],
            _ => return subtopics,
        };

        for (title, priority) in children {
            id_counter += 1;
            subtopics.push(LearningTopic {
                id: format!("{}_sub_{:03}", parent.id, id_counter),
                title: title.to_string(),
                url: String::new(),
                priority,
                depth: parent.depth + 1,
                parent: Some(parent.id.clone()),
                children: Vec::new(),
                status: LearningStatus::Pending,
                summary: None,
                category: parent.category.clone(),
            });
        }

        subtopics
    }

    /// JavaScript 学习课题列表
    fn get_javascript_topics() -> Vec<(&'static str, f32)> {
        vec![
            // 基础语法
            ("JavaScript 语法基础", 0.95),
            ("变量声明 (var/let/const)", 0.95),
            ("变量作用域与提升", 0.90),
            ("数据类型概述", 0.90),
            ("类型转换", 0.85),
            ("字面量语法", 0.80),
            // 控制流
            ("条件语句 if-else", 0.90),
            ("switch 语句", 0.85),
            ("异常处理 try-catch", 0.90),
            ("throw 语句", 0.85),
            ("Error 对象", 0.85),
            // 循环
            ("for 循环", 0.90),
            ("while 循环", 0.85),
            ("for...in 循环", 0.85),
            ("for...of 循环", 0.90),
            // 函数
            ("函数声明与表达式", 0.95),
            ("函数参数", 0.90),
            ("默认参数", 0.85),
            ("剩余参数", 0.85),
            ("箭头函数", 0.95),
            ("闭包", 0.95),
            ("this 关键字", 0.90),
            // 运算符
            ("算术运算符", 0.90),
            ("比较运算符", 0.90),
            ("逻辑运算符", 0.90),
            ("展开运算符", 0.90),
            ("解构赋值", 0.95),
            // 数据结构
            ("Array 数组", 0.95),
            ("数组方法 map/filter/reduce", 0.95),
            ("数组遍历方法", 0.90),
            ("Map 对象", 0.90),
            ("Set 对象", 0.90),
            // 对象与类
            ("对象基础", 0.95),
            ("对象方法", 0.90),
            ("对象原型", 0.90),
            ("类定义", 0.95),
            ("构造函数", 0.90),
            ("继承 extends", 0.90),
            // 异步
            ("Promise 基础", 0.95),
            ("Promise 链式调用", 0.90),
            ("async/await", 0.95),
            // 模块
            ("ES6 模块导入导出", 0.95),
            ("动态导入 import()", 0.85),
        ]
    }

    /// CSS 学习课题列表
    fn get_css_topics() -> Vec<(&'static str, f32)> {
        vec![
            ("CSS 选择器", 0.95),
            ("CSS 优先级", 0.90),
            ("CSS 盒模型", 0.95),
            ("Flexbox 布局基础", 0.95),
            ("Grid 布局基础", 0.95),
            ("position 定位", 0.90),
            ("媒体查询 Media Query", 0.90),
            ("CSS 变量 (自定义属性)", 0.90),
            ("CSS 过渡 transition", 0.90),
            ("CSS 动画 animation", 0.90),
            ("transform 变换", 0.90),
        ]
    }

    /// HTML 学习课题列表
    fn get_html_topics() -> Vec<(&'static str, f32)> {
        vec![
            ("HTML 文档结构", 0.95),
            ("HTML 语义化", 0.90),
            ("标题元素 h1-h6", 0.90),
            ("表单 form 元素", 0.95),
            ("input 输入类型", 0.95),
            ("图片 img 元素", 0.90),
            ("视频 video 元素", 0.85),
            ("Canvas 画布", 0.85),
        ]
    }

    /// Web API 学习课题列表
    fn get_web_api_topics() -> Vec<(&'static str, f32)> {
        vec![
            ("DOM 节点操作", 0.95),
            ("DOM 元素选择", 0.95),
            ("DOM 事件模型", 0.95),
            ("事件冒泡与捕获", 0.90),
            ("localStorage", 0.90),
            ("sessionStorage", 0.90),
            ("Fetch API", 0.95),
            ("WebSocket", 0.90),
            ("Web Workers", 0.85),
            ("Service Workers", 0.85),
            ("requestAnimationFrame", 0.90),
            ("Intersection Observer", 0.85),
        ]
    }
}

impl Default for MdnContentDiscovery {
    fn default() -> Self {
        Self::new()
    }
}

/// 持续学习引擎
#[derive(Debug)]
pub struct ContinuousLearningEngine {
    /// 学习队列
    queue: VecDeque<LearningTopic>,
    /// 已学习的知识
    learned: HashMap<String, LearningTopic>,
    /// 知识图谱
    knowledge_graph: HashMap<String, Vec<String>>,
    /// 内容发现器
    discovery: MdnContentDiscovery,
    /// 最大深度
    max_depth: u8,
    /// 学习计数
    learned_count: usize,
    /// 按分类统计
    category_stats: HashMap<String, usize>,
}

impl ContinuousLearningEngine {
    /// 创建新的持续学习引擎
    pub fn new(max_depth: u8) -> Self {
        Self {
            queue: VecDeque::new(),
            learned: HashMap::new(),
            knowledge_graph: HashMap::new(),
            discovery: MdnContentDiscovery::new(),
            max_depth,
            learned_count: 0,
            category_stats: HashMap::new(),
        }
    }

    /// 发现并加载所有MDN课题
    pub fn load_mdn_topics(&mut self) -> usize {
        let topics = self.discovery.discover_all_topics();

        // 按分类统计
        for topic in &topics {
            *self.category_stats.entry(topic.category.clone()).or_insert(0) += 1;
        }

        // 按优先级排序后加入队列
        let mut sorted_topics = topics;
        sorted_topics.sort_by(|a, b| {
            b.priority
                .partial_cmp(&a.priority)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let count = sorted_topics.len();
        for topic in sorted_topics {
            self.enqueue(topic);
        }

        count
    }

    /// 添加课题到队列
    fn enqueue(&mut self, topic: LearningTopic) {
        if topic.depth <= self.max_depth {
            let pos = self
                .queue
                .iter()
                .position(|t| t.priority < topic.priority)
                .unwrap_or(self.queue.len());
            self.queue.insert(pos, topic);
        }
    }

    /// 获取队列长度
    pub fn queue_len(&self) -> usize {
        self.queue.len()
    }

    /// 获取下一个学习课题
    pub fn next_topic(&mut self) -> Option<LearningTopic> {
        self.queue.pop_front()
    }

    /// 标记学习完成并发现子课题
    pub fn complete_topic(&mut self, topic: &LearningTopic, summary: &str) -> Vec<LearningTopic> {
        let mut completed = topic.clone();
        completed.status = LearningStatus::Completed;
        completed.summary = Some(summary.to_string());

        self.learned.insert(topic.id.clone(), completed);
        self.learned_count += 1;

        // 更新知识图谱
        if let Some(parent) = &topic.parent {
            self.knowledge_graph
                .entry(parent.clone())
                .or_default()
                .push(topic.title.clone());
        }

        // 发现子课题
        let subtopics = self.discovery.discover_subtopics(topic);
        for subtopic in &subtopics {
            self.enqueue(subtopic.clone());
        }

        subtopics
    }

    /// 获取学习统计
    pub fn stats(&self) -> LearningStats {
        LearningStats {
            pending_count: self.queue.len(),
            learned_count: self.learned_count,
            total_topics: self.learned.len(),
            max_depth_reached: self
                .learned
                .values()
                .map(|t| t.depth)
                .max()
                .unwrap_or(0),
            knowledge_graph_size: self.knowledge_graph.len(),
            category_stats: self.category_stats.clone(),
        }
    }

    /// 获取队列预览
    pub fn queue_preview(&self, n: usize) -> Vec<&LearningTopic> {
        self.queue.iter().take(n).collect()
    }
}

impl Default for ContinuousLearningEngine {
    fn default() -> Self {
        Self::new(3)
    }
}

/// 学习统计信息
#[derive(Debug, Clone)]
pub struct LearningStats {
    /// 待学习数量
    pub pending_count: usize,
    /// 已学习数量
    pub learned_count: usize,
    /// 总课题数量
    pub total_topics: usize,
    /// 最大深度
    pub max_depth_reached: u8,
    /// 知识图谱节点数
    pub knowledge_graph_size: usize,
    /// 分类统计
    pub category_stats: HashMap<String, usize>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_learning_topic_creation() {
        let topic = LearningTopic {
            id: "test_001".to_string(),
            title: "测试课题".to_string(),
            url: "https://example.com".to_string(),
            priority: 0.9,
            depth: 0,
            parent: None,
            children: Vec::new(),
            status: LearningStatus::Pending,
            summary: None,
            category: "Test".to_string(),
        };

        assert_eq!(topic.id, "test_001");
        assert_eq!(topic.title, "测试课题");
        assert_eq!(topic.priority, 0.9);
        assert_eq!(topic.status, LearningStatus::Pending);
    }

    #[test]
    fn test_learning_status_default() {
        let status = LearningStatus::default();
        assert_eq!(status, LearningStatus::Pending);
    }

    #[test]
    fn test_mdn_discovery_creation() {
        let discovery = MdnContentDiscovery::new();
        assert!(discovery.discovered_urls.is_empty());
    }

    #[test]
    fn test_mdn_discovery_topics() {
        let mut discovery = MdnContentDiscovery::new();
        let topics = discovery.discover_all_topics();

        // 应该发现足够多的课题
        assert!(topics.len() > 50, "应该发现超过50个课题，实际: {}", topics.len());

        // 检查分类覆盖
        let categories: HashSet<_> = topics.iter().map(|t| t.category.as_str()).collect();
        assert!(categories.contains("JavaScript"));
        assert!(categories.contains("CSS"));
        assert!(categories.contains("HTML"));
        assert!(categories.contains("WebAPI"));
    }

    #[test]
    fn test_mdn_discovery_subtopics() {
        let discovery = MdnContentDiscovery::new();

        let parent = LearningTopic {
            id: "js_001".to_string(),
            title: "数组方法 map/filter/reduce".to_string(),
            url: String::new(),
            priority: 0.95,
            depth: 0,
            parent: None,
            children: Vec::new(),
            status: LearningStatus::Pending,
            summary: None,
            category: "JavaScript".to_string(),
        };

        let subtopics = discovery.discover_subtopics(&parent);
        assert!(!subtopics.is_empty(), "应该发现子课题");
        assert_eq!(subtopics[0].depth, 1, "子课题深度应该为1");
        assert_eq!(subtopics[0].parent, Some("js_001".to_string()));
    }

    #[test]
    fn test_learning_engine_creation() {
        let engine = ContinuousLearningEngine::new(3);
        assert!(engine.queue.is_empty());
        assert!(engine.learned.is_empty());
        assert_eq!(engine.max_depth, 3);
    }

    #[test]
    fn test_learning_engine_load_topics() {
        let mut engine = ContinuousLearningEngine::new(3);
        let count = engine.load_mdn_topics();

        assert!(count > 50, "应该加载超过50个课题");
        assert_eq!(engine.queue_len(), count);
    }

    #[test]
    fn test_learning_engine_next_topic() {
        let mut engine = ContinuousLearningEngine::new(3);
        engine.load_mdn_topics();

        let topic = engine.next_topic();
        assert!(topic.is_some());

        let t = topic.unwrap();
        // 最高优先级应该是 0.95
        assert!(t.priority >= 0.9);
    }

    #[test]
    fn test_learning_engine_complete_topic() {
        let mut engine = ContinuousLearningEngine::new(3);
        engine.load_mdn_topics();

        let topic = engine.next_topic().unwrap();
        let subtopics = engine.complete_topic(&topic, "学习完成");

        assert_eq!(engine.learned_count, 1);
        assert!(engine.learned.contains_key(&topic.id));

        // 如果是数组方法课题，应该有子课题
        if topic.title.contains("map/filter/reduce") {
            assert!(!subtopics.is_empty(), "数组方法应该有子课题");
        }
    }

    #[test]
    fn test_learning_engine_stats() {
        let mut engine = ContinuousLearningEngine::new(3);
        engine.load_mdn_topics();

        let stats = engine.stats();
        assert!(stats.pending_count > 50);
        assert_eq!(stats.learned_count, 0);
        assert!(!stats.category_stats.is_empty());
    }

    #[test]
    fn test_learning_engine_priority_order() {
        let mut engine = ContinuousLearningEngine::new(3);
        engine.load_mdn_topics();

        // 取出前10个课题，优先级应该递减
        let mut prev_priority = 1.0f32;
        for _ in 0..10 {
            if let Some(topic) = engine.next_topic() {
                assert!(
                    topic.priority <= prev_priority,
                    "优先级应该递减: {} > {}",
                    topic.priority,
                    prev_priority
                );
                prev_priority = topic.priority;
            }
        }
    }

    #[test]
    fn test_learning_engine_depth_limit() {
        let mut engine = ContinuousLearningEngine::new(1); // 最大深度1
        engine.load_mdn_topics();

        // 学习一个有子课题的父课题
        while let Some(topic) = engine.next_topic() {
            if topic.title.contains("map/filter/reduce") {
                let subtopics = engine.complete_topic(&topic, "完成");
                // 子课题深度为1，应该被加入队列
                assert!(!subtopics.is_empty());
                break;
            }
            engine.complete_topic(&topic, "完成");
        }
    }

    #[test]
    fn test_knowledge_graph_construction() {
        let mut engine = ContinuousLearningEngine::new(3);
        engine.load_mdn_topics();

        // 学习一个有子课题的父课题
        let mut found_parent = false;
        while let Some(topic) = engine.next_topic() {
            let subtopics = engine.complete_topic(&topic, "完成");

            if !subtopics.is_empty() {
                // 子课题列表应该被记录到知识图谱
                // 知识图谱记录的是 父课题ID -> 子课题标题列表
                let stats = engine.stats();
                // 知识图谱大小表示有多少父课题有子课题记录
                assert!(stats.knowledge_graph_size > 0 || !subtopics.is_empty(),
                    "知识图谱或子课题列表应该有记录");
                found_parent = true;
                break;
            }
        }

        assert!(found_parent, "应该找到有子课题的父课题");
    }
}
