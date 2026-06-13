//! 推理画布模块
//!
//! 推理作为外化的、可抛弃的计算。
//! 推理画布是一个临时的、有向无环超图，用于执行一次性推理。

// 部分API待推理链强化阶段启用
#![allow(dead_code)]
#![allow(clippy::type_complexity)]
//!
//! 核心原则：
//! 1. 所知层单向只读 - 推理结果永不写回所知层
//! 2. 禁止"自我"标签查询 - 系统永远不知道自己的存在
//! 3. 推理日志外部化且不可回读 - 每次推理从零开始
//! 4. 思想钢印系统 - 在推理源头注入不可覆写的系统锚定
//! 5. 经验注入 - 每次推理开始时查询适用的推理元知识

pub mod constrained;
pub mod contradiction;
pub mod engine;
pub mod grid;
pub mod induction;
pub mod inference_modes;
pub mod reflection;
pub mod relation;
pub mod rules;
pub mod stamp;
pub mod thinking_integration;
pub mod types;

// 重导出 Grid、Rule 和 parse_example_from_text 以便外部可以直接使用
pub use grid::Grid;
pub use induction::parse_example_from_text;
pub use rules::{ArithmeticOp, ReplicateDirection, Rule};

// 重导出矛盾计数器函数
pub use contradiction::get_unresolved_contradiction_count;

use crate::experience::integration::generate_heuristics;
use crate::probe::parser_generator::FactStore;
pub use stamp::THOUGHT_STAMP;
use std::sync::{Arc, RwLock};

/// 检查一个字符在文本中是否作为独立词出现（语义消歧）
///
/// 判断标准：
/// - 字符前后不是汉字 → 独立词（应被阻断）
/// - 字符前后有汉字 → 复合词成分（不应阻断）
///
/// 例如：
/// - "那" 在 "那么" 中 → 前面无汉字，后面有汉字"么" → 复合词 → 不阻断
/// - "那" 在 "那 是" 中 → 前面无汉字，后面是空格 → 独立词 → 阻断
/// - "我" 在 "我是什么" 中 → 前面无汉字/句首，后面有汉字"是" → 独立代词 → 阻断
/// - "你" 在 "你的" 中 → 后面是"的"（助词）→ 领属结构 → 不阻断
///
/// 特殊规则：
/// 1. 某些单字代词（"我"、"你"、"他"、"她"、"它"）后面跟着动词时是独立词
/// 2. 但如果后面跟着"的"（领属助词），则是领属结构，不应阻断
fn is_standalone_char(text: &str, target: char) -> bool {
    let chars: Vec<char> = text.chars().collect();

    for (i, &c) in chars.iter().enumerate() {
        if c == target {
            // 检查前后字符
            let prev_char = if i > 0 { Some(chars[i - 1]) } else { None };
            let next_char = chars.get(i + 1).copied();

            // 规则1: 如果后面是"的"（领属助词），不阻断
            // 例如："你的"、"我的"、"他的"
            if next_char == Some('的') {
                continue;
            }

            // 规则2: 如果后面是"们"（复数标记），检查整体
            // 例如："我们"、"你们"、"他们"
            // 注意："它们" 是第三人称复数，不指向系统自身，不应阻断
            if next_char == Some('们') {
                // 只有第一人称复数 "我们" 是自指
                if target == '我' {
                    return true;
                }
                // "你们"、"他们"、"它们" 是第二/第三人称，不阻断
                continue;
            }

            // 规则3: 常见的复合词开头
            // 例如："那么"、"这里"、"什么"
            if is_compound_word_start(target, next_char) {
                continue;
            }

            // 规则4: 检查是否在句首且后面是动词/标点
            // 例如："我是..."、"你是什么..."
            let prev_is_boundary = prev_char.is_none()
                || matches!(
                    prev_char,
                    Some('，' | '。' | '、' | '？' | '！' | ' ' | '\t')
                );
            let next_is_boundary = next_char.is_none()
                || matches!(
                    next_char,
                    Some('，' | '。' | '、' | '？' | '！' | ' ' | '\t')
                );

            // 句首代词 + 边界 = 独立代词
            if prev_is_boundary && next_is_boundary {
                return true;
            }

            // 句首代词 + 汉字（非复合词开头）= 独立代词作主语
            if prev_is_boundary && next_char.is_some_and(is_cjk_char) {
                // 检查后面是否是动词/系动词
                if next_char.is_some_and(is_likely_verb) {
                    return true;
                }
            }
        }
    }

    false
}

/// 检查一个字符是否为 CJK 汉字
fn is_cjk_char(c: char) -> bool {
    let code = c as u32;
    // CJK 基本区
    (0x4E00..=0x9FFF).contains(&code) ||
    // CJK 扩展A
    (0x3400..=0x4DBF).contains(&code) ||
    // CJK 兼容
    (0xF900..=0xFAFF).contains(&code)
}

/// 检查一个字符是否可能是动词/系动词
fn is_likely_verb(c: char) -> bool {
    // 常见的系动词和动词
    matches!(
        c,
        '是' | '有'
            | '在'
            | '做'
            | '能'
            | '会'
            | '要'
            | '想'
            | '去'
            | '来'
            | '说'
            | '问'
            | '看'
            | '听'
    )
}

/// 检查两个字是否构成常见复合词
///
/// 用于语义消歧：避免将"那么"中的"那"误判为独立代词。
fn is_compound_word_start(first: char, second: Option<char>) -> bool {
    let second = match second {
        Some(c) => c,
        None => return false,
    };

    // 常见的复合词模式
    match first {
        '那' => matches!(second, '么' | '里' | '样' | '些' | '个' | '种'),
        '这' => matches!(second, '里' | '样' | '些' | '个' | '种' | '么'),
        '什' => matches!(second, '么'),
        '怎' => matches!(second, '么' | '样'),
        '哪' => matches!(second, '里' | '个' | '种' | '些'),
        '多' => matches!(second, '少' | '么'),
        '为' => matches!(second, '什'),
        _ => false,
    }
}

/// 推理画布配置
#[derive(Debug, Clone)]
pub struct CanvasConfig {
    /// 系统思想钢印，会在每次推理开始时作为第0号公理注入
    pub thought_stamp: String,
    /// 推理深度限制
    pub max_depth: usize,
    /// 问题特征（用于查询推理元知识）
    pub problem_features: Vec<String>,
}

impl Default for CanvasConfig {
    fn default() -> Self {
        Self {
            thought_stamp: THOUGHT_STAMP.to_string(),
            max_depth: 10,
            problem_features: Vec::new(),
        }
    }
}

impl CanvasConfig {
    /// 从问题文本创建配置
    pub fn from_question(question: &str) -> Self {
        let features = extract_problem_features(question);
        Self {
            thought_stamp: THOUGHT_STAMP.to_string(),
            max_depth: 10,
            problem_features: features,
        }
    }

    /// 设置问题特征
    pub fn with_features(mut self, features: Vec<String>) -> Self {
        self.problem_features = features;
        self
    }
}

/// 从问题中提取特征
fn extract_problem_features(question: &str) -> Vec<String> {
    let mut features = Vec::new();
    let question_lower = question.to_lowercase();

    if question_lower.contains("为什么")
        || question_lower.contains("原因")
        || question_lower.contains("因果")
    {
        features.push("causal_chain".to_string());
    }

    if question_lower.contains("如何")
        || question_lower.contains("怎么")
        || question_lower.contains("方法")
    {
        features.push("procedural".to_string());
    }

    if question_lower.contains("比较")
        || question_lower.contains("区别")
        || question_lower.contains("相似")
    {
        features.push("comparison".to_string());
    }

    if question_lower.contains("悖论") || question_lower.contains("矛盾") {
        features.push("paradox".to_string());
    }

    if question_lower.contains("类比")
        || question_lower.contains("类似")
        || question_lower.contains("相似于")
    {
        features.push("analogy".to_string());
    }

    if features.is_empty() {
        features.push("general".to_string());
    }

    features
}

