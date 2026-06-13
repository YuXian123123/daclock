//! 命令注册表模块
//!
//! 统一管理所有CLI命令的定义、别名、参数和触发条件。
//! 支持自动发现已实现的命令，并根据用户自然语言输入匹配命令。

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 参数定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamDef {
    /// 参数名
    pub name: String,
    /// 参数类型
    pub param_type: ParamType,
    /// 参数描述
    pub description: String,
    /// 默认值
    pub default: Option<String>,
}

impl ParamDef {
    pub fn new(name: &str, param_type: ParamType, description: &str) -> Self {
        Self {
            name: name.to_string(),
            param_type,
            description: description.to_string(),
            default: None,
        }
    }

    pub fn with_default(mut self, default: &str) -> Self {
        self.default = Some(default.to_string());
        self
    }
}

/// 参数类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParamType {
    /// 字符串
    String,
    /// 路径
    Path,
    /// 整数
    Integer,
    /// 布尔值
    Boolean,
    /// 枚举值
    Enum,
}

/// 意图触发器
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntentTrigger {
    /// 触发关键词
    pub keywords: Vec<String>,
    /// 匹配权重（0.0-1.0）
    pub weight: f32,
}

impl IntentTrigger {
    pub fn new(keywords: Vec<&str>, weight: f32) -> Self {
        Self {
            keywords: keywords.iter().map(|s| s.to_string()).collect(),
            weight,
        }
    }
}

/// 命令定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandDefinition {
    /// 命令名
    pub name: String,
    /// 命令别名
    pub aliases: Vec<String>,
    /// 功能描述
    pub description: String,
    /// 必需参数
    pub required_params: Vec<ParamDef>,
    /// 可选参数
    pub optional_params: Vec<ParamDef>,
    /// 返回类型描述
    pub return_type: String,
    /// 依赖的其他命令
    pub dependencies: Vec<String>,
    /// 触发该命令的意图关键词
    pub triggers: Vec<IntentTrigger>,
    /// 命令分类
    pub category: CommandCategory,
}

impl CommandDefinition {
    /// 创建新的命令定义
    pub fn new(name: &str, description: &str) -> Self {
        Self {
            name: name.to_string(),
            aliases: Vec::new(),
            description: description.to_string(),
            required_params: Vec::new(),
            optional_params: Vec::new(),
            return_type: String::new(),
            dependencies: Vec::new(),
            triggers: Vec::new(),
            category: CommandCategory::General,
        }
    }

    /// 添加别名
    pub fn with_alias(mut self, alias: &str) -> Self {
        self.aliases.push(alias.to_string());
        self
    }

    /// 添加必需参数
    pub fn with_required_param(mut self, param: ParamDef) -> Self {
        self.required_params.push(param);
        self
    }

    /// 添加可选参数
    pub fn with_optional_param(mut self, param: ParamDef) -> Self {
        self.optional_params.push(param);
        self
    }

    /// 设置返回类型
    pub fn with_return_type(mut self, return_type: &str) -> Self {
        self.return_type = return_type.to_string();
        self
    }

    /// 添加依赖命令
    pub fn with_dependency(mut self, dependency: &str) -> Self {
        self.dependencies.push(dependency.to_string());
        self
    }

    /// 添加意图触发器
    pub fn with_trigger(mut self, trigger: IntentTrigger) -> Self {
        self.triggers.push(trigger);
        self
    }

    /// 设置分类
    pub fn with_category(mut self, category: CommandCategory) -> Self {
        self.category = category;
        self
    }

    /// 获取所有匹配关键词
    pub fn all_keywords(&self) -> Vec<&str> {
        let mut keywords: Vec<&str> = Vec::new();
        keywords.push(&self.name);
        for alias in &self.aliases {
            keywords.push(alias);
        }
        for trigger in &self.triggers {
            for kw in &trigger.keywords {
                keywords.push(kw);
            }
        }
        keywords
    }
}

/// 命令分类
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommandCategory {
    /// 探索类
    Exploration,
    /// 推理类
    Reasoning,
    /// 学习类
    Learning,
    /// 分析类
    Analysis,
    /// 管理类
    Management,
    /// 通用类
    General,
}

