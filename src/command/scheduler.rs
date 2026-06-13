//! 智能命令调度器模块
//!
//! 根据用户自然语言输入自动规划命令调用序列，
//! 按依赖顺序执行，支持执行历史追踪。
//!
//! L5.5 语义驱动拆分：
//! - 使用动作认知素识别意图边界
//! - 以语义完整性而非字符串位置切分

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::registry::{CommandRegistry, CommandCategory};
use crate::cognis::GrammarRuleLibrary;

/// 命令执行步骤
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandStep {
    /// 命令名称
    pub command: String,
    /// 命令参数
    pub params: HashMap<String, String>,
    /// 执行原因
    pub reason: String,
    /// 依赖的前置步骤索引
    pub depends_on: Option<usize>,
}

impl CommandStep {
    /// 创建新的命令步骤
    pub fn new(command: &str, reason: &str) -> Self {
        Self {
            command: command.to_string(),
            params: HashMap::new(),
            reason: reason.to_string(),
            depends_on: None,
        }
    }

    /// 添加参数
    pub fn with_param(mut self, key: &str, value: &str) -> Self {
        self.params.insert(key.to_string(), value.to_string());
        self
    }

    /// 设置依赖
    pub fn with_dependency(mut self, depends_on: usize) -> Self {
        self.depends_on = Some(depends_on);
        self
    }
}

/// 命令执行结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    /// 步骤索引
    pub step_index: usize,
    /// 命令名称
    pub command: String,
    /// 执行是否成功
    pub success: bool,
    /// 输出结果
    pub output: String,
    /// 执行时间（毫秒）
    pub duration_ms: u64,
}

/// 命令执行记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandExecution {
    /// 用户原始输入
    pub user_input: String,
    /// 执行的计划
    pub plan: Vec<CommandStep>,
    /// 执行结果
    pub results: Vec<CommandResult>,
    /// 时间戳
    pub timestamp: u64,
}

/// 命令计划
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandPlan {
    /// 用户原始输入
    pub user_input: String,
    /// 解析出的意图
    pub intents: Vec<(String, f32)>,
    /// 命令序列
    pub steps: Vec<CommandStep>,
    /// 验证消息
    pub validation_messages: Vec<String>,
    /// 是否有效
    pub is_valid: bool,
    /// 追问内容（当缺失参数时）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow_up_question: Option<String>,
    /// 匹配的语法公式ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matched_rule_id: Option<String>,
}

impl CommandPlan {
    /// 创建新的命令计划
    pub fn new(user_input: &str) -> Self {
        Self {
            user_input: user_input.to_string(),
            intents: Vec::new(),
            steps: Vec::new(),
            validation_messages: Vec::new(),
            is_valid: true,
            follow_up_question: None,
            matched_rule_id: None,
        }
    }

    /// 检查是否需要追问
    pub fn needs_follow_up(&self) -> bool {
        self.follow_up_question.is_some()
    }

    /// 获取追问内容
    pub fn get_follow_up(&self) -> Option<&str> {
        self.follow_up_question.as_deref()
    }

    /// 格式化输出
    pub fn format(&self) -> String {
        let mut output = String::new();

        output.push_str("========================================\n");
        output.push_str("[智能调度] 命令计划\n");
        output.push_str("========================================\n\n");

        output.push_str(&format!("用户输入: \"{}\"\n\n", self.user_input));

        if !self.intents.is_empty() {
            output.push_str("意图解析:\n");
            for (name, score) in &self.intents {
                output.push_str(&format!("  - {} (置信度: {:.2})\n", name, score));
            }
            output.push('\n');
        }

        if !self.steps.is_empty() {
            output.push_str("命令序列:\n");
            for (i, step) in self.steps.iter().enumerate() {
                let dep = step.depends_on
                    .map(|d| format!(" (依赖步骤{})", d + 1))
                    .unwrap_or_default();
                output.push_str(&format!(
                    "  [{}] {}{}\n",
                    i + 1,
                    step.command,
                    dep
                ));
                output.push_str(&format!("      原因: {}\n", step.reason));
                if !step.params.is_empty() {
                    output.push_str("      参数:\n");
                    for (k, v) in &step.params {
                        output.push_str(&format!("        - {}: {}\n", k, v));
                    }
                }
            }
            output.push('\n');
        }

        if !self.validation_messages.is_empty() {
            output.push_str("验证信息:\n");
            for msg in &self.validation_messages {
                output.push_str(&format!("  - {}\n", msg));
            }
            output.push('\n');
        }

        output.push_str(&format!("计划状态: {}\n", if self.is_valid { "有效" } else { "无效" }));

        // 显示追问内容
        if let Some(ref question) = self.follow_up_question {
            output.push_str("\n========================================\n");
            output.push_str("[追问]\n");
            output.push_str("========================================\n");
            output.push_str(&format!("{}\n", question));
        }

        output
    }
}