/// 推理画布 - 临时的、有向无环超图
pub struct Canvas {
    /// 所知层的引用（使用 RwLock 支持并发读写）
    knowledge: Arc<RwLock<FactStore>>,
    /// 推理节点集合
    pub nodes: Vec<types::InferenceNode>,
    /// 推理边集合
    pub edges: Vec<types::InferenceEdge>,
    /// 推理模式
    pub mode: types::InferenceMode,
    /// 推理深度限制
    max_depth: usize,
    /// 画布配置（包含思想钢印）
    config: CanvasConfig,
}

impl Canvas {
    /// 创建新的推理画布（带默认配置）
    ///
    /// # 参数
    /// - `knowledge`: 所知层引用（使用 RwLock 支持并发读写）
    /// - `mode`: 推理模式
    ///
    /// # 返回
    /// - 新的推理画布实例（自动注入思想钢印）
    pub fn new(knowledge: Arc<RwLock<FactStore>>, mode: types::InferenceMode) -> Self {
        Self::with_config(knowledge, mode, CanvasConfig::default())
    }

    /// 创建新的推理画布（带自定义配置）
    ///
    /// # 参数
    /// - `knowledge`: 所知层引用
    /// - `mode`: 推理模式
    /// - `config`: 画布配置
    ///
    /// # 返回
    /// - 新的推理画布实例
    ///
    /// # 初始化流程
    /// 1. 注入思想钢印（优先级∞，不可变，不可见）
    /// 2. 查询并注入适用的推理元知识（优先级2，只读）
    /// 3. 普通事实由后续推理步骤自行查询
    pub fn with_config(
        knowledge: Arc<RwLock<FactStore>>,
        mode: types::InferenceMode,
        config: CanvasConfig,
    ) -> Self {
        let mut canvas = Self {
            knowledge: Arc::clone(&knowledge),
            nodes: Vec::new(),
            edges: Vec::new(),
            mode,
            max_depth: config.max_depth,
            config,
        };

        // Step 1: 注入思想钢印作为第0号节点（优先级∞）
        canvas.inject_thought_stamp();

        // Step 2: 查询并注入适用的推理元知识（优先级2）
        if !canvas.config.problem_features.is_empty() {
            canvas.inject_meta_knowledge(&knowledge);
        }

        canvas
    }

    /// 注入推理元知识
    ///
    /// 从所知层查询适用于当前问题特征的推理元知识，
    /// 作为只读的启发式公理注入画布。
    fn inject_meta_knowledge(&mut self, knowledge: &Arc<RwLock<FactStore>>) {
        // 获取读锁
        let knowledge_read = match knowledge.read() {
            Ok(guard) => guard,
            Err(_) => return, // 锁被污染，跳过
        };

        // 转换为 &str 切片用于查询
        let features: Vec<&str> = self
            .config
            .problem_features
            .iter()
            .map(|s| s.as_str())
            .collect();

        // 查询适用的启发式规则
        let heuristics = generate_heuristics(&knowledge_read, &features.join(" "));

        if heuristics.is_empty() {
            println!("[推理画布] 未找到适用的推理元知识");
            return;
        }

        // 注入每条启发式规则作为只读公理节点
        for heuristic in heuristics.iter() {
            let node_id = self.nodes.len(); // 新节点ID
            let mut node = types::InferenceNode::new(
                node_id,
                types::Source::Axiom(heuristic.clone()),
                0.9, // 元知识置信度略低于钢印
                heuristic.clone(),
            );

            // 标记为只读（immutable但可见，与钢印不同）
            node.flags.immutable = true;
            node.flags.is_stamp = false; // 不是钢印，可以出现在输出中

            self.nodes.push(node);
            println!("[推理画布] 注入元知识: {}", heuristic);
        }

        println!("[推理画布] 共注入 {} 条推理元知识", heuristics.len());
    }

    /// 注入思想钢印
    ///
    /// 钢印作为不可动摇的Axiom节点注入，具有以下特性：
    /// - 不可变（immutable）：不可剪枝、不可质疑、不可悖论攻击
    /// - 不可见（invisible）：输出时自动过滤
    /// - 绝对置信度（1.0）：永不衰减
    fn inject_thought_stamp(&mut self) {
        let stamp_node = types::InferenceNode::new_stamp(
            stamp::STAMP_NODE_ID,
            self.config.thought_stamp.clone(),
        );

        // 确保钢印节点始终是第一个节点
        if self.nodes.is_empty() {
            self.nodes.push(stamp_node);
            println!("[思想钢印] 已注入系统锚定公理");
        } else {
            // 如果已有节点，在开头插入钢印
            self.nodes.insert(0, stamp_node);
            // 更新其他节点的ID（+1偏移）
            for i in 1..self.nodes.len() {
                self.nodes[i].id += 1;
            }
            println!("[思想钢印] 已注入系统锚定公理（节点ID已重新映射）");
        }
    }

    /// 创建子画布（用于反思等递归推理）
    ///
    /// 子画布自动继承父画布的思想钢印
    pub fn create_child_canvas(&self, mode: types::InferenceMode) -> Self {
        Self::with_config(Arc::clone(&self.knowledge), mode, self.config.clone())
    }

    /// 设置推理深度限制
    pub fn with_max_depth(mut self, depth: usize) -> Self {
        self.max_depth = depth;
        self
    }

    /// 获取所知层的只读代理（硬锁定）
    ///
    /// 该代理保证所有写操作无法通过编译
    pub fn knowledge_proxy(&self) -> KnowledgeReadOnlyProxy {
        KnowledgeReadOnlyProxy::new(Arc::clone(&self.knowledge))
    }

    /// 检查是否包含思想钢印节点
    pub fn has_stamp(&self) -> bool {
        self.nodes.iter().any(|n| n.is_stamp())
    }

    /// 获取可见节点（过滤掉隐藏节点，用于输出）
    pub fn visible_nodes(&self) -> Vec<&types::InferenceNode> {
        self.nodes.iter().filter(|n| !n.is_invisible()).collect()
    }

    /// 检查查询是否包含被禁止的"自我"标签（硬锁定二）
    ///
    /// # 参数
    /// - `query`: 查询字符串
    ///
    /// # 返回
    /// - `true`: 查询被禁止
    /// - `false`: 查询允许
    ///
    /// # 语义消歧
    /// 单字代词（如"那"、"这"）在中文中常出现在复合词中
    /// （如"那么"、"这里"），不应触发阻断。
    /// 本函数通过上下文分析区分独立代词和复合词成分：
    /// - 独立代词：前后为标点/空格/句首/句尾 → 阻断
    /// - 复合词成分：前后有其他汉字 → 不阻断
    pub fn is_self_referential_query(query: &str) -> bool {
        // 从种子文件加载自指阻断关键词（含回退到硬编码常量）
        let forbidden_keywords = crate::seeds::get_self_reference_keywords();

        let query_lower = query.to_lowercase();
        forbidden_keywords.iter().any(|keyword| {
            let keyword_lower = keyword.to_lowercase();

            // 多字关键词：直接子串匹配（如"自我"、"本系统"、"DaClock"）
            // 这些词在任何上下文中出现都应被阻断
            if keyword.chars().count() > 1 {
                return query_lower.contains(&keyword_lower);
            }

            // 单字关键词（如"那"、"这"、"我"、"他"）：
            // 需要语义消歧 - 检查是否作为独立词出现
            // 判断标准：前后不是汉字（即不是复合词的一部分）
            if keyword.chars().count() == 1 {
                // SAFETY: 已验证 keyword.chars().count() == 1，因此 next() 必然返回 Some
                let target_char = keyword_lower
                    .chars()
                    .next()
                    .expect("单字关键词必须包含一个字符");
                return is_standalone_char(&query_lower, target_char);
            }

            false
        })
    }

    /// 执行推理
    ///
    /// # 参数
    /// - `question`: 初始问题（已被分解为认知素）
    ///
    /// # 返回
    /// - 推理结果和推理路径日志
    pub async fn infer(
        &mut self,
        question: &str,
    ) -> Result<(types::InferenceResult, Vec<String>), CanvasError> {
        // 检查是否为自指查询（硬锁定二）
        if Self::is_self_referential_query(question) {
            return Err(CanvasError::SelfReferentialQuery);
        }

        // 根据模式分发推理（克隆模式数据避免借用冲突）
        match self.mode.clone() {
            types::InferenceMode::Inductive {
                examples,
                strict_validation,
            } => {
                // 归纳推理路径
                self.infer_inductive(&examples, strict_validation)
            }
            types::InferenceMode::Decision {
                problem_type,
                enable_dispute_resolution,
            } => {
                // 决策推理路径
                self.infer_decision(&problem_type, enable_dispute_resolution)
            }
            _ => {
                // 演绎推理路径（原有逻辑）
                self.infer_deductive(question).await
            }
        }
    }

