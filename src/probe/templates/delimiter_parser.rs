//! 分隔符文本解析器模板（CSV/TSV/日志等）

use crate::probe::parser_generator::ParserBlueprint;

/// 生成分隔符文本解析器的Rust源代码
///
/// # 参数
/// - `blueprint`: 解析器蓝图，包含格式信息
///
/// # 返回
/// - `Ok(String)`: 完整的Rust源代码
/// - `Err(String)`: 生成失败原因
pub fn generate(blueprint: &ParserBlueprint) -> Result<String, String> {
    let format_name = &blueprint.format_name;

    // 从structure_hint中提取分隔符信息
    let delimiter = extract_delimiter(&blueprint.structure_hint);
    let delim_str = delimiter.to_string();

    Ok(format!(
        r#"//! 自动生成的分隔符文本解析器: {format_name}
//!
//! 由大时钟自噬式解析器生成器自动生成
//! 分隔符: {delim_str}

use nom::{{IResult, bytes::complete::{{tag, take_while, take_until}}, multi::many0, sequence::tuple}};

/// 解析字段（根据分隔符）
fn parse_field(input: &[u8]) -> IResult<&[u8], &[u8]> {{
    take_while(|c: u8| c != b'{delim_str}' && c != b'\n')(input)
}}

/// 解析分隔符
fn parse_delimiter(input: &[u8]) -> IResult<&[u8], &[u8]> {{
    tag(b"{delim_str}")(input)
}}

/// 解析一行记录
fn parse_line(input: &[u8]) -> IResult<&[u8], Vec<&[u8]>> {{
    let (input, fields) = many0(tuple((parse_field, parse_delimiter)))(input)?;
    let fields: Vec<&[u8]> = fields.into_iter().map(|(field, _)| field).collect();
    Ok((input, fields))
}}

/// 解析文本并提取结构化信息
#[no_mangle]
pub extern "C" fn parse(input: &[u8]) -> Vec<u8> {{
    // 将输入转换为文本
    let text = match std::str::from_utf8(input) {{
        Ok(t) => t,
        Err(_) => return Vec::new(),
    }};

    // 按行解析
    let lines: Vec<&str> = text.lines().collect();

    // 解析每一行为字段数组
    let mut result = Vec::new();
    for line in lines {{
        if line.is_empty() {{
            continue;
        }}

        let fields: Vec<&str> = line.split('{delim_str}').collect();
        result.push(fields);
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
    format!("{{\"name\": \"{format_name}\", \"type\": \"delimiter\", \"delimiter\": \"{delim_str}\"}}")
        .into_bytes()
}}
"#,
        format_name = format_name,
        delim_str = delim_str
    ))
}

/// 从结构描述中提取分隔符
fn extract_delimiter(hint: &str) -> char {
    let hint_lower = hint.to_lowercase();

    // 常见分隔符检测
    if hint_lower.contains("csv") || hint_lower.contains("comma") {
        ','
    } else if hint_lower.contains("tsv") || hint_lower.contains("tab") {
        '\t'
    } else if hint_lower.contains("semicolon") {
        ';'
    } else if hint_lower.contains("pipe") || hint_lower.contains("|") {
        '|'
    } else if hint_lower.contains("colon") {
        ':'
    } else if hint_lower.contains("space") || hint_lower.contains("whitespace") {
        ' '
    } else {
        // 默认使用逗号
        ','
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::parser_generator::SampleStats;
    use chrono::Utc;

    fn create_test_blueprint(format_name: &str, hint: &str) -> ParserBlueprint {
        ParserBlueprint {
            magic: "text/csv".to_string(),
            format_name: format_name.to_string(),
            structure_hint: hint.to_string(),
            source_facts: vec![],
            generated_at: Utc::now(),
            sample_stats: SampleStats::from_sample(b"test"),
        }
    }

    #[test]
    fn test_generate_csv_parser() {
        let blueprint = create_test_blueprint("CSV", "Comma-separated values");
        let code = generate(&blueprint).unwrap();

        assert!(code.contains("自动生成的分隔符文本解析器"));
        assert!(code.contains("CSV"));
        assert!(code.contains(','));
    }

    #[test]
    fn test_generate_tsv_parser() {
        let blueprint = create_test_blueprint("TSV", "Tab-separated values");
        let code = generate(&blueprint).unwrap();

        assert!(code.contains("TSV"));
    }

    #[test]
    fn test_extract_delimiter() {
        assert_eq!(extract_delimiter("CSV with comma"), ',');
        assert_eq!(extract_delimiter("TSV with tab"), '\t');
        assert_eq!(extract_delimiter("semicolon separated"), ';');
        assert_eq!(extract_delimiter("pipe delimited"), '|');
    }
}
