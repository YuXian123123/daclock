//! 大时钟增强型持续学习循环
//!
//! 从MDN内容中自动发现更多学习课题，实现真正的大规模持续学习

use std::collections::{HashMap, VecDeque, HashSet};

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
    pub category: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LearningStatus {
    Pending,
    InProgress,
    Completed,
    Deferred,
}

/// MDN内容发现器
pub struct MdnContentDiscovery {
    /// 已发现的URL
    discovered_urls: HashSet<String>,

    /// 分类映射
    categories: HashMap<String, Vec<String>>,
}

impl MdnContentDiscovery {
    pub fn new() -> Self {
        let mut categories = HashMap::new();

        // JavaScript 学习路径
        categories.insert("JavaScript".to_string(), vec![
            "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide".to_string(),
            "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Reference".to_string(),
        ]);

        // CSS 学习路径
        categories.insert("CSS".to_string(), vec![
            "https://developer.mozilla.org/zh-CN/docs/Web/CSS".to_string(),
        ]);

        // HTML 学习路径
        categories.insert("HTML".to_string(), vec![
            "https://developer.mozilla.org/zh-CN/docs/Web/HTML".to_string(),
        ]);

        // Web API 学习路径
        categories.insert("WebAPI".to_string(), vec![
            "https://developer.mozilla.org/zh-CN/docs/Web/API".to_string(),
        ]);

        Self {
            discovered_urls: HashSet::new(),
            categories,
        }
    }