/// 命令注册表
#[derive(Debug, Clone, Default)]
pub struct CommandRegistry {
    /// 命令映射（名称 -> 定义）
    commands: HashMap<String, CommandDefinition>,
    /// 别名映射（别名 -> 主命令名）
    alias_map: HashMap<String, String>,
    /// 关键词索引（关键词 -> 命令名列表）
    keyword_index: HashMap<String, Vec<String>>,
}

impl CommandRegistry {
    /// 创建新的命令注册表
    pub fn new() -> Self {
        Self::default()
    }

    /// 注册一个新命令
    pub fn register(&mut self, command: CommandDefinition) {
        let name = command.name.clone();

        // 建立别名映射
        for alias in &command.aliases {
            self.alias_map.insert(alias.clone(), name.clone());
        }

        // 建立关键词索引
        for trigger in &command.triggers {
            for keyword in &trigger.keywords {
                self.keyword_index
                    .entry(keyword.clone())
                    .or_insert_with(Vec::new)
                    .push(name.clone());
            }
        }
        // 同时索引命令名本身
        self.keyword_index
            .entry(name.clone())
            .or_insert_with(Vec::new)
            .push(name.clone());

        // 存储命令定义
        self.commands.insert(name, command);
    }

    /// 根据名称或别名获取命令
    pub fn get(&self, name: &str) -> Option<&CommandDefinition> {
        // 直接查找
        if let Some(cmd) = self.commands.get(name) {
            return Some(cmd);
        }
        // 通过别名查找
        if let Some(real_name) = self.alias_map.get(name) {
            return self.commands.get(real_name);
        }
        None
    }

    /// 根据用户输入匹配最可能的命令
    ///
    /// # 返回
    /// - 命令名和匹配分数的列表，按分数降序排列
    pub fn match_intent(&self, input: &str) -> Vec<(String, f32)> {
        let input_lower = input.to_lowercase();
        let mut scores: HashMap<String, f32> = HashMap::new();

        // 分词
        let tokens: Vec<&str> = input_lower
            .split(|c: char| c.is_whitespace() || "，。、！？；：".contains(c))
            .filter(|s| !s.is_empty())
            .collect();

        // 对每个词，查找匹配的命令
        for token in &tokens {
            // 精确匹配关键词
            if let Some(cmd_names) = self.keyword_index.get(*token) {
                for cmd_name in cmd_names {
                    if let Some(cmd) = self.commands.get(cmd_name) {
                        // 找到该关键词对应的触发器权重
                        for trigger in &cmd.triggers {
                            if trigger.keywords.contains(&token.to_string()) {
                                *scores.entry(cmd_name.clone()).or_insert(0.0) += trigger.weight;
                            }
                        }
                    }
                }
            }

            // 模糊匹配（包含）
            for (keyword, cmd_names) in &self.keyword_index {
                if keyword.contains(token) || token.contains(keyword) {
                    for cmd_name in cmd_names {
                        *scores.entry(cmd_name.clone()).or_insert(0.0) += 0.3;
                    }
                }
            }
        }

        // 按分数排序
        let mut result: Vec<(String, f32)> = scores.into_iter().collect();
        result.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        // 归一化分数
        if let Some(max_score) = result.first().map(|(_, s)| *s) {
            if max_score > 0.0 {
                for ( _, score) in &mut result {
                    *score /= max_score;
                }
            }
        }

        result
    }

    /// 根据主命令和参数，规划完整的命令调用序列
    pub fn plan_sequence(
        &self,
        primary: &str,
        _params: &HashMap<String, String>,
    ) -> Vec<super::scheduler::CommandStep> {
        use super::scheduler::CommandStep;

        let mut sequence = Vec::new();

        // 获取主命令
        let primary_cmd = match self.get(primary) {
            Some(cmd) => cmd,
            None => {
                // 命令不存在，返回空序列
                return sequence;
            }
        };

        // 添加依赖命令
        for (i, dep_name) in primary_cmd.dependencies.iter().enumerate() {
            if let Some(dep_cmd) = self.get(dep_name) {
                sequence.push(CommandStep {
                    command: dep_name.clone(),
                    params: HashMap::new(),
                    reason: format!("依赖命令: {}", dep_cmd.description),
                    depends_on: if i > 0 { Some(i - 1) } else { None },
                });
            }
        }

        // 添加主命令
        let depends_on = if sequence.is_empty() {
            None
        } else {
            Some(sequence.len() - 1)
        };

        sequence.push(CommandStep {
            command: primary.to_string(),
            params: HashMap::new(),
            reason: format!("主命令: {}", primary_cmd.description),
            depends_on,
        });

        sequence
    }

