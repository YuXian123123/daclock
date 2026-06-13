//! 分词器模块
//!
//! L6.1 自然语言理解增强：集成 jieba 分词器
//! 提供统一的分词接口，支持回退机制。

use std::sync::OnceLock;

#[cfg(feature = "jieba")]
use jieba_rs::Jieba;

/// 分词结果
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// 词文本
    pub text: String,
    /// 词性标注（可选）
    pub pos: Option<String>,
    /// 在原文中的位置
    pub start: usize,
    /// 在原文中的结束位置
    pub end: usize,
}

impl Token {
    pub fn new(text: &str, start: usize, end: usize) -> Self {
        Self {
            text: text.to_string(),
            pos: None,
            start,
            end,
        }
    }

    pub fn with_pos(text: &str, pos: &str, start: usize, end: usize) -> Self {
        Self {
            text: text.to_string(),
            pos: Some(pos.to_string()),
            start,
            end,
        }
    }
}

/// 分词器 trait
pub trait Tokenizer: Send + Sync {
    /// 分词
    fn tokenize(&self, text: &str) -> Vec<Token>;

    /// 分词（返回字符串）
    fn cut(&self, text: &str) -> Vec<String> {
        self.tokenize(text).into_iter().map(|t| t.text).collect()
    }
}

/// Jieba 分词器
#[cfg(feature = "jieba")]
pub struct JiebaTokenizer {
    jieba: Jieba,
}

#[cfg(feature = "jieba")]
impl JiebaTokenizer {
    pub fn new() -> Self {
        Self {
            jieba: Jieba::new(),
        }
    }

    /// 使用自定义词典
    pub fn with_dict(dict_path: &str) -> Self {
        let mut jieba = Jieba::new();
        // 加载自定义词典
        if let Ok(content) = std::fs::read_to_string(dict_path) {
            for line in content.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if !parts.is_empty() {
                    jieba.add_word(parts[0], None, None);
                }
            }
        }
        Self { jieba }
    }
}

#[cfg(feature = "jieba")]
impl Default for JiebaTokenizer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "jieba")]
impl Tokenizer for JiebaTokenizer {
    fn tokenize(&self, text: &str) -> Vec<Token> {
        let words = self.jieba.cut(text, false);
        let mut tokens = Vec::new();
        let mut pos = 0;

        for word in words {
            let start = pos;
            let end = start + word.len();
            tokens.push(Token::new(word, start, end));
            pos = end;
        }

        tokens
    }
}

/// 简单分词器（回退方案）
pub struct SimpleTokenizer {
    /// 分隔符列表
    delimiters: Vec<char>,
    /// 功能词列表（用于拆分）
    function_words: Vec<String>,
}

impl Default for SimpleTokenizer {
    fn default() -> Self {
        Self::new()
    }
}

impl SimpleTokenizer {
    pub fn new() -> Self {
        Self {
            delimiters: vec![' ', '\t', '\n', '\r', '，', '。', '、', '！', '？', '；', '：', '"', '\'', '（', '）', '【', '】'],
            function_words: vec![
                "一下".to_string(), "一个".to_string(), "什么".to_string(),
                "这个".to_string(), "那个".to_string(), "怎么".to_string(),
                "如何".to_string(), "为什么".to_string(), "你好".to_string(),
                "您好".to_string(), "吗".to_string(), "呢".to_string(),
                "的".to_string(), "了".to_string(), "在".to_string(),
            ],
        }
    }

    pub fn with_function_words(words: Vec<String>) -> Self {
        Self {
            delimiters: vec![' ', '\t', '\n', '\r', '，', '。', '、', '！', '？', '；', '：', '"', '\'', '（', '）', '【', '】'],
            function_words: words,
        }
    }
}