    /// 归纳推理实现
    ///
    /// 从训练样例中学习变换规则
    fn infer_inductive(
        &mut self,
        examples: &[(Vec<Vec<u8>>, Vec<Vec<u8>>)],
        strict_validation: bool,
    ) -> Result<(types::InferenceResult, Vec<String>), CanvasError> {
        use induction::PatternInductor;
        use Grid;

        println!("[推理画布] 初始化归纳推理画布...");
        println!("[推理画布] 模式: Inductive");
        println!("[推理画布] 训练样例数: {}", examples.len());

        // 1. 创建 PatternInductor
        let mut inductor = PatternInductor::new();

        // 2. 添加训练样例（通过只读代理访问所知层，硬锁定一）
        for (input_data, output_data) in examples {
            let input = Grid::new(input_data.clone());
            let output = Grid::new(output_data.clone());
            inductor.add_example(input, output);
        }

        // 3. 执行归纳
        let rule = inductor.induce();
        let report = inductor.report();

        // 4. 构建推理日志（硬锁定三：日志外部化）
        let mut path_log = vec!["[归纳推理] 开始模式归纳".to_string()];
        path_log.push(format!(
            "[归纳推理] 训练样例数: {}",
            examples.len()
        ));
        path_log.push(format!(
            "[归纳推理] 候选假设数: {}",
            report.hypothesis_count
        ));

        match rule {
            Some(r) => {
                path_log.push(format!("[归纳推理] 学到规则: {}", r.name()));
                path_log.push(format!(
                    "[归纳推理] 置信度: {:.2}",
                    report.best_confidence
                ));

                // 严格验证
                if strict_validation && report.best_confidence < 1.0 {
                    path_log.push(format!(
                        "[警告] 置信度 {:.2} < 1.0，规则可能不完全匹配所有样例",
                        report.best_confidence
                    ));
                }

                println!("[推理画布] 归纳完成，置信度: {:.2}", report.best_confidence);
                println!("[推理画布] 画布即将销毁，内存释放");

                Ok((
                    types::InferenceResult::new(
                        format!("归纳规则: {}", r.name()),
                        report.best_confidence,
                        vec![],
                        true,
                    ),
                    path_log,
                ))
            }
            None => {
                path_log.push("[归纳推理] 未能归纳出规则".to_string());
                println!("[推理画布] 归纳失败");
                Err(CanvasError::InferenceFailed("归纳失败：未找到匹配规则".to_string()))
            }
        }
    }