    /// 自动扫描所有已实现的CLI命令，构建注册表
    pub fn auto_discover() -> Self {
        let mut registry = Self::new();

        // 注册探索命令
        registry.register(
            CommandDefinition::new("探索", "探索文件系统并构建知识库")
                .with_alias("学习")
                .with_alias("了解")
                .with_alias("扫描")
                .with_required_param(ParamDef::new("path", ParamType::Path, "要探索的路径"))
                .with_optional_param(ParamDef::new("depth", ParamType::Integer, "探索深度").with_default("10"))
                .with_return_type("知识库")
                .with_trigger(IntentTrigger::new(
                    vec!["学习", "探索", "了解", "扫描", "分析", "读取", "读取文件"],
                    1.0,
                ))
                .with_trigger(IntentTrigger::new(
                    vec!["看一下", "看一看", "看看"],
                    0.8,
                ))
                .with_category(CommandCategory::Exploration)
        );

        // 注册推理命令
        registry.register(
            CommandDefinition::new("推理", "基于知识库进行逻辑推理")
                .with_alias("思考")
                .with_alias("推导")
                .with_alias("演绎")
                .with_required_param(ParamDef::new("query", ParamType::String, "推理问题"))
                .with_return_type("推理结果")
                .with_dependency("探索")
                .with_trigger(IntentTrigger::new(
                    vec!["推理", "思考", "推导", "演绎", "为什么", "原因"],
                    1.0,
                ))
                .with_trigger(IntentTrigger::new(
                    vec!["分析", "理解", "解释"],
                    0.7,
                ))
                .with_category(CommandCategory::Reasoning)
        );

        // 注册归纳命令
        registry.register(
            CommandDefinition::new("归纳", "从训练数据中归纳变换规则")
                .with_alias("学习规则")
                .with_alias("模式识别")
                .with_required_param(ParamDef::new("task", ParamType::Path, "任务文件路径"))
                .with_return_type("归纳规则")
                .with_trigger(IntentTrigger::new(
                    vec!["归纳", "学习规则", "模式识别", "找规律"],
                    1.0,
                ))
                .with_trigger(IntentTrigger::new(
                    vec!["训练", "学习"],
                    0.8,
                ))
                .with_category(CommandCategory::Learning)
        );

        // 注册问题发现命令
        registry.register(
            CommandDefinition::new("问题发现", "自动发现研究领域中的问题")
                .with_alias("发现问题")
                .with_alias("研究")
                .with_return_type("问题列表")
                .with_dependency("探索")
                .with_trigger(IntentTrigger::new(
                    vec!["问题", "发现", "研究", "课题"],
                    1.0,
                ))
                .with_category(CommandCategory::Analysis)
        );

        // 注册问题池命令
        registry.register(
            CommandDefinition::new("问题池", "管理待研究的问题池")
                .with_alias("任务池")
                .with_alias("待办")
                .with_return_type("问题池状态")
                .with_trigger(IntentTrigger::new(
                    vec!["问题池", "任务池", "待办", "任务"],
                    1.0,
                ))
                .with_category(CommandCategory::Management)
        );

        // 注册状态命令
        registry.register(
            CommandDefinition::new("状态", "查看系统当前状态")
                .with_alias("汇报")
                .with_alias("报告")
                .with_return_type("状态报告")
                .with_trigger(IntentTrigger::new(
                    vec!["状态", "汇报", "报告", "怎么样", "如何"],
                    1.0,
                ))
                .with_category(CommandCategory::Management)
        );

        // 注册知识共享命令
        registry.register(
            CommandDefinition::new("知识共享", "管理跨项目知识共享")
                .with_alias("共享知识")
                .with_return_type("共享状态")
                .with_trigger(IntentTrigger::new(
                    vec!["共享", "知识共享", "同步"],
                    1.0,
                ))
                .with_category(CommandCategory::Management)
        );

        // 注册会话管理命令
        registry.register(
            CommandDefinition::new("会话", "管理跨会话记忆")
                .with_alias("记忆")
                .with_alias("保存")
                .with_return_type("会话状态")
                .with_trigger(IntentTrigger::new(
                    vec!["会话", "记忆", "保存", "恢复"],
                    1.0,
                ))
                .with_category(CommandCategory::Management)
        );

        // 注册对比命令
        registry.register(
            CommandDefinition::new("对比", "对比两个或多个项目的知识")
                .with_alias("比较")
                .with_return_type("对比结果")
                .with_dependency("探索")
                .with_trigger(IntentTrigger::new(
                    vec!["对比", "比较", "差异", "区别"],
                    1.0,
                ))
                .with_category(CommandCategory::Analysis)
        );

        // 注册合并命令
        registry.register(
            CommandDefinition::new("合并", "合并多个知识库")
                .with_alias("融合")
                .with_return_type("合并结果")
                .with_dependency("探索")
                .with_trigger(IntentTrigger::new(
                    vec!["合并", "融合", "整合"],
                    1.0,
                ))
                .with_category(CommandCategory::Management)
        );

        registry
    }

