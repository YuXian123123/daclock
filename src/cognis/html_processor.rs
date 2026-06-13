//! HTML 内容处理器
//!
//! 解析HTML内容，提取语义化结构，清理噪声。
//!
//! ## 核心功能
//!
//! - 标签解析：识别HTML标签和属性
//! - 文本提取：提取纯净文本内容
//! - 语义识别：识别语义化结构（article, section, nav等）
//! - 元素提取：提取链接、图片、表格等关键元素
//! - 噪声清理：移除脚本、样式、注释等

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// HTML元素类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HtmlElementType {
    /// 文档根元素
    Document,

    /// 头部
    Head,

    /// 主体
    Body,

    /// 语义化标签
    Article,
    Section,
    Nav,
    Aside,
    Header,
    Footer,
    Main,

    /// 标题
    Heading,

    /// 段落
    Paragraph,

    /// 列表
    List,
    ListItem,

    /// 链接
    Link,

    /// 图片
    Image,

    /// 表格
    Table,
    TableRow,
    TableCell,

    /// 表单
    Form,
    Input,
    Button,

    /// 代码
    Code,
    Pre,

    /// 引用
    Blockquote,

    /// 分隔
    Divider,

    /// 通用容器
    Div,
    Span,

    /// 文本
    Text,

    /// 脚本（噪声）
    Script,

    /// 样式（噪声）
    Style,

    /// 注释（噪声）
    Comment,

    /// 其他
    Other,
}

impl HtmlElementType {
    /// 从标签名推断元素类型
    pub fn from_tag(tag: &str) -> Self {
        match tag.to_lowercase().as_str() {
            "html" => Self::Document,
            "head" => Self::Head,
            "body" => Self::Body,
            "article" => Self::Article,
            "section" => Self::Section,
            "nav" => Self::Nav,
            "aside" => Self::Aside,
            "header" => Self::Header,
            "footer" => Self::Footer,
            "main" => Self::Main,
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => Self::Heading,
            "p" => Self::Paragraph,
            "ul" | "ol" | "dl" => Self::List,
            "li" | "dt" | "dd" => Self::ListItem,
            "a" => Self::Link,
            "img" => Self::Image,
            "table" => Self::Table,
            "tr" => Self::TableRow,
            "td" | "th" => Self::TableCell,
            "form" => Self::Form,
            "input" | "select" | "textarea" => Self::Input,
            "button" => Self::Button,
            "code" => Self::Code,
            "pre" => Self::Pre,
            "blockquote" => Self::Blockquote,
            "hr" => Self::Divider,
            "div" => Self::Div,
            "span" => Self::Span,
            "script" | "noscript" => Self::Script,
            "style" => Self::Style,
            _ => Self::Other,
        }
    }

    /// 是否为噪声元素
    pub fn is_noise(&self) -> bool {
        matches!(self, Self::Script | Self::Style | Self::Comment)
    }

    /// 是否为语义化元素
    pub fn is_semantic(&self) -> bool {
        matches!(
            self,
            Self::Article
                | Self::Section
                | Self::Nav
                | Self::Aside
                | Self::Header
                | Self::Footer
                | Self::Main
        )
    }

    /// 是否为内容元素
    pub fn is_content(&self) -> bool {
        matches!(
            self,
            Self::Heading
                | Self::Paragraph
                | Self::List
                | Self::ListItem
                | Self::Link
                | Self::Image
                | Self::Table
                | Self::Code
                | Self::Pre
                | Self::Blockquote
                | Self::Text
        )
    }
}

/// HTML元素
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HtmlElement {
    /// 元素ID
    pub id: u64,

    /// 元素类型
    pub element_type: HtmlElementType,

    /// 标签名
    pub tag_name: String,

    /// 属性列表
    pub attributes: HashMap<String, String>,

    /// 文本内容
    pub text_content: String,

    /// 子元素ID列表
    pub children: Vec<u64>,

    /// 父元素ID
    pub parent_id: Option<u64>,

    /// 深度层级
    pub depth: usize,

    /// 是否自闭合
    pub self_closing: bool,
}

impl HtmlElement {
    /// 创建新的HTML元素
    pub fn new(id: u64, tag_name: &str, depth: usize) -> Self {
        let element_type = HtmlElementType::from_tag(tag_name);
        Self {
            id,
            element_type,
            tag_name: tag_name.to_lowercase(),
            attributes: HashMap::new(),
            text_content: String::new(),
            children: Vec::new(),
            parent_id: None,
            depth,
            self_closing: false,
        }
    }

