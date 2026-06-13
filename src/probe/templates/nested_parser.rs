//! 嵌套结构解析器模板（JSON/代码AST等）

use crate::probe::parser_generator::ParserBlueprint;

/// 生成嵌套结构解析器的Rust源代码
///
/// # 参数
/// - `blueprint`: 解析器蓝图，包含格式信息
///
/// # 返回
/// - `Ok(String)`: 完整的Rust源代码
/// - `Err(String)`: 生成失败原因
pub fn generate(blueprint: &ParserBlueprint) -> Result<String, String> {
    let format_name = &blueprint.format_name;

    Ok(format!(
        r#"//! 自动生成的嵌套结构解析器: {format_name}
//!
//! 由大时钟自噬式解析器生成器自动生成
//! 支持嵌套括号和花括号结构

use nom::{{IResult, bytes::complete::{{tag, take_while}}, multi::many0, branch::alt}};

/// 解析花括号块
fn parse_brace_block(input: &[u8]) -> IResult<&[u8], &[u8]> {{
    // 简化的括号匹配
    let mut depth = 0;
    let mut end = 0;
    for (i, &c) in input.iter().enumerate() {{
        if c == b'{{' {{
            depth += 1;
        }} else if c == b'}}' {{
            depth -= 1;
            if depth == 0 {{
                end = i + 1;
                break;
            }}
        }}
    }}
    if end > 0 {{
        Ok((&input[end..], &input[..end]))
    }} else {{
        Err(nom::Err::Error(nom::error::Error::new(input, nom::error::ErrorKind::Tag)))
    }}
}}

/// 解析方括号块
fn parse_bracket_block(input: &[u8]) -> IResult<&[u8], &[u8]> {{
    let mut depth = 0;
    let mut end = 0;
    for (i, &c) in input.iter().enumerate() {{
        if c == b'[' {{
            depth += 1;
        }} else if c == b']' {{
            depth -= 1;
            if depth == 0 {{
                end = i + 1;
                break;
            }}
        }}
    }}
    if end > 0 {{
        Ok((&input[end..], &input[..end]))
    }} else {{
        Err(nom::Err::Error(nom::error::Error::new(input, nom::error::ErrorKind::Tag)))
    }}
}}

/// 解析文本并提取结构化信息
#[no_mangle]
pub extern "C" fn parse(input: &[u8]) -> Vec<u8> {{
    // 将输入转换为文本
    let text = match std::str::from_utf8(input) {{
        Ok(t) => t,
        Err(_) => return Vec::new(),
    }};

    // 简单的结构提取
    let mut elements = Vec::new();
    let mut in_string = false;
    let mut current = String::new();

    for c in text.chars() {{
        if c == '"' {{
            in_string = !in_string;
        }}
        if c == '{{' || c == '[' || c == '}}' || c == ']' {{
            if !in_string {{
                elements.push(format!("bracket: {format_name}", c));
            }}
        }}
        current.push(c);
    }}

    // 将结果序列化为JSON格式
    match serde_json::to_string(&elements) {{
        Ok(json) => json.into_bytes(),
        Err(_) => Vec::new(),
    }}
}}

/// 获取解析器信息
#[no_mangle]
pub extern "C" fn parser_info() -> Vec<u8> {{
    format!("{{\"name\": \"{format_name}\", \"type\": \"nested\"}}").into_bytes()
}}
"#,
        format_name = format_name
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::parser_generator::SampleStats;
    use chrono::Utc;

    fn create_test_blueprint(format_name: &str) -> ParserBlueprint {
        ParserBlueprint {
            magic: "application/json".to_string(),
            format_name: format_name.to_string(),
            structure_hint: "Nested braces and brackets".to_string(),
            source_facts: vec![],
            generated_at: Utc::now(),
            sample_stats: SampleStats::from_sample(b"test"),
        }
    }

    #[test]
    fn test_generate_json_parser() {
        let blueprint = create_test_blueprint("JSON");
        let code = generate(&blueprint).unwrap();

        assert!(code.contains("自动生成的嵌套结构解析器"));
        assert!(code.contains("JSON"));
        assert!(code.contains("brace"));
    }
}