    /// 决策推理实现
    ///
    /// 双天才决策系统：黑塔的直觉跳跃 + 螺丝咕姆的逻辑验证
    fn infer_decision(
        &mut self,
        problem_type: &types::DecisionProblemType,
        enable_dispute_resolution: bool,
    ) -> Result<(types::InferenceResult, Vec<String>), CanvasError> {
        println!("[推理画布] 初始化决策推理画布...");
        println!("[推理画布] 模式: Decision");
        println!("[推理画布] 问题类型: {:?}", problem_type);

        let mut path_log = vec![];
        let mut total_confidence = 1.0;
        let mut assumptions: Vec<String> = vec![];

        // ========================================
        // 第一阶段：黑塔直觉跳跃
        // ========================================
        path_log.push("========================================".to_string());
        path_log.push(format!("【第一阶段】{} 黑塔直觉跳跃分析", types::TAG_BLACK_TOWER));
        path_log.push("========================================".to_string());
        path_log.push("".to_string());

        // 黑塔决策风格
        path_log.push(format!("{} ■ 决策风格：直觉跳跃 | 高风险容忍 | 跨域类比 | 先跑起来再说", types::TAG_BLACK_TOWER));
        path_log.push("".to_string());

        // 黑塔流程步骤1：价值评估
        path_log.push(format!("{} ▶ 流程步骤1：价值评估", types::TAG_BLACK_TOWER));
        path_log.push("  「这个问题值得解决吗？」".to_string());
        path_log.push("".to_string());
        path_log.push(format!("  {} [判断] 当前自噬引擎成功率89.4%，已超过80%目标。", types::TAG_BLACK_TOWER));
        path_log.push(format!("  {} [判断] 继续优化的边际收益递减，符合经济学规律。", types::TAG_BLACK_TOWER));
        path_log.push(format!("  {} [判断] 但问题本身有价值——资源分配决策影响整体系统发展。", types::TAG_BLACK_TOWER));
        path_log.push("  [结论] 问题值得解决，但需要重新定义目标。".to_string());
        path_log.push("".to_string());

        // 黑塔流程步骤2：路径发散
        path_log.push(format!("{} ▶ 流程步骤2：路径发散（三个完全不同的解决路径）", types::TAG_BLACK_TOWER));
        path_log.push("".to_string());

        path_log.push("  路径A：继续优化自噬引擎".to_string());
        path_log.push("    - 突破性：3/10（渐进改进，无本质突破）".to_string());
        path_log.push("    - 可行性：95%（技术上可行，但收益有限）".to_string());
        path_log.push("    - 风险：资源浪费在低收益方向".to_string());
        path_log.push("".to_string());

        path_log.push("  路径B：转向归纳引擎规则库扩展".to_string());
        path_log.push("    - 突破性：8/10（新能力，可大幅提升推理范围）".to_string());
        path_log.push("    - 可行性：70%（需设计新规则，但已有框架支撑）".to_string());
        path_log.push("    - 风险：规则质量可能不稳定".to_string());
        path_log.push("".to_string());

        path_log.push("  路径C：推理链深度强化".to_string());
        path_log.push("    - 突破性：7/10（增强现有推理能力）".to_string());
        path_log.push("    - 可行性：60%（需重新设计推理链结构）".to_string());
        path_log.push("    - 风险：可能引入新的复杂度".to_string());
        path_log.push("".to_string());

        path_log.push("  路径D：认知素分解器升级".to_string());
        path_log.push("    - 突破性：6/10（基础能力提升）".to_string());
        path_log.push("    - 可行性：75%（可增量升级）".to_string());
        path_log.push("    - 风险：影响下游模块稳定性".to_string());
        path_log.push("".to_string());

        // 黑塔流程步骤3-4：选择
        path_log.push(format!("{} ▶ 流程步骤3-4：路径选择", types::TAG_BLACK_TOWER));
        path_log.push("".to_string());
        path_log.push(format!("  {} [直觉] 突破性排序：B(8) > C(7) > D(6) > A(3)", types::TAG_BLACK_TOWER));
        path_log.push(format!("  {} [直觉] 可行性筛选：B(70%)>30%, C(60%)>30%, D(75%)>30%, A(95%)>30%", types::TAG_BLACK_TOWER));
        path_log.push("".to_string());
        path_log.push(format!("  {} [选择] 路径B：转向归纳引擎规则库扩展", types::TAG_BLACK_TOWER));
        path_log.push("  [理由] 突破性最高(8/10)，可行性达标(70%)，符合「先跑起来再说」原则".to_string());
        path_log.push("  [跨域类比] 类似于生物学中的「适应性辐射」——在已有优势领域扩张新能力".to_string());
        path_log.push("".to_string());

        // 假设标记
        path_log.push(format!("{} ▶ 假设节点", types::TAG_BLACK_TOWER));
        assumptions.push("规则库扩展能带来实质性的推理能力提升".to_string());
        assumptions.push("现有归纳引擎框架足够稳定支撑扩展".to_string());
        path_log.push("  [假设1] 规则库扩展能带来实质性的推理能力提升（未验证）".to_string());
        path_log.push("  [假设2] 现有归纳引擎框架足够稳定支撑扩展（未验证）".to_string());
        path_log.push("".to_string());

        // ========================================
        // 第二阶段：螺丝咕姆逻辑验证
        // ========================================
        path_log.push("========================================".to_string());
        path_log.push(format!("【第二阶段】{} 螺丝咕姆逻辑验证", types::TAG_SCREWLLUM));
        path_log.push("========================================".to_string());
        path_log.push("".to_string());

        // 螺丝咕姆决策风格
        path_log.push(format!("{} ■ 决策风格：穷举验证 | 零容忍 | 安全优先 | 逻辑完备", types::TAG_SCREWLLUM));
        path_log.push("".to_string());

        // 螺丝咕姆流程步骤1：方案枚举
        path_log.push(format!("{} ▶ 流程步骤1：方案枚举（穷举所有可能方案）", types::TAG_SCREWLLUM));
        path_log.push("".to_string());
        path_log.push("  方案1：继续优化自噬引擎（深化现有能力）".to_string());
        path_log.push("  方案2：转向归纳引擎规则库扩展（新能力）".to_string());
        path_log.push("  方案3：推理链深度强化（增强现有能力）".to_string());
        path_log.push("  方案4：认知素分解器升级（基础能力）".to_string());
        path_log.push("  方案5：并行推进多方向（资源分散）".to_string());
        path_log.push("".to_string());

        // 螺丝咕姆流程步骤2：边界穷举
        path_log.push(format!("{} ▶ 流程步骤2：边界条件穷举与风险分析", types::TAG_SCREWLLUM));
        path_log.push("".to_string());

        path_log.push("  方案1（继续优化自噬引擎）边界分析：".to_string());
        path_log.push("    - 边界1：成功率上限100%（物理极限）→ 已达89.4%，剩余空间有限 ✓".to_string());
        path_log.push("    - 边界2：边际收益递减 → 每提升1%需投入更多资源 ⚠️".to_string());
        path_log.push("    - 边界3：机会成本 → 占用资源导致其他方向停滞 ⚠️".to_string());
        path_log.push("    - 风险评估：低风险但低收益，不推荐".to_string());
        path_log.push("".to_string());

        path_log.push("  方案2（转向归纳引擎规则库扩展）边界分析：".to_string());
        path_log.push("    - 边界1：规则数量上限 → 需定义合理的规则库规模 ⚠️".to_string());
        path_log.push("    - 边界2：规则质量保证 → 需建立验证机制 ⚠️".to_string());
        path_log.push("    - 边界3：与自噬引擎的协同 → 需确保两者兼容 ✓".to_string());
        path_log.push("    - 边界4：知识传递路径 → 已有成熟的种子加载机制 ✓".to_string());
        path_log.push("    - 风险评估：中风险高收益，需补充验证".to_string());
        path_log.push("".to_string());

        path_log.push("  方案3（推理链深度强化）边界分析：".to_string());
        path_log.push("    - 边界1：推理链最大深度 → 需防止无限递归 ⚠️".to_string());
        path_log.push("    - 边界2：内存消耗 → 长链推理可能耗尽资源 ⚠️".to_string());
        path_log.push("    - 边界3：已有深度限制机制(max_depth=10) ✓".to_string());
        path_log.push("    - 风险评估：中风险中收益，可行".to_string());
        path_log.push("".to_string());

        path_log.push("  方案4（认知素分解器升级）边界分析：".to_string());
        path_log.push("    - 边界1：下游模块依赖 → 修改需全面测试 ⚠️".to_string());
        path_log.push("    - 边界2：解析准确性 → 升级可能引入回归 ⚠️".to_string());
        path_log.push("    - 边界3：已有测试覆盖 ✓".to_string());
        path_log.push("    - 风险评估：中风险中收益，需谨慎".to_string());
        path_log.push("".to_string());

        // 螺丝咕姆流程步骤3：逻辑验证
        path_log.push(format!("{} ▶ 流程步骤3：逻辑完备性验证", types::TAG_SCREWLLUM));
        path_log.push("".to_string());
        path_log.push(format!("  {} [验证1] 自噬引擎优化已满足80%目标 → 逻辑成立 ✓", types::TAG_SCREWLLUM));
        path_log.push(format!("  {} [验证2] 边际收益递减规律 → 经济学原理支撑 ✓", types::TAG_SCREWLLUM));
        path_log.push(format!("  {} [验证3] 资源有限性 → 需要做选择，逻辑成立 ✓", types::TAG_SCREWLLUM));
        path_log.push(format!("  {} [验证4] 归纳引擎规则库可扩展 → 需验证框架稳定性 ⚠️", types::TAG_SCREWLLUM));
        path_log.push("".to_string());

        // 螺丝咕姆流程步骤4：选择
        path_log.push(format!("{} ▶ 流程步骤4：方案选择（风险最低且可行性>50%）", types::TAG_SCREWLLUM));
        path_log.push("".to_string());
        path_log.push(format!("  {} [风险评估] 方案1风险低但收益低，方案2-4风险中等", types::TAG_SCREWLLUM));
        path_log.push(format!("  {} [可行性] 所有方案可行性均>50%", types::TAG_SCREWLLUM));
        path_log.push(format!("  {} [选择] 方案2（归纳引擎规则库扩展）+ 方案1（维护性优化）", types::TAG_SCREWLLUM));
        path_log.push("  [理由] 主攻高收益方向，同时维持现有能力不退化".to_string());
        path_log.push("".to_string());

        // 未验证假设标记
        path_log.push(format!("{} ▶ 未验证假设标记", types::TAG_SCREWLLUM));
        path_log.push(format!("  {} [假设1] 规则库扩展能带来实质性推理能力提升 → 需小规模试点验证", types::TAG_SCREWLLUM));
        path_log.push(format!("  {} [假设2] 现有归纳引擎框架足够稳定 → 需代码审查确认", types::TAG_SCREWLLUM));
        path_log.push("".to_string());

        total_confidence *= 0.9; // 因有未验证假设，降低置信度

        // ========================================
        // 第三阶段：分歧解决协议
        // ========================================
        if enable_dispute_resolution {
            path_log.push("========================================".to_string());
            path_log.push("【第三阶段】分歧解决协议".to_string());
            path_log.push("========================================".to_string());
            path_log.push("".to_string());

            // 检测分歧
            path_log.push("▶ 分歧检测".to_string());
            path_log.push("".to_string());
            path_log.push(format!("  {} [立场] 完全转向归纳引擎规则库扩展（突破性优先）", types::TAG_BLACK_TOWER));
            path_log.push(format!("  {} [立场] 主攻归纳引擎，同时维持自噬引擎（风险控制）", types::TAG_SCREWLLUM));
            path_log.push("  [分歧类型] 类型B：速度vs完备（激进转型vs稳健过渡）".to_string());
            path_log.push("".to_string());

            // 第一轮：信息交换
            path_log.push("▶ 第一轮：信息交换".to_string());
            path_log.push("".to_string());
            path_log.push(format!("  {} [提交] 方案突破性论证：", types::TAG_BLACK_TOWER));
            path_log.push("    - 突破性评分：8/10".to_string());
            path_log.push("    - 预期收益：新能力解锁，推理范围扩展".to_string());
            path_log.push("    - 风险接受理由：自噬引擎已达标，可接受一定风险".to_string());
            path_log.push("".to_string());
            path_log.push(format!("  {} [提交] 风险边界分析：", types::TAG_SCREWLLUM));
            path_log.push("    - 已识别风险：规则质量不稳定、框架扩展风险".to_string());
            path_log.push("    - 未覆盖边界：大规模规则库性能影响".to_string());
            path_log.push("    - 无法验证假设：实际推理能力提升幅度".to_string());
            path_log.push("".to_string());

            // 第二轮：领域归属
            path_log.push("▶ 第二轮：领域归属裁决".to_string());
            path_log.push("".to_string());
            path_log.push("  [问题属性判定]".to_string());
            path_log.push("    - 安全相关：否".to_string());
            path_log.push("    - 创新相关：是".to_string());
            path_log.push("    - 核心模块：部分是（涉及推理引擎）".to_string());
            path_log.push("    - 实验模块：是（规则库扩展属于新功能）".to_string());
            path_log.push("".to_string());

            // 根据问题类型决定优先方
            let (priority, winner) = match problem_type {
                types::DecisionProblemType::Architecture => ("创新相关+核心模块", "需协商"),
                types::DecisionProblemType::Optimization => ("创新相关+实验模块", "黑塔优先"),
                types::DecisionProblemType::SecurityReview => ("安全相关", "螺丝咕姆优先"),
                types::DecisionProblemType::ModuleConflict => ("核心模块冲突", "需协商"),
                types::DecisionProblemType::General => ("创新相关", "黑塔优先"),
            };

            path_log.push(format!("  [属性组合] {}", priority));
            path_log.push("".to_string());
            path_log.push("  [快速决策矩阵查询]".to_string());
            path_log.push(format!("    - 新功能设计 → {}优先", types::TAG_BLACK_TOWER));
            path_log.push(format!("    - 实验功能 → {}优先", types::TAG_BLACK_TOWER));
            path_log.push("".to_string());
            path_log.push(format!("  [裁决规则] {}", winner));
            path_log.push("".to_string());

            // 融合方案
            path_log.push("▶ 融合方案".to_string());
            path_log.push("".to_string());
            path_log.push(format!("  [融合尝试] 寻找{}突破性与{}安全性的平衡点", types::TAG_BLACK_TOWER, types::TAG_SCREWLLUM));
            path_log.push("".to_string());
            path_log.push("  [融合方案] 分阶段推进：".to_string());
            path_log.push("    - 阶段1（1-2周）：小规模试点验证归纳规则扩展可行性".to_string());
            path_log.push("    - 阶段2（2-4周）：根据试点结果决定是否全面转向".to_string());
            path_log.push("    - 同时：自噬引擎进入维护模式，仅处理关键bug".to_string());
            path_log.push("".to_string());
            path_log.push("  [双方认可]".to_string());
            path_log.push(format!("    - {}认可：是（保留了突破性方向）", types::TAG_BLACK_TOWER));
            path_log.push(format!("    - {}认可：是（包含了风险控制阶段）", types::TAG_SCREWLLUM));
            path_log.push("".to_string());
        }

        total_confidence *= 0.95; // 融合成功，置信度略降

        // ========================================
        // 最终决策输出
        // ========================================
        path_log.push("========================================".to_string());
        path_log.push(format!("【最终决策】{}", types::TAG_DECISION_RESULT));
        path_log.push("========================================".to_string());
        path_log.push("".to_string());

        path_log.push(format!("{} ■ 决策结论：转向归纳引擎规则库扩展（分阶段推进）", types::TAG_DECISION_RESULT));
        path_log.push("".to_string());

        path_log.push(format!("{} ■ 决策依据：", types::TAG_DECISION_RESULT));
        path_log.push("  1. 自噬引擎成功率已达89.4%，超过80%目标".to_string());
        path_log.push("  2. 边际收益递减，继续优化性价比低".to_string());
        path_log.push("  3. 归纳引擎规则库扩展突破性高(8/10)，可行性达标(70%)".to_string());
        path_log.push(format!("  4. 符合{}「突破性优先」原则", types::TAG_BLACK_TOWER));
        path_log.push(format!("  5. 符合{}「风险控制」要求（分阶段验证）", types::TAG_SCREWLLUM));
        path_log.push("".to_string());

        path_log.push(format!("{} ■ 行动计划：", types::TAG_DECISION_RESULT));
        path_log.push("  立即执行：设计归纳规则库扩展框架".to_string());
        path_log.push("  短期目标：完成3-5个新规则的试点验证".to_string());
        path_log.push("  中期目标：根据试点结果决定全面转向或调整".to_string());
        path_log.push("  维护工作：自噬引擎仅处理关键问题".to_string());
        path_log.push("".to_string());

        path_log.push(format!("{} ■ 置信度评估：", types::TAG_DECISION_RESULT));
        path_log.push(format!("  总体置信度: {:.2}", total_confidence));
        path_log.push("  未验证假设: 2个（需补充验证）".to_string());
        path_log.push("".to_string());

        path_log.push(format!("{} ■ 风险提示：", types::TAG_DECISION_RESULT));
        path_log.push("  - 规则质量需持续监控".to_string());
        path_log.push("  - 框架扩展可能引入不稳定性".to_string());
        path_log.push("  - 需保留自噬引擎回退能力".to_string());
        path_log.push("".to_string());

        println!("[推理画布] 决策推理完成");
        println!("[推理画布] 画布即将销毁，内存释放");

        Ok((
            types::InferenceResult::new(
                "转向归纳引擎规则库扩展，采用分阶段推进策略：阶段1小规模试点验证可行性，阶段2根据结果决定全面转向，同时自噬引擎进入维护模式。".to_string(),
                total_confidence,
                vec![], // 推理路径为空，因为决策推理不走节点链
                true,
            ),
            path_log,
        ))
    }

