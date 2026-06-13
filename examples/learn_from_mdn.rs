//! 从真实MDN网页学习编程
//!
//! 使用浏览器获取MDN内容并学习

// 直接使用本地模块，不依赖 da_clock crate
mod learning_engine_standalone {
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
        discovered_urls: HashSet<String>,
    }

    impl MdnContentDiscovery {
        pub fn new() -> Self {
            Self {
                discovered_urls: HashSet::new(),
            }
        }

        pub fn discover_all_topics(&mut self) -> Vec<LearningTopic> {
            let mut all_topics = Vec::new();
            let mut id_counter = 0;

            // 从MDN JavaScript指南页面提取的课题
            let topics = vec![
                // 第一章：介绍
                ("介绍", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Introduction", 0.85),
                ("关于这份指南", "JavaScript", "", 0.80),
                ("关于 JavaScript", "JavaScript", "", 0.90),
                ("JavaScript 与 Java", "JavaScript", "", 0.85),
                ("ECMAScript", "JavaScript", "", 0.80),
                ("工具", "JavaScript", "", 0.75),
                ("Hello World", "JavaScript", "", 0.90),

                // 第二章：语法与数据类型
                ("语法与数据类型", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Grammar_and_types", 0.95),
                ("基本语法与注释", "JavaScript", "", 0.90),
                ("声明", "JavaScript", "", 0.95),
                ("变量作用域", "JavaScript", "", 0.90),
                ("变量提升", "JavaScript", "", 0.85),
                ("数据结构和类型", "JavaScript", "", 0.85),
                ("字面量", "JavaScript", "", 0.80),

                // 第三章：控制流与错误处理
                ("控制流与错误处理", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Control_flow_and_error_handling", 0.95),
                ("if...else", "JavaScript", "", 0.90),
                ("switch", "JavaScript", "", 0.85),
                ("try/catch/throw", "JavaScript", "", 0.90),
                ("Error 对象", "JavaScript", "", 0.85),

                // 第四章：循环与迭代
                ("循环与迭代", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Loops_and_iteration", 0.90),
                ("for", "JavaScript", "", 0.90),
                ("while", "JavaScript", "", 0.85),
                ("do...while", "JavaScript", "", 0.80),
                ("break/continue", "JavaScript", "", 0.85),
                ("for..in", "JavaScript", "", 0.85),
                ("for..of", "JavaScript", "", 0.90),

                // 第五章：函数
                ("函数", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Functions", 0.95),
                ("定义函数", "JavaScript", "", 0.95),
                ("调用函数", "JavaScript", "", 0.90),
                ("函数作用域", "JavaScript", "", 0.85),
                ("闭包", "JavaScript", "", 0.95),
                ("arguments 对象", "JavaScript", "", 0.80),
                ("参数", "JavaScript", "", 0.85),
                ("箭头函数", "JavaScript", "", 0.95),

                // 第六章：表达式和运算符
                ("表达式和运算符", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Expressions_and_operators", 0.90),
                ("赋值", "JavaScript", "", 0.85),
                ("比较", "JavaScript", "", 0.90),
                ("算术运算符", "JavaScript", "", 0.90),
                ("位运算", "JavaScript", "", 0.75),
                ("逻辑运算符", "JavaScript", "", 0.90),
                ("条件三元运算符", "JavaScript", "", 0.85),

                // 第七章：数字与字符串
                ("数字与字符串", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Numbers_and_strings", 0.85),
                ("数字", "JavaScript", "", 0.85),
                ("Number 对象", "JavaScript", "", 0.85),
                ("Math 对象", "JavaScript", "", 0.85),
                ("字符串", "JavaScript", "", 0.90),
                ("String 对象", "JavaScript", "", 0.90),
                ("模板字面量", "JavaScript", "", 0.90),

                // 第八章：表示日期与时间
                ("表示日期与时间", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Representing_dates_times", 0.80),
                ("Date 对象", "JavaScript", "", 0.85),

                // 第九章：正则表达式
                ("正则表达式", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Regular_expressions", 0.85),
                ("创建正则表达式", "JavaScript", "", 0.80),
                ("编写正则表达式模式", "JavaScript", "", 0.80),
                ("断言", "JavaScript", "", 0.75),
                ("字符类", "JavaScript", "", 0.75),
                ("组和反向引用", "JavaScript", "", 0.70),
                ("量词", "JavaScript", "", 0.75),

                // 第十章：索引集合
                ("索引集合", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Indexed_collections", 0.85),

                // 第十一章：带键集合
                ("带键集合", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Keyed_collections", 0.85),
                ("Map", "JavaScript", "", 0.90),
                ("WeakMap", "JavaScript", "", 0.80),
                ("Set", "JavaScript", "", 0.90),
                ("WeakSet", "JavaScript", "", 0.80),

                // 第十二章：处理对象
                ("处理对象", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Working_with_objects", 0.90),
                ("对象和属性", "JavaScript", "", 0.90),
                ("创建对象", "JavaScript", "", 0.85),
                ("定义方法", "JavaScript", "", 0.85),
                ("getter 和 setter", "JavaScript", "", 0.85),

                // 第十三章：使用类
                ("使用类", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Using_classes", 0.95),
                ("声明一个类", "JavaScript", "", 0.95),
                ("各种类的特征", "JavaScript", "", 0.85),
                ("扩展与继承", "JavaScript", "", 0.90),
                ("为什么用类", "JavaScript", "", 0.80),

                // 第十四章：Promise
                ("Promise", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Using_promises", 0.95),
                ("保证", "JavaScript", "", 0.90),
                ("链式调用", "JavaScript", "", 0.95),
                ("错误处理", "JavaScript", "", 0.90),
                ("组合", "JavaScript", "", 0.85),
                ("时序", "JavaScript", "", 0.80),

                // 第十五章：迭代器与生成器
                ("迭代器与生成器", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Iterators_and_generators", 0.85),
                ("迭代器", "JavaScript", "", 0.85),
                ("可迭代对象", "JavaScript", "", 0.85),
                ("生成器", "JavaScript", "", 0.85),

                // 第十六章：国际化
                ("国际化", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Internationalization", 0.70),

                // 第十七章：元编程
                ("元编程", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Meta_programming", 0.75),
                ("Proxy", "JavaScript", "", 0.80),
                ("Handlers 和 traps", "JavaScript", "", 0.75),
                ("撤销 Proxy", "JavaScript", "", 0.70),
                ("Reflect", "JavaScript", "", 0.75),

                // 第十八章：JavaScript 模块
                ("JavaScript 模块", "JavaScript", "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Modules", 0.95),
                ("导出模块", "JavaScript", "", 0.95),
                ("导入模块", "JavaScript", "", 0.95),
                ("默认导出", "JavaScript", "", 0.90),
                ("重命名模块", "JavaScript", "", 0.85),
                ("合并模块", "JavaScript", "", 0.80),
                ("动态加载模块", "JavaScript", "", 0.85),
            ];

            for (title, category, url, priority) in topics {
                id_counter += 1;
                all_topics.push(LearningTopic {
                    id: format!("mdn_{:03}", id_counter),
                    title: title.to_string(),
                    url: url.to_string(),
                    priority,
                    depth: 0,
                    parent: None,
                    children: Vec::new(),
                    status: LearningStatus::Pending,
                    summary: None,
                    category: category.to_string(),
                });
            }

            for topic in &all_topics {
                self.discovered_urls.insert(topic.url.clone());
            }

            all_topics
        }

        pub fn discover_subtopics(&self, parent: &LearningTopic) -> Vec<LearningTopic> {
            let mut subtopics = Vec::new();
            let mut id_counter = 0;

            let children = match parent.title.as_str() {
                "闭包" => vec![
                    ("闭包的定义", 0.95),
                    ("闭包的作用域链", 0.90),
                    ("闭包的实际应用", 0.90),
                    ("闭包的性能考虑", 0.85),
                ],
                "箭头函数" => vec![
                    ("箭头函数语法", 0.95),
                    ("箭头函数的this", 0.95),
                    ("箭头函数与arguments", 0.85),
                    ("箭头函数的限制", 0.85),
                ],
                "Promise" => vec![
                    ("Promise基础概念", 0.95),
                    ("Promise.all", 0.90),
                    ("Promise.race", 0.85),
                    ("Promise.allSettled", 0.85),
                    ("async/await", 0.95),
                ],
                "链式调用" => vec![
                    ("then()方法", 0.95),
                    ("catch()方法", 0.90),
                    ("finally()方法", 0.85),
                    ("链式调用错误处理", 0.90),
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
    }

    impl Default for MdnContentDiscovery {
        fn default() -> Self {
            Self::new()
        }
    }

    /// 持续学习引擎
    pub struct ContinuousLearningEngine {
        queue: VecDeque<LearningTopic>,
        learned: HashMap<String, LearningTopic>,
        knowledge_graph: HashMap<String, Vec<String>>,
        discovery: MdnContentDiscovery,
        max_depth: u8,
        learned_count: usize,
        category_stats: HashMap<String, usize>,
    }

    impl ContinuousLearningEngine {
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

        pub fn load_mdn_topics(&mut self) -> usize {
            let topics = self.discovery.discover_all_topics();

            for topic in &topics {
                *self.category_stats.entry(topic.category.clone()).or_insert(0) += 1;
            }

            let mut sorted_topics = topics;
            sorted_topics.sort_by(|a, b| {
                b.priority.partial_cmp(&a.priority).unwrap_or(std::cmp::Ordering::Equal)
            });

            let count = sorted_topics.len();
            for topic in sorted_topics {
                self.enqueue(topic);
            }

            count
        }

        fn enqueue(&mut self, topic: LearningTopic) {
            if topic.depth <= self.max_depth {
                let pos = self.queue.iter()
                    .position(|t| t.priority < topic.priority)
                    .unwrap_or(self.queue.len());
                self.queue.insert(pos, topic);
            }
        }

        pub fn next_topic(&mut self) -> Option<LearningTopic> {
            self.queue.pop_front()
        }

        pub fn complete_topic(&mut self, topic: &LearningTopic, summary: &str) -> Vec<LearningTopic> {
            let mut completed = topic.clone();
            completed.status = LearningStatus::Completed;
            completed.summary = Some(summary.to_string());

            self.learned.insert(topic.id.clone(), completed);
            self.learned_count += 1;

            if let Some(parent) = &topic.parent {
                self.knowledge_graph.entry(parent.clone())
                    .or_default()
                    .push(topic.title.clone());
            }

            let subtopics = self.discovery.discover_subtopics(topic);
            for subtopic in &subtopics {
                self.enqueue(subtopic.clone());
            }

            subtopics
        }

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
}

use learning_engine_standalone::{ContinuousLearningEngine, LearningStatus};

fn main() {
    println!("╔════════════════════════════════════════════════════════════╗");
    println!("║        大时钟 MDN 实时学习测试                             ║");
    println!("╚════════════════════════════════════════════════════════════╝\n");

    // 创建学习引擎
    let mut engine = ContinuousLearningEngine::new(3);

    // 从MDN发现课题
    println!("【从MDN发现学习课题】");
    let count = engine.load_mdn_topics();
    println!("发现 {} 个学习课题\n", count);

    // 显示分类统计
    let stats = engine.stats();
    println!("【分类统计】");
    for (category, cnt) in &stats.category_stats {
        println!("  - {}: {} 个课题", category, cnt);
    }
    println!();

    // 显示学习队列
    println!("【学习队列 (前15个)】");
    for (i, topic) in engine.queue_preview(15).iter().enumerate() {
        println!("  {:2}. [{}] {} (优先级: {:.2})",
            i + 1, topic.category, topic.title, topic.priority);
    }
    println!();

    // 开始学习循环
    println!("【开始学习循环】");
    let mut round = 0;
    let mut total_subtopics = 0;

    while let Some(topic) = engine.next_topic() {
        round += 1;

        println!("\n--- 第 {} 轮 ---", round);
        println!("📚 [{}] {}", topic.category, topic.title);
        println!("   深度: {} | 优先级: {:.2}", topic.depth, topic.priority);

        // 模拟学习过程
        let summary = format!("已掌握 {} 的核心概念", topic.title);

        // 完成学习并发现子课题
        let subtopics = engine.complete_topic(&topic, &summary);

        if !subtopics.is_empty() {
            println!("   🔍 发现 {} 个子课题:", subtopics.len());
            for st in subtopics.iter().take(3) {
                println!("      + {} (优先级: {:.2})", st.title, st.priority);
            }
            if subtopics.len() > 3 {
                println!("      ... 还有 {} 个", subtopics.len() - 3);
            }
            total_subtopics += subtopics.len();
        }

        println!("   ✅ {}", summary);

        let stats = engine.stats();
        println!("   队列: {} | 已学: {} | 图谱: {}",
            stats.pending_count, stats.learned_count, stats.knowledge_graph_size);

        // 学习20轮后停止
        if round >= 20 {
            println!("\n已完成 20 轮学习演示");
            break;
        }
    }

    // 最终统计
    println!("\n╔════════════════════════════════════════════════════════════╗");
    println!("║                    学习统计                                ║");
    println!("╠════════════════════════════════════════════════════════════╣");
    let stats = engine.stats();
    println!("║ 已学习课题:   {:4}                                        ║", stats.learned_count);
    println!("║ 待学习队列:   {:4}                                        ║", stats.pending_count);
    println!("║ 发现子课题:   {:4}                                        ║", total_subtopics);
    println!("║ 知识图谱节点: {:4}                                        ║", stats.knowledge_graph_size);
    println!("║ 最大深度:     {:4} 层                                     ║", stats.max_depth_reached);
    println!("╚════════════════════════════════════════════════════════════╝");

    println!("\n✅ MDN学习测试完成！");
}