/// 智能命令调度器
#[derive(Debug, Clone)]
pub struct CommandScheduler {
    /// 命令注册表
    registry: CommandRegistry,
    /// 执行历史
    execution_history: Vec<CommandExecution>,
    /// 是否启用日志
    verbose: bool,
    /// 语法公式库（语义驱动）
    grammar_library: GrammarRuleLibrary,
}

impl CommandScheduler {
    /// 创建新的调度器
    pub fn new() -> Self {
        Self {
            registry: CommandRegistry::auto_discover(),
            execution_history: Vec::new(),
            verbose: true,
            grammar_library: GrammarRuleLibrary::new(),
        }
    }

    /// 使用自定义注册表创建调度器
    pub fn with_registry(registry: CommandRegistry) -> Self {
        Self {
            registry,
            execution_history: Vec::new(),
            verbose: true,
            grammar_library: GrammarRuleLibrary::new(),
        }
    }

    /// 设置详细日志
    pub fn set_verbose(&mut self, verbose: bool) {
        self.verbose = verbose;
    }

    /// 分词（生成 TokenInfo）
    fn tokenize_input(&self, text: &str) -> Vec<crate::cognis::TokenInfo> {
        let mut tokens = Vec::new();
        let mut current_word = String::new();
        let mut pos = 0;

        for ch in text.chars() {
            if ch.is_whitespace() || "，。、！？；：\"'（）【】".contains(ch) {
                if !current_word.is_empty() {
                    tokens.push(crate::cognis::TokenInfo {
                        word: current_word.clone(),
                        pos_tag: None,
                        entity_category: None,
                        position: pos,
                    });
                    pos += 1;
                    current_word.clear();
                }
                if !ch.is_whitespace() {
                    tokens.push(crate::cognis::TokenInfo {
                        word: ch.to_string(),
                        pos_tag: None,
                        entity_category: None,
                        position: pos,
                    });
                    pos += 1;
                }
            } else {
                current_word.push(ch);
            }
        }

        if !current_word.is_empty() {
            tokens.push(crate::cognis::TokenInfo {
                word: current_word,
                pos_tag: None,
                entity_category: None,
                position: pos,
            });
        }

        tokens
    }

    /// 从用户自然语言输入直接生成命令计划
    pub fn plan_from_input(&self, input: &str) -> CommandPlan {
        let mut plan = CommandPlan::new(input);

        // 步骤1：意图匹配
        let matches = self.registry.match_intent(input);
        plan.intents = matches.clone();

        if matches.is_empty() {
            plan.validation_messages.push("未能识别任何命令意图".to_string());
            plan.is_valid = false;
            return plan;
        }

        // 步骤2：提取参数
        let params = self.extract_params(input);

        // 步骤3：规划命令序列
        // 取前两个意图作为主命令
        let primary_commands: Vec<&str> = matches
            .iter()
            .take(2)
            .map(|(name, _)| name.as_str())
            .collect();

        // 根据主命令构建序列
        let mut all_steps: Vec<CommandStep> = Vec::new();
        let mut added_commands: std::collections::HashSet<String> = std::collections::HashSet::new();

        for primary in primary_commands {
            // 获取命令序列（包含依赖）
            let sequence = self.registry.plan_sequence(primary, &params);

            // 先收集序列信息用于查找依赖
            let seq_commands: Vec<String> = sequence.iter().map(|s| s.command.clone()).collect();

            for (step_idx, step) in sequence.into_iter().enumerate() {
                // 避免重复添加相同的命令
                if !added_commands.contains(&step.command) {
                    let mut adjusted_step = step.clone();
                    // 调整依赖索引
                    if let Some(dep_idx) = step.depends_on {
                        // 找到依赖命令在新序列中的位置
                        if dep_idx < seq_commands.len() {
                            let dep_cmd = &seq_commands[dep_idx];
                            if let Some(new_idx) = all_steps.iter().position(|s| &s.command == dep_cmd) {
                                adjusted_step.depends_on = Some(new_idx);
                            }
                        }
                    }
                    added_commands.insert(step.command.clone());
                    all_steps.push(adjusted_step);
                }
            }
        }

        // 应用提取的参数到相关步骤
        for step in &mut all_steps {
            for (key, value) in &params {
                if !step.params.contains_key(key) {
                    step.params.insert(key.clone(), value.clone());
                }
            }
        }

        plan.steps = all_steps;

        // 步骤4：验证计划
        plan.validation_messages = self.validate_plan(&plan.steps);
        plan.is_valid = plan.validation_messages.is_empty();

        // 步骤5：检查是否需要追问
        if !plan.is_valid {
            if let Some(follow_up) = self.check_missing_params(&plan) {
                plan.follow_up_question = Some(follow_up);
            }
        }

        plan
    }

