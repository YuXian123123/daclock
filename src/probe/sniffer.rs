//! 文件魔数检测器模块
//!
//! 通过读取文件头部字节来识别文件类型，支持多种常见文件格式。

use std::path::Path;
use std::str;
use tokio::fs;

/// 检测文件类型
///
/// # 参数
/// - `path`: 文件路径
///
/// # 返回
/// - `Ok(String)`: 文件的魔数类型字符串
/// - `Err(ProbeError)`: 检测过程中发生错误
///
/// # 示例
/// ```
/// use std::path::Path;
/// use da_clock::probe::sniffer::identify_file_type;
///
/// #[tokio::main]
/// async fn main() {
///     let path = Path::new("test.pdf");
///     let file_type = identify_file_type(path).await.unwrap();
///     assert_eq!(file_type, "application/pdf");
/// }
/// ```
pub async fn identify_file_type(path: &Path) -> Result<String, crate::probe::ProbeError> {
    // 最优先检查文件扩展名（Markdown等文本格式）
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        if let Some(text_type) = get_text_type(ext) {
            return Ok(text_type);
        }
    }

    // 其次检查文件扩展名（源代码文件）
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        if let Some(source_type) = get_source_code_type(ext) {
            return Ok(source_type);
        }
    }

    // 读取文件头部256字节
    let header = read_file_header(path, 256).await?;

    if header.is_empty() {
        return Ok("application/octet-stream".to_string());
    }

    // 检测魔数
    let magic = detect_magic_number(&header);

    Ok(magic)
}

/// 文本文件扩展名到 MIME 类型的映射
const TEXT_EXTENSIONS: &[(&str, &str)] = &[
    ("md", "text/markdown"),
    ("markdown", "text/markdown"),
    ("txt", "text/plain"),
    ("text", "text/plain"),
    ("rst", "text/x-rst"),
    ("adoc", "text/x-asciidoc"),
    ("asciidoc", "text/x-asciidoc"),
    ("org", "text/x-org"),
    ("tex", "text/x-tex"),
    ("ltog", "text/x-ltog"), // 大时钟种子知识格式
    ("xml", "text/xml"),     // XML 格式
    ("json", "application/json"), // JSON 格式
];

/// 根据扩展名获取文本类型
fn get_text_type(ext: &str) -> Option<String> {
    let ext_lower = ext.to_lowercase();
    for (extension, mime_type) in TEXT_EXTENSIONS {
        if *extension == ext_lower {
            return Some(mime_type.to_string());
        }
    }
    None
}

/// 源代码文件扩展名到 MIME 类型的映射
const SOURCE_CODE_EXTENSIONS: &[(&str, &str)] = &[
    ("py", "text/x-python"),
    ("c", "text/x-c"),
    ("h", "text/x-c"),
    ("cpp", "text/x-c++"),
    ("hpp", "text/x-c++"),
    ("cc", "text/x-c++"),
    ("cxx", "text/x-c++"),
    ("rs", "text/x-rust"),
    ("js", "text/javascript"),
    ("ts", "text/x-typescript"),
    ("java", "text/x-java"),
    ("go", "text/x-go"),
    ("rb", "text/x-ruby"),
    ("php", "text/x-php"),
    ("cs", "text/x-csharp"),
    ("swift", "text/x-swift"),
    ("kt", "text/x-kotlin"),
    ("scala", "text/x-scala"),
    ("lua", "text/x-lua"),
    ("pl", "text/x-perl"),
    ("sh", "text/x-shellscript"),
    ("bash", "text/x-shellscript"),
    ("zsh", "text/x-shellscript"),
    ("ps1", "text/x-powershell"),
];

/// 根据扩展名获取源代码类型
fn get_source_code_type(ext: &str) -> Option<String> {
    let ext_lower = ext.to_lowercase();
    for (extension, mime_type) in SOURCE_CODE_EXTENSIONS {
        if *extension == ext_lower {
            return Some(mime_type.to_string());
        }
    }
    None
}