    /// 设置属性
    pub fn set_attribute(&mut self, name: &str, value: &str) {
        self.attributes.insert(name.to_lowercase(), value.to_string());
    }

    /// 获取属性
    pub fn get_attribute(&self, name: &str) -> Option<&str> {
        self.attributes.get(&name.to_lowercase()).map(|s| s.as_str())
    }

    /// 获取ID属性
    pub fn element_id(&self) -> Option<&str> {
        self.get_attribute("id")
    }

    /// 获取class属性
    pub fn class_name(&self) -> Option<&str> {
        self.get_attribute("class")
    }

    /// 获取href属性（链接）
    pub fn href(&self) -> Option<&str> {
        self.get_attribute("href")
    }

    /// 获取src属性（图片、脚本等）
    pub fn src(&self) -> Option<&str> {
        self.get_attribute("src")
    }

    /// 获取alt属性（图片）
    pub fn alt_text(&self) -> Option<&str> {
        self.get_attribute("alt")
    }

    /// 获取title属性
    pub fn title(&self) -> Option<&str> {
        self.get_attribute("title")
    }

    /// 追加文本内容
    pub fn append_text(&mut self, text: &str) {
        if !self.text_content.is_empty() {
            self.text_content.push(' ');
        }
        self.text_content.push_str(text.trim());
    }

    /// 添加子元素
    pub fn add_child(&mut self, child_id: u64) {
        self.children.push(child_id);
    }
}

/// HTML解析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HtmlParseResult {
    /// 所有元素
    pub elements: HashMap<u64, HtmlElement>,

    /// 根元素ID
    pub root_id: Option<u64>,

    /// 文档标题
    pub title: Option<String>,

    /// 提取的链接
    pub links: Vec<LinkInfo>,

    /// 提取的图片
    pub images: Vec<ImageInfo>,

    /// 提取的标题层级
    pub headings: Vec<HeadingInfo>,

    /// 提取的文本段落
    pub paragraphs: Vec<String>,

    /// 清理后的纯文本
    pub clean_text: String,

    /// 元素计数
    pub element_count: usize,

    /// 文本长度
    pub text_length: usize,
}

/// 链接信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkInfo {
    pub href: String,
    pub text: String,
    pub title: Option<String>,
    pub is_external: bool,
}

/// 图片信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageInfo {
    pub src: String,
    pub alt: Option<String>,
    pub title: Option<String>,
}

/// 标题信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeadingInfo {
    pub level: usize,
    pub text: String,
    pub id: Option<String>,
}

/// HTML内容处理器
#[derive(Debug, Default)]
pub struct HtmlProcessor {
    /// 下一个元素ID
    next_id: u64,

    /// 是否跳过脚本
    skip_scripts: bool,

    /// 是否跳过样式
    skip_styles: bool,

    /// 是否跳过注释
    skip_comments: bool,

    /// 最大深度
    max_depth: usize,
}

impl HtmlProcessor {
    /// 创建新的HTML处理器
    pub fn new() -> Self {
        Self {
            next_id: 1,
            skip_scripts: true,
            skip_styles: true,
            skip_comments: true,
            max_depth: 100,
        }
    }

    /// 设置是否跳过脚本
    pub fn with_skip_scripts(mut self, skip: bool) -> Self {
        self.skip_scripts = skip;
        self
    }

    /// 设置是否跳过样式
    pub fn with_skip_styles(mut self, skip: bool) -> Self {
        self.skip_styles = skip;
        self
    }

    /// 设置是否跳过注释
    pub fn with_skip_comments(mut self, skip: bool) -> Self {
        self.skip_comments = skip;
        self
    }

    /// 设置最大深度
    pub fn with_max_depth(mut self, depth: usize) -> Self {
        self.max_depth = depth;
        self
    }

    /// 解析HTML内容
    pub fn parse(&mut self, html: &str) -> HtmlParseResult {
        let mut result = HtmlParseResult {
            elements: HashMap::new(),
            root_id: None,
            title: None,
            links: Vec::new(),
            images: Vec::new(),
            headings: Vec::new(),
            paragraphs: Vec::new(),
            clean_text: String::new(),
            element_count: 0,
            text_length: 0,
        };

        // 简化的HTML解析：逐行处理
        self.parse_html_content(html, &mut result);

        // 生成清理后的纯文本
        self.generate_clean_text(&mut result);

        result
    }

