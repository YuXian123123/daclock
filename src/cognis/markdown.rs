//! Markdown 解析器模块
//!
//! 将 Markdown 文件解析为认知素（CogniParticle）。
//! 支持标题、列表、代码块等结构化元素。

// 预留API待后续版本启用
#![allow(dead_code)]
//!
//! 输出格式：
//! - 标题 → Entity + Attribute (level, content)
//! - 列表项 → Entity + Attribute (content)
//! - 代码块 → Entity + Attribute (language, content)
//! - 段落 → Entity + Attribute (content)


/// Markdown 元素类型
#[derive(Debug, Clone, PartialEq)]
pub enum MarkdownElement {
    /// 标题：级别和内容
    Heading { level: usize, content: String },
    /// 列表项：内容和是否有序
    ListItem {
        content: String,
        ordered: bool,
        index: Option<usize>,
    },
    /// 代码块：语言和内容
    CodeBlock {
        language: Option<String>,
        content: String,
    },
    /// 段落：内容
    Paragraph { content: String },
    /// 引用块：内容
    BlockQuote { content: String },
    /// 分隔线
    HorizontalRule,
    /// 链接：文本和 URL
    Link { text: String, url: String },
    /// 图片：alt 文本和 URL
    Image { alt: String, url: String },
}

impl MarkdownElement {
    /// 获取元素类型名称
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::Heading { .. } => "heading",
            Self::ListItem { .. } => "list_item",
            Self::CodeBlock { .. } => "code_block",
            Self::Paragraph { .. } => "paragraph",
            Self::BlockQuote { .. } => "block_quote",
            Self::HorizontalRule => "horizontal_rule",
            Self::Link { .. } => "link",
            Self::Image { .. } => "image",
        }
    }

    /// 获取主要内容
    pub fn content(&self) -> Option<&str> {
        match self {
            Self::Heading { content, .. } => Some(content),
            Self::ListItem { content, .. } => Some(content),
            Self::CodeBlock { content, .. } => Some(content),
            Self::Paragraph { content } => Some(content),
            Self::BlockQuote { content } => Some(content),
            Self::Link { text, .. } => Some(text),
            Self::Image { alt, .. } => Some(alt),
            Self::HorizontalRule => None,
        }
    }
}

/// Markdown 解析器
pub struct MarkdownParser {
    /// 当前实体 ID 计数器
    next_id: u64,
    /// 解析出的元素列表
    elements: Vec<(u64, MarkdownElement)>,
}

impl MarkdownParser {
    /// 创建新的解析器
    pub fn new() -> Self {
        Self {
            next_id: 1,
            elements: Vec::new(),
        }
    }

    /// 解析 Markdown 文本
    ///
    /// # 参数
    /// - `input`: Markdown 文本
    ///
    /// # 返回
    /// - 解析出的 Markdown 元素列表（带 ID）
    pub fn parse(&mut self, input: &str) -> Vec<(u64, MarkdownElement)> {
        self.elements.clear();

        let mut lines = input.lines().peekable();
        let mut current_paragraph = String::new();

        while let Some(line) = lines.next() {
            // 尝试解析各种元素
            if let Some(element) = self.parse_line(line, &mut lines) {
                // 如果有累积的段落，先保存
                if !current_paragraph.is_empty() {
                    let trimmed = current_paragraph.trim().to_string();
                    if !trimmed.is_empty() {
                        let id = self.next_id();
                        self.elements
                            .push((id, MarkdownElement::Paragraph { content: trimmed }));
                    }
                    current_paragraph.clear();
                }

                let id = self.next_id();
                self.elements.push((id, element));
            } else {
                // 不是特殊元素，累积到段落
                if !line.trim().is_empty() {
                    if !current_paragraph.is_empty() {
                        current_paragraph.push(' ');
                    }
                    current_paragraph.push_str(line.trim());
                } else if !current_paragraph.is_empty() {
                    // 空行结束段落
                    let id = self.next_id();
                    self.elements.push((
                        id,
                        MarkdownElement::Paragraph {
                            content: current_paragraph.trim().to_string(),
                        },
                    ));
                    current_paragraph.clear();
                }
            }
        }

        // 处理最后的段落
        if !current_paragraph.trim().is_empty() {
            let id = self.next_id();
            self.elements.push((
                id,
                MarkdownElement::Paragraph {
                    content: current_paragraph.trim().to_string(),
                },
            ));
        }

        self.elements.clone()
    }