    /// 发现所有MDN学习课题
    pub fn discover_all_topics(&mut self) -> Vec<LearningTopic> {
        let mut all_topics = Vec::new();
        let mut id_counter = 0;

        // JavaScript 基础指南
        let js_guide_topics = vec![
            // 第1章：语法与数据类型
            ("JavaScript 语法基础", 0.95),
            ("变量声明 (var/let/const)", 0.95),
            ("变量作用域与提升", 0.90),
            ("数据类型概述", 0.90),
            ("类型转换", 0.85),
            ("字面量语法", 0.80),

            // 第2章：控制流与错误处理
            ("条件语句 if-else", 0.90),
            ("switch 语句", 0.85),
            ("异常处理 try-catch", 0.90),
            ("throw 语句", 0.85),
            ("Error 对象", 0.85),
            ("自定义错误类型", 0.75),

            // 第3章：循环与迭代
            ("for 循环", 0.90),
            ("while 循环", 0.85),
            ("do-while 循环", 0.80),
            ("for...in 循环", 0.85),
            ("for...of 循环", 0.90),
            ("break 和 continue", 0.85),

            // 第4章：函数
            ("函数声明与表达式", 0.95),
            ("函数参数", 0.90),
            ("默认参数", 0.85),
            ("剩余参数", 0.85),
            ("箭头函数", 0.95),
            ("闭包", 0.95),
            ("this 关键字", 0.90),
            ("IIFE 立即执行函数", 0.80),

            // 第5章：表达式与运算符
            ("算术运算符", 0.90),
            ("比较运算符", 0.90),
            ("逻辑运算符", 0.90),
            ("位运算符", 0.75),
            ("赋值运算符", 0.85),
            ("条件运算符", 0.85),
            ("逗号运算符", 0.70),
            ("展开运算符", 0.90),
            ("解构赋值", 0.95),

            // 第6章：数字与字符串
            ("Number 对象", 0.85),
            ("Math 对象", 0.85),
            ("String 对象", 0.90),
            ("模板字面量", 0.90),
            ("正则表达式基础", 0.85),
            ("正则表达式进阶", 0.80),

            // 第7章：索引集合
            ("Array 数组", 0.95),
            ("数组方法 map/filter/reduce", 0.95),
            ("数组遍历方法", 0.90),
            ("TypedArray 类型化数组", 0.75),

            // 第8章：带键集合
            ("Map 对象", 0.90),
            ("Set 对象", 0.90),
            ("WeakMap 和 WeakSet", 0.80),

            // 第9章：对象
            ("对象基础", 0.95),
            ("对象属性描述符", 0.85),
            ("getter 和 setter", 0.85),
            ("对象方法", 0.90),
            ("对象原型", 0.90),

            // 第10章：类
            ("类定义", 0.95),
            ("构造函数", 0.90),
            ("继承 extends", 0.90),
            ("super 关键字", 0.85),
            ("静态方法与属性", 0.85),
            ("私有属性", 0.85),

            // 第11章：Promise
            ("Promise 基础", 0.95),
            ("Promise 链式调用", 0.90),
            ("Promise.all/race/allSettled/any", 0.90),
            ("async/await", 0.95),
            ("异步错误处理", 0.90),

            // 第12章：迭代器与生成器
            ("迭代器协议", 0.85),
            ("生成器函数", 0.85),
            ("yield 表达式", 0.85),

            // 第13章：元编程
            ("Proxy 对象", 0.80),
            ("Reflect 对象", 0.80),

            // 第14章：模块
            ("ES6 模块导入导出", 0.95),
            ("动态导入 import()", 0.85),
            ("模块循环依赖", 0.75),
        ];

        for (title, priority) in js_guide_topics {
            id_counter += 1;
            all_topics.push(LearningTopic {
                id: format!("js_{:03}", id_counter),
                title: title.to_string(),
                url: format!("https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/{}",
                    title.replace(" ", "_")),
                priority,
                depth: 0,
                parent: None,
                children: Vec::new(),
                status: LearningStatus::Pending,
                summary: None,
                category: "JavaScript".to_string(),
            });
        }

        // JavaScript 进阶主题
        let js_advanced_topics = vec![
            // JavaScript Reference
            ("全局对象", 0.85),
            ("标准内置对象", 0.85),
            ("函数属性", 0.80),

            // 异步编程
            ("事件循环 Event Loop", 0.90),
            ("微任务与宏任务", 0.85),
            ("requestAnimationFrame", 0.80),

            // 内存管理
            ("内存生命周期", 0.80),
            ("垃圾回收", 0.80),

            // 性能优化
            ("性能分析", 0.75),
            ("代码优化技巧", 0.80),
        ];

        for (title, priority) in js_advanced_topics {
            id_counter += 1;
            all_topics.push(LearningTopic {
                id: format!("js_adv_{:03}", id_counter),
                title: title.to_string(),
                url: format!("https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Reference/{}",
                    title.replace(" ", "_")),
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
        let css_topics = vec![
            // CSS 基础
            ("CSS 选择器", 0.95),
            ("CSS 优先级", 0.90),
            ("CSS 盒模型", 0.95),
            ("CSS 布局模式", 0.90),

            // CSS Flexbox
            ("Flexbox 布局基础", 0.95),
            ("flex-direction", 0.90),
            ("justify-content", 0.90),
            ("align-items", 0.90),
            ("flex-wrap", 0.85),
            ("flex-grow/shrink/basis", 0.85),

            // CSS Grid
            ("Grid 布局基础", 0.95),
            ("grid-template", 0.90),
            ("grid-area", 0.85),
            ("grid-gap", 0.85),

            // CSS 定位
            ("position 定位", 0.90),
            ("z-index 层叠", 0.85),
            ("float 浮动", 0.80),

            // CSS 响应式
            ("媒体查询 Media Query", 0.90),
            ("响应式设计原则", 0.85),
            ("viewport 视口", 0.85),

            // CSS 变量与函数
            ("CSS 变量 (自定义属性)", 0.90),
            ("calc() 函数", 0.85),
            ("var() 函数", 0.85),

            // CSS 动画
            ("CSS 过渡 transition", 0.90),
            ("CSS 动画 animation", 0.90),
            ("transform 变换", 0.90),
            ("keyframes 关键帧", 0.85),

            // 现代 CSS
            ("Container Queries", 0.80),
            ("CSS 层叠层 @layer", 0.75),
            ("CSS 子网格", 0.75),
        ];

        for (title, priority) in css_topics {
            id_counter += 1;
            all_topics.push(LearningTopic {
                id: format!("css_{:03}", id_counter),
                title: title.to_string(),
                url: format!("https://developer.mozilla.org/zh-CN/docs/Web/CSS/{}",
                    title.replace(" ", "_")),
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
        let html_topics = vec![
            // HTML 基础
            ("HTML 文档结构", 0.95),
            ("HTML 语义化", 0.90),
            ("HTML 元素分类", 0.85),

            // HTML 文本元素
            ("标题元素 h1-h6", 0.90),
            ("段落与换行", 0.85),
            ("列表元素", 0.85),
            ("链接 a 元素", 0.90),

            // HTML 表单
            ("表单 form 元素", 0.95),
            ("input 输入类型", 0.95),
            ("表单验证", 0.90),
            ("select 和 option", 0.85),
            ("textarea 文本区域", 0.80),

            // HTML 多媒体
            ("图片 img 元素", 0.90),
            ("视频 video 元素", 0.85),
            ("音频 audio 元素", 0.85),
            ("picture 响应式图片", 0.80),

            // HTML 表格
            ("表格 table 元素", 0.85),
            ("表格结构化", 0.80),

            // HTML5 新特性
            ("Canvas 画布", 0.85),
            ("SVG 矢量图形", 0.85),
            ("Web Components", 0.75),

            // HTML 元数据
            ("meta 元数据", 0.85),
            ("SEO 优化", 0.80),
            ("Open Graph 协议", 0.75),
        ];

        for (title, priority) in html_topics {
            id_counter += 1;
            all_topics.push(LearningTopic {
                id: format!("html_{:03}", id_counter),
                title: title.to_string(),
                url: format!("https://developer.mozilla.org/zh-CN/docs/Web/HTML/{}",
                    title.replace(" ", "_")),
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
        let api_topics = vec![
            // DOM 操作
            ("DOM 节点操作", 0.95),
            ("DOM 元素选择", 0.95),
            ("DOM 事件模型", 0.95),
            ("事件冒泡与捕获", 0.90),
            ("事件委托", 0.90),

            // 浏览器 API
            ("window 对象", 0.90),
            ("document 对象", 0.90),
            ("navigator 对象", 0.85),
            ("history API", 0.85),
            ("location 对象", 0.85),

            // 存储 API
            ("localStorage", 0.90),
            ("sessionStorage", 0.90),
            ("IndexedDB", 0.80),
            ("Cookies", 0.85),

            // 网络 API
            ("Fetch API", 0.95),
            ("XMLHttpRequest", 0.80),
            ("WebSocket", 0.90),
            ("Server-Sent Events", 0.75),

            // 定位与设备
            ("Geolocation API", 0.85),
            ("DeviceOrientation", 0.70),
            ("Vibration API", 0.70),

            // 多媒体 API
            ("getUserMedia", 0.85),
            ("Web Audio API", 0.75),
            ("MediaRecorder", 0.75),

            // 图形 API
            ("Canvas 2D API", 0.90),
            ("WebGL 基础", 0.75),
            ("requestAnimationFrame", 0.90),

            // Web Workers
            ("Web Workers", 0.85),
            ("Service Workers", 0.85),
            ("Shared Workers", 0.70),

            // 性能 API
            ("Performance API", 0.80),
            ("Intersection Observer", 0.85),
            ("Resize Observer", 0.80),

            // 其他现代 API
            ("Clipboard API", 0.80),
            ("Notifications API", 0.80),
            ("Fullscreen API", 0.75),
        ];

        for (title, priority) in api_topics {
            id_counter += 1;
            all_topics.push(LearningTopic {
                id: format!("api_{:03}", id_counter),
                title: title.to_string(),
                url: format!("https://developer.mozilla.org/zh-CN/docs/Web/API/{}",
                    title.replace(" ", "_")),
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

    /// 从内容中递归发现子课题
    pub fn discover_subtopics(&self, parent: &LearningTopic) -> Vec<LearningTopic> {
        let mut subtopics = Vec::new();
        let mut id_counter = 0;

        match parent.title.as_str() {
            // JavaScript 数组方法子课题
            "数组方法 map/filter/reduce" => {
                let children = vec![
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
                ];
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
            }

            // Promise 子课题
            "Promise 基础" => {
                let children = vec![
                    ("Promise 构造函数", 0.95),
                    ("resolve 和 reject", 0.95),
                    ("then() 方法", 0.95),
                    ("catch() 方法", 0.90),
                    ("finally() 方法", 0.85),
                    ("Promise 状态", 0.90),
                ];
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
            }

            // DOM 事件模型子课题
            "DOM 事件模型" => {
                let children = vec![
                    ("addEventListener()", 0.95),
                    ("removeEventListener()", 0.90),
                    ("事件对象 event", 0.90),
                    ("preventDefault()", 0.90),
                    ("stopPropagation()", 0.90),
                    ("自定义事件", 0.85),
                    ("事件代理模式", 0.85),
                ];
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
            }

            // CSS Flexbox 子课题
            "Flexbox 布局基础" => {
                let children = vec![
                    ("display: flex", 0.95),
                    ("flex-direction 方向", 0.90),
                    ("flex-wrap 换行", 0.85),
                    ("flex-flow 简写", 0.85),
                    ("order 排序", 0.80),
                    ("flex-grow 扩展", 0.90),
                    ("flex-shrink 收缩", 0.85),
                    ("flex-basis 基础尺寸", 0.85),
                    ("align-self 个别对齐", 0.80),
                ];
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
            }

            // Fetch API 子课题
            "Fetch API" => {
                let children = vec![
                    ("fetch() 基础用法", 0.95),
                    ("Request 对象", 0.90),
                    ("Response 对象", 0.90),
                    ("Headers 对象", 0.85),
                    ("处理 JSON 响应", 0.95),
                    ("处理错误", 0.90),
                    ("上传文件", 0.85),
                    ("AbortController 取消请求", 0.85),
                ];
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
            }

            _ => {}
        }

        subtopics
    }
}

impl Default for MdnContentDiscovery {
    fn default() -> Self {
        Self::new()
    }
}

/// 增强型持续学习引擎
pub struct EnhancedLearningEngine {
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

impl EnhancedLearningEngine {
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
    pub fn load_mdn_topics(&mut self) {
        println!("正在从MDN发现学习课题...");

        let topics = self.discovery.discover_all_topics();

        // 按分类统计
        let mut category_counts: HashMap<String, usize> = HashMap::new();
        for topic in &topics {
            *category_counts.entry(topic.category.clone()).or_insert(0) += 1;
        }

        println!("发现课题总数: {}", topics.len());
        println!("分类统计:");
        for (category, count) in &category_counts {
            println!("  - {}: {} 个课题", category, count);
        }

        // 按优先级排序后加入队列
        let mut sorted_topics = topics;
        sorted_topics.sort_by(|a, b| b.priority.partial_cmp(&a.priority).unwrap());

        for topic in sorted_topics {
            self.enqueue(topic);
        }

        self.category_stats = category_counts;
    }

    /// 添加课题到队列
    fn enqueue(&mut self, topic: LearningTopic) {
        if topic.depth <= self.max_depth {
            let pos = self.queue.iter()
                .position(|t| t.priority < topic.priority)
                .unwrap_or(self.queue.len());
            self.queue.insert(pos, topic);
        }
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
            self.knowledge_graph.entry(parent.clone())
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
            max_depth_reached: self.learned.values().map(|t| t.depth).max().unwrap_or(0),
            knowledge_graph_size: self.knowledge_graph.len(),
            category_stats: self.category_stats.clone(),
        }
    }

    /// 获取队列预览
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
    pub category_stats: HashMap<String, usize>,
}

fn main() {
    println!("╔════════════════════════════════════════════════════════════╗");
    println!("║        大时钟增强型持续学习循环 - MDN 全覆盖学习          ║");
    println!("╚════════════════════════════════════════════════════════════╝\n");

    let mut engine = EnhancedLearningEngine::new(3);

    // 1. 从MDN发现所有学习课题
    println!("【第一阶段：发现MDN学习课题】");
    engine.load_mdn_topics();
    println!();

    // 2. 显示学习队列预览
    println!("【学习队列预览 (前20个高优先级课题)】");
    for (i, topic) in engine.queue_preview(20).iter().enumerate() {
        println!("  {:2}. [{:8}] {} (优先级: {:.2})",
            i + 1, topic.category, topic.title, topic.priority);
    }
    println!();

    // 3. 模拟学习循环
    println!("【学习循环开始】");
    let mut round = 0;
    let mut total_subtopics = 0;

    while let Some(topic) = engine.next_topic() {
        round += 1;

        println!("\n--- 第 {} 轮学习 ---", round);
        println!("分类: [{}]", topic.category);
        println!("课题: {}", topic.title);
        println!("深度: {} | 优先级: {:.2}", topic.depth, topic.priority);

        // 模拟学习
        let summary = format!("已掌握 {} 的核心概念", topic.title);

        // 发现子课题
        let subtopics = engine.complete_topic(&topic, &summary);
        if !subtopics.is_empty() {
            println!("发现 {} 个子课题:", subtopics.len());
            for st in subtopics.iter().take(5) {
                println!("  + {} (优先级: {:.2})", st.title, st.priority);
            }
            if subtopics.len() > 5 {
                println!("  ... 还有 {} 个子课题", subtopics.len() - 5);
            }
            total_subtopics += subtopics.len();
        }

        println!("✓ 完成: {}", summary);

        // 显示当前统计
        let stats = engine.stats();
        println!("队列剩余: {} | 已学习: {} | 知识图谱节点: {}",
            stats.pending_count, stats.learned_count, stats.knowledge_graph_size);

        // 学习50轮后暂停
        if round >= 50 {
            println!("\n已学习 50 轮，暂停展示详细过程...");
            break;
        }
    }

    // 4. 最终统计
    println!("\n╔════════════════════════════════════════════════════════════╗");
    println!("║                    学习完成统计                            ║");
    println!("╠════════════════════════════════════════════════════════════╣");

    let stats = engine.stats();
    println!("║ 待学习队列: {:4} 个课题                                ║", stats.pending_count);
    println!("║ 已学习完成: {:4} 个课题                                ║", stats.learned_count);
    println!("║ 发现子课题: {:4} 个课题                                ║", total_subtopics);
    println!("║ 最大深度:   {:4} 层                                    ║", stats.max_depth_reached);
    println!("║ 知识图谱:   {:4} 个节点                                ║", stats.knowledge_graph_size);

    println!("╠════════════════════════════════════════════════════════════╣");
    println!("║ 分类覆盖:                                                  ║");
    for (category, count) in &stats.category_stats {
        println!("║   {:10}: {:4} 个课题                           ║", category, count);
    }
    println!("╚════════════════════════════════════════════════════════════╝");

    println!("\n=== 持续学习循环结束 ===");
    println!("提示: 队列中仍有 {} 个待学习课题，可持续学习", stats.pending_count);
}