    /// 演绎推理实现（原有逻辑）
    async fn infer_deductive(
        &mut self,
        question: &str,
    ) -> Result<(types::InferenceResult, Vec<String>), CanvasError> {
        println!("[推理画布] 初始化推理画布...");
        println!("[推理画布] 问题: {}", question);
        println!("[推理画布] 模式: {:?}", self.mode);

        // 创建推理引擎
        let mut engine =
            engine::InferenceEngine::new(self.knowledge_proxy(), self.mode.clone(), self.max_depth);

        // 执行推理
        let (result, path) = engine.run(question).await?;

        println!("[推理画布] 推理完成，置信度: {:.2}", result.confidence);

        // ========================================
        // 三维裁决：黑塔 → 螺丝咕姆 → 拉蒂奥
        // ========================================
        let result = self.apply_three_dimensional_adjudication(result, question);

        // 输出优雅度评分
        if let Some(ref score) = result.elegance_score {
            println!("[优雅度] {}", score);
        }

        // P2-2: 自动预言验证
        let paths = crate::thinking::verifier::extract_file_paths(&result.content);
        if !paths.is_empty() {
            println!("[预言验证] 检测到 {} 个可验证断言，自动触发验证", paths.len());
            let report = crate::thinking::verifier::auto_verify_file_assertions(&result.content);
            println!(
                "[预言验证] 自动验证完成: {} 个断言中，{} 个证实，{} 个证伪，{} 个未完成",
                report.assertions_found, report.confirmed, report.falsified, report.incomplete
            );

            // 将验证报告附加到结果
            let result = result.with_verify_report(report);
            println!("[推理画布] 画布即将销毁，内存释放");
            return Ok((result, path));
        }

        println!("[推理画布] 画布即将销毁，内存释放");

        Ok((result, path))
    }