    /// 解析HTML内容
    fn parse_html_content(&mut self, html: &str, result: &mut HtmlParseResult) {
        let mut element_stack: Vec<u64> = Vec::new();
        let mut in_script = false;
        let mut in_style = false;

        let mut pos = 0;
        let chars: Vec<char> = html.chars().collect();

        while pos < chars.len() {
            // 检测注释
            if pos + 3 < chars.len() && chars[pos..pos + 4].iter().collect::<String>() == "<!--" {
                if self.skip_comments {
                    // 跳过注释
                    while pos + 2 < chars.len() {
                        if chars[pos..pos + 3].iter().collect::<String>() == "-->" {
                            pos += 3;
                            break;
                        }
                        pos += 1;
                    }
                    continue;
                }
            }

            // 检测标签开始
            if chars[pos] == '<' && pos + 1 < chars.len() && chars[pos + 1] != '/' {
                // 提取标签名
                let tag_start = pos + 1;
                let mut tag_end = tag_start;
                while tag_end < chars.len()
                    && !chars[tag_end].is_whitespace()
                    && chars[tag_end] != '>'
                    && chars[tag_end] != '/'
                {
                    tag_end += 1;
                }

                let tag_name: String = chars[tag_start..tag_end].iter().collect();
                let tag_lower = tag_name.to_lowercase();

                // 检查是否跳过
                if self.skip_scripts && tag_lower == "script" {
                    in_script = true;
                }
                if self.skip_styles && tag_lower == "style" {
                    in_style = true;
                }

                // 找到标签结束位置
                let mut tag_close_pos = pos;
                while tag_close_pos < chars.len() && chars[tag_close_pos] != '>' {
                    tag_close_pos += 1;
                }

                if !in_script && !in_style && !tag_name.is_empty() {
                    // 创建元素
                    let depth = element_stack.len();
                    if depth < self.max_depth {
                        let id = self.next_id;
                        self.next_id += 1;

                        let mut element = HtmlElement::new(id, &tag_name, depth);

                        // 解析属性（简化）
                        let attr_content = &html[tag_start..tag_close_pos.min(html.len())];
                        self.parse_attributes(attr_content, &mut element);

                        // 检查是否自闭合
                        if tag_close_pos > 0 && chars[tag_close_pos - 1] == '/' {
                            element.self_closing = true;
                        }

                        // 设置父元素
                        if let Some(&parent_id) = element_stack.last() {
                            element.parent_id = Some(parent_id);
                            if let Some(parent) = result.elements.get_mut(&parent_id) {
                                parent.add_child(id);
                            }
                        }

                        // 特殊处理
                        self.process_special_element(&element, result);

                        result.elements.insert(id, element.clone());
                        result.element_count += 1;

                        if !element.self_closing && !Self::is_void_element(&tag_name) {
                            element_stack.push(id);
                        }
                    }
                }

                pos = tag_close_pos;
            }
            // 检测标签结束
            else if chars[pos] == '<' && pos + 1 < chars.len() && chars[pos + 1] == '/' {
                // 提取结束标签名
                let tag_start = pos + 2;
                let mut tag_end = tag_start;
                while tag_end < chars.len() && chars[tag_end] != '>' {
                    tag_end += 1;
                }

                let tag_name: String = chars[tag_start..tag_end].iter().collect();
                let tag_lower = tag_name.to_lowercase();

                if tag_lower == "script" {
                    in_script = false;
                }
                if tag_lower == "style" {
                    in_style = false;
                }

                // 弹出栈顶元素
                if !in_script && !in_style {
                    if let Some(closed_id) = element_stack.pop() {
                        if let Some(closed) = result.elements.get(&closed_id).cloned() {
                            // 处理完整元素
                            self.process_complete_element(&closed, result);
                        }
                    }
                }

                // 跳过结束标签
                while pos < chars.len() && chars[pos] != '>' {
                    pos += 1;
                }
            }
            // 文本内容
            else if !in_script && !in_style {
                // 提取文本
                let mut text_end = pos;
                while text_end < chars.len() && chars[text_end] != '<' {
                    text_end += 1;
                }

                let text: String = chars[pos..text_end].iter().collect();
                let trimmed = text.trim();

                if !trimmed.is_empty() {
                    // 处理文本内容
                    if let Some(&parent_id) = element_stack.last() {
                        if let Some(parent) = result.elements.get_mut(&parent_id) {
                            parent.append_text(trimmed);
                        }
                    } else {
                        // 顶层文本
                        result.paragraphs.push(trimmed.to_string());
                    }
                }

                pos = text_end;
                continue;
            }

            pos += 1;
        }

        // 处理栈中剩余元素
        while let Some(element_id) = element_stack.pop() {
            if let Some(element) = result.elements.get(&element_id).cloned() {
                self.process_complete_element(&element, result);
            }
        }
    }