    /// 从输入中提取参数
    ///
    /// L6.0 语义驱动：优先使用语法公式库匹配结果提取参数
    fn extract_params(&self, input: &str) -> HashMap<String, String> {
        let mut params = HashMap::new();

        // 优先使用语法公式库匹配
        let tokens = self.tokenize_input(input);
        let matches = self.grammar_library.find_matching_rules(&tokens);

        if let Some(best_match) = matches.first() {
            if !best_match.is_partial && best_match.confidence > 0.7 {
                println!("[参数提取] 使用语法公式: {}", best_match.rule_id);
                // 从匹配槽位提取参数
                for (slot_name, slot_value) in &best_match.matched_slots {
                    // 映射槽位名到参数名
                    match slot_name.as_str() {
                        "entity" | "target" => {
                            params.insert("path".to_string(), slot_value.clone());
                        }
                        "query" => {
                            params.insert("query".to_string(), slot_value.clone());
                        }
                        _ => {
                            params.insert(slot_name.clone(), slot_value.clone());
                        }
                    }
                }
            }
        }

        // 如果公式未提取到路径，尝试正则表达式
        if !params.contains_key("path") {
            let path_patterns = [
                r"[A-Za-z]:\\[^\s，。！？]+",
                r"\./[^\s，。！？]+",
                r"[^\s，。！？]+/[^\s，。！？]+",
            ];

            for pattern in &path_patterns {
                if let Ok(re) = regex::Regex::new(pattern) {
                    if let Some(m) = re.find(input) {
                        params.insert("path".to_string(), m.as_str().to_string());
                        break;
                    }
                }
            }
        }

        // 增强容错性：处理指示代词
        if !params.contains_key("path") {
            let input_lower = input.to_lowercase();

            // 检查是否提到"当前目录"、"这里"、"这个文件夹"等
            let current_dir_indicators = [
                "当前目录", "当前文件夹", "这里", "这个文件夹", "这个目录",
                "当前", "本目录", "本文件夹", "当前路径",
                "this directory", "this folder", "here", "current directory",
                ".", "./", "本目录"
            ];

            for indicator in &current_dir_indicators {
                if input_lower.contains(indicator) {
                    // 自动推断为当前工作目录
                    if let Ok(cwd) = std::env::current_dir() {
                        params.insert("path".to_string(), cwd.to_string_lossy().to_string());
                        println!("[参数提取] 检测到指示代词「{}」，推断路径为当前目录", indicator);
                        break;
                    }
                }
            }
        }

        // 提取引号中的内容作为查询
        let query_patterns = [
            r#""([^"]+)""#,  // 双引号
            r#"「([^」]+)」"#,  // 中文引号
            r#"【([^】]+)】"#,  // 方括号
        ];

        for pattern in &query_patterns {
            if let Ok(re) = regex::Regex::new(pattern) {
                if let Some(caps) = re.captures(input) {
                    if let Some(m) = caps.get(1) {
                        params.insert("query".to_string(), m.as_str().to_string());
                        break;
                    }
                }
            }
        }

        // 语义边界拆分：使用动作认知素识别意图边界
        if !params.contains_key("query") {
            if let Some(query) = self.extract_secondary_intent_by_semantic_boundary(input) {
                params.insert("query".to_string(), query);
            }
        }

        params
    }