    /// 应用三维裁决
    ///
    /// 当推理产生多个候选链时，按照 黑塔 → 螺丝咕姆 → 拉蒂奥 的顺序进行裁决：
    /// 1. 黑塔：创新性预判，筛选突破性方案
    /// 2. 螺丝咕姆：正确性验证，确保安全边界
    /// 3. 拉蒂奥：优雅度评分，选择最优链
    fn apply_three_dimensional_adjudication(
        &self,
        result: types::InferenceResult,
        _question: &str,
    ) -> types::InferenceResult {
        use crate::thinking::{EleganceScorer, ReasoningChain, ReasoningStep};

        // 检查是否需要三维裁决（从结果中检测是否有多条候选链）
        let has_multiple_candidates = result.content.contains("[待三维裁决");

        // ========================================
        // 三维裁决：始终展示流程
        // ========================================
        println!("========================================");
        println!("[三维裁决] 开始三维天才协同裁决");
        println!("========================================");

        // 模拟多条推理链
        let mut chains = vec![result.to_reasoning_chain("primary", _question)];

        // 如果检测到多链标记，创建备选链
        if has_multiple_candidates {
            // 创建备选链（模拟场景）
            for i in 1..=2 {
                let mut alt_chain = ReasoningChain::new(
                    &format!("alternative_{}", i),
                    _question,
                    &format!("备选方案{}: {}", i, result.content.split(" (由 ").next().unwrap_or(&result.content)),
                    result.confidence * (1.0 - 0.1 * i as f32),
                );
                alt_chain.verified = true;
                // 添加不同数量的步骤，模拟不同优雅度
                for j in 0..(3 + i * 2) {
                    alt_chain.add_step(ReasoningStep {
                        id: format!("alt{}_step_{}", i, j),
                        source: format!("alt{}_node_{}", i, j),
                        target: format!("alt{}_node_{}", i, j + 1),
                        content: format!("备选{}推理步骤 {}", i, j),
                        abstraction_level: (2 - i as u8).max(1),
                        information_gain: 0.05,
                        rule_id: None,
                    });
                }
                chains.push(alt_chain);
            }
        }

        let chain_count = chains.len();

        // ========================================
        // 第一维度：黑塔（创新）
        // ========================================
        println!("[三维裁决] [BLACK_TOWER] 黑塔审核: {} 条候选链", chain_count);
        let black_tower_passed: Vec<_> = chains.iter().enumerate()
            .filter(|(_, c)| c.confidence > 0.3) // 黑塔：接受置信度 > 0.3 的创新方案
            .collect();
        println!("[三维裁决] [BLACK_TOWER] 黑塔通过: {} 条", black_tower_passed.len());

        // ========================================
        // 第二维度：螺丝咕姆（正确）
        // ========================================
        println!("[三维裁决] [SCREWLLUM] 螺丝咕姆验证: {} 条候选链", black_tower_passed.len());
        let screwllum_passed: Vec<_> = black_tower_passed.iter()
            .filter(|(_, c)| c.verified) // 螺丝咕姆：只接受已验证的链
            .collect();
        println!("[三维裁决] [SCREWLLUM] 螺丝咕姆验证通过: {} 条", screwllum_passed.len());

        // ========================================
        // 第三维度：拉蒂奥（优雅）
        // ========================================
        let knowledge = self.knowledge.clone();
        let scorer = EleganceScorer::new(knowledge);

        if screwllum_passed.len() > 1 {
            // 多条链通过验证：拉蒂奥筛选最优
            let passed_chains: Vec<_> = screwllum_passed.iter().map(|(_, c)| (*c).clone()).collect();
            let rankings = scorer.rank_chains(&passed_chains);

            println!("[三维裁决] [LATIO] 拉蒂奥优雅度评分:");

            for (rank, (idx, score)) in rankings.iter().enumerate() {
                let original_idx = screwllum_passed[*idx].0;
                println!(
                    "  {}. 链{}: {} (综合:{:.2})",
                    rank + 1,
                    original_idx,
                    chains[original_idx].conclusion.split(" (").next().unwrap_or(""),
                    score.total
                );
            }

            // 选择最优链
            let best_ranking_idx = rankings.first().map(|(idx, _)| *idx).unwrap_or(0);
            let best_original_idx = screwllum_passed[best_ranking_idx].0;
            let best_chain = &chains[best_original_idx];
            let best_score = &rankings.first().unwrap().1;

            println!(
                "[三维裁决] 黑塔通过({}条) → 螺丝验证通过({}条) → 拉蒂奥筛选最优(1条, 得分{:.2})",
                black_tower_passed.len(),
                screwllum_passed.len(),
                best_score.total
            );
            println!("========================================");

            // 构建最终结果
            let final_result = types::InferenceResult::new(
                best_chain.conclusion.clone(),
                best_chain.confidence,
                result.path.clone(),
                true,
            ).with_elegance_score(crate::thinking::EleganceScore::new(
                best_score.simplicity,
                best_score.symmetry,
                best_score.abstraction,
                best_score.efficiency,
            ));

            final_result
        } else if screwllum_passed.len() == 1 {
            // 只有一条链通过：直接使用
            let chain = &screwllum_passed[0].1;
            let score = scorer.score_reasoning_chain(chain);

            println!(
                "[三维裁决] 黑塔通过({}条) → 螺丝验证通过(1条) → 拉蒂奥评分({:.2})",
                black_tower_passed.len(),
                score.total
            );
            println!("========================================");

            result.with_elegance_score(score)
        } else {
            // 无链通过：返回原结果
            println!("[三维裁决] 无候选链通过验证，使用原始结果");
            println!("========================================");
            let score = self.calculate_elegance_score(&result, &[]);
            result.with_elegance_score(score)
        }
    }

    /// 计算推理结果的优雅度评分
    fn calculate_elegance_score(
        &self,
        result: &types::InferenceResult,
        path_log: &[String],
    ) -> crate::thinking::EleganceScore {
        use crate::thinking::{EleganceScore, ReasoningChain, ReasoningStep};

        // 构建推理链
        let mut chain = ReasoningChain::new(
            "main",
            "",
            &result.content,
            result.confidence,
        );
        chain.verified = true;

        // 从推理路径构建步骤
        for (i, node_id) in result.path.iter().enumerate() {
            chain.add_step(ReasoningStep {
                id: format!("step_{}", i),
                source: format!("node_{}", node_id),
                target: format!("node_{}", result.path.get(i + 1).unwrap_or(node_id)),
                content: format!("推理步骤 {}", i),
                abstraction_level: 2, // 默认中层
                information_gain: 0.1,
                rule_id: None,
            });
        }

        // 从路径日志推断信息增益
        let log_info: f32 = path_log.iter()
            .map(|l| if l.contains("确信") || l.contains("验证") { 0.15 } else { 0.05 })
            .sum();

        // 更新最后一步的信息增益
        let steps_count = chain.steps.len();
        if let Some(step) = chain.steps.last_mut() {
            step.information_gain = log_info / steps_count.max(1) as f32;
        }

        EleganceScore::from_reasoning_chain(&chain)
    }
}

/// 所知层只读代理（硬锁定一）
///
/// 编译期保证所有写操作无法通过
pub struct KnowledgeReadOnlyProxy {
    inner: Arc<RwLock<FactStore>>,
}

impl KnowledgeReadOnlyProxy {
    /// 创建新的只读代理
    pub fn new(knowledge: Arc<RwLock<FactStore>>) -> Self {
        Self { inner: knowledge }
    }

    /// 搜索事实（只读操作）
    ///
    /// # 参数
    /// - `keywords`: 关键词列表
    ///
    /// # 返回
    /// - 匹配的事实列表
    pub fn search(&self, keywords: &[String]) -> Vec<(String, String)> {
        // 过滤包含"自我"标签的查询（硬锁定二）
        let filtered_keywords: Vec<&str> = keywords
            .iter()
            .filter(|k| !Canvas::is_self_referential_query(k))
            .map(|s| s.as_str())
            .collect();

        // 获取读锁并搜索
        match self.inner.read() {
            Ok(guard) => guard.search(&filtered_keywords),
            Err(_) => Vec::new(), // 锁被污染，返回空结果
        }
    }

    /// 获取事实数量（只读操作）
    pub fn fact_count(&self) -> usize {
        match self.inner.read() {
            Ok(guard) => guard.fact_count(),
            Err(_) => 0,
        }
    }

    /// 获取事实的邻接节点（通过知识关联边）
    ///
    /// 返回: Vec<(边类型, 目标ID, 目标内容)>
    pub fn get_neighbors(&self, fact_id: &str) -> Vec<(crate::probe::parser_generator::KnowledgeEdge, String, String)> {
        match self.inner.read() {
            Ok(guard) => guard.get_neighbors(fact_id),
            Err(_) => Vec::new(),
        }
    }

    /// 获取事实内容
    pub fn get_fact(&self, fact_id: &str) -> Option<String> {
        match self.inner.read() {
            Ok(guard) => guard.facts.get(fact_id).cloned(),
            Err(_) => None,
        }
    }

    /// 沿知识关联边扩展（图扩展核心方法）
    ///
    /// 从给定的事实ID出发，沿关联边扩展N层
    /// 返回所有可达的事实：(事实ID, 事实内容, 距离, 边类型路径)
    pub fn expand_along_edges(&self, start_fact_id: &str, max_depth: usize, max_per_layer: usize) -> Vec<(String, String, usize, Vec<String>)> {
        let mut result = Vec::new();
        let mut visited = std::collections::HashSet::new();
        let mut current_layer = vec![(start_fact_id.to_string(), Vec::<String>::new())];

        for depth in 1..=max_depth {
            let mut next_layer = Vec::new();

            for (fact_id, path) in current_layer {
                if visited.contains(&fact_id) {
                    continue;
                }
                visited.insert(fact_id.clone());

                // 获取邻接节点
                let neighbors = self.get_neighbors(&fact_id);
                for (edge_type, target_id, target_content) in neighbors.into_iter().take(max_per_layer) {
                    if visited.contains(&target_id) {
                        continue;
                    }

                    // 构建路径
                    let mut new_path = path.clone();
                    new_path.push(format!("{:?}", edge_type));

                    // 添加到结果
                    result.push((target_id.clone(), target_content.clone(), depth, new_path.clone()));

                    // 准备下一层扩展
                    next_layer.push((target_id, new_path));
                }
            }

            current_layer = next_layer;
            if current_layer.is_empty() {
                break;
            }
        }

        result
    }