/// 读取文件头部字节
///
/// # 参数
/// - `path`: 文件路径
/// - `size`: 要读取的字节数
///
/// # 返回
/// - `Ok(Vec<u8>)`: 文件头部字节
/// - `Err(ProbeError)`: 读取过程中发生错误
async fn read_file_header(path: &Path, size: usize) -> Result<Vec<u8>, crate::probe::ProbeError> {
    let mut buffer = vec![0u8; size];

    let file = match fs::File::open(path).await {
        Ok(f) => f,
        Err(e) => {
            // 如果文件不存在或无法打开，返回空向量
            if e.kind() == std::io::ErrorKind::NotFound {
                return Ok(Vec::new());
            }
            return Err(e.into());
        }
    };

    let mut reader = tokio::io::BufReader::new(file);
    let bytes_read = match tokio::io::AsyncReadExt::read(&mut reader, &mut buffer).await {
        Ok(n) => n,
        Err(e) => return Err(e.into()),
    };

    Ok(buffer[..bytes_read].to_vec())
}

/// 魔数检测库条目
struct MagicNumber {
    bytes: Vec<u8>,
    magic_type: String,
}

impl MagicNumber {
    fn new(bytes: &[u8], magic_type: &str) -> Self {
        Self {
            bytes: bytes.to_vec(),
            magic_type: magic_type.to_string(),
        }
    }
}

/// 初始化魔数库
///
/// 返回包含所有预定义魔数的向量，按照您指定的格式
fn init_magic_library() -> Vec<MagicNumber> {
    vec![
        // UTF-8 BOM
        MagicNumber::new(&[0xEF, 0xBB, 0xBF], "text/plain; charset=utf-8"),
        // UTF-16 LE
        MagicNumber::new(&[0xFF, 0xFE], "text/plain; charset=utf-16le"),
        // UTF-16 BE
        MagicNumber::new(&[0xFE, 0xFF], "text/plain; charset=utf-16be"),
        // PDF (您指定的格式: 25 50 44 46)
        MagicNumber::new(&[0x25, 0x50, 0x44, 0x46], "application/pdf"),
        // ZIP/DOCX/XLSX (您指定的格式: 50 4B 03 04)
        MagicNumber::new(&[0x50, 0x4B, 0x03, 0x04], "application/zip"),
        // PNG (您指定的格式: 89 50 4E 47)
        MagicNumber::new(
            &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A],
            "image/png",
        ),
        // JPEG (您指定的格式: FF D8 FF)
        MagicNumber::new(&[0xFF, 0xD8, 0xFF], "image/jpeg"),
        // ELF (Linux可执行) (您指定的格式: 7F 45 4C 46)
        MagicNumber::new(&[0x7F, 0x45, 0x4C, 0x46], "application/x-executable"),
        // Mach-O (macOS可执行) (您指定的格式: CF FA ED FE)
        MagicNumber::new(&[0xCF, 0xFA, 0xED, 0xFE], "application/x-mach-binary"),
        // PE (Windows可执行) (您指定的格式: 4D 5A)
        MagicNumber::new(&[0x4D, 0x5A], "application/x-ms-dos-executable"),
        // Shebang脚本 (您指定的格式: 23 21)
        MagicNumber::new(&[0x23, 0x21], "text/x-script"),
        // 文本代码注释开头（C/Rust/Python）(您指定的格式: 2F 2A 或 2F 2F 或 23)
        MagicNumber::new(&[0x2F, 0x2A], "text/x-source-code"), // /*
        MagicNumber::new(&[0x2F, 0x2F], "text/x-source-code"), // //
        MagicNumber::new(&[0x23], "text/x-source-code"),       // #
    ]
}