    /// 解析单行
    fn parse_line(
        &mut self,
        line: &str,
        lines: &mut std::iter::Peekable<std::str::Lines>,
    ) -> Option<MarkdownElement> {
        let trimmed = line.trim();

        // 空行
        if trimmed.is_empty() {
            return None;
        }

        // 标题：# ## ### 等
        if trimmed.starts_with('#') {
            let level = trimmed.chars().take_while(|&c| c == '#').count();
            let content = trimmed[level..].trim().to_string();
            if (1..=6).contains(&level) && !content.is_empty() {
                return Some(MarkdownElement::Heading { level, content });
            }
        }

        // 分隔线：--- *** ___
        if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            return Some(MarkdownElement::HorizontalRule);
        }

        // 无序列表：- * +
        if trimmed.starts_with('-') || trimmed.starts_with('*') || trimmed.starts_with('+') {
            let content = trimmed[1..].trim().to_string();
            if !content.is_empty() {
                return Some(MarkdownElement::ListItem {
                    content,
                    ordered: false,
                    index: None,
                });
            }
        }

        // 有序列表：1. 2. 等
        if let Some(dot_pos) = trimmed.find('.') {
            if dot_pos > 0 {
                let number_part = &trimmed[..dot_pos];
                if let Ok(index) = number_part.parse::<usize>() {
                    let content = trimmed[dot_pos + 1..].trim().to_string();
                    if !content.is_empty() {
                        return Some(MarkdownElement::ListItem {
                            content,
                            ordered: true,
                            index: Some(index),
                        });
                    }
                }
            }
        }

        // 代码块开始：```
        if trimmed.starts_with("```") {
            let language = if trimmed.len() > 3 {
                Some(trimmed[3..].trim().to_string())
            } else {
                None
            };

            // 收集代码块内容
            let mut code_content = String::new();
            while let Some(next_line) = lines.peek() {
                if next_line.trim().starts_with("```") {
                    lines.next(); // 消耗结束标记
                    break;
                }
                if !code_content.is_empty() {
                    code_content.push('\n');
                }
                code_content.push_str(lines.next().unwrap());
            }

            return Some(MarkdownElement::CodeBlock {
                language,
                content: code_content,
            });
        }

        // 引用块：>
        if trimmed.starts_with('>') {
            let content = trimmed[1..].trim().to_string();
            return Some(MarkdownElement::BlockQuote { content });
        }

        // 图片：![alt](url)
        if trimmed.starts_with("![") {
            if let Some(end_alt) = trimmed.find(']') {
                let alt = trimmed[2..end_alt].to_string();
                if trimmed[end_alt + 1..].starts_with('(') {
                    if let Some(end_url) = trimmed[end_alt + 1..].find(')') {
                        let url = trimmed[end_alt + 2..end_alt + 1 + end_url].to_string();
                        return Some(MarkdownElement::Image { alt, url });
                    }
                }
            }
        }

        // 链接：[text](url)
        if trimmed.starts_with('[') {
            if let Some(end_text) = trimmed.find(']') {
                let text = trimmed[1..end_text].to_string();
                if trimmed[end_text + 1..].starts_with('(') {
                    if let Some(end_url) = trimmed[end_text + 1..].find(')') {
                        let url = trimmed[end_text + 2..end_text + 1 + end_url].to_string();
                        return Some(MarkdownElement::Link { text, url });
                    }
                }
            }
        }