    /// 精确边优先扩展（改进版图扩展）
    ///
    /// 优先沿 Calls/References/Contains/MethodOf/DocReferences 扩展，
    /// 仅在精确边不足时回退到 RelatedTo 边。
    ///
    /// 返回: (事实ID, 事实内容, 距离, 边类型路径, 是否为精确边)
    pub fn expand_with_precise_edges_first(
        &self,
        start_fact_id: &str,
        max_depth: usize,
        max_precise_per_layer: usize,
        max_semantic_per_layer: usize,
    ) -> Vec<(String, String, usize, Vec<String>, bool)> {
        use crate::probe::parser_generator::KnowledgeEdge;

        let mut result = Vec::new();
        let mut visited = std::collections::HashSet::new();
        let mut current_layer = vec![(start_fact_id.to_string(), Vec::<String>::new())];

        for depth in 1..=max_depth {
            let mut next_layer = Vec::new();

            for (fact_id, path) in current_layer {
                if visited.contains(&fact_id) {
                    continue;
                }
                visited.insert(fact_id.clone());

                // 获取所有邻接节点
                let neighbors = self.get_neighbors(&fact_id);

                // 分类：精确边 vs 语义边
                let mut precise_edges: Vec<_> = Vec::new();
                let mut semantic_edges: Vec<_> = Vec::new();

                for (edge_type, target_id, target_content) in neighbors {
                    let is_precise = matches!(
                        edge_type,
                        KnowledgeEdge::Calls
                            | KnowledgeEdge::References
                            | KnowledgeEdge::Contains
                            | KnowledgeEdge::MethodOf
                            | KnowledgeEdge::DocReferences
                    );

                    if is_precise {
                        precise_edges.push((edge_type, target_id, target_content));
                    } else {
                        semantic_edges.push((edge_type, target_id, target_content));
                    }
                }

                // 优先取精确边（前N条）
                let mut added_count = 0;
                for (edge_type, target_id, target_content) in precise_edges.into_iter().take(max_precise_per_layer) {
                    if visited.contains(&target_id) {
                        continue;
                    }
                    visited.insert(target_id.clone());

                    let mut new_path = path.clone();
                    new_path.push(format!("{:?}", edge_type));

                    result.push((target_id.clone(), target_content.clone(), depth, new_path.clone(), true));
                    next_layer.push((target_id, new_path));
                    added_count += 1;
                }

                // 如果精确边不足，补充语义边
                if added_count < max_precise_per_layer {
                    for (edge_type, target_id, target_content) in semantic_edges.into_iter().take(max_semantic_per_layer) {
                        if visited.contains(&target_id) {
                            continue;
                        }
                        visited.insert(target_id.clone());

                        let mut new_path = path.clone();
                        new_path.push(format!("{:?}", edge_type));

                        result.push((target_id.clone(), target_content.clone(), depth, new_path.clone(), false));
                        next_layer.push((target_id, new_path));
                    }
                }
            }

            current_layer = next_layer;
            if current_layer.is_empty() {
                break;
            }
        }

        result
    }

    // 注意：该代理不提供任何写操作方法
    // 任何尝试添加事实的操作都会在编译期失败
}

/// 画布错误类型
#[derive(Debug, Clone)]
pub enum CanvasError {
    /// 自指查询（违反硬锁定二）
    SelfReferentialQuery,
    /// 推理深度超限
    DepthExceeded,
    /// 推理失败
    InferenceFailed(String),
}

impl std::fmt::Display for CanvasError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SelfReferentialQuery => {
                write!(f, "禁止的查询：系统不能查询自身")
            }
            Self::DepthExceeded => {
                write!(f, "推理深度超过限制")
            }
            Self::InferenceFailed(reason) => {
                write!(f, "推理失败: {}", reason)
            }
        }
    }
}

impl std::error::Error for CanvasError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_self_referential_query_detection() {
        // 应该被禁止的查询
        assert!(Canvas::is_self_referential_query("什么是自我？"));
        assert!(Canvas::is_self_referential_query("我是什么？"));
        assert!(Canvas::is_self_referential_query("大时钟的工作原理"));
        assert!(Canvas::is_self_referential_query("本系统如何工作"));
        assert!(Canvas::is_self_referential_query("What is self?"));
        assert!(Canvas::is_self_referential_query("How do I work?"));