    /// 获取所有命令名称
    pub fn command_names(&self) -> Vec<&str> {
        self.commands.keys().map(|s| s.as_str()).collect()
    }

    /// 获取命令数量
    pub fn len(&self) -> usize {
        self.commands.len()
    }

    /// 是否为空
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_definition_creation() {
        let cmd = CommandDefinition::new("探索", "探索文件系统")
            .with_alias("学习")
            .with_required_param(ParamDef::new("path", ParamType::Path, "路径"))
            .with_category(CommandCategory::Exploration);

        assert_eq!(cmd.name, "探索");
        assert_eq!(cmd.aliases, vec!["学习"]);
        assert_eq!(cmd.category, CommandCategory::Exploration);
        assert_eq!(cmd.required_params.len(), 1);
    }

    #[test]
    fn test_registry_registration() {
        let mut registry = CommandRegistry::new();

        registry.register(
            CommandDefinition::new("探索", "探索文件系统")
                .with_alias("学习")
                .with_trigger(IntentTrigger::new(vec!["探索", "学习"], 1.0))
        );

        assert_eq!(registry.len(), 1);
        assert!(registry.get("探索").is_some());
        assert!(registry.get("学习").is_some());
    }

    #[test]
    fn test_match_intent() {
        let registry = CommandRegistry::auto_discover();

        // 测试探索意图 - 使用更明确的探索关键词
        let matches = registry.match_intent("探索一下这个文件夹");
        assert!(!matches.is_empty());
        assert_eq!(matches[0].0, "探索");

        // 测试推理意图
        let matches = registry.match_intent("为什么天空是蓝色的");
        assert!(!matches.is_empty());
        assert_eq!(matches[0].0, "推理");

        // 测试归纳意图 - 使用明确的归纳关键词
        let matches = registry.match_intent("归纳这个模式");
        assert!(!matches.is_empty());
        assert_eq!(matches[0].0, "归纳");
    }

    #[test]
    fn test_plan_sequence() {
        let registry = CommandRegistry::auto_discover();

        let sequence = registry.plan_sequence("推理", &HashMap::new());
        assert!(!sequence.is_empty());

        // 推理依赖探索，所以应该有两步
        assert!(sequence.len() >= 2);
        assert_eq!(sequence[0].command, "探索");
        assert_eq!(sequence[sequence.len() - 1].command, "推理");
    }

    #[test]
    fn test_auto_discover() {
        let registry = CommandRegistry::auto_discover();

        // 应该发现所有预定义命令
        assert!(registry.len() >= 8);
        assert!(registry.get("探索").is_some());
        assert!(registry.get("推理").is_some());
        assert!(registry.get("归纳").is_some());
        assert!(registry.get("问题发现").is_some());
        assert!(registry.get("状态").is_some());
    }

    #[test]
    fn test_alias_lookup() {
        let registry = CommandRegistry::auto_discover();

        // 通过别名查找
        assert!(registry.get("学习").is_some());
        assert!(registry.get("思考").is_some());
        assert!(registry.get("找规律").is_none()); // 这不是别名
    }

    #[test]
    fn test_complex_intent() {
        let registry = CommandRegistry::auto_discover();

        // 复合意图：学习然后分析
        let matches = registry.match_intent("学习一下D盘的训练数据然后分析架构");

        // 应该匹配到探索和推理
        assert!(!matches.is_empty());

        // 探索应该排在前面（因为"学习"关键词权重高）
        let explore_rank = matches.iter().position(|(name, _)| name == "探索");
        let reason_rank = matches.iter().position(|(name, _)| name == "推理");

        assert!(explore_rank.is_some());
        assert!(reason_rank.is_some());
    }
}
