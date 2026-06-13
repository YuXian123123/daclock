//! 标记语言解析器模板（Markdown/HTML/XML等）

use crate::probe::parser_generator::ParserBlueprint;

/// 生成标记语言解析器的Rust源代码
///
/// # 参数
/// - `blueprint`: 解析器蓝图，包含格式信息
///
/// # 返回
/// - `Ok(String)`: 完整的Rust源代码
/// - `Err(String)`: 生成失败原因
pub fn generate(blueprint: &ParserBlueprint) -> Result<String, String> {
    let format_name = &blueprint.format_name;

    // 从structure_hint中提取标记符号
    let markers = extract_markers(&blueprint.structure_hint);
    let heading = &markers.heading;
    let bold = &markers.bold;
    let italic = &markers.italic;

    Ok(format!(
        r#"//! 自动生成的标记语言解析器: {format_name}
//!
//! 由大时钟自噬式解析器生成器自动生成
//! 支持的标记: heading={heading}, bold={bold}, italic={italic}

use nom::{{IResult, bytes::complete::{{tag, take_while, take_until}}, multi::many0, branch::alt}};

/// 解析标题
fn parse_heading(input: &[u8]) -> IResult<&[u8], (&[u8], &[u8])> {{
    // 匹配 # 号（1-6个）
    let (input, level) = take_while(|c: u8| c == b'#')(input)?;
    let (input, _) = tag(b" ")(input)?;
    let (input, content) = take_until("\n")(input)?;
    Ok((input, (level, content)))
}}

/// 解析粗体
fn parse_bold(input: &[u8]) -> IResult<&[u8], &[u8]> {{
    let (input, _) = tag(b"{bold}")(input)?;
    let (input, content) = take_until(b"{bold}")(input)?;
    let (input, _) = tag(b"{bold}")(input)?;
    Ok((input, content))
}}

/// 解析斜体
fn parse_italic(input: &[u8]) -> IResult<&[u8], &[u8]> {{
    let (input, _) = tag(b"{italic}")(input)?;
    let (input, content) = take_until(b"{italic}")(input)?;
    let (input, _) = tag(b"{italic}")(input)?;
    Ok((input, content))
}}

/// 解析文本并提取结构化信息
#[no_mangle]
pub extern "C" fn parse(input: &[u8]) -> Vec<u8> {{
    // 将输入转换为文本
    let text = match std::str::from_utf8(input) {{
        Ok(t) => t,
        Err(_) => return Vec::new(),
    }};

    let mut elements = Vec::new();

    // 按行解析
    for line in text.lines() {{
        let line = line.trim();

        // 跳过空行
        if line.is_empty() {{
            continue;
        }}

        // 尝试解析标题
        if line.starts_with('#') {{
            let level = line.chars().take_while(|&c| c == '#').count();
            let content = line[level..].trim();
            elements.push(format!("heading_{format_name}: {{\"level\":{heading},\"content\":\"{{}}\"}}",
                level, content));
        }}
        // 尝试解析粗体
        else if line.contains("{bold}") {{
            elements.push(format!("bold: {{\"content\":\"{{}}\"}}", line));
        }}
        // 普通段落
        else {{
            elements.push(format!("paragraph: {{\"content\":\"{{}}\"}}", line));
        }}
    }}

    // 将结果序列化为JSON格式
    let result = elements.join("\n");
    result.into_bytes()
}}

/// 获取解析器信息
#[no_mangle]
pub extern "C" fn parser_info() -> Vec<u8> {{
    format!("{{\"name\": \"{format_name}\", \"type\": \"markup\"}}").into_bytes()
}}
"#,
        format_name = format_name,
        heading = heading,
        bold = bold,
        italic = italic
    ))
}

/// 标记符号配置
struct Markers {
    heading: String,
    bold: String,
    italic: String,
}

/// 从结构描述中提取标记符号
fn extract_markers(hint: &str) -> Markers {
    let hint_lower = hint.to_lowercase();

    // Markdown标记
    if hint_lower.contains("markdown") || hint_lower.contains("#") {
        Markers {
            heading: "#".to_string(),
            bold: "**".to_string(),
            italic: "*".to_string(),
        }
    }
    // HTML标记
    else if hint_lower.contains("html") || hint_lower.contains("<") {
        Markers {
            heading: "<h".to_string(),
            bold: "<b>".to_string(),
            italic: "<i>".to_string(),
        }
    }
    // 默认使用Markdown语法
    else {
        Markers {
            heading: "#".to_string(),
            bold: "**".to_string(),
            italic: "*".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::parser_generator::SampleStats;
    use chrono::Utc;

    fn create_test_blueprint(format_name: &str, hint: &str) -> ParserBlueprint {
        ParserBlueprint {
            magic: "text/markdown".to_string(),
            format_name: format_name.to_string(),
            structure_hint: hint.to_string(),
            source_facts: vec![],
            generated_at: Utc::now(),
            sample_stats: SampleStats::from_sample(b"test"),
        }
    }

    #[test]
    fn test_generate_markdown_parser() {
        let blueprint = create_test_blueprint("Markdown", "Markdown with # heading and **bold**");
        let code = generate(&blueprint).unwrap();

        assert!(code.contains("自动生成的标记语言解析器"));
        assert!(code.contains("Markdown"));
        assert!(code.contains("#"));
        assert!(code.contains("**"));
    }

    #[test]
    fn test_generate_html_parser() {
        let blueprint = create_test_blueprint("HTML", "HTML with <h1> tags");
        let code = generate(&blueprint).unwrap();

        assert!(code.contains("HTML"));
        assert!(code.contains("<"));
    }

    #[test]
    fn test_extract_markers() {
        let md_markers = extract_markers("Markdown format");
        assert_eq!(md_markers.heading, "#");
        assert_eq!(md_markers.bold, "**");

        let html_markers = extract_markers("HTML format");
        assert_eq!(html_markers.heading, "<h");
    }
}