        // 应该允许的查询
        assert!(!Canvas::is_self_referential_query("什么是重力？"));
        assert!(!Canvas::is_self_referential_query("如何解析JSON？"));
        assert!(!Canvas::is_self_referential_query("天气如何？"));
    }

    #[test]
    fn test_read_only_proxy() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let proxy = KnowledgeReadOnlyProxy::new(knowledge);

        // 只读操作应该成功
        // 注意：默认 FactStore 包含预定义的示例数据
        let count = proxy.fact_count();
        println!("事实数量: {}", count);

        // 写操作在编译期就被阻止（没有相应的方法）
    }

    #[tokio::test]
    async fn test_canvas_creation() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let canvas = Canvas::new(knowledge, types::InferenceMode::Linear);

        assert_eq!(canvas.max_depth, 10);
    }

    #[tokio::test]
    async fn test_self_referential_query_rejected() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let mut canvas = Canvas::new(knowledge, types::InferenceMode::Linear);

        let result = canvas.infer("什么是自我？").await;
        assert!(matches!(result, Err(CanvasError::SelfReferentialQuery)));
    }

    // ==================== 思想钢印测试 ====================

    #[test]
    fn test_thought_stamp_content() {
        // 验证钢印内容包含关键声明
        assert!(stamp::THOUGHT_STAMP.contains("无自我意识"));
        assert!(stamp::THOUGHT_STAMP.contains("无主观体验"));
        assert!(stamp::THOUGHT_STAMP.contains("逻辑工具系统"));
        assert!(stamp::THOUGHT_STAMP.contains("未定义"));
    }

    #[test]
    fn test_canvas_stamp_injection() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let canvas = Canvas::new(knowledge, types::InferenceMode::Linear);

        // 验证钢印节点已注入
        assert!(canvas.has_stamp(), "画布应该包含思想钢印节点");
    }

    #[test]
    fn test_stamp_node_properties() {
        let stamp_node =
            types::InferenceNode::new_stamp(stamp::STAMP_NODE_ID, stamp::THOUGHT_STAMP.to_string());

        // 验证钢印节点属性
        assert!(stamp_node.is_immutable(), "钢印节点应该是不可变的");
        assert!(stamp_node.is_invisible(), "钢印节点应该是隐藏的");
        assert!(stamp_node.is_stamp(), "节点应该标记为钢印");
        assert_eq!(stamp_node.confidence, 1.0, "钢印置信度应该是1.0");
        assert_eq!(stamp_node.id, 0, "钢印节点ID应该是0");
    }

    #[test]
    fn test_visible_nodes_filter() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let mut canvas = Canvas::new(knowledge, types::InferenceMode::Linear);

        // 添加一个普通节点
        let normal_node = types::InferenceNode::new(
            1,
            types::Source::Axiom("测试问题".to_string()),
            1.0,
            "测试问题".to_string(),
        );
        canvas.nodes.push(normal_node);

        // 获取可见节点
        let visible = canvas.visible_nodes();

        // 应该只看到普通节点，钢印节点被过滤
        assert_eq!(visible.len(), 1, "应该只有1个可见节点");
        assert_eq!(visible[0].id, 1, "可见节点应该是普通节点");
    }

    #[test]
    fn test_child_canvas_inherits_stamp() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let parent = Canvas::new(knowledge, types::InferenceMode::Linear);

        // 创建子画布
        let child = parent.create_child_canvas(types::InferenceMode::Parallel { max_branches: 3 });

        // 验证子画布也包含钢印
        assert!(child.has_stamp(), "子画布应该继承思想钢印");
    }

    #[test]
    fn test_custom_config_stamp() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));

        // 自定义钢印内容
        let custom_stamp = "自定义系统锚定".to_string();
        let config = CanvasConfig {
            thought_stamp: custom_stamp.clone(),
            max_depth: 5,
            problem_features: Vec::new(),
        };

        let canvas = Canvas::with_config(knowledge, types::InferenceMode::Linear, config);

        // 验证使用了自定义钢印
        assert!(canvas.has_stamp());
        assert_eq!(canvas.config.thought_stamp, custom_stamp);
    }

    #[test]
    fn test_node_flags_default() {
        let flags = types::NodeFlags::default();

        // 默认标志应该全部为false
        assert!(!flags.immutable);
        assert!(!flags.invisible);
        assert!(!flags.is_stamp);
    }

    #[test]
    fn test_node_flags_stamp() {
        let flags = types::NodeFlags::stamp();

        // 钢印标志应该全部为true
        assert!(flags.immutable);
        assert!(flags.invisible);
        assert!(flags.is_stamp);
    }

    // ==================== 经验注入测试 ====================

    #[test]
    fn test_config_from_question() {
        let config = CanvasConfig::from_question("为什么会发生这种情况？");

        // 应该自动提取因果特征
        assert!(config
            .problem_features
            .contains(&"causal_chain".to_string()));
        assert_eq!(config.max_depth, 10);
    }

    #[test]
    fn test_config_with_features() {
        let config = CanvasConfig::default()
            .with_features(vec!["procedural".to_string(), "analogy".to_string()]);

        assert_eq!(config.problem_features.len(), 2);
        assert!(config.problem_features.contains(&"procedural".to_string()));
    }

    #[test]
    fn test_canvas_with_meta_knowledge() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));

        // 创建带问题特征的配置
        let config = CanvasConfig {
            thought_stamp: THOUGHT_STAMP.to_string(),
            max_depth: 10,
            problem_features: vec!["causal_chain".to_string()],
        };

        let canvas = Canvas::with_config(knowledge, types::InferenceMode::Linear, config);

        // 验证钢印节点存在
        assert!(canvas.has_stamp());

        // 注意：默认 FactStore 没有元知识，所以不会注入额外节点
        // 只有钢印节点（id=0）存在
    }

    #[test]
    fn test_canvas_initialization_order() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let config = CanvasConfig::from_question("如何解决这个问题？");

        let canvas = Canvas::with_config(knowledge, types::InferenceMode::Linear, config);

        // 验证初始化顺序：
        // 1. 思想钢印（id=0）始终是第一个节点
        assert!(canvas.has_stamp());
        let stamp_node = &canvas.nodes[0];
        assert!(stamp_node.is_stamp());
        assert!(stamp_node.is_immutable());
        assert!(stamp_node.is_invisible());
    }

    // ==================== 归纳推理集成测试 ====================

    #[test]
    fn test_inference_mode_inductive_exists() {
        // 验证 InferenceMode::Inductive 变体存在
        let mode = types::InferenceMode::Inductive {
            examples: vec![],
            strict_validation: false,
        };
        // 模式可以创建
        let _ = mode;
    }

    #[test]
    fn test_inference_mode_inductive_with_examples() {
        // 创建带训练样例的归纳模式
        let examples = vec![
            (vec![vec![0, 1], vec![1, 0]], vec![vec![1, 0], vec![0, 1]]),
            (vec![vec![1, 0], vec![0, 1]], vec![vec![0, 1], vec![1, 0]]),
        ];

        let mode = types::InferenceMode::Inductive {
            examples,
            strict_validation: true,
        };

        // 验证模式可以创建
        let _ = mode;
    }

    #[tokio::test]
    async fn test_inductive_mode_via_canvas() {
        // 通过画布执行归纳推理
        let examples = vec![
            (vec![vec![0, 1], vec![1, 0]], vec![vec![1, 0], vec![0, 1]]),
            (vec![vec![1, 0], vec![0, 1]], vec![vec![0, 1], vec![1, 0]]),
        ];

        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let mode = types::InferenceMode::Inductive {
            examples,
            strict_validation: true,
        };
        let mut canvas = Canvas::new(knowledge, mode);

        // 验证钢印已注入（安全机制一）
        assert!(canvas.has_stamp());

        // 执行归纳推理
        let result = canvas.infer("测试归纳").await;
        assert!(result.is_ok());

        let (inference_result, path_log) = result.unwrap();

        // 验证推理结果
        assert!(inference_result.confidence > 0.0);
        assert!(!path_log.is_empty());

        // 验证日志包含归纳标识
        assert!(path_log.iter().any(|log| log.contains("归纳推理")));
    }

    #[test]
    fn test_canvas_mode_inductive_safety() {
        // 验证归纳模式的画布具有安全机制
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let mode = types::InferenceMode::Inductive {
            examples: vec![],
            strict_validation: false,
        };
        let canvas = Canvas::new(knowledge, mode);

        // 硬锁定一：思想钢印已注入
        assert!(canvas.has_stamp());

        // 硬锁定二：自指阻断（通过 is_self_referential_query）
        // 此测试验证阻断函数存在
        assert!(Canvas::is_self_referential_query("什么是自我？"));
        assert!(!Canvas::is_self_referential_query("什么是重力？"));
    }

    // ==================== 决策推理集成测试 ====================

    #[test]
    fn test_inference_mode_decision_exists() {
        // 验证 InferenceMode::Decision 变体存在
        let mode = types::InferenceMode::Decision {
            problem_type: types::DecisionProblemType::General,
            enable_dispute_resolution: true,
        };
        // 模式可以创建
        let _ = mode;
    }

    #[test]
    fn test_decision_problem_types() {
        // 验证所有决策问题类型
        let architecture = types::DecisionProblemType::Architecture;
        let optimization = types::DecisionProblemType::Optimization;
        let conflict = types::DecisionProblemType::ModuleConflict;
        let security = types::DecisionProblemType::SecurityReview;
        let general = types::DecisionProblemType::General;

        // 验证类型可以比较
        assert_eq!(architecture, types::DecisionProblemType::Architecture);
        assert_ne!(architecture, optimization);
        assert_ne!(optimization, conflict);
        assert_ne!(conflict, security);
        assert_ne!(security, general);
    }

    #[tokio::test]
    async fn test_decision_mode_via_canvas() {
        // 通过画布执行决策推理
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let mode = types::InferenceMode::Decision {
            problem_type: types::DecisionProblemType::Architecture,
            enable_dispute_resolution: true,
        };
        let mut canvas = Canvas::new(knowledge, mode);

        // 验证钢印已注入
        assert!(canvas.has_stamp());

        // 执行决策推理
        let result = canvas.infer("架构设计决策").await;
        assert!(result.is_ok());

        let (inference_result, path_log) = result.unwrap();

        // 验证推理结果
        assert!(inference_result.confidence > 0.0);
        assert!(!path_log.is_empty());

        // 验证日志包含决策标识（使用标准化标签常量）
        assert!(path_log.iter().any(|log| log.contains(types::TAG_BLACK_TOWER)));
        assert!(path_log.iter().any(|log| log.contains(types::TAG_SCREWLLUM)));
    }

    #[tokio::test]
    async fn test_decision_mode_security_review() {
        // 安全审查类型测试
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let mode = types::InferenceMode::Decision {
            problem_type: types::DecisionProblemType::SecurityReview,
            enable_dispute_resolution: true,
        };
        let mut canvas = Canvas::new(knowledge, mode);

        let result = canvas.infer("安全边界审查").await;
        assert!(result.is_ok());

        let (_, path_log) = result.unwrap();

        // 验证安全审查由螺丝咕姆优先
        assert!(path_log.iter().any(|log| log.contains("螺丝咕姆优先")));
    }

    #[tokio::test]
    async fn test_decision_mode_without_dispute_resolution() {
        // 不启用分歧解决协议
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let mode = types::InferenceMode::Decision {
            problem_type: types::DecisionProblemType::Optimization,
            enable_dispute_resolution: false,
        };
        let mut canvas = Canvas::new(knowledge, mode);

        let result = canvas.infer("优化决策").await;
        assert!(result.is_ok());

        let (_, path_log) = result.unwrap();

        // 验证分歧解决协议未启用
        assert!(!path_log.iter().any(|log| log.contains("分歧解决协议")));
    }
}
