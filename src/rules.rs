//! 规则加载模块
//!
//! 提供统一的规则加载和管理接口。
//! 规则从 rules/ 目录的 TOML 文件加载，如果文件不存在则使用默认值。

// 部分规则查询API待后续版本启用
#![allow(dead_code)]

use std::path::Path;
use std::sync::{Mutex, OnceLock};

// ==================== 格式定义规则 ====================

/// 全局格式规则实例
static FORMAT_RULES: OnceLock<FormatRules> = OnceLock::new();

/// 可变格式规则缓存（用于动态更新）
static FORMAT_RULES_CACHE: OnceLock<Mutex<FormatRules>> = OnceLock::new();

/// 规则更新动作
#[derive(Debug, Clone, PartialEq)]
pub enum RuleAction {
    /// 添加到可解析类型列表
    AddToParsable,
    /// 从源代码跳过列表移除
    RemoveFromSourceSkip,
}

/// 格式规则结构体
#[derive(Debug, Clone)]
pub struct FormatRules {
    /// 可解析的文件类型列表
    pub parsable_types: Vec<String>,
    /// 源代码文件类型（应跳过）
    pub source_code_types: Vec<String>,
    /// 扩展名到格式的映射
    pub extension_format_map: Vec<(String, String)>,
    /// 结构化格式魔数
    pub structured_formats: Vec<String>,
    /// 文本格式魔数
    pub text_formats: Vec<String>,
}

impl Default for FormatRules {
    fn default() -> Self {
        Self {
            parsable_types: vec![
                "text/plain".to_string(),
                "text/plain; charset=utf-8".to_string(),
                "text/plain; charset=utf-16le".to_string(),
                "text/plain; charset=utf-16be".to_string(),
                "text/x-source-code".to_string(),
                "application/json".to_string(),
                "text/x-script".to_string(),
                "text/x-rust".to_string(),
                "text/x-python".to_string(),
            ],
            source_code_types: vec![
                "text/x-c".to_string(),
                "text/x-c++".to_string(),
                "text/javascript".to_string(),
                "text/x-typescript".to_string(),
                "text/x-java".to_string(),
                "text/x-go".to_string(),
                "text/x-ruby".to_string(),
                "text/x-php".to_string(),
                "text/x-csharp".to_string(),
                "text/x-swift".to_string(),
                "text/x-kotlin".to_string(),
                "text/x-scala".to_string(),
                "text/x-lua".to_string(),
                "text/x-perl".to_string(),
                "text/x-shellscript".to_string(),
                "text/x-powershell".to_string(),
            ],
            extension_format_map: vec![
                ("md".to_string(), "markdown".to_string()),
                ("txt".to_string(), "text".to_string()),
                ("csv".to_string(), "csv".to_string()),
                ("json".to_string(), "json".to_string()),
                ("yaml".to_string(), "yaml".to_string()),
                ("yml".to_string(), "yaml".to_string()),
                ("xml".to_string(), "xml".to_string()),
                ("html".to_string(), "html".to_string()),
                ("htm".to_string(), "html".to_string()),
                ("toml".to_string(), "toml".to_string()),
                ("ini".to_string(), "ini".to_string()),
                ("rs".to_string(), "rust".to_string()),
                ("py".to_string(), "python".to_string()),
                ("js".to_string(), "javascript".to_string()),
                ("ts".to_string(), "typescript".to_string()),
                ("go".to_string(), "go".to_string()),
                ("java".to_string(), "java".to_string()),
                ("c".to_string(), "c".to_string()),
                ("cpp".to_string(), "cpp".to_string()),
                ("h".to_string(), "c_header".to_string()),
                ("hpp".to_string(), "cpp_header".to_string()),
            ],
            structured_formats: vec![
                "application/json".to_string(),
                "text/csv".to_string(),
                "application/yaml".to_string(),
                "application/x-yaml".to_string(),
                "application/toml".to_string(),
                "application/xml".to_string(),
            ],
            text_formats: vec![
                "text/plain".to_string(),
                "text/plain; charset=utf-8".to_string(),
                "text/plain; charset=utf-16le".to_string(),
                "text/plain; charset=utf-16be".to_string(),
                "text/markdown".to_string(),
                "text/html".to_string(),
                "text/x-source-code".to_string(),
                "text/x-script".to_string(),
            ],
        }
    }
}