        None
    }

    /// 获取下一个 ID
    fn next_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// 获取解析出的元素数量
    pub fn element_count(&self) -> usize {
        self.elements.len()
    }

    /// 按类型筛选元素
    pub fn filter_by_type(&self, type_name: &str) -> Vec<&MarkdownElement> {
        self.elements
            .iter()
            .filter(|(_, e)| e.type_name() == type_name)
            .map(|(_, e)| e)
            .collect()
    }

    /// 获取所有标题
    pub fn headings(&self) -> Vec<(usize, &str)> {
        self.elements
            .iter()
            .filter_map(|(_, e)| {
                if let MarkdownElement::Heading { level, content } = e {
                    Some((*level, content.as_str()))
                } else {
                    None
                }
            })
            .collect()
    }

    /// 获取所有代码块
    pub fn code_blocks(&self) -> Vec<(Option<&str>, &str)> {
        self.elements
            .iter()
            .filter_map(|(_, e)| {
                if let MarkdownElement::CodeBlock { language, content } = e {
                    Some((language.as_deref(), content.as_str()))
                } else {
                    None
                }
            })
            .collect()
    }
}

impl Default for MarkdownParser {
    fn default() -> Self {
        Self::new()
    }
}

/// 解析 Markdown 文件内容
///
/// 便捷函数，创建解析器并解析
pub fn parse_markdown(input: &str) -> Vec<(u64, MarkdownElement)> {
    let mut parser = MarkdownParser::new();
    parser.parse(input)
}