/// 检测魔数
///
/// # 参数
/// - `header`: 文件头部字节
///
/// # 返回
/// - 匹配的魔数类型字符串
fn detect_magic_number(header: &[u8]) -> String {
    let magic_library = init_magic_library();

    // 检查预定义魔数
    for magic in magic_library {
        if header.len() >= magic.bytes.len() && header.starts_with(&magic.bytes) {
            return magic.magic_type;
        }
    }

    // 检查是否为疑似 JSON（以 { 开头）
    if !header.is_empty() && header[0] == 0x7B {
        // '{'
        // 简单检查：查找匹配的 '}'
        let mut brace_count = 0;
        for &byte in header {
            if byte == 0x7B {
                // '{'
                brace_count += 1;
            } else if byte == 0x7D {
                // '}'
                brace_count -= 1;
                if brace_count == 0 {
                    return "application/json".to_string();
                }
            }
        }
    }

    // 检查是否为有效UTF-8文本
    if is_valid_utf8_text(header) {
        // 优先检查是否为 XML（通过内容特征）
        if is_likely_xml(header) {
            return "text/xml".to_string();
        }

        // 检查是否为 JSON（以 { 或 [ 开头）
        if is_likely_json(header) {
            return "application/json".to_string();
        }

        // 进一步检查是否为源代码
        if is_likely_source_code(header) {
            return "text/x-source-code".to_string();
        }
        return "text/plain; charset=utf-8".to_string();
    }

    // 默认：二进制文件
    "application/octet-stream".to_string()
}

/// 检查是否为有效UTF-8文本
fn is_valid_utf8_text(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return false;
    }

    // 尝试解码为UTF-8
    match str::from_utf8(bytes) {
        Ok(text) => {
            // 计算字符总数
            let total_chars = text.chars().count();
            if total_chars == 0 {
                return false;
            }

            // 计算可打印字符比例
            // 包括：ASCII 可打印字符、中文字符（CJK）、其他 Unicode 字符
            let printable_count = text
                .chars()
                .filter(|c| {
                    // ASCII 可打印字符和空白
                    c.is_ascii_graphic() ||
                    c.is_ascii_whitespace() ||
                    // CJK 统一表意文字（中文）
                    (*c >= '\u{4E00}' && *c <= '\u{9FFF}') ||
                    // CJK 扩展区
                    (*c >= '\u{3400}' && *c <= '\u{4DBF}') ||
                    // 其他常见 Unicode 字符
                    c.is_alphabetic() ||
                    c.is_numeric()
                })
                .count();

            // 如果可打印字符比例超过85%，认为是文本
            // 降低阈值以适应更多中文文本
            let ratio = printable_count as f64 / total_chars as f64;
            ratio > 0.85
        }
        Err(_) => false,
    }
}

/// 检查是否可能是源代码
fn is_likely_source_code(header: &[u8]) -> bool {
    if let Ok(text) = str::from_utf8(header) {
        // 检查常见的关键字
        let text_lower = text.to_lowercase();
        text_lower.contains("fn ")
            || text_lower.contains("def ")
            || text_lower.contains("function ")
            || text_lower.contains("import ")
            || text_lower.contains("export ")
            || text_lower.contains("class ")
            || text_lower.contains("struct ")
            || text_lower.contains("let ")
            || text_lower.contains("const ")
            || text_lower.contains("var ")
    } else {
        false
    }
}