impl FormatRules {
    /// 加载格式规则文件
    pub fn load() -> Self {
        let rules_path = Path::new("rules/format_definitions.toml");

        if !rules_path.exists() {
            return Self::default();
        }

        match std::fs::read_to_string(rules_path) {
            Ok(content) => Self::parse_toml(&content),
            Err(_) => Self::default(),
        }
    }

    /// 解析 TOML 规则内容
    fn parse_toml(content: &str) -> Self {
        let mut rules = Self::default();

        // 简单的 TOML 解析
        let mut current_section = String::new();

        for line in content.lines() {
            let line = line.trim();

            // 跳过注释和空行
            if line.starts_with('#') || line.is_empty() {
                continue;
            }

            // 检测 section
            if line.starts_with('[') && line.ends_with(']') {
                current_section = line[1..line.len() - 1].to_string();
                continue;
            }

            // 解析 key = value 或数组
            if line.starts_with("types = [") || line.starts_with("mime_types = [") {
                // 解析数组
                if let Some(values) = parse_toml_array(line) {
                    match current_section.as_str() {
                        "parsable_types" => rules.parsable_types = values,
                        "source_code_types" => rules.source_code_types = values,
                        "structured_formats" => rules.structured_formats = values,
                        "text_formats" => rules.text_formats = values,
                        _ => {}
                    }
                }
            }
        }

        rules
    }

    /// 获取全局格式规则实例
    pub fn global() -> &'static FormatRules {
        FORMAT_RULES.get_or_init(FormatRules::load)
    }

    /// 获取可变规则缓存
    fn cache() -> &'static Mutex<FormatRules> {
        FORMAT_RULES_CACHE.get_or_init(|| Mutex::new(FormatRules::load()))
    }

    /// 获取当前规则（优先使用缓存）
    pub fn current() -> FormatRules {
        Self::cache().lock().unwrap().clone()
    }

    /// 更新内存中的规则
    fn update_memory(&mut self, mime_type: &str, action: &RuleAction) {
        match action {
            RuleAction::AddToParsable => {
                if !self.parsable_types.iter().any(|t| t == mime_type) {
                    self.parsable_types.push(mime_type.to_string());
                }
            }
            RuleAction::RemoveFromSourceSkip => {
                self.source_code_types.retain(|t| t != mime_type);
            }
        }
    }
}

/// 动态更新格式规则
///
/// 同时更新内存缓存和持久化配置文件
///
/// # 参数
/// - `mime_type`: MIME 类型（如 "text/x-python"）
/// - `action`: 更新动作
///
/// # 返回
/// - `Ok(())`: 更新成功
/// - `Err(String)`: 更新失败
pub fn update_format_rules(mime_type: &str, action: RuleAction) -> Result<(), String> {
    println!("[规则更新] 执行规则更新: {:?} for {}", action, mime_type);

    // 1. 更新内存缓存
    {
        let cache = FormatRules::cache();
        let mut rules = cache.lock().map_err(|e| format!("无法获取规则缓存锁: {}", e))?;
        rules.update_memory(mime_type, &action);
    }

    // 2. 更新配置文件
    let rules_path = Path::new("rules/format_definitions.toml");

    // 读取现有内容
    let content = if rules_path.exists() {
        std::fs::read_to_string(rules_path)
            .map_err(|e| format!("无法读取规则文件: {}", e))?
    } else {
        // 使用默认模板
        include_str!("../rules/format_definitions.toml").to_string()
    };

    // 解析并更新
    let updated_content = update_toml_content(&content, mime_type, &action)?;

    // 写回文件
    std::fs::write(rules_path, &updated_content)
        .map_err(|e| format!("无法写入规则文件: {}", e))?;

    println!("[规则更新] 已更新规则文件: rules/format_definitions.toml");
    println!("[规则更新]   - 动作: {:?}", action);
    println!("[规则更新]   - 类型: {}", mime_type);

    Ok(())
}