    /// 解析属性（简化版）
    fn parse_attributes(&self, content: &str, element: &mut HtmlElement) {
        // 简化的属性解析：查找 name="value" 或 name='value' 模式
        let content = content.trim();

        // 使用正则表达式风格的解析
        let mut pos = 0;
        let chars: Vec<char> = content.chars().collect();

        while pos < chars.len() {
            // 跳过空白
            while pos < chars.len() && chars[pos].is_whitespace() {
                pos += 1;
            }

            if pos >= chars.len() {
                break;
            }

            // 读取属性名
            let name_start = pos;
            while pos < chars.len()
                && !chars[pos].is_whitespace()
                && chars[pos] != '='
                && chars[pos] != '>'
            {
                pos += 1;
            }

            let name: String = chars[name_start..pos].iter().collect();
            if name.is_empty() {
                pos += 1;
                continue;
            }

            // 跳过空白
            while pos < chars.len() && chars[pos].is_whitespace() {
                pos += 1;
            }

            // 检查是否有值
            if pos < chars.len() && chars[pos] == '=' {
                pos += 1;

                // 跳过空白
                while pos < chars.len() && chars[pos].is_whitespace() {
                    pos += 1;
                }

                if pos >= chars.len() {
                    break;
                }

                // 读取值
                let quote = chars[pos];
                if quote == '"' || quote == '\'' {
                    pos += 1;
                    let value_start = pos;
                    while pos < chars.len() && chars[pos] != quote {
                        pos += 1;
                    }
                    let value: String = chars[value_start..pos].iter().collect();
                    element.set_attribute(&name, &value);
                    pos += 1; // 跳过结束引号
                } else {
                    // 无引号的值
                    let value_start = pos;
                    while pos < chars.len()
                        && !chars[pos].is_whitespace()
                        && chars[pos] != '>'
                    {
                        pos += 1;
                    }
                    let value: String = chars[value_start..pos].iter().collect();
                    element.set_attribute(&name, &value);
                }
            } else {
                // 布尔属性
                element.set_attribute(&name, "");
            }
        }
    }

    /// 处理特殊元素
    fn process_special_element(&self, element: &HtmlElement, result: &mut HtmlParseResult) {
        match element.element_type {
            HtmlElementType::Link => {
                if let Some(href) = element.href() {
                    // 先收集链接，稍后处理文本
                    if !href.starts_with('#') && !href.starts_with("javascript:") {
                        result.links.push(LinkInfo {
                            href: href.to_string(),
                            text: String::new(), // 稍后填充
                            title: element.title().map(|s| s.to_string()),
                            is_external: href.starts_with("http") || href.starts_with("//"),
                        });
                    }
                }
            }
            HtmlElementType::Image => {
                if let Some(src) = element.src() {
                    result.images.push(ImageInfo {
                        src: src.to_string(),
                        alt: element.alt_text().map(|s| s.to_string()),
                        title: element.title().map(|s| s.to_string()),
                    });
                }
            }
            _ => {}
        }
    }

    /// 处理完整元素
    fn process_complete_element(&self, element: &HtmlElement, result: &mut HtmlParseResult) {
        // 提取标题
        if element.tag_name == "title" && result.title.is_none() {
            result.title = Some(element.text_content.clone());
        }

        // 提取标题级别
        if element.element_type == HtmlElementType::Heading {
            let level = element
                .tag_name
                .trim_start_matches('h')
                .parse::<usize>()
                .unwrap_or(1);
            result.headings.push(HeadingInfo {
                level,
                text: element.text_content.clone(),
                id: element.element_id().map(|s| s.to_string()),
            });
        }

        // 提取段落
        if element.element_type == HtmlElementType::Paragraph
            && !element.text_content.trim().is_empty()
        {
            result.paragraphs.push(element.text_content.clone());
        }

        // 更新链接文本
        if element.element_type == HtmlElementType::Link {
            if let Some(href) = element.href() {
                if let Some(link) = result.links.iter_mut().find(|l| l.href == href && l.text.is_empty()) {
                    link.text = element.text_content.clone();
                }
            }
        }
    }