/// 检查是否可能是 XML 文件
///
/// 检测规则：
/// 1. 内容以 `<?xml` 开头（XML 声明）
/// 2. 或内容以 `<` 开头并包含 `</`（标签闭合特征）
fn is_likely_xml(header: &[u8]) -> bool {
    if let Ok(text) = str::from_utf8(header) {
        let trimmed = text.trim();

        // 检查 XML 声明
        if trimmed.starts_with("<?xml") {
            return true;
        }

        // 检查标签闭合特征：<tag>...</tag> 或 <tag/>
        // 必须以 < 开头（排除空白）
        if trimmed.starts_with('<') {
            // 检查是否包含闭合标签 </ 或自闭合 />
            if trimmed.contains("</") || trimmed.contains("/>") {
                return true;
            }
            // 检查是否包含 > 后跟内容再跟 <（嵌套结构）
            if trimmed.contains('>') && trimmed.contains('<') {
                let first_gt = trimmed.find('>');
                let last_lt = trimmed.rfind('<');
                if let (Some(gt), Some(lt)) = (first_gt, last_lt) {
                    if gt < lt {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// 检查是否可能是 JSON 文件
///
/// 检测规则：
/// 1. 内容以 `{` 开头（JSON 对象）
/// 2. 或内容以 `[` 开头（JSON 数组）
fn is_likely_json(header: &[u8]) -> bool {
    if let Ok(text) = str::from_utf8(header) {
        let trimmed = text.trim();

        // JSON 对象以 { 开头
        if trimmed.starts_with('{') {
            // 简单验证：检查是否有匹配的 }
            if trimmed.contains('}') {
                return true;
            }
        }

        // JSON 数组以 [ 开头
        if trimmed.starts_with('[') {
            // 简单验证：检查是否有匹配的 ]
            if trimmed.contains(']') {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    /// 创建测试文件
    fn create_test_file(content: &[u8]) -> NamedTempFile {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(content).unwrap();
        file
    }

    #[tokio::test]
    async fn test_identify_pdf() {
        // PDF 文件头: %PDF-1.4
        let pdf_content = b"%PDF-1.4\n%test content";
        let file = create_test_file(pdf_content);
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "application/pdf");
    }

    #[tokio::test]
    async fn test_identify_zip() {
        // ZIP 文件头: PK\x03\x04
        let zip_content = b"PK\x03\x04\x00\x00\x00\x00";
        let file = create_test_file(zip_content);
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "application/zip");
    }

    #[tokio::test]
    async fn test_identify_utf8_bom() {
        // UTF-8 BOM: EF BB BF
        let utf8_bom_content = b"\xEF\xBB\xBFHello World";
        let file = create_test_file(utf8_bom_content);
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "text/plain; charset=utf-8");
    }

    #[tokio::test]
    async fn test_identify_plain_text() {
        // 纯ASCII文本
        let text_content = b"Hello, this is plain text.\nSecond line.";
        let file = create_test_file(text_content);
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "text/plain; charset=utf-8");
    }

    #[tokio::test]
    async fn test_identify_empty_file() {
        // 空文件
        let empty_content = b"";
        let file = create_test_file(empty_content);
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "application/octet-stream");
    }

    #[tokio::test]
    async fn test_identify_binary() {
        // 随机二进制数据
        let binary_content = &[0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07];
        let file = create_test_file(binary_content);
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "application/octet-stream");
    }

    #[tokio::test]
    async fn test_identify_json() {
        // JSON 文件
        let json_content = b"{\"name\": \"test\", \"value\": 42}";
        let file = create_test_file(json_content);
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "application/json");
    }

    #[tokio::test]
    async fn test_identify_source_code() {
        // Rust 源代码
        let rust_content = b"// Comment\nfn main() {\n    println!(\"Hello\");\n}";
        let file = create_test_file(rust_content);
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "text/x-source-code");
    }

    #[tokio::test]
    async fn test_identify_png() {
        // PNG 文件头
        let png_content = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR";
        let file = create_test_file(png_content);
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "image/png");
    }

    #[tokio::test]
    async fn test_identify_jpeg() {
        // JPEG 文件头
        let jpeg_content = b"\xFF\xD8\xFF\xE0\x00\x10JFIF\x00\x01";
        let file = create_test_file(jpeg_content);
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "image/jpeg");
    }

    #[tokio::test]
    async fn test_file_not_found() {
        // 不存在的文件
        let path = Path::new("/tmp/nonexistent_file_12345.bin");
        let result = identify_file_type(path).await;
        assert!(result.is_ok()); // 应该返回空文件的类型
        assert_eq!(result.unwrap(), "application/octet-stream");
    }

    #[tokio::test]
    async fn test_read_file_header() {
        // 测试读取文件头部
        let content = b"Hello World! This is a test file.";
        let file = create_test_file(content);

        let header = read_file_header(file.path(), 10).await.unwrap();
        assert_eq!(header, b"Hello Worl");

        let header_full = read_file_header(file.path(), 100).await.unwrap();
        assert_eq!(header_full, content);
    }

    #[test]
    fn test_is_valid_utf8_text() {
        // 有效UTF-8文本
        assert!(is_valid_utf8_text(b"Hello World"));
        assert!(is_valid_utf8_text(b"Hello\nWorld\n"));
        assert!(is_valid_utf8_text(b"Test 123 !@#"));

        // 无效UTF-8文本
        assert!(!is_valid_utf8_text(b""));
        assert!(!is_valid_utf8_text(&[0xFF, 0xFE, 0x00])); // UTF-16 LE
        assert!(!is_valid_utf8_text(&[0x00, 0x01, 0x02, 0x03])); // 二进制
    }

    #[test]
    fn test_is_likely_source_code() {
        // 可能是源代码
        assert!(is_likely_source_code(b"fn main() {"));
        assert!(is_likely_source_code(b"def function():"));
        assert!(is_likely_source_code(b"import sys"));
        assert!(is_likely_source_code(b"class Test {"));
        assert!(is_likely_source_code(b"let x = 10;"));

        // 不是源代码
        assert!(!is_likely_source_code(b"Hello World"));
        assert!(!is_likely_source_code(b"This is plain text."));
        assert!(!is_likely_source_code(b"{\"json\": true}"));
    }

    #[test]
    fn test_detect_magic_number() {
        // 测试各种魔数
        assert_eq!(
            detect_magic_number(b"\xEF\xBB\xBFtest"),
            "text/plain; charset=utf-8"
        );
        assert_eq!(detect_magic_number(b"%PDF-1.4"), "application/pdf");
        assert_eq!(detect_magic_number(b"PK\x03\x04"), "application/zip");
        assert_eq!(detect_magic_number(b"\xFF\xD8\xFF"), "image/jpeg");
        assert_eq!(detect_magic_number(b"{\"test\": 1}"), "application/json");
        assert_eq!(detect_magic_number(b"// comment"), "text/x-source-code");
        assert_eq!(detect_magic_number(b"# comment"), "text/x-source-code");
        assert_eq!(detect_magic_number(b"/* comment"), "text/x-source-code");
        assert_eq!(
            detect_magic_number(b"Hello World"),
            "text/plain; charset=utf-8"
        );
        assert_eq!(
            detect_magic_number(b"\x00\x01\x02"),
            "application/octet-stream"
        );
    }

    #[test]
    fn test_get_source_code_type() {
        // 测试源代码扩展名识别
        assert_eq!(
            get_source_code_type("py"),
            Some("text/x-python".to_string())
        );
        assert_eq!(
            get_source_code_type("PY"),
            Some("text/x-python".to_string())
        );
        assert_eq!(get_source_code_type("c"), Some("text/x-c".to_string()));
        assert_eq!(get_source_code_type("h"), Some("text/x-c".to_string()));
        assert_eq!(get_source_code_type("cpp"), Some("text/x-c++".to_string()));
        assert_eq!(get_source_code_type("hpp"), Some("text/x-c++".to_string()));
        assert_eq!(get_source_code_type("rs"), Some("text/x-rust".to_string()));
        assert_eq!(
            get_source_code_type("js"),
            Some("text/javascript".to_string())
        );
        assert_eq!(
            get_source_code_type("ts"),
            Some("text/x-typescript".to_string())
        );
        assert_eq!(
            get_source_code_type("java"),
            Some("text/x-java".to_string())
        );
        assert_eq!(get_source_code_type("go"), Some("text/x-go".to_string()));
        // 非源代码扩展名
        assert_eq!(get_source_code_type("txt"), None);
        assert_eq!(get_source_code_type("md"), None);
        assert_eq!(get_source_code_type("json"), None);
    }

    #[tokio::test]
    async fn test_identify_python_file() {
        // Python 文件通过扩展名识别
        let py_content = b"def hello():\n    print('Hello')";
        let mut file = NamedTempFile::with_suffix(".py").unwrap();
        file.write_all(py_content).unwrap();
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "text/x-python");
    }

    #[tokio::test]
    async fn test_identify_rust_file() {
        // Rust 文件通过扩展名识别
        let rs_content = b"fn main() { println!(\"Hello\"); }";
        let mut file = NamedTempFile::with_suffix(".rs").unwrap();
        file.write_all(rs_content).unwrap();
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "text/x-rust");
    }

    #[tokio::test]
    async fn test_identify_c_file() {
        // C 文件通过扩展名识别
        let c_content = b"#include <stdio.h>\nint main() { return 0; }";
        let mut file = NamedTempFile::with_suffix(".c").unwrap();
        file.write_all(c_content).unwrap();
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "text/x-c");
    }

    #[tokio::test]
    async fn test_identify_javascript_file() {
        // JavaScript 文件通过扩展名识别
        let js_content = b"function hello() { console.log('Hello'); }";
        let mut file = NamedTempFile::with_suffix(".js").unwrap();
        file.write_all(js_content).unwrap();
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "text/javascript");
    }

    #[test]
    fn test_get_text_type() {
        // 测试文本文件扩展名识别
        assert_eq!(get_text_type("md"), Some("text/markdown".to_string()));
        assert_eq!(get_text_type("MD"), Some("text/markdown".to_string()));
        assert_eq!(get_text_type("markdown"), Some("text/markdown".to_string()));
        assert_eq!(get_text_type("txt"), Some("text/plain".to_string()));
        assert_eq!(get_text_type("rst"), Some("text/x-rst".to_string()));
        assert_eq!(get_text_type("ltog"), Some("text/x-ltog".to_string()));
        assert_eq!(get_text_type("xml"), Some("text/xml".to_string()));
        assert_eq!(get_text_type("json"), Some("application/json".to_string()));
        // 非文本扩展名
        assert_eq!(get_text_type("py"), None);
    }

    #[tokio::test]
    async fn test_identify_markdown_file() {
        // Markdown 文件通过扩展名识别，不应被识别为源代码
        let md_content = b"# Title\n\n## Section\n\nThis is *markdown* content.";
        let mut file = NamedTempFile::with_suffix(".md").unwrap();
        file.write_all(md_content).unwrap();
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(
            result, "text/markdown",
            "Markdown files should be identified as text/markdown"
        );
    }

    #[tokio::test]
    async fn test_identify_markdown_with_code_keywords() {
        // 即使包含代码关键字，Markdown 文件也不应被识别为源代码
        let md_content =
            b"# Code Example\n\n```python\ndef hello():\n    pass\n```\n\nThis is markdown.";
        let mut file = NamedTempFile::with_suffix(".md").unwrap();
        file.write_all(md_content).unwrap();
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(
            result, "text/markdown",
            "Markdown files with code blocks should still be text/markdown"
        );
    }

    #[tokio::test]
    async fn test_identify_text_file() {
        // 纯文本文件通过扩展名识别
        let txt_content = b"This is plain text content.";
        let mut file = NamedTempFile::with_suffix(".txt").unwrap();
        file.write_all(txt_content).unwrap();
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "text/plain");
    }

    // ========== XML 检测测试 ==========

    #[tokio::test]
    async fn test_identify_xml_by_extension() {
        // XML 文件通过扩展名识别
        let xml_content = br#"<?xml version="1.0" encoding="UTF-8"?><root><item>test</item></root>"#;
        let mut file = NamedTempFile::with_suffix(".xml").unwrap();
        file.write_all(xml_content).unwrap();
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "text/xml", "XML files should be identified as text/xml by extension");
    }

    #[tokio::test]
    async fn test_identify_xml_by_content_declaration() {
        // XML 文件通过内容识别（包含 XML 声明）
        let xml_content = br#"<?xml version="1.0"?><root><item>test</item></root>"#;
        let file = create_test_file(xml_content);
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "text/xml", "XML content with declaration should be identified as text/xml");
    }

    #[tokio::test]
    async fn test_identify_xml_by_content_tags() {
        // XML 文件通过内容识别（标签闭合特征）
        let xml_content = br#"<root><item>test</item></root>"#;
        let file = create_test_file(xml_content);
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "text/xml", "XML content with closing tags should be identified as text/xml");
    }

    #[tokio::test]
    async fn test_identify_xml_self_closing() {
        // XML 自闭合标签
        let xml_content = br#"<root><item attr="value"/></root>"#;
        let file = create_test_file(xml_content);
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "text/xml", "XML with self-closing tags should be identified as text/xml");
    }

    #[test]
    fn test_is_likely_xml() {
        // XML 声明
        assert!(is_likely_xml(b"<?xml version=\"1.0\"?><root/>"));
        // 标签闭合
        assert!(is_likely_xml(b"<root><item>text</item></root>"));
        // 自闭合
        assert!(is_likely_xml(b"<root><item/></root>"));
        // 嵌套结构
        assert!(is_likely_xml(b"<root><item></item></root>"));

        // 非 XML
        assert!(!is_likely_xml(b"Hello World"));
        assert!(!is_likely_xml(b"{\"key\": \"value\"}"));
        assert!(!is_likely_xml(b"# Markdown"));
    }

    // ========== JSON 检测测试 ==========

    #[tokio::test]
    async fn test_identify_json_by_extension() {
        // JSON 文件通过扩展名识别
        let json_content = br#"{"name": "test", "value": 42}"#;
        let mut file = NamedTempFile::with_suffix(".json").unwrap();
        file.write_all(json_content).unwrap();
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "application/json", "JSON files should be identified by extension");
    }

    #[tokio::test]
    async fn test_identify_json_by_content_object() {
        // JSON 对象通过内容识别
        let json_content = br#"{"name": "test", "nested": {"key": "value"}}"#;
        let file = create_test_file(json_content);
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "application/json", "JSON object should be identified by content");
    }

    #[tokio::test]
    async fn test_identify_json_by_content_array() {
        // JSON 数组通过内容识别
        let json_content = br#"[{"id": 1}, {"id": 2}]"#;
        let file = create_test_file(json_content);
        let result = identify_file_type(file.path()).await.unwrap();
        assert_eq!(result, "application/json", "JSON array should be identified by content");
    }

    #[test]
    fn test_is_likely_json() {
        // JSON 对象
        assert!(is_likely_json(b"{\"key\": \"value\"}"));
        assert!(is_likely_json(b"  {\"key\": \"value\"}  ")); // 带空白

        // JSON 数组
        assert!(is_likely_json(b"[1, 2, 3]"));
        assert!(is_likely_json(b"  [{\"id\": 1}]  ")); // 带空白

        // 非 JSON
        assert!(!is_likely_json(b"Hello World"));
        assert!(!is_likely_json(b"<root></root>"));
        assert!(!is_likely_json(b"# Markdown"));
    }

    // ========== 扩展名优先级测试 ==========

    #[tokio::test]
    async fn test_extension_priority_over_content() {
        // .txt 扩展名应该优先于内容检测
        // 即使内容看起来像 JSON，扩展名为 .txt 应该返回 text/plain
        let json_like_content = br#"{"name": "test"}"#;
        let mut file = NamedTempFile::with_suffix(".txt").unwrap();
        file.write_all(json_like_content).unwrap();
        let result = identify_file_type(file.path()).await.unwrap();
        // 注意：当前实现中 .txt 会返回 "text/plain"，不是 "text/plain; charset=utf-8"
        // 因为扩展名优先级在魔数检测之前
        assert!(result.starts_with("text/plain"), "Extension .txt should take priority");
    }
}