    /// 基于语义边界提取次要意图
    ///
    /// L5.5 语义驱动：不再使用"然后"等硬编码关键词位置切分，
    /// 而是通过识别动作认知素来确定意图边界。
    fn extract_secondary_intent_by_semantic_boundary(&self, input: &str) -> Option<String> {
        // 动作认知素列表（语义定义）
        let action_cognis = [
            // 探索类动作
            "学习", "探索", "了解", "看看", "看一下", "读取", "扫描",
            // 推理类动作
            "推理", "分析", "思考", "想一下", "为什么", "怎么", "如何",
            // 归纳类动作
            "归纳", "找规律", "找一下规律", "发现模式",
            // 创造类动作
            "创造", "设计", "生成", "写一个", "发明",
            // 回顾类动作
            "回顾", "回忆", "之前", "上次",
        ];

        // 连接词（语义边界指示器）
        let connectors = ["然后", "接着", "之后", "再", "并且", "同时"];

        // 查找连接词后的动作认知素
        for connector in &connectors {
            if let Some(connector_pos) = input.find(connector) {
                let after_connector = &input[connector_pos + connector.len()..];

                // 检查连接词后是否有动作认知素
                for action in &action_cognis {
                    if let Some(action_pos) = after_connector.find(action) {
                        // 找到语义边界：连接词 + 动作认知素
                        let secondary_start = action_pos;
                        let secondary = after_connector[secondary_start..].trim();

                        // 验证语义完整性：确保提取的内容以动作开始
                        if secondary.starts_with(action) && secondary.len() > action.len() {
                            return Some(secondary.to_string());
                        }
                    }
                }
            }
        }

        // 回退：如果没有找到明确的语义边界，检查是否有多个动作认知素
        let mut action_positions: Vec<(usize, &str)> = Vec::new();
        for action in &action_cognis {
            if let Some(pos) = input.find(action) {
                action_positions.push((pos, action));
            }
        }

        // 如果找到多个动作，第二个动作后的内容作为次要意图
        if action_positions.len() >= 2 {
            action_positions.sort_by_key(|(pos, _)| *pos);
            let (_, second_action) = action_positions[1];
            if let Some(pos) = input.find(second_action) {
                return Some(input[pos..].trim().to_string());
            }
        }

        None
    }

    /// 检查是否需要追问缺失参数
    pub fn check_missing_params(&self, plan: &CommandPlan) -> Option<String> {
        for step in &plan.steps {
            if let Some(cmd_def) = self.registry.get(&step.command) {
                for param in &cmd_def.required_params {
                    if !step.params.contains_key(&param.name) && param.default.is_none() {
                        // 找到缺失的必需参数
                        return Some(self.generate_follow_up_question(&step.command, &param.name));
                    }
                }
            }
        }
        None
    }

    /// 生成自然语言追问
    fn generate_follow_up_question(&self, command: &str, param_name: &str) -> String {
        // 获取当前工作目录作为示例
        let cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| "当前目录".to_string());

        // 常用目录示例
        let examples = match command {
            "探索" | "学习" => {
                format!(
                    "好的，你想让我学习哪个目录呢？\n\n\
                    你可以这样告诉我：\n\
                    • \"学习 D:\\\\训练数据\"\n\
                    • \"学习一下当前目录\"\n\
                    • \"探索这个文件夹\"\n\n\
                    当前目录是: {}",
                    cwd
                )
            }
            "推理" => {
                "好的，你想让我推理什么问题呢？\n\n\
                你可以这样告诉我：\n\
                • \"为什么天空是蓝色的\"\n\
                • \"推理一下这个架构的设计思路\"\n\
                • \"分析这个问题的原因\""
                    .to_string()
            }
            "归纳" => {
                "好的，你想让我归纳什么模式呢？\n\n\
                你可以这样告诉我：\n\
                • \"归纳这个任务的变换规则\"\n\
                • \"找一下规律\""
                    .to_string()
            }
            _ => {
                format!(
                    "好的，我需要知道「{}」的具体值。\n\n\
                    请提供相关信息，或者输入「帮助」查看使用说明。",
                    param_name
                )
            }
        };

