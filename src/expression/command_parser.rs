//! 指令解析器模块
//!
//! 使用 nom 解析用户调整详细度和风格的指令。
//! 支持：详细度设为N、更详细/简洁、风格切换等。

use nom::IResult;

/// 用户指令类型
#[derive(Debug, Clone, PartialEq)]
pub enum UserCommand {
    /// 设置详细度等级
    SetVerbosity(u8),
    /// 增加详细度
    MoreVerbose,
    /// 减少详细度
    LessVerbose,
    /// 设置输出风格
    SetStyle(String),
    /// 显示当前设置
    ShowSettings,
    /// 普通查询（非指令）
    Query(String),
}

/// 解析用户输入，识别是否为指令
///
/// # 参数
/// - `input`: 用户输入字符串
///
/// # 返回
/// - 识别出的指令类型
pub fn parse_command(input: &str) -> UserCommand {
    let trimmed = input.trim();

    // 尝试解析各种指令
    if let Ok((_, cmd)) = parse_verbosity_command(trimmed) {
        return cmd;
    }

    if let Ok((_, cmd)) = parse_style_command(trimmed) {
        return cmd;
    }

    if let Ok((_, cmd)) = parse_adjustment_command(trimmed) {
        return cmd;
    }

    // 检查是否为设置显示指令
    let lower = trimmed.to_lowercase();
    if lower.contains("设置") && lower.contains("显示") || lower == "settings" {
        return UserCommand::ShowSettings;
    }

    // 非指令，作为普通查询处理
    UserCommand::Query(input.to_string())
}

/// 解析详细度设置指令
///
/// 支持格式：
/// - "详细度设为3" / "verbosity 3" / "level 3"
/// - "L3" / "l3" / "等级3"
/// - "设置详细度为3" / "详细度为3"
fn parse_verbosity_command(input: &str) -> IResult<&str, UserCommand> {
    let lower = input.to_lowercase();

    // 尝试解析 "详细度设为N" 或 "详细度为N" 或 "设置详细度为N" 格式
    if lower.contains("详细度") || lower.starts_with("verbosity") || lower.starts_with("level") {
        // 提取数字
        if let Some(digit_pos) = lower.chars().position(|c| c.is_ascii_digit()) {
            if let Some(digit) = lower.chars().nth(digit_pos) {
                if let Some(level) = digit.to_digit(10) {
                    if (1..=5).contains(&level) {
                        return Ok(("", UserCommand::SetVerbosity(level as u8)));
                    }
                }
            }
        }
    }

    // 尝试解析 "L3" / "l3" 格式
    if lower.starts_with('l') && lower.len() == 2 {
        if let Some(digit) = lower.chars().nth(1) {
            if let Some(level) = digit.to_digit(10) {
                if (1..=5).contains(&level) {
                    return Ok(("", UserCommand::SetVerbosity(level as u8)));
                }
            }
        }
    }

    // 尝试解析 "等级N" 格式
    if lower.starts_with("等级") {
        let chars: Vec<char> = lower.chars().collect();
        if chars.len() == 3 {
            if let Some(digit) = chars.get(2) {
                if let Some(level) = digit.to_digit(10) {
                    if (1..=5).contains(&level) {
                        return Ok(("", UserCommand::SetVerbosity(level as u8)));
                    }
                }
            }
        }
    }

    Err(nom::Err::Error(nom::error::Error::new(
        input,
        nom::error::ErrorKind::Tag,
    )))
}

/// 解析风格设置指令
///
/// 支持格式：
/// - "风格设为中性" / "style neutral" / "切换为技术"
/// - "中性风格" / "技术风格" / "叙述风格"
fn parse_style_command(input: &str) -> IResult<&str, UserCommand> {
    let lower = input.to_lowercase();

    // 检查关键词
    if lower.contains("风格") || lower.contains("style") || lower.contains("切换") {
        if lower.contains("中性") || lower.contains("neutral") {
            return Ok(("", UserCommand::SetStyle("neutral".to_string())));
        }
        if lower.contains("技术") || lower.contains("technical") {
            return Ok(("", UserCommand::SetStyle("technical".to_string())));
        }
        if lower.contains("叙述") || lower.contains("narrative") {
            return Ok(("", UserCommand::SetStyle("narrative".to_string())));
        }
    }

    // 直接风格名称
    if lower == "中性" || lower == "neutral" {
        return Ok(("", UserCommand::SetStyle("neutral".to_string())));
    }
    if lower == "技术" || lower == "technical" {
        return Ok(("", UserCommand::SetStyle("technical".to_string())));
    }
    if lower == "叙述" || lower == "narrative" {
        return Ok(("", UserCommand::SetStyle("narrative".to_string())));
    }

    Err(nom::Err::Error(nom::error::Error::new(
        input,
        nom::error::ErrorKind::Tag,
    )))
}