/// 提取 Markdown 文档结构摘要
///
/// 返回标题层级结构
pub fn extract_outline(input: &str) -> Vec<(usize, String)> {
    let mut parser = MarkdownParser::new();
    parser.parse(input);

    parser
        .headings()
        .into_iter()
        .map(|(level, content)| (level, content.to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_heading() {
        let mut parser = MarkdownParser::new();
        let elements = parser.parse("# 标题");

        assert_eq!(elements.len(), 1);
        if let MarkdownElement::Heading { level, content } = &elements[0].1 {
            assert_eq!(*level, 1);
            assert_eq!(content, "标题");
        } else {
            panic!("Expected heading");
        }
    }

    #[test]
    fn test_parse_heading_level() {
        let mut parser = MarkdownParser::new();
        let elements = parser.parse("### 三级标题");

        assert_eq!(elements.len(), 1);
        if let MarkdownElement::Heading { level, content } = &elements[0].1 {
            assert_eq!(*level, 3);
            assert_eq!(content, "三级标题");
        } else {
            panic!("Expected heading");
        }
    }

    #[test]
    fn test_parse_unordered_list() {
        let mut parser = MarkdownParser::new();
        let elements = parser.parse("- 列表项");

        assert_eq!(elements.len(), 1);
        if let MarkdownElement::ListItem {
            content, ordered, ..
        } = &elements[0].1
        {
            assert_eq!(content, "列表项");
            assert!(!ordered);
        } else {
            panic!("Expected list item");
        }
    }

    #[test]
    fn test_parse_ordered_list() {
        let mut parser = MarkdownParser::new();
        let elements = parser.parse("1. 第一项");

        assert_eq!(elements.len(), 1);
        if let MarkdownElement::ListItem {
            content,
            ordered,
            index,
        } = &elements[0].1
        {
            assert_eq!(content, "第一项");
            assert!(ordered);
            assert_eq!(*index, Some(1));
        } else {
            panic!("Expected list item");
        }
    }

    #[test]
    fn test_parse_code_block() {
        let mut parser = MarkdownParser::new();
        let elements = parser.parse("```rust\nfn main() {}\n```");

        assert_eq!(elements.len(), 1);
        if let MarkdownElement::CodeBlock { language, content } = &elements[0].1 {
            assert_eq!(*language, Some("rust".to_string()));
            assert_eq!(content, "fn main() {}");
        } else {
            panic!("Expected code block");
        }
    }

    #[test]
    fn test_parse_paragraph() {
        let mut parser = MarkdownParser::new();
        let elements = parser.parse("这是一段普通文本。");

        assert_eq!(elements.len(), 1);
        if let MarkdownElement::Paragraph { content } = &elements[0].1 {
            assert_eq!(content, "这是一段普通文本。");
        } else {
            panic!("Expected paragraph");
        }
    }

    #[test]
    fn test_parse_blockquote() {
        let mut parser = MarkdownParser::new();
        let elements = parser.parse("> 引用内容");

        assert_eq!(elements.len(), 1);
        if let MarkdownElement::BlockQuote { content } = &elements[0].1 {
            assert_eq!(content, "引用内容");
        } else {
            panic!("Expected block quote");
        }
    }

    #[test]
    fn test_parse_horizontal_rule() {
        let mut parser = MarkdownParser::new();
        let elements = parser.parse("---");

        assert_eq!(elements.len(), 1);
        assert!(matches!(elements[0].1, MarkdownElement::HorizontalRule));
    }

    #[test]
    fn test_parse_link() {
        let mut parser = MarkdownParser::new();
        let elements = parser.parse("[链接文本](https://example.com)");

        assert_eq!(elements.len(), 1);
        if let MarkdownElement::Link { text, url } = &elements[0].1 {
            assert_eq!(text, "链接文本");
            assert_eq!(url, "https://example.com");
        } else {
            panic!("Expected link");
        }
    }

    #[test]
    fn test_parse_image() {
        let mut parser = MarkdownParser::new();
        let elements = parser.parse("![替代文本](image.png)");

        assert_eq!(elements.len(), 1);
        if let MarkdownElement::Image { alt, url } = &elements[0].1 {
            assert_eq!(alt, "替代文本");
            assert_eq!(url, "image.png");
        } else {
            panic!("Expected image");
        }
    }

    #[test]
    fn test_parse_complex_document() {
        let mut parser = MarkdownParser::new();
        let doc = r#"# 主标题

这是一段介绍文字。

## 二级标题

- 列表项1
- 列表项2

```python
print("Hello")
```

> 这是引用
"#;
        let elements = parser.parse(doc);

        // 应该解析出：标题1, 段落, 标题2, 列表项1, 列表项2, 代码块, 引用
        assert!(elements.len() >= 7);

        // 验证标题
        let headings = parser.headings();
        assert_eq!(headings.len(), 2);
        assert_eq!(headings[0], (1, "主标题"));
        assert_eq!(headings[1], (2, "二级标题"));
    }

    #[test]
    fn test_extract_outline() {
        let doc = r#"# 第一章
## 第一节
### 小节
## 第二节
"#;
        let outline = extract_outline(doc);

        assert_eq!(outline.len(), 4);
        assert_eq!(outline[0], (1, "第一章".to_string()));
        assert_eq!(outline[1], (2, "第一节".to_string()));
        assert_eq!(outline[2], (3, "小节".to_string()));
        assert_eq!(outline[3], (2, "第二节".to_string()));
    }

    #[test]
    fn test_filter_by_type() {
        let mut parser = MarkdownParser::new();
        let doc = r#"# 标题
- 列表1
- 列表2
"#;
        parser.parse(doc);

        let list_items = parser.filter_by_type("list_item");
        assert_eq!(list_items.len(), 2);
    }

    #[test]
    fn test_code_blocks_extraction() {
        let mut parser = MarkdownParser::new();
        let doc = r#"```rust
let x = 1;
```

```python
x = 1
```
"#;
        parser.parse(doc);

        let blocks = parser.code_blocks();
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].0, Some("rust"));
        assert_eq!(blocks[1].0, Some("python"));
    }
}