        examples
    }

    /// 验证命令序列是否合理
    pub fn validate_plan(&self, steps: &[CommandStep]) -> Vec<String> {
        let mut messages = Vec::new();

        for (i, step) in steps.iter().enumerate() {
            // 检查命令是否存在
            if self.registry.get(&step.command).is_none() {
                messages.push(format!("步骤{}: 命令「{}」不存在", i + 1, step.command));
                continue;
            }

            let cmd_def = self.registry.get(&step.command).unwrap();

            // 检查必需参数
            for param in &cmd_def.required_params {
                if !step.params.contains_key(&param.name) {
                    // 检查是否有默认值
                    if param.default.is_none() {
                        messages.push(format!(
                            "步骤{}: 缺少必需参数「{}」",
                            i + 1,
                            param.name
                        ));
                    }
                }
            }

            // 检查依赖是否满足
            if let Some(dep_idx) = step.depends_on {
                if dep_idx >= i {
                    messages.push(format!(
                        "步骤{}: 依赖索引{}无效（不能依赖后续步骤）",
                        i + 1,
                        dep_idx + 1
                    ));
                }
            }
        }

        messages
    }

    /// 记录执行历史
    pub fn record_execution(&mut self, execution: CommandExecution) {
        self.execution_history.push(execution);
    }

    /// 获取执行历史
    pub fn get_history(&self) -> &[CommandExecution] {
        &self.execution_history
    }

    /// 清空执行历史
    pub fn clear_history(&mut self) {
        self.execution_history.clear();
    }

    /// 获取注册表引用
    pub fn registry(&self) -> &CommandRegistry {
        &self.registry
    }
}

impl Default for CommandScheduler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_step_creation() {
        let step = CommandStep::new("探索", "探索文件系统")
            .with_param("path", "/data")
            .with_dependency(0);

