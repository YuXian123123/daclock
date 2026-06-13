//! 解析器模板模块
//!
//! 提供多种文件格式的解析器模板

mod delimiter_parser;
mod keyvalue_parser;
mod markup_parser;
mod nested_parser;

use crate::probe::parser_generator::ParserBlueprint;

/// 模板类型
#[derive(Debug, Clone)]
pub enum TemplateType {
    /// 分隔符文本（CSV/TSV/日志）
    Delimiter,
    /// 标记语言（Markdown/HTML/XML）
    Markup,
    /// 键值对（INI/YAML/TOML）
    KeyValue,
    /// 嵌套结构（JSON/代码AST）
    Nested,
    /// 通用文本
    GenericText,
}

/// 根据蓝图选择合适的模板
pub fn select_template(blueprint: &ParserBlueprint) -> TemplateType {
    let hint = &blueprint.structure_hint.to_lowercase();
    let magic = &blueprint.magic.to_lowercase();

    // 根据魔数判断
    if magic.contains("csv") || magic.contains("tsv") {
        return TemplateType::Delimiter;
    }

    if magic.contains("json") {
        return TemplateType::Nested;
    }

    if magic.contains("html") || magic.contains("xml") || magic.contains("markdown") {
        return TemplateType::Markup;
    }

    // 根据结构描述判断
    if hint.contains("delimiter")
        || hint.contains("separated")
        || hint.contains("csv")
        || hint.contains("tsv")
    {
        return TemplateType::Delimiter;
    }

    if hint.contains("markup")
        || hint.contains("markdown")
        || hint.contains("html")
        || hint.contains("xml")
    {
        return TemplateType::Markup;
    }

    if hint.contains("key")
        || hint.contains("value")
        || hint.contains("ini")
        || hint.contains("yaml")
        || hint.contains("toml")
    {
        return TemplateType::KeyValue;
    }

    if hint.contains("json") || hint.contains("nested") || hint.contains("brace") {
        return TemplateType::Nested;
    }

    // 默认使用通用文本解析器
    TemplateType::GenericText
}

/// 生成解析器源代码
///
/// # 参数
/// - `blueprint`: 解析器蓝图
///
/// # 返回
/// - `Ok(String)`: 完整的Rust源代码
/// - `Err(String)`: 生成失败原因
pub fn generate_parser(blueprint: &ParserBlueprint) -> Result<String, String> {
    let template_type = select_template(blueprint);

    match template_type {
        TemplateType::Delimiter => delimiter_parser::generate(blueprint),
        TemplateType::Markup => markup_parser::generate(blueprint),
        TemplateType::KeyValue => keyvalue_parser::generate(blueprint),
        TemplateType::Nested => nested_parser::generate(blueprint),
        TemplateType::GenericText => generate_generic_text_parser(blueprint),
    }
}

/// 生成通用文本解析器（最简单的默认解析器）
fn generate_generic_text_parser(blueprint: &ParserBlueprint) -> Result<String, String> {
    let format_name = &blueprint.format_name;

    Ok(format!(
        r#"//! 自动生成的通用文本解析器: {format_name}
//!
//! 由大时钟自噬式解析器生成器自动生成

use nom::{{IResult, bytes::complete::{{tag, take_while}}, multi::many0}};

/// 解析文本并提取结构化信息
#[no_mangle]
pub extern "C" fn parse(input: &[u8]) -> Vec<u8> {{
    // 将输入转换为UTF-8文本
    let text = match std::str::from_utf8(input) {{
        Ok(t) => t,
        Err(_) => return Vec::new(),
    }};

    // 简单的行解析
    let lines: Vec<&str> = text.lines().collect();

    // 将结果序列化为简单的文本格式
    let result = lines.join("\n");
    result.into_bytes()
}}

/// 获取解析器信息
#[no_mangle]
pub extern "C" fn parser_info() -> Vec<u8> {{
    format!("{{\"name\": \"{format_name}\", \"type\": \"generic_text\"}}").into_bytes()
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

    fn create_test_blueprint(format_name: &str, magic: &str, hint: &str) -> ParserBlueprint {
        ParserBlueprint {
            magic: magic.to_string(),
            format_name: format_name.to_string(),
            structure_hint: hint.to_string(),
            source_facts: vec![],
            generated_at: Utc::now(),
            sample_stats: SampleStats::from_sample(b"test"),
        }
    }

    #[test]
    fn test_select_template_csv() {
        let blueprint = create_test_blueprint("CSV", "text/csv", "Comma separated");
        let template = select_template(&blueprint);
        assert!(matches!(template, TemplateType::Delimiter));
    }

    #[test]
    fn test_select_template_json() {
        let blueprint = create_test_blueprint("JSON", "application/json", "Nested structure");
        let template = select_template(&blueprint);
        assert!(matches!(template, TemplateType::Nested));
    }

    #[test]
    fn test_generate_parser() {
        let blueprint = create_test_blueprint("Test", "text/plain", "Generic text");
        let code = generate_parser(&blueprint).unwrap();
        assert!(code.contains("自动生成"));
        assert!(code.contains("Test"));
    }
}
