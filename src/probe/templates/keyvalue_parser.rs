//! 键值对解析器模板（INI/YAML/TOML等）

use crate::probe::parser_generator::ParserBlueprint;

/// 生成键值对解析器的Rust源代码
///
/// # 参数
/// - `blueprint`: 解析器蓝图，包含格式信息
///
/// # 返回
/// - `Ok(String)`: 完整的Rust源代码
/// - `Err(String)`: 生成失败原因
pub fn generate(blueprint: &ParserBlueprint) -> Result<String, String> {
    let format_name = &blueprint.format_name;

    // 从structure_hint中提取分隔符
    let separator = extract_separator(&blueprint.structure_hint);
    let sep_str = separator.to_string();

    Ok(format!(
        r#"//! 自动生成的键值对解析器: {format_name}
//!
//! 由大时钟自噬式解析器生成器自动生成
//! 键值分隔符: {sep_str}

use nom::{{IResult, bytes::complete::{{tag, take_while}}, multi::many0}};

/// 解析键
fn parse_key(input: &[u8]) -> IResult<&[u8], &[u8]> {{
    take_while(|c: u8| c != b'{sep_str}' && c != b'\n' && c != b'#')(input)
}}

/// 解析分隔符
fn parse_separator(input: &[u8]) -> IResult<&[u8], &[u8]> {{
    tag(b"{sep_str}")(input)
}}

/// 解析文本并提取结构化信息
#[no_mangle]
pub extern "C" fn parse(input: &[u8]) -> Vec<u8> {{
    // 将输入转换为文本
    let text = match std::str::from_utf8(input) {{
        Ok(t) => t,
        Err(_) => return Vec::new(),
    }};

    let mut result = std::collections::HashMap::new();

    // 按行解析
    for line in text.lines() {{
        let line = line.trim();

        // 跳过注释和空行
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {{
            continue;
        }}

        // 查找分隔符
        if let Some(pos) = line.find('{sep_str}') {{
            let key = line[..pos].trim();
            let value = line[pos + {sep_len}..].trim();
            result.insert(key.to_string(), value.to_string());
        }}
    }}

    // 将结果序列化为JSON格式
    match serde_json::to_string(&result) {{
        Ok(json) => json.into_bytes(),
        Err(_) => Vec::new(),
    }}
}}

/// 获取解析器信息
#[no_mangle]
pub extern "C" fn parser_info() -> Vec<u8> {{
    format!("{{\"name\": \"{format_name}\", \"type\": \"keyvalue\", \"separator\": \"{sep_str}\"}}")
        .into_bytes()
}}
"#,
        format_name = format_name,
        sep_str = sep_str,
        sep_len = sep_str.len()
    ))
}

/// 从结构描述中提取分隔符
fn extract_separator(hint: &str) -> char {
    let hint_lower = hint.to_lowercase();

    // 常见分隔符检测
    if hint_lower.contains("ini") || hint_lower.contains("=") {
        '='
    } else if hint_lower.contains("yaml") || hint_lower.contains(":") {
        ':'
    } else if hint_lower.contains("toml") {
        '='
    } else {
        // 默认使用等号
        '='
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::parser_generator::SampleStats;
    use chrono::Utc;

    fn create_test_blueprint(format_name: &str, hint: &str) -> ParserBlueprint {
        ParserBlueprint {
            magic: "text/plain".to_string(),
            format_name: format_name.to_string(),
            structure_hint: hint.to_string(),
            source_facts: vec![],
            generated_at: Utc::now(),
            sample_stats: SampleStats::from_sample(b"test"),
        }
    }

    #[test]
    fn test_generate_ini_parser() {
        let blueprint = create_test_blueprint("INI", "INI configuration format");
        let code = generate(&blueprint).unwrap();

        assert!(code.contains("自动生成的键值对解析器"));
        assert!(code.contains("INI"));
        assert!(code.contains("="));
    }

    #[test]
    fn test_extract_separator() {
        assert_eq!(extract_separator("INI format"), '=');
        assert_eq!(extract_separator("YAML format"), ':');
        assert_eq!(extract_separator("TOML format"), '=');
    }
}