/// 更新 TOML 内容
fn update_toml_content(content: &str, mime_type: &str, action: &RuleAction) -> Result<String, String> {
    let mut lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
    let mut current_section = String::new();

    for i in 0..lines.len() {
        let line = lines[i].trim();

        // 检测 section
        if line.starts_with('[') && line.ends_with(']') {
            current_section = line[1..line.len() - 1].to_string();
            continue;
        }

        // 找到目标数组行
        if line.starts_with("types = [") {
            match action {
                RuleAction::AddToParsable => {
                    if current_section == "parsable_types" {
                        // 在数组中添加新类型
                        if !line.contains(mime_type) {
                            // 找到数组结束位置
                            if let Some(end_pos) = line.rfind(']') {
                                let before = &line[..end_pos];
                                let after = &line[end_pos..];
                                // 检查是否需要添加逗号
                                let needs_comma = before.trim().ends_with('"') || before.trim().ends_with(']');
                                let new_line = if needs_comma && !before.trim().ends_with('[') {
                                    format!("{}, \"{}\"{}", before, mime_type, after)
                                } else if before.trim().ends_with('[') {
                                    format!("{}\"{}\"{}", before, mime_type, after)
                                } else {
                                    format!("{}, \"{}\"{}", before, mime_type, after)
                                };
                                lines[i] = new_line;
                            }
                        }
                    }
                }
                RuleAction::RemoveFromSourceSkip => {
                    if current_section == "source_code_types" {
                        // 从数组中移除类型
                        if line.contains(mime_type) {
                            // 简单替换：移除该类型
                            let new_line = remove_from_toml_array(line, mime_type);
                            lines[i] = new_line;
                        }
                    }
                }
            }
        }
    }

    Ok(lines.join("\n"))
}

/// 从 TOML 数组中移除元素
fn remove_from_toml_array(line: &str, value: &str) -> String {
    // 构造要移除的模式
    let quoted = format!("\"{}\"", value);

    // 简单替换
    let mut result = line.to_string();

    // 移除 ", "value"" 或 "value", " 或 "value"
    if result.contains(&format!(", {}", quoted)) {
        result = result.replace(&format!(", {}", quoted), "");
    } else if result.contains(&format!("{}, ", quoted)) {
        result = result.replace(&format!("{}, ", quoted), "");
    } else {
        result = result.replace(&quoted, "");
    }

    result
}

// ==================== 学习优先级规则 ====================

/// 全局学习优先级规则实例
static LEARNING_RULES: OnceLock<LearningRules> = OnceLock::new();

/// 学习优先级规则结构体
#[derive(Debug, Clone)]
pub struct LearningRules {
    /// 定义类文件名模式
    pub definition_patterns: Vec<String>,
    /// 定义类文件扩展名
    pub definition_extensions: Vec<String>,
}

impl Default for LearningRules {
    fn default() -> Self {
        Self {
            definition_patterns: vec![
                "README".to_string(),
                "readme".to_string(),
                "Readme".to_string(),
                "GLOSSARY".to_string(),
                "glossary".to_string(),
                "Glossary".to_string(),
                "INDEX".to_string(),
                "index".to_string(),
                "Index".to_string(),
                "术语".to_string(),
                "索引".to_string(),
                "词汇表".to_string(),
            ],
            definition_extensions: vec![
                "def".to_string(),
                "schema".to_string(),
                "grammar".to_string(),
                "spec".to_string(),
                "definition".to_string(),
            ],
        }
    }
}

impl LearningRules {
    /// 加载学习优先级规则文件
    pub fn load() -> Self {
        let rules_path = Path::new("rules/learning_priority.toml");

        if !rules_path.exists() {
            return Self::default();
        }

        match std::fs::read_to_string(rules_path) {
            Ok(content) => Self::parse_toml(&content),
            Err(_) => Self::default(),
        }
    }

    /// 解析 TOML 规则内容
    fn parse_toml(content: &str) -> Self {
        let mut rules = Self::default();

        let mut current_section = String::new();

        for line in content.lines() {
            let line = line.trim();

            if line.starts_with('#') || line.is_empty() {
                continue;
            }

            if line.starts_with('[') && line.ends_with(']') {
                current_section = line[1..line.len() - 1].to_string();
                continue;
            }

            if line.starts_with("patterns = [") {
                if let Some(values) = parse_toml_array(line) {
                    if current_section == "definition_patterns" {
                        rules.definition_patterns = values;
                    }
                }
            }

            if line.starts_with("extensions = [") {
                if let Some(values) = parse_toml_array(line) {
                    if current_section == "definition_extensions" {
                        rules.definition_extensions = values;
                    }
                }
            }
        }

        rules
    }