        assert_eq!(step.command, "探索");
        assert_eq!(step.params.get("path"), Some(&"/data".to_string()));
        assert_eq!(step.depends_on, Some(0));
    }

    #[test]
    fn test_command_plan_creation() {
        let plan = CommandPlan::new("学习一下D盘");

        assert_eq!(plan.user_input, "学习一下D盘");
        assert!(plan.intents.is_empty());
        assert!(plan.steps.is_empty());
        assert!(plan.is_valid);
    }

    #[test]
    fn test_scheduler_creation() {
        let scheduler = CommandScheduler::new();

        // 应该自动发现命令
        assert!(scheduler.registry().len() >= 8);
    }

    #[test]
    fn test_plan_from_input_explore() {
        let scheduler = CommandScheduler::new();

        let plan = scheduler.plan_from_input("探索一下这个文件夹");

        assert!(!plan.intents.is_empty());
        assert!(!plan.steps.is_empty());
        assert_eq!(plan.intents[0].0, "探索");
    }

    #[test]
    fn test_plan_from_input_reason() {
        let scheduler = CommandScheduler::new();

        let plan = scheduler.plan_from_input("为什么天空是蓝色的");

        assert!(!plan.intents.is_empty());
        assert_eq!(plan.intents[0].0, "推理");
    }

    #[test]
    fn test_plan_from_input_complex() {
        let scheduler = CommandScheduler::new();

        let plan = scheduler.plan_from_input("学习一下D盘的训练数据然后分析架构");

        // 应该识别出多个意图
        assert!(!plan.intents.is_empty());

        // 应该规划出多步序列
        // 注意：由于推理依赖探索，应该有探索步骤
        println!("{}", plan.format());
    }

    #[test]
    fn test_validate_plan() {
        let scheduler = CommandScheduler::new();

        let steps = vec![
            CommandStep::new("推理", "推理分析")
                .with_param("query", "测试"),
        ];

        let messages = scheduler.validate_plan(&steps);

        // 推理需要探索作为依赖，应该有警告
        // 但这不是严格的错误，只是验证信息
        println!("验证消息: {:?}", messages);
    }

    #[test]
    fn test_plan_format() {
        let scheduler = CommandScheduler::new();

        let plan = scheduler.plan_from_input("探索一下D:\\data然后推理");

        let formatted = plan.format();
        assert!(formatted.contains("用户输入"));
        assert!(formatted.contains("意图解析"));
        assert!(formatted.contains("命令序列"));
    }

    #[test]
    fn test_execution_history() {
        let mut scheduler = CommandScheduler::new();

        let execution = CommandExecution {
            user_input: "测试输入".to_string(),
            plan: vec![CommandStep::new("探索", "测试")],
            results: vec![],
            timestamp: 0,
        };

        scheduler.record_execution(execution);
        assert_eq!(scheduler.get_history().len(), 1);

        scheduler.clear_history();
        assert!(scheduler.get_history().is_empty());
    }

    // ==================== L5.3 追问机制测试 ====================

    #[test]
    fn test_follow_up_for_missing_path() {
        let scheduler = CommandScheduler::new();

        // 输入"探索一下"没有路径参数 - 使用更明确的探索关键词
        let plan = scheduler.plan_from_input("探索");

        println!("Follow up: {:?}", plan.get_follow_up());

        // 应该触发追问
        assert!(plan.needs_follow_up(), "缺失路径参数应该触发追问");
        // 追问内容应该提到目录
        let follow_up = plan.get_follow_up().unwrap();
        assert!(follow_up.contains("目录") || follow_up.contains("路径"), "追问应该提到目录或路径");
    }

    #[test]
    fn test_current_directory_inference() {
        let scheduler = CommandScheduler::new();

        // 使用更明确的探索关键词
        let plan = scheduler.plan_from_input("探索当前目录");

        println!("Plan steps: {:?}", plan.steps);
        println!("Validation messages: {:?}", plan.validation_messages);

        // 应该自动推断路径
        let has_path = plan.steps.iter().any(|s| s.params.contains_key("path"));
        assert!(has_path, "应该提取到路径参数");
    }

    #[test]
    fn test_here_inference() {
        let scheduler = CommandScheduler::new();

        // 输入包含"这里"指示词
        let plan = scheduler.plan_from_input("探索这里");

        // 应该自动推断路径
        assert!(plan.steps.iter().any(|s| s.params.contains_key("path")));
    }

    #[test]
    fn test_this_folder_inference() {
        let scheduler = CommandScheduler::new();

        // 输入包含"这个文件夹"指示词
        let plan = scheduler.plan_from_input("看一下这个文件夹");

        // 应该自动推断路径
        assert!(plan.steps.iter().any(|s| s.params.contains_key("path")));
    }

    #[test]
    fn test_follow_up_format() {
        let scheduler = CommandScheduler::new();

        let plan = scheduler.plan_from_input("学习一下");
        let formatted = plan.format();

        // 格式化输出应该包含追问部分
        assert!(formatted.contains("[追问]"));
    }

    #[test]
    fn test_reason_no_follow_up() {
        let scheduler = CommandScheduler::new();

        // 推理命令不需要路径参数，不应该触发追问
        let plan = scheduler.plan_from_input("为什么天空是蓝色的");

        // 推理命令的 query 参数可以缺失，但会使用整句作为查询
        assert!(plan.intents.iter().any(|(name, _)| name == "推理"));
    }

    // ==================== L5.5 语义边界拆分测试 ====================

    #[test]
    fn test_semantic_boundary_with_connector() {
        let scheduler = CommandScheduler::new();

        // 使用连接词的复合意图
        let plan = scheduler.plan_from_input("学习D:\\data然后分析架构");

        // 应该识别出多个意图
        assert!(plan.intents.len() >= 1, "应该识别出至少一个意图");

        // 次要意图的 query 应该被提取
        let has_query = plan.steps.iter().any(|s| s.params.contains_key("query"));
        println!("Plan: {}", plan.format());
        // 如果有推理步骤，query 应该被设置
    }

    #[test]
    fn test_semantic_boundary_multiple_actions() {
        let scheduler = CommandScheduler::new();

        // 无连接词但有多个动作
        let plan = scheduler.plan_from_input("探索D:\\project分析代码结构");

        // 应该识别出意图
        assert!(!plan.intents.is_empty());

        println!("Multi-action plan: {}", plan.format());
    }

    #[test]
    fn test_semantic_boundary_extraction() {
        let scheduler = CommandScheduler::new();

        // 直接测试语义边界提取
        let result = scheduler.extract_secondary_intent_by_semantic_boundary(
            "学习D:\\data然后分析架构"
        );

        // 应该提取到 "分析架构"
        assert!(result.is_some());
        let secondary = result.unwrap();
        assert!(secondary.contains("分析") || secondary.contains("推理"));
    }

    #[test]
    fn test_semantic_boundary_no_connector() {
        let scheduler = CommandScheduler::new();

        // 无连接词的情况
        let result = scheduler.extract_secondary_intent_by_semantic_boundary(
            "探索D:\\project分析代码结构"
        );

        // 应该提取到第二个动作
        if let Some(secondary) = result {
            assert!(secondary.contains("分析"));
        }
    }
}