/// 解析调整指令
///
/// 支持格式：
/// - "更详细" / "more verbose" / "详细一点"
/// - "简洁一点" / "less verbose" / "更简洁"
/// - "太啰嗦了" / "只要结论"
fn parse_adjustment_command(input: &str) -> IResult<&str, UserCommand> {
    let lower = input.to_lowercase();

    // 增加详细度
    if lower.contains("更详细")
        || lower.contains("详细一点")
        || lower.contains("详细些")
        || lower.contains("more verbose")
        || lower.contains("more detail")
    {
        return Ok(("", UserCommand::MoreVerbose));
    }

    // 减少详细度
    if lower.contains("简洁")
        || lower.contains("简单")
        || lower.contains("less verbose")
        || lower.contains("太啰嗦")
        || lower.contains("太长")
        || lower.contains("只要结论")
        || lower.contains("只看结论")
    {
        return Ok(("", UserCommand::LessVerbose));
    }

    Err(nom::Err::Error(nom::error::Error::new(
        input,
        nom::error::ErrorKind::Tag,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_verbosity_numeric() {
        let cmd = parse_command("详细度设为2");
        assert_eq!(cmd, UserCommand::SetVerbosity(2));

        let cmd = parse_command("verbosity 3");
        assert_eq!(cmd, UserCommand::SetVerbosity(3));

        let cmd = parse_command("L4");
        assert_eq!(cmd, UserCommand::SetVerbosity(4));

        let cmd = parse_command("l1");
        assert_eq!(cmd, UserCommand::SetVerbosity(1));

        let cmd = parse_command("等级5");
        assert_eq!(cmd, UserCommand::SetVerbosity(5));
    }

    #[test]
    fn test_parse_style_command() {
        let cmd = parse_command("风格设为中性");
        assert_eq!(cmd, UserCommand::SetStyle("neutral".to_string()));

        let cmd = parse_command("切换为技术风格");
        assert_eq!(cmd, UserCommand::SetStyle("technical".to_string()));

        let cmd = parse_command("叙述风格");
        assert_eq!(cmd, UserCommand::SetStyle("narrative".to_string()));

        let cmd = parse_command("technical");
        assert_eq!(cmd, UserCommand::SetStyle("technical".to_string()));
    }

    #[test]
    fn test_parse_adjustment_command() {
        let cmd = parse_command("更详细");
        assert_eq!(cmd, UserCommand::MoreVerbose);

        let cmd = parse_command("详细一点");
        assert_eq!(cmd, UserCommand::MoreVerbose);

        let cmd = parse_command("简洁一点");
        assert_eq!(cmd, UserCommand::LessVerbose);

        let cmd = parse_command("太啰嗦了");
        assert_eq!(cmd, UserCommand::LessVerbose);

        let cmd = parse_command("只要结论");
        assert_eq!(cmd, UserCommand::LessVerbose);
    }

    #[test]
    fn test_parse_query() {
        let cmd = parse_command("什么是超导？");
        assert!(matches!(cmd, UserCommand::Query(_)));

        let cmd = parse_command("今天天气如何");
        assert!(matches!(cmd, UserCommand::Query(_)));
    }

    #[test]
    fn test_verbosity_boundaries() {
        // 有效范围 1-5
        let cmd = parse_command("L3");
        assert_eq!(cmd, UserCommand::SetVerbosity(3));

        // 超出范围应该被当作普通查询
        let cmd = parse_command("L6");
        assert!(matches!(cmd, UserCommand::Query(_)));

        let cmd = parse_command("L0");
        assert!(matches!(cmd, UserCommand::Query(_)));
    }

    #[test]
    fn test_combined_commands() {
        // 测试组合指令
        let cmd = parse_command("详细度设为2，风格切换为技术");
        // 应该识别第一个指令
        assert_eq!(cmd, UserCommand::SetVerbosity(2));
    }

    #[test]
    fn test_whitespace_handling() {
        let cmd = parse_command("  详细度设为3  ");
        assert_eq!(cmd, UserCommand::SetVerbosity(3));

        let cmd = parse_command("  更详细  ");
        assert_eq!(cmd, UserCommand::MoreVerbose);
    }

    #[test]
    fn test_chinese_variations() {
        let cmd = parse_command("设置详细度为3");
        // 这应该被解析为 SetVerbosity(3)
        assert_eq!(cmd, UserCommand::SetVerbosity(3));

        let cmd = parse_command("换个叙述风格");
        assert_eq!(cmd, UserCommand::SetStyle("narrative".to_string()));
    }
}