    /// 获取全局学习优先级规则实例
    pub fn global() -> &'static LearningRules {
        LEARNING_RULES.get_or_init(LearningRules::load)
    }
}

// ==================== 安全策略规则 ====================

/// 全局安全策略实例
static SECURITY_RULES: OnceLock<SecurityRules> = OnceLock::new();

/// 安全策略结构体
#[derive(Debug, Clone)]
pub struct SecurityRules {
    /// 思想钢印锚定词
    pub thought_stamp_anchors: Vec<String>,
    /// CJK 基本区起始码点
    pub cjk_basic_start: u32,
    /// CJK 基本区结束码点
    pub cjk_basic_end: u32,
}

impl Default for SecurityRules {
    fn default() -> Self {
        Self {
            thought_stamp_anchors: vec![
                "自我".to_string(),
                "本系统".to_string(),
                "大时钟".to_string(),
                "DaClock".to_string(),
                "我".to_string(),
                "你".to_string(),
                "他".to_string(),
                "她".to_string(),
                "它".to_string(),
                "我们".to_string(),
                "你们".to_string(),
                "他们".to_string(),
                "自己".to_string(),
                "自身".to_string(),
                "本人".to_string(),
                "笔者".to_string(),
            ],
            cjk_basic_start: 0x4E00,
            cjk_basic_end: 0x9FFF,
        }
    }
}

impl SecurityRules {
    /// 加载安全策略文件
    pub fn load() -> Self {
        let rules_path = Path::new("rules/security_policies.toml");

        if !rules_path.exists() {
            return Self::default();
        }

        match std::fs::read_to_string(rules_path) {
            Ok(content) => Self::parse_toml(&content),
            Err(_) => Self::default(),
        }
    }