    /// 生成清理后的纯文本
    fn generate_clean_text(&self, result: &mut HtmlParseResult) {
        let mut text_parts = Vec::new();

        // 添加标题
        for heading in &result.headings {
            text_parts.push(format!("{} {}", "#".repeat(heading.level), heading.text));
        }

        // 添加段落
        for para in &result.paragraphs {
            text_parts.push(para.clone());
        }

        result.clean_text = text_parts.join("\n\n");
        result.text_length = result.clean_text.len();
    }

    /// 检查是否为空元素（自闭合）
    fn is_void_element(tag: &str) -> bool {
        matches!(
            tag.to_lowercase().as_str(),
            "area"
                | "base"
                | "br"
                | "col"
                | "embed"
                | "hr"
                | "img"
                | "input"
                | "link"
                | "meta"
                | "param"
                | "source"
                | "track"
                | "wbr"
        )
    }

    /// 提取网页摘要
    pub fn extract_summary(&mut self, html: &str, max_length: usize) -> String {
        let result = self.parse(html);

        // 优先使用meta描述
        // 然后使用第一个段落
        // 最后截取纯文本

        if let Some(first_para) = result.paragraphs.first() {
            if first_para.len() <= max_length {
                return first_para.clone();
            }
            return first_para.chars().take(max_length).collect();
        }

        if result.clean_text.len() <= max_length {
            return result.clean_text;
        }

        result.clean_text.chars().take(max_length).collect()
    }

    /// 提取文章内容
    pub fn extract_article(&mut self, html: &str) -> Option<String> {
        let result = self.parse(html);

        // 查找article元素
        let article_elements: Vec<_> = result
            .elements
            .values()
            .filter(|e| e.element_type == HtmlElementType::Article)
            .collect();

        if let Some(article) = article_elements.first() {
            return Some(article.text_content.clone());
        }

        // 回退到main元素
        let main_elements: Vec<_> = result
            .elements
            .values()
            .filter(|e| e.element_type == HtmlElementType::Main)
            .collect();

        if let Some(main) = main_elements.first() {
            return Some(main.text_content.clone());
        }

        // 回退到所有段落
        if !result.paragraphs.is_empty() {
            return Some(result.paragraphs.join("\n\n"));
        }

        None
    }
}

/// 便捷函数：解析HTML
pub fn parse_html(html: &str) -> HtmlParseResult {
    let mut processor = HtmlProcessor::new();
    processor.parse(html)
}

/// 便捷函数：提取HTML纯文本
pub fn extract_text(html: &str) -> String {
    let mut processor = HtmlProcessor::new();
    let result = processor.parse(html);
    result.clean_text
}