impl Tokenizer for SimpleTokenizer {
    fn tokenize(&self, text: &str) -> Vec<Token> {
        let mut tokens = Vec::new();
        let mut current = String::new();
        let mut start = 0;

        for (i, ch) in text.char_indices() {
            if self.delimiters.contains(&ch) {
                if !current.is_empty() {
                    // 尝试拆分功能词
                    tokens.extend(self.split_function_words(&current, start));
                    current.clear();
                }
                start = i + ch.len_utf8();
            } else {
                current.push(ch);
            }
        }

        if !current.is_empty() {
            tokens.extend(self.split_function_words(&current, start));
        }

        tokens
    }
}

impl SimpleTokenizer {
    /// 尝试拆分功能词
    fn split_function_words(&self, text: &str, base_start: usize) -> Vec<Token> {
        let mut tokens = Vec::new();
        let mut remaining = text;
        let mut offset = 0;

        while !remaining.is_empty() {
            let mut found = false;

            for func_word in &self.function_words {
                if let Some(pos) = remaining.find(func_word.as_str()) {
                    // 添加功能词之前的部分
                    if pos > 0 {
                        let prefix = &remaining[..pos];
                        tokens.push(Token::new(prefix, base_start + offset, base_start + offset + prefix.len()));
                        offset += prefix.len();
                    }

                    // 添加功能词
                    tokens.push(Token::new(func_word, base_start + offset, base_start + offset + func_word.len()));
                    offset += func_word.len();
                    remaining = &remaining[pos + func_word.len()..];
                    found = true;
                    break;
                }
            }

            if !found {
                // 没有找到功能词，添加剩余部分
                if !remaining.is_empty() {
                    tokens.push(Token::new(remaining, base_start + offset, base_start + offset + remaining.len()));
                }
                break;
            }
        }

        tokens
    }
}

/// 全局分词器实例
static GLOBAL_TOKENIZER: OnceLock<Box<dyn Tokenizer>> = OnceLock::new();

/// 获取全局分词器
pub fn get_tokenizer() -> &'static dyn Tokenizer {
    GLOBAL_TOKENIZER.get_or_init(|| {
        #[cfg(feature = "jieba")]
        {
            Box::new(JiebaTokenizer::new())
        }
        #[cfg(not(feature = "jieba"))]
        {
            Box::new(SimpleTokenizer::new())
        }
    }).as_ref()
}

/// 分词便捷函数
pub fn tokenize(text: &str) -> Vec<Token> {
    get_tokenizer().tokenize(text)
}

/// 分词便捷函数（返回字符串）
pub fn cut(text: &str) -> Vec<String> {
    get_tokenizer().cut(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_tokenizer() {
        let tokenizer = SimpleTokenizer::new();
        let tokens = tokenizer.tokenize("你好世界");

        assert!(!tokens.is_empty());
        println!("Tokens: {:?}", tokens);
    }

    #[test]
    fn test_simple_tokenizer_with_function_word() {
        let tokenizer = SimpleTokenizer::new();
        let tokens = tokenizer.tokenize("找一下规律");

        // 应该拆分为 ["找", "一下", "规律"]
        let texts: Vec<&str> = tokens.iter().map(|t| t.text.as_str()).collect();
        println!("Tokens: {:?}", texts);

        assert!(texts.contains(&"一下"));
    }

    #[test]
    fn test_simple_tokenizer_with_delimiter() {
        let tokenizer = SimpleTokenizer::new();
        let tokens = tokenizer.tokenize("学习，探索");

        let texts: Vec<&str> = tokens.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(texts, vec!["学习", "探索"]);
    }

    #[test]
    fn test_global_tokenizer() {
        let tokens = tokenize("你好世界");
        assert!(!tokens.is_empty());
    }

    #[test]
    fn test_cut_function() {
        let words = cut("你好世界");
        assert!(!words.is_empty());
    }

    #[test]
    fn test_token_creation() {
        let token = Token::new("测试", 0, 6);
        assert_eq!(token.text, "测试");
        assert_eq!(token.start, 0);
        assert_eq!(token.end, 6);
        assert!(token.pos.is_none());
    }

    #[test]
    fn test_token_with_pos() {
        let token = Token::with_pos("测试", "n", 0, 6);
        assert_eq!(token.text, "测试");
        assert_eq!(token.pos, Some("n".to_string()));
    }
}