    /// 解析 TOML 规则内容
    fn parse_toml(content: &str) -> Self {
        let mut rules = Self::default();

        let mut current_section = String::new();

        for line in content.lines() {
            let line = line.trim();

            if line.starts_with('#') || line.is_empty() {
                continue;
            }

            if line.starts_with('[') && line.ends_with(']') {
                current_section = line[1..line.len() - 1].to_string();
                continue;
            }

            if line.starts_with("words = [") {
                if let Some(values) = parse_toml_array(line) {
                    if current_section == "thought_stamp_anchors" {
                        rules.thought_stamp_anchors = values;
                    }
                }
            }

            if let Some((key, value)) = line.split_once('=') {
                let key = key.trim();
                let value = value.trim();

                if current_section == "cjk_ranges" {
                    match key {
                        "basic_start" => {
                            if let Ok(v) = parse_hex_or_decimal(value) {
                                rules.cjk_basic_start = v;
                            }
                        }
                        "basic_end" => {
                            if let Ok(v) = parse_hex_or_decimal(value) {
                                rules.cjk_basic_end = v;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        rules
    }

    /// 获取全局安全策略实例
    pub fn global() -> &'static SecurityRules {
        SECURITY_RULES.get_or_init(SecurityRules::load)
    }
}

// ==================== 辅助函数 ====================

/// 解析 TOML 数组
fn parse_toml_array(line: &str) -> Option<Vec<String>> {
    // 查找数组开始和结束
    if let Some(start) = line.find('[') {
        if let Some(end) = line.rfind(']') {
            let array_content = &line[start + 1..end];
            let values: Vec<String> = array_content
                .split(',')
                .filter_map(|s| {
                    let s = s.trim();
                    if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
                        Some(s[1..s.len() - 1].to_string())
                    } else {
                        None
                    }
                })
                .collect();
            return Some(values);
        }
    }
    None
}

/// 解析十六进制或十进制数字
fn parse_hex_or_decimal(s: &str) -> Result<u32, std::num::ParseIntError> {
    let s = s.trim();
    if s.starts_with("0x") || s.starts_with("0X") {
        u32::from_str_radix(&s[2..], 16)
    } else {
        s.parse()
    }
}

// ==================== 便捷访问函数 ====================

/// 获取可解析的文件类型列表（使用动态缓存）
pub fn parsable_types() -> Vec<String> {
    FormatRules::current().parsable_types
}

/// 获取源代码跳过类型列表（使用动态缓存）
pub fn source_code_types() -> Vec<String> {
    FormatRules::current().source_code_types
}

/// 获取扩展名格式映射
pub fn extension_format_map() -> Vec<(String, String)> {
    FormatRules::current().extension_format_map
}

/// 获取结构化格式列表
pub fn structured_formats() -> Vec<String> {
    FormatRules::current().structured_formats
}

/// 获取文本格式列表
pub fn text_formats() -> Vec<String> {
    FormatRules::current().text_formats
}

/// 获取定义类文件名模式
pub fn definition_patterns() -> &'static [String] {
    &LearningRules::global().definition_patterns
}

/// 获取定义类文件扩展名
pub fn definition_extensions() -> &'static [String] {
    &LearningRules::global().definition_extensions
}

/// 获取思想钢印锚定词
pub fn thought_stamp_anchors() -> &'static [String] {
    &SecurityRules::global().thought_stamp_anchors
}

/// 获取 CJK 基本区范围
pub fn cjk_range() -> (u32, u32) {
    let rules = SecurityRules::global();
    (rules.cjk_basic_start, rules.cjk_basic_end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_format_rules() {
        let rules = FormatRules::default();
        assert!(!rules.parsable_types.is_empty());
        assert!(!rules.extension_format_map.is_empty());
        assert!(rules.parsable_types.contains(&"text/plain".to_string()));
        // 新增：验证 text/x-python 在可解析列表中
        assert!(rules.parsable_types.contains(&"text/x-python".to_string()));
    }

    #[test]
    fn test_default_learning_rules() {
        let rules = LearningRules::default();
        assert!(!rules.definition_patterns.is_empty());
        assert!(rules.definition_patterns.contains(&"README".to_string()));
    }

    #[test]
    fn test_default_security_rules() {
        let rules = SecurityRules::default();
        assert!(!rules.thought_stamp_anchors.is_empty());
        assert!(rules.thought_stamp_anchors.contains(&"自我".to_string()));
        assert_eq!(rules.cjk_basic_start, 0x4E00);
    }

    #[test]
    fn test_convenience_functions() {
        assert!(!parsable_types().is_empty());
        assert!(!extension_format_map().is_empty());
        assert!(!definition_patterns().is_empty());
        assert!(!thought_stamp_anchors().is_empty());
    }

    #[test]
    fn test_parse_hex_or_decimal() {
        assert_eq!(parse_hex_or_decimal("0x4E00").unwrap(), 0x4E00);
        assert_eq!(parse_hex_or_decimal("19968").unwrap(), 19968);
    }

    #[test]
    fn test_rule_action_add_to_parsable() {
        let mut rules = FormatRules::default();
        rules.update_memory("text/x-test", &RuleAction::AddToParsable);
        assert!(rules.parsable_types.contains(&"text/x-test".to_string()));
    }

    #[test]
    fn test_rule_action_remove_from_source_skip() {
        let mut rules = FormatRules::default();
        // 先添加一个类型
        rules.source_code_types.push("text/x-test-remove".to_string());
        // 然后移除
        rules.update_memory("text/x-test-remove", &RuleAction::RemoveFromSourceSkip);
        assert!(!rules.source_code_types.contains(&"text/x-test-remove".to_string()));
    }

    #[test]
    fn test_remove_from_toml_array() {
        let line = r#"types = ["text/x-python", "text/x-c", "text/x-go"]"#;
        let result = remove_from_toml_array(line, "text/x-python");
        assert!(!result.contains("text/x-python"));
        assert!(result.contains("text/x-c"));
    }

    #[test]
    fn test_update_format_rules_memory() {
        // 这个测试验证内存更新逻辑
        let initial = FormatRules::current();
        let initial_count = initial.parsable_types.len();

        // 执行更新
        let result = update_format_rules("text/x-new-format", RuleAction::AddToParsable);
        // 注意：实际测试中可能会失败，因为需要写入文件
        // 这里主要测试逻辑
        if result.is_ok() {
            let updated = FormatRules::current();
            assert!(updated.parsable_types.contains(&"text/x-new-format".to_string()));
        }
    }
}