/// 便捷函数：提取HTML摘要
pub fn extract_summary(html: &str, max_length: usize) -> String {
    let mut processor = HtmlProcessor::new();
    processor.extract_summary(html, max_length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_html_element_type_from_tag() {
        assert_eq!(HtmlElementType::from_tag("div"), HtmlElementType::Div);
        assert_eq!(HtmlElementType::from_tag("DIV"), HtmlElementType::Div);
        assert_eq!(HtmlElementType::from_tag("article"), HtmlElementType::Article);
        assert_eq!(HtmlElementType::from_tag("h1"), HtmlElementType::Heading);
        assert_eq!(HtmlElementType::from_tag("script"), HtmlElementType::Script);
    }

    #[test]
    fn test_html_element_type_is_noise() {
        assert!(HtmlElementType::Script.is_noise());
        assert!(HtmlElementType::Style.is_noise());
        assert!(!HtmlElementType::Div.is_noise());
    }

    #[test]
    fn test_html_element_type_is_semantic() {
        assert!(HtmlElementType::Article.is_semantic());
        assert!(HtmlElementType::Section.is_semantic());
        assert!(!HtmlElementType::Div.is_semantic());
    }

    #[test]
    fn test_html_element_creation() {
        let element = HtmlElement::new(1, "div", 0);
        assert_eq!(element.id, 1);
        assert_eq!(element.tag_name, "div");
        assert_eq!(element.element_type, HtmlElementType::Div);
        assert_eq!(element.depth, 0);
    }

    #[test]
    fn test_html_element_attributes() {
        let mut element = HtmlElement::new(1, "a", 0);
        element.set_attribute("href", "https://example.com");
        element.set_attribute("class", "link");

        assert_eq!(element.href(), Some("https://example.com"));
        assert_eq!(element.class_name(), Some("link"));
    }

    #[test]
    fn test_html_processor_new() {
        let processor = HtmlProcessor::new();
        assert_eq!(processor.next_id, 1);
        assert!(processor.skip_scripts);
        assert!(processor.skip_styles);
    }

    #[test]
    fn test_html_processor_parse_simple() {
        let mut processor = HtmlProcessor::new();
        let html = "<p>Hello World</p>";
        let result = processor.parse(html);

        assert!(result.element_count > 0);
    }

    #[test]
    fn test_html_processor_parse_heading() {
        let mut processor = HtmlProcessor::new();
        let html = "<h1>Title</h1>";
        let result = processor.parse(html);

        assert_eq!(result.headings.len(), 1);
        assert_eq!(result.headings[0].level, 1);
        assert_eq!(result.headings[0].text, "Title");
    }

    #[test]
    fn test_html_processor_parse_link() {
        let mut processor = HtmlProcessor::new();
        let html = r#"<a href="https://example.com">Example</a>"#;
        let result = processor.parse(html);

        assert_eq!(result.links.len(), 1);
        assert_eq!(result.links[0].href, "https://example.com");
        assert_eq!(result.links[0].text, "Example");
        assert!(result.links[0].is_external);
    }

    #[test]
    fn test_html_processor_parse_image() {
        let mut processor = HtmlProcessor::new();
        let html = r#"<img src="image.png" alt="Test Image">"#;
        let result = processor.parse(html);

        assert_eq!(result.images.len(), 1);
        assert_eq!(result.images[0].src, "image.png");
        assert_eq!(result.images[0].alt, Some("Test Image".to_string()));
    }

    #[test]
    fn test_html_processor_skip_script() {
        let mut processor = HtmlProcessor::new();
        let html = r#"<script>alert('test')</script><p>Content</p>"#;
        let result = processor.parse(html);

        // 脚本内容不应出现在文本中
        assert!(!result.clean_text.contains("alert"));
    }

    #[test]
    fn test_html_processor_skip_style() {
        let mut processor = HtmlProcessor::new();
        let html = r#"<style>.red { color: red; }</style><p>Content</p>"#;
        let result = processor.parse(html);

        // 样式内容不应出现在文本中
        assert!(!result.clean_text.contains("color"));
    }

    #[test]
    fn test_html_processor_complex_document() {
        let mut processor = HtmlProcessor::new();
        let html = r#"<!DOCTYPE html>
<html>
<head><title>Test Page</title></head>
<body>
    <h1>Main Title</h1>
    <p>First paragraph.</p>
    <p>Second paragraph.</p>
    <a href="https://example.com">Link</a>
    <img src="test.png" alt="Test">
</body>
</html>"#;
        let result = processor.parse(html);

        assert_eq!(result.title, Some("Test Page".to_string()));
        assert!(result.headings.len() >= 1);
        assert!(result.paragraphs.len() >= 2);
        assert!(result.links.len() >= 1);
        assert!(result.images.len() >= 1);
    }

    #[test]
    fn test_extract_text() {
        let html = "<h1>Title</h1><p>Paragraph</p>";
        let text = extract_text(html);

        assert!(text.contains("Title"));
        assert!(text.contains("Paragraph"));
    }

    #[test]
    fn test_extract_summary() {
        let html = "<p>This is a long paragraph that should be truncated when extracting summary.</p>";
        let summary = extract_summary(html, 20);

        assert!(summary.len() <= 20);
    }

    #[test]
    fn test_html_processor_skip_comments() {
        let mut processor = HtmlProcessor::new();
        let html = r#"<!-- This is a comment --><p>Content</p>"#;
        let result = processor.parse(html);

        // 注释不应出现在文本中
        assert!(!result.clean_text.contains("comment"));
    }

    #[test]
    fn test_html_processor_nested_elements() {
        let mut processor = HtmlProcessor::new();
        let html = r#"<div><section><article><p>Nested content</p></article></section></div>"#;
        let result = processor.parse(html);

        assert!(result.element_count >= 4); // div, section, article, p
    }

    #[test]
    fn test_html_processor_self_closing() {
        let mut processor = HtmlProcessor::new();
        let html = r#"<img src="test.png"/><br/><hr/>"#;
        let result = processor.parse(html);

        assert!(result.images.len() >= 1);
    }
}
