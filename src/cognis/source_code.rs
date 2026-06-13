//! 源代码解析模块
//!
//! 用于预处理检测输入是否为源代码，并从源代码中提取认知素。
//!
//! ## 支持的语言
//!
//! - Rust: 函数定义、模块声明、常量、结构体、枚举、文档注释

use super::{CogniParticle, CognisError};
use super::markdown::MarkdownParser;
use std::collections::HashSet;

/// 源代码关键字列表
/// 用于预处理检测，如果输入包含这些关键字，判定为源代码
const SOURCE_CODE_KEYWORDS: &[&str] = &[
    // Python
    "def ",
    "class ",
    "import ",
    "from ",
    "elif ",
    "lambda ",
    // C/C++
    "#include",
    "#define",
    "#ifdef",
    "#ifndef",
    "int main",
    "void main",
    "std::",
    "cout",
    "cin",
    "printf",
    "scanf",
    // JavaScript/TypeScript
    "function ",
    "const ",
    "let ",
    "var ",
    "export ",
    "require(",
    "console.log",
    "async ",
    "await ",
    // Rust
    "fn ",
    "pub fn",
    "impl ",
    "struct ",
    "enum ",
    "trait ",
    "macro_rules!",
    // Go
    "package ",
    "func ",
    "defer ",
    "goroutine",
    // Java
    "public class",
    "private class",
    "static void",
    "System.out",
    // Shell
    "#!/bin/",
    "bash ",
    "echo ",
];

/// 检测输入是否为源代码
///
/// # 参数
/// - `text`: 输入文本
///
/// # 返回
/// - `true`: 输入被判定为源代码
/// - `false`: 输入不是源代码
pub fn is_source_code(text: &str) -> bool {
    let text_lower = text.to_lowercase();

    // 检查关键字
    for keyword in SOURCE_CODE_KEYWORDS {
        if text_lower.contains(keyword) {
            return true;
        }
    }

    // 检查缩进层级：如果连续多行有深层缩进，判定为源代码
    let lines: Vec<&str> = text.lines().take(20).collect();
    if lines.len() >= 3 {
        let mut deep_indent_count = 0;
        for line in &lines {
            // 计算4空格或制表符开头的缩进层级
            let indent = line.chars().take_while(|&c| c == ' ' || c == '\t').count();
            if indent >= 8 {
                // 2层缩进（每层4空格）或更多
                deep_indent_count += 1;
            }
        }
        // 如果超过30%的行有深层缩进，判定为源代码
        if deep_indent_count as f64 / lines.len() as f64 > 0.3 {
            return true;
        }
    }

    false
}

// ==================== Rust 源代码解析器 ====================

/// Rust 源代码元素
#[derive(Debug, Clone, PartialEq)]
pub enum RustElement {
    /// 函数定义：名称、是否公开、起始行、结束行、文档注释、函数体
    Function {
        name: String,
        is_pub: bool,
        start_line: usize,
        end_line: usize,
        doc_comments: Vec<String>,
        body: String,
    },
    /// 模块声明：名称、是否公开
    Module { name: String, is_pub: bool },
    /// 常量定义：名称、值、是否公开
    Constant {
        name: String,
        value: String,
        is_pub: bool,
    },
    /// 结构体定义：名称、是否公开、文档注释
    Struct {
        name: String,
        is_pub: bool,
        doc_comments: Vec<String>,
    },
    /// 枚举定义：名称、是否公开、文档注释
    Enum {
        name: String,
        is_pub: bool,
        doc_comments: Vec<String>,
    },
    /// Trait 定义：名称、是否公开、文档注释
    Trait {
        name: String,
        is_pub: bool,
        doc_comments: Vec<String>,
    },
    /// impl 块：目标类型名称、方法列表
    Impl { target: String, methods: Vec<String> },
    /// 文档注释：内容
    DocComment { content: String },
}

/// Rust 元素间的关系
#[derive(Debug, Clone, PartialEq)]
pub enum RustRelation {
    /// 函数调用关系：调用者 -> 被调用函数
    Calls { caller: String, callee: String },
    /// 引用关系：引用者 -> 被引用的常量/变量
    References { referencer: String, referenced: String },
    /// 包含关系：容器 -> 被包含的元素
    Contains { container: String, contained: String },
    /// 方法关系：方法 -> 所属结构体
    MethodOf { method: String, struct_name: String },
    /// 文档引用关系：文档 -> 被引用的实体
    DocReferences { doc_source: String, referenced: String },
}

/// Rust 源代码解析器
pub struct RustSourceParser {
    /// 下一个实体 ID
    next_id: u64,
    /// 解析出的元素
    elements: Vec<RustElement>,
    /// 解析出的关系
    relations: Vec<RustRelation>,
    /// 当前模块名（用于建立包含关系）
    current_module: Option<String>,
    /// 当前 impl 目标（用于建立方法关系）
    current_impl_target: Option<String>,
    /// 已知的函数名列表（用于识别函数调用）
    known_functions: HashSet<String>,
    /// 已知的常量名列表（用于识别常量引用）
    known_constants: HashSet<String>,
    /// 已知的结构体名列表
    known_structs: HashSet<String>,
}

impl RustSourceParser {
    /// 创建新的解析器
    pub fn new() -> Self {
        Self {
            next_id: 1,
            elements: Vec::new(),
            relations: Vec::new(),
            current_module: None,
            current_impl_target: None,
            known_functions: HashSet::new(),
            known_constants: HashSet::new(),
            known_structs: HashSet::new(),
        }
    }

    /// 解析 Rust 源代码
    pub fn parse(&mut self, source: &str) -> Vec<RustElement> {
        self.elements.clear();
        self.relations.clear();
        self.known_functions.clear();
        self.known_constants.clear();
        self.known_structs.clear();
        let lines: Vec<&str> = source.lines().collect();

        // 第一遍：收集所有已知名称
        self.collect_known_names(&lines);

        // 第二遍：解析元素和关系
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i];
            let trimmed = line.trim();

            // 收集文档注释（连续的 /// 行）
            let doc_comments = self.collect_doc_comments(&lines, &mut i);
            if i >= lines.len() {
                break;
            }
            let current_line = lines[i];
            let current_trimmed = current_line.trim();

            // 解析各种元素
            if let Some(element) = self.parse_line(current_trimmed, &lines, i, &doc_comments) {
                self.elements.push(element);
            }

            i += 1;
        }

        self.elements.clone()
    }

    /// 第一遍：收集所有已知名称（函数、常量、结构体等）
    fn collect_known_names(&mut self, lines: &[&str]) {
        for line in lines {
            let trimmed = line.trim();

            // 收集函数名
            if trimmed.starts_with("fn ") || trimmed.starts_with("pub fn ") {
                let after_fn = if trimmed.starts_with("pub fn ") {
                    trimmed[7..].trim()
                } else {
                    trimmed[3..].trim()
                };
                if let Some(name) = after_fn.split('(').next() {
                    let name = name.split('<').next().unwrap_or(name).trim();
                    if !name.is_empty() {
                        self.known_functions.insert(name.to_string());
                    }
                }
            }

            // 收集常量名
            if trimmed.starts_with("const ") || trimmed.starts_with("pub const ") {
                let after_const = if trimmed.starts_with("pub const ") {
                    trimmed[10..].trim()
                } else {
                    trimmed[6..].trim()
                };
                if let Some(name) = after_const.split(':').next() {
                    let name = name.trim();
                    if !name.is_empty() {
                        self.known_constants.insert(name.to_string());
                    }
                }
            }

            // 收集结构体名
            if trimmed.starts_with("struct ") || trimmed.starts_with("pub struct ") {
                let after_struct = if trimmed.starts_with("pub struct ") {
                    trimmed[11..].trim()
                } else {
                    trimmed[7..].trim()
                };
                let name = after_struct
                    .split(|c: char| c == '{' || c == '<' || c == ';')
                    .next()
                    .unwrap_or("")
                    .trim();
                if !name.is_empty() {
                    self.known_structs.insert(name.to_string());
                }
            }

            // 收集枚举名
            if trimmed.starts_with("enum ") || trimmed.starts_with("pub enum ") {
                let after_enum = if trimmed.starts_with("pub enum ") {
                    trimmed[9..].trim()
                } else {
                    trimmed[5..].trim()
                };
                let name = after_enum
                    .split(|c: char| c == '{' || c == '<')
                    .next()
                    .unwrap_or("")
                    .trim();
                if !name.is_empty() {
                    self.known_structs.insert(name.to_string()); // 枚举也作为结构体处理
                }
            }
        }
    }

    /// 从函数体中提取函数调用
    fn extract_function_calls(&self, body: &str) -> Vec<String> {
        let mut calls = Vec::new();

        // 简单的模式匹配：查找 identifier( 或 identifier::
        for word in body.split(|c: char| !c.is_alphanumeric() && c != '_') {
            if self.known_functions.contains(word) {
                calls.push(word.to_string());
            }
        }

        calls.into_iter().collect::<std::collections::HashSet<_>>().into_iter().collect()
    }

    /// 从代码中提取常量引用
    fn extract_constant_references(&self, code: &str) -> Vec<String> {
        let mut refs = Vec::new();

        for word in code.split(|c: char| !c.is_alphanumeric() && c != '_') {
            // 常量通常是全大写或驼峰命名
            if self.known_constants.contains(word) {
                refs.push(word.to_string());
            }
            // 也检查全大写的标识符（可能是常量）
            if word.chars().all(|c| c.is_ascii_uppercase() || c == '_') && word.len() > 2 {
                refs.push(word.to_string());
            }
        }

        refs.into_iter().collect::<std::collections::HashSet<_>>().into_iter().collect()
    }

    /// 从文档注释中提取引用的实体
    fn extract_doc_references(&self, doc: &str) -> Vec<String> {
        let mut refs = Vec::new();

        // 提取反引号中的代码引用
        let mut in_backtick = false;
        let mut current_ref = String::new();
        for ch in doc.chars() {
            if ch == '`' {
                if in_backtick {
                    // 结束引用
                    if !current_ref.is_empty() {
                        refs.push(current_ref.clone());
                    }
                    current_ref.clear();
                    in_backtick = false;
                } else {
                    // 开始引用
                    in_backtick = true;
                }
            } else if in_backtick {
                current_ref.push(ch);
            }
        }

        // 检查引用是否是已知实体
        refs.into_iter()
            .filter(|r| {
                self.known_functions.contains(r)
                    || self.known_constants.contains(r)
                    || self.known_structs.contains(r)
            })
            .collect()
    }

    /// 获取解析出的关系
    pub fn get_relations(&self) -> &[RustRelation] {
        &self.relations
    }

    /// 收集连续的文档注释
    fn collect_doc_comments(&self, lines: &[&str], idx: &mut usize) -> Vec<String> {
        let mut comments = Vec::new();

        while *idx < lines.len() {
            let trimmed = lines[*idx].trim();
            if trimmed.starts_with("///") {
                let content = trimmed[3..].trim().to_string();
                if !content.is_empty() {
                    comments.push(content);
                }
                *idx += 1;
            } else if trimmed.starts_with("//!") {
                // 模块级文档注释
                let content = trimmed[3..].trim().to_string();
                if !content.is_empty() {
                    comments.push(format!("[模块文档] {}", content));
                }
                *idx += 1;
            } else {
                break;
            }
        }

        comments
    }

    /// 解析单行
    fn parse_line(
        &mut self,
        trimmed: &str,
        lines: &[&str],
        line_idx: usize,
        doc_comments: &[String],
    ) -> Option<RustElement> {
        // 跳过空行和普通注释
        if trimmed.is_empty() || trimmed.starts_with("//") {
            return None;
        }

        // pub 前缀检测
        let (is_pub, rest) = if trimmed.starts_with("pub ") {
            (true, trimmed[4..].trim())
        } else {
            (false, trimmed)
        };

        // 函数定义: fn name(...) 或 pub fn name(...)
        if rest.starts_with("fn ") || trimmed.starts_with("fn ") {
            let fn_line = if is_pub { rest } else { trimmed };
            return self.parse_function(fn_line, lines, line_idx, is_pub, doc_comments);
        }

        // 模块声明: mod name; 或 mod name { }
        if rest.starts_with("mod ") {
            return self.parse_module(rest, is_pub);
        }

        // 常量定义: const NAME: Type = value;
        if rest.starts_with("const ") {
            return self.parse_constant(rest, is_pub);
        }

        // 静态变量: static NAME: Type = value;
        if rest.starts_with("static ") {
            return self.parse_static(rest, is_pub);
        }

        // 结构体定义: struct Name { ... }
        if rest.starts_with("struct ") {
            return self.parse_struct(rest, is_pub, doc_comments);
        }

        // 枚举定义: enum Name { ... }
        if rest.starts_with("enum ") {
            return self.parse_enum(rest, is_pub, doc_comments);
        }

        // Trait 定义: trait Name { ... }
        if rest.starts_with("trait ") {
            return self.parse_trait(rest, is_pub, doc_comments);
        }

        // impl 块: impl Type { ... } 或 impl Trait for Type { ... }
        if rest.starts_with("impl ") {
            return self.parse_impl(rest, lines, line_idx);
        }

        // use 声明（作为模块导入信息）
        if rest.starts_with("use ") {
            return self.parse_use(rest, is_pub);
        }

        None
    }

    /// 解析函数定义
    fn parse_function(
        &mut self,
        line: &str,
        lines: &[&str],
        start_idx: usize,
        is_pub: bool,
        doc_comments: &[String],
    ) -> Option<RustElement> {
        // fn name(
        let after_fn = line.strip_prefix("fn ")?;
        let name_end = after_fn.find('(').unwrap_or_else(|| {
            // 可能有泛型参数: fn name<T>(
            after_fn
                .find('<')
                .and_then(|lt| after_fn[lt..].find('(').map(|p| lt + p))
                .unwrap_or(after_fn.len())
        });
        let name = after_fn[..name_end].trim();

        // 跳过泛型参数提取名称
        let actual_name = if name.contains('<') {
            name.split('<').next().unwrap_or(name)
        } else {
            name
        };

        // 查找函数结束（简化的行计数）并提取函数体
        let (end_idx, body) = self.extract_function_body(lines, start_idx);

        // 提取函数调用关系
        let calls = self.extract_function_calls(&body);
        for callee in calls {
            if callee != actual_name {  // 不建立自引用
                self.relations.push(RustRelation::Calls {
                    caller: actual_name.to_string(),
                    callee,
                });
            }
        }

        // 提取常量引用关系
        let const_refs = self.extract_constant_references(&body);
        for const_name in const_refs {
            self.relations.push(RustRelation::References {
                referencer: actual_name.to_string(),
                referenced: const_name,
            });
        }

        // 提取文档注释中的引用
        for doc in doc_comments {
            let doc_refs = self.extract_doc_references(doc);
            for referenced in doc_refs {
                self.relations.push(RustRelation::DocReferences {
                    doc_source: actual_name.to_string(),
                    referenced,
                });
            }
        }

        // 如果在 impl 块中，建立方法关系
        if let Some(ref target) = self.current_impl_target {
            self.relations.push(RustRelation::MethodOf {
                method: actual_name.to_string(),
                struct_name: target.clone(),
            });
        }

        // 如果在模块中，建立包含关系
        if let Some(ref module) = self.current_module {
            self.relations.push(RustRelation::Contains {
                container: module.clone(),
                contained: actual_name.to_string(),
            });
        }

        Some(RustElement::Function {
            name: actual_name.to_string(),
            is_pub,
            start_line: start_idx + 1,
            end_line: end_idx + 1,
            doc_comments: doc_comments.to_vec(),
            body,
        })
    }

    /// 提取函数体并返回结束行索引和函数体内容
    fn extract_function_body(&self, lines: &[&str], start_idx: usize) -> (usize, String) {
        let mut brace_count = 0;
        let mut found_open = false;
        let mut body_lines = Vec::new();
        let mut end_idx = start_idx;

        for (i, line) in lines.iter().enumerate().skip(start_idx) {
            for ch in line.chars() {
                match ch {
                    '{' => {
                        brace_count += 1;
                        found_open = true;
                    }
                    '}' => {
                        brace_count -= 1;
                        if found_open && brace_count == 0 {
                            body_lines.push(*line);
                            end_idx = i;
                            return (end_idx, body_lines.join("\n"));
                        }
                    }
                    _ => {}
                }
            }
            if found_open {
                body_lines.push(*line);
            }
            if found_open && brace_count == 0 {
                end_idx = i;
                break;
            }
        }

        (end_idx, body_lines.join("\n"))
    }

    /// 查找函数结束位置
    fn find_function_end(&self, lines: &[&str], start_idx: usize) -> usize {
        let mut brace_count = 0;
        let mut found_open = false;

        for (i, line) in lines.iter().enumerate().skip(start_idx) {
            for ch in line.chars() {
                match ch {
                    '{' => {
                        brace_count += 1;
                        found_open = true;
                    }
                    '}' => {
                        brace_count -= 1;
                        if found_open && brace_count == 0 {
                            return i;
                        }
                    }
                    _ => {}
                }
            }
        }

        start_idx
    }

    /// 解析模块声明
    fn parse_module(&self, line: &str, is_pub: bool) -> Option<RustElement> {
        let after_mod = line.strip_prefix("mod ")?;
        // mod name; 或 mod name {
        let name = if let Some(brace_pos) = after_mod.find('{') {
            after_mod[..brace_pos].trim()
        } else if let Some(semi_pos) = after_mod.find(';') {
            after_mod[..semi_pos].trim()
        } else {
            after_mod.trim()
        };

        Some(RustElement::Module {
            name: name.to_string(),
            is_pub,
        })
    }

    /// 解析常量定义
    fn parse_constant(&self, line: &str, is_pub: bool) -> Option<RustElement> {
        let after_const = line.strip_prefix("const ")?;
        // const NAME: Type = value;
        let name_end = after_const.find(':').unwrap_or(after_const.len());
        let name = after_const[..name_end].trim();

        // 提取值（简化处理）
        let value = if let Some(eq_pos) = after_const.find('=') {
            let val_part = after_const[eq_pos + 1..].trim();
            val_part.trim_end_matches(';').trim().to_string()
        } else {
            String::new()
        };

        Some(RustElement::Constant {
            name: name.to_string(),
            value,
            is_pub,
        })
    }

    /// 解析静态变量
    fn parse_static(&self, line: &str, is_pub: bool) -> Option<RustElement> {
        let after_static = line.strip_prefix("static ")?;
        let name_end = after_static.find(':').unwrap_or(after_static.len());
        let name = after_static[..name_end].trim();

        let value = if let Some(eq_pos) = after_static.find('=') {
            let val_part = after_static[eq_pos + 1..].trim();
            val_part.trim_end_matches(';').trim().to_string()
        } else {
            String::new()
        };

        Some(RustElement::Constant {
            name: format!("static:{}", name),
            value,
            is_pub,
        })
    }

    /// 解析结构体定义
    fn parse_struct(&self, line: &str, is_pub: bool, doc_comments: &[String]) -> Option<RustElement> {
        let after_struct = line.strip_prefix("struct ")?;
        // struct Name { 或 struct Name<T> {
        let name = if let Some(lt_pos) = after_struct.find('<') {
            after_struct[..lt_pos].trim()
        } else if let Some(brace_pos) = after_struct.find('{') {
            after_struct[..brace_pos].trim()
        } else if let Some(semi_pos) = after_struct.find(';') {
            // unit struct: struct Name;
            after_struct[..semi_pos].trim()
        } else {
            after_struct.trim()
        };

        Some(RustElement::Struct {
            name: name.to_string(),
            is_pub,
            doc_comments: doc_comments.to_vec(),
        })
    }

    /// 解析枚举定义
    fn parse_enum(&self, line: &str, is_pub: bool, doc_comments: &[String]) -> Option<RustElement> {
        let after_enum = line.strip_prefix("enum ")?;
        let name = if let Some(lt_pos) = after_enum.find('<') {
            after_enum[..lt_pos].trim()
        } else if let Some(brace_pos) = after_enum.find('{') {
            after_enum[..brace_pos].trim()
        } else {
            after_enum.trim()
        };

        Some(RustElement::Enum {
            name: name.to_string(),
            is_pub,
            doc_comments: doc_comments.to_vec(),
        })
    }

    /// 解析 Trait 定义
    fn parse_trait(&self, line: &str, is_pub: bool, doc_comments: &[String]) -> Option<RustElement> {
        let after_trait = line.strip_prefix("trait ")?;
        let name = if let Some(lt_pos) = after_trait.find('<') {
            after_trait[..lt_pos].trim()
        } else if let Some(brace_pos) = after_trait.find('{') {
            after_trait[..brace_pos].trim()
        } else {
            after_trait.trim()
        };

        Some(RustElement::Trait {
            name: name.to_string(),
            is_pub,
            doc_comments: doc_comments.to_vec(),
        })
    }

    /// 解析 impl 块
    fn parse_impl(&mut self, line: &str, lines: &[&str], start_idx: usize) -> Option<RustElement> {
        let after_impl = line.strip_prefix("impl ")?;
        // impl Trait for Type 或 impl Type
        let target = if let Some(for_pos) = after_impl.find(" for ") {
            // impl Trait for Type
            after_impl[for_pos + 5..]
                .trim()
                .split(|c: char| c == '{' || c == '<')
                .next()
                .unwrap_or("")
                .trim()
        } else {
            // impl Type
            after_impl
                .split(|c: char| c == '{' || c == '<')
                .next()
                .unwrap_or("")
                .trim()
        };

        if target.is_empty() {
            return None;
        }

        // 设置当前 impl 目标，用于后续函数解析建立方法关系
        self.current_impl_target = Some(target.to_string());

        // 提取 impl 块中的方法名
        let methods = self.extract_impl_methods(lines, start_idx);
        for method in &methods {
            self.relations.push(RustRelation::MethodOf {
                method: method.clone(),
                struct_name: target.to_string(),
            });
        }

        Some(RustElement::Impl {
            target: target.to_string(),
            methods,
        })
    }

    /// 从 impl 块中提取方法名
    fn extract_impl_methods(&self, lines: &[&str], start_idx: usize) -> Vec<String> {
        let mut methods = Vec::new();
        let mut brace_count = 0;
        let mut found_open = false;

        for line in lines.iter().skip(start_idx) {
            let trimmed = line.trim();

            // 计算大括号
            for ch in line.chars() {
                match ch {
                    '{' => {
                        brace_count += 1;
                        found_open = true;
                    }
                    '}' => {
                        brace_count -= 1;
                    }
                    _ => {}
                }
            }

            // 如果已经进入 impl 块且大括号归零，结束
            if found_open && brace_count == 0 {
                break;
            }

            // 查找函数定义
            if trimmed.starts_with("fn ") || trimmed.starts_with("pub fn ") {
                let after_fn = if trimmed.starts_with("pub fn ") {
                    trimmed[7..].trim()
                } else {
                    trimmed[3..].trim()
                };
                if let Some(name) = after_fn.split('(').next() {
                    let name = name.split('<').next().unwrap_or(name).trim();
                    if !name.is_empty() {
                        methods.push(name.to_string());
                    }
                }
            }
        }

        methods
    }

    /// 解析 use 声明
    fn parse_use(&self, line: &str, _is_pub: bool) -> Option<RustElement> {
        let after_use = line.strip_prefix("use ")?;
        let path = after_use.trim_end_matches(';').trim();

        // 提取最后一个模块名作为实体
        let name = path.split("::").last().unwrap_or(path);
        if name.contains('{') {
            // use xxx::{a, b, c} 形式
            return None;
        }

        Some(RustElement::Module {
            name: format!("import:{}", name),
            is_pub: false,
        })
    }

    /// 获取下一个实体 ID
    fn next_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// 将 RustElement 转换为 CogniParticle
    pub fn to_cogni_particles(&mut self, elements: &[RustElement]) -> Vec<CogniParticle> {
        let mut particles = Vec::new();

        for element in elements {
            match element {
                RustElement::Function {
                    name,
                    is_pub,
                    start_line,
                    end_line,
                    doc_comments,
                    body: _, // 忽略函数体，仅用于关系提取
                } => {
                    let id = self.next_id();
                    particles.push(CogniParticle::Entity {
                        id,
                        name: format!("函数:{}", name),
                    });

                    // 添加属性
                    let func_id = id;
                    particles.push(CogniParticle::Attribute {
                        target: func_id,
                        key: "可见性".to_string(),
                        value: if *is_pub { "公开".to_string() } else { "私有".to_string() },
                    });
                    particles.push(CogniParticle::Attribute {
                        target: func_id,
                        key: "行范围".to_string(),
                        value: format!("{}-{}", start_line, end_line),
                    });

                    // 文档注释作为属性
                    for (i, doc) in doc_comments.iter().enumerate() {
                        particles.push(CogniParticle::Attribute {
                            target: func_id,
                            key: format!("文档{}", i + 1),
                            value: doc.clone(),
                        });
                    }
                }
                RustElement::Module { name, is_pub } => {
                    let id = self.next_id();
                    particles.push(CogniParticle::Entity {
                        id,
                        name: format!("模块:{}", name),
                    });
                    particles.push(CogniParticle::Attribute {
                        target: id,
                        key: "可见性".to_string(),
                        value: if *is_pub { "公开".to_string() } else { "私有".to_string() },
                    });
                }
                RustElement::Constant { name, value, is_pub } => {
                    let id = self.next_id();
                    particles.push(CogniParticle::Entity {
                        id,
                        name: format!("常量:{}", name),
                    });
                    particles.push(CogniParticle::Attribute {
                        target: id,
                        key: "值".to_string(),
                        value: value.clone(),
                    });
                    particles.push(CogniParticle::Attribute {
                        target: id,
                        key: "可见性".to_string(),
                        value: if *is_pub { "公开".to_string() } else { "私有".to_string() },
                    });
                }
                RustElement::Struct {
                    name,
                    is_pub,
                    doc_comments,
                } => {
                    let id = self.next_id();
                    particles.push(CogniParticle::Entity {
                        id,
                        name: format!("结构体:{}", name),
                    });
                    particles.push(CogniParticle::Attribute {
                        target: id,
                        key: "可见性".to_string(),
                        value: if *is_pub { "公开".to_string() } else { "私有".to_string() },
                    });
                    for (i, doc) in doc_comments.iter().enumerate() {
                        particles.push(CogniParticle::Attribute {
                            target: id,
                            key: format!("文档{}", i + 1),
                            value: doc.clone(),
                        });
                    }
                }
                RustElement::Enum {
                    name,
                    is_pub,
                    doc_comments,
                } => {
                    let id = self.next_id();
                    particles.push(CogniParticle::Entity {
                        id,
                        name: format!("枚举:{}", name),
                    });
                    particles.push(CogniParticle::Attribute {
                        target: id,
                        key: "可见性".to_string(),
                        value: if *is_pub { "公开".to_string() } else { "私有".to_string() },
                    });
                    for (i, doc) in doc_comments.iter().enumerate() {
                        particles.push(CogniParticle::Attribute {
                            target: id,
                            key: format!("文档{}", i + 1),
                            value: doc.clone(),
                        });
                    }
                }
                RustElement::Trait {
                    name,
                    is_pub,
                    doc_comments,
                } => {
                    let id = self.next_id();
                    particles.push(CogniParticle::Entity {
                        id,
                        name: format!("Trait:{}", name),
                    });
                    particles.push(CogniParticle::Attribute {
                        target: id,
                        key: "可见性".to_string(),
                        value: if *is_pub { "公开".to_string() } else { "私有".to_string() },
                    });
                    for (i, doc) in doc_comments.iter().enumerate() {
                        particles.push(CogniParticle::Attribute {
                            target: id,
                            key: format!("文档{}", i + 1),
                            value: doc.clone(),
                        });
                    }
                }
                RustElement::Impl { target, methods: _ } => {
                    let id = self.next_id();
                    particles.push(CogniParticle::Entity {
                        id,
                        name: format!("Impl:{}", target),
                    });
                }
                RustElement::DocComment { content } => {
                    let id = self.next_id();
                    particles.push(CogniParticle::Entity {
                        id,
                        name: format!("文档:{}", content.chars().take(50).collect::<String>()),
                    });
                }
            }
        }

        particles
    }
}

impl Default for RustSourceParser {
    fn default() -> Self {
        Self::new()
    }
}

/// 解析 Rust 源代码文件
///
/// 返回认知素列表
pub fn parse_rust_source(source: &str) -> Result<Vec<CogniParticle>, CognisError> {
    let mut parser = RustSourceParser::new();
    let elements = parser.parse(source);
    let particles = parser.to_cogni_particles(&elements);

    if particles.is_empty() {
        Err(CognisError::UnrecognizedFormat {
            sample: source.chars().take(100).collect(),
        })
    } else {
        Ok(particles)
    }
}

/// 解析 Rust 源代码文件，返回认知素和关系
///
/// 返回认知素列表和元素间的关系列表
pub fn parse_rust_source_with_relations(source: &str) -> Result<(Vec<CogniParticle>, Vec<RustRelation>), CognisError> {
    let mut parser = RustSourceParser::new();
    let elements = parser.parse(source);
    let particles = parser.to_cogni_particles(&elements);
    let relations = parser.get_relations().to_vec();

    if particles.is_empty() {
        Err(CognisError::UnrecognizedFormat {
            sample: source.chars().take(100).collect(),
        })
    } else {
        Ok((particles, relations))
    }
}

/// 解析 Rust 文档注释为 Markdown
///
/// 将 /// 注释转换为 Markdown 元素
pub fn parse_rust_doc_comments(source: &str) -> Vec<String> {
    let mut doc_lines = Vec::new();

    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("///") {
            let content = trimmed[3..].trim();
            if !content.is_empty() {
                doc_lines.push(content.to_string());
            }
        }
    }

    // 使用 Markdown 解析器处理文档注释
    if doc_lines.is_empty() {
        return Vec::new();
    }

    let doc_content = doc_lines.join("\n");
    let mut md_parser = MarkdownParser::new();
    let elements = md_parser.parse(&doc_content);

    // 提取有意义的内容
    let mut results = Vec::new();
    for (_, element) in elements {
        if let Some(content) = element.content() {
            results.push(content.to_string());
        }
    }

    results
}

/// 获取 Rust 源代码统计信息
pub fn rust_source_stats(source: &str) -> RustSourceStats {
    let mut parser = RustSourceParser::new();
    let elements = parser.parse(source);

    let mut stats = RustSourceStats::default();
    for element in &elements {
        match element {
            RustElement::Function { .. } => stats.functions += 1,
            RustElement::Module { .. } => stats.modules += 1,
            RustElement::Constant { .. } => stats.constants += 1,
            RustElement::Struct { .. } => stats.structs += 1,
            RustElement::Enum { .. } => stats.enums += 1,
            RustElement::Trait { .. } => stats.traits += 1,
            RustElement::Impl { .. } => stats.impls += 1,
            RustElement::DocComment { .. } => stats.doc_comments += 1,
        }
    }
    stats.lines = source.lines().count();

    stats
}

/// Rust 源代码统计信息
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RustSourceStats {
    /// 行数
    pub lines: usize,
    /// 函数数量
    pub functions: usize,
    /// 模块数量
    pub modules: usize,
    /// 常量数量
    pub constants: usize,
    /// 结构体数量
    pub structs: usize,
    /// 枚举数量
    pub enums: usize,
    /// Trait 数量
    pub traits: usize,
    /// impl 块数量
    pub impls: usize,
    /// 文档注释数量
    pub doc_comments: usize,
}

// ==================== Python 源代码解析器 ====================

/// Python 源代码元素
#[derive(Debug, Clone, PartialEq)]
pub enum PythonElement {
    /// 函数定义：名称、起始行、结束行、文档字符串、参数列表
    Function {
        name: String,
        start_line: usize,
        end_line: usize,
        docstring: Option<String>,
        params: Vec<String>,
        is_async: bool,
    },
    /// 类定义：名称、起始行、结束行、文档字符串、基类列表
    Class {
        name: String,
        start_line: usize,
        end_line: usize,
        docstring: Option<String>,
        bases: Vec<String>,
    },
    /// 导入语句：模块名、别名
    Import { module: String, alias: Option<String> },
    /// 从...导入：模块名、导入项列表
    FromImport { module: String, items: Vec<String> },
    /// 全局变量：名称、值
    GlobalVariable { name: String, value: Option<String> },
    /// 装饰器：名称
    Decorator { name: String },
    /// 文档字符串：内容
    Docstring { content: String },
}

/// Python 元素间的关系
#[derive(Debug, Clone, PartialEq)]
pub enum PythonRelation {
    /// 方法关系：方法 -> 所属类
    MethodOf { method: String, class_name: String },
    /// 继承关系：子类 -> 父类
    Inherits { child: String, parent: String },
    /// 导入关系：导入者 -> 被导入模块
    Imports { importer: String, imported: String },
    /// 调用关系：调用者 -> 被调用函数
    Calls { caller: String, callee: String },
    /// 包含关系：容器 -> 被包含元素
    Contains { container: String, contained: String },
}

/// Python 源代码解析器
pub struct PythonSourceParser {
    /// 解析出的元素
    elements: Vec<PythonElement>,
    /// 解析出的关系
    relations: Vec<PythonRelation>,
    /// 当前类名（用于建立方法关系）
    current_class: Option<String>,
    /// 已知的函数名列表
    known_functions: HashSet<String>,
    /// 已知的类名列表
    known_classes: HashSet<String>,
}

impl PythonSourceParser {
    /// 创建新的解析器
    pub fn new() -> Self {
        Self {
            elements: Vec::new(),
            relations: Vec::new(),
            current_class: None,
            known_functions: HashSet::new(),
            known_classes: HashSet::new(),
        }
    }

    /// 解析 Python 源代码
    pub fn parse(&mut self, source: &str) -> Vec<PythonElement> {
        self.elements.clear();
        self.relations.clear();
        self.known_functions.clear();
        self.known_classes.clear();
        self.current_class = None;

        let lines: Vec<&str> = source.lines().collect();

        // 第一遍：收集所有已知名称
        self.collect_known_names(&lines);

        // 第二遍：解析元素和关系
        let mut i = 0;
        let mut pending_decorators: Vec<String> = Vec::new();

        while i < lines.len() {
            let line = lines[i];
            let trimmed = line.trim();

            // 跳过空行和注释
            if trimmed.is_empty() || trimmed.starts_with('#') {
                i += 1;
                continue;
            }

            // 解析装饰器
            if trimmed.starts_with('@') {
                let decorator_name = trimmed[1..].split('(').next().unwrap_or("").trim();
                pending_decorators.push(decorator_name.to_string());
                i += 1;
                continue;
            }

            // 解析导入语句
            if trimmed.starts_with("import ") {
                self.parse_import(trimmed);
                i += 1;
                continue;
            }

            if trimmed.starts_with("from ") {
                self.parse_from_import(trimmed);
                i += 1;
                continue;
            }

            // 解析类定义
            if trimmed.starts_with("class ") {
                let class_name = self.parse_class_definition(trimmed, &pending_decorators);
                self.current_class = Some(class_name.clone());
                pending_decorators.clear();

                // 检查是否有文档字符串
                if i + 1 < lines.len() {
                    let next_line = lines[i + 1].trim();
                    if let Some(docstring) = self.extract_docstring(next_line) {
                        self.elements.push(PythonElement::Docstring { content: docstring });
                        i += 1;
                    }
                }
                i += 1;
                continue;
            }

            // 解析函数定义
            if trimmed.starts_with("def ") || trimmed.starts_with("async def ") {
                let (func_name, params, is_async) = self.parse_function_definition(trimmed);

                // 如果在类中，建立方法关系
                if let Some(ref class_name) = self.current_class {
                    self.relations.push(PythonRelation::MethodOf {
                        method: func_name.clone(),
                        class_name: class_name.clone(),
                    });
                }

                self.elements.push(PythonElement::Function {
                    name: func_name,
                    start_line: i + 1,
                    end_line: i + 1,
                    docstring: None,
                    params,
                    is_async,
                });

                // 检查是否有文档字符串
                if i + 1 < lines.len() {
                    let next_line = lines[i + 1].trim();
                    if let Some(docstring) = self.extract_docstring(next_line) {
                        self.elements.push(PythonElement::Docstring { content: docstring });
                        i += 1;
                    }
                }

                pending_decorators.clear();
                i += 1;
                continue;
            }

            // 检测类结束（缩进减少）
            if !trimmed.is_empty() && !line.starts_with(' ') && !line.starts_with('\t') {
                if self.current_class.is_some() && !trimmed.starts_with('#') {
                    self.current_class = None;
                }
            }

            // 解析全局变量
            if let Some((name, value)) = self.try_parse_global_variable(trimmed) {
                self.elements.push(PythonElement::GlobalVariable { name, value });
            }

            i += 1;
        }

        self.elements.clone()
    }

    /// 第一遍：收集所有已知名称
    fn collect_known_names(&mut self, lines: &[&str]) {
        for line in lines {
            let trimmed = line.trim();

            // 收集函数名
            if trimmed.starts_with("def ") || trimmed.starts_with("async def ") {
                let after_def = if trimmed.starts_with("async def ") {
                    &trimmed[10..]
                } else {
                    &trimmed[4..]
                };
                if let Some(name) = after_def.split('(').next() {
                    self.known_functions.insert(name.trim().to_string());
                }
            }

            // 收集类名
            if trimmed.starts_with("class ") {
                let after_class = &trimmed[6..];
                if let Some(name) = after_class.split('(').next().or_else(|| after_class.split(':').next()) {
                    self.known_classes.insert(name.trim().to_string());
                }
            }
        }
    }

    /// 解析 import 语句
    fn parse_import(&mut self, line: &str) {
        // import module [as alias]
        let after_import = &line[7..];
        for part in after_import.split(',') {
            let part = part.trim();
            let (module, alias) = if part.contains(" as ") {
                let parts: Vec<&str> = part.splitn(2, " as ").collect();
                (parts[0].trim(), Some(parts[1].trim().to_string()))
            } else {
                (part, None)
            };
            self.elements.push(PythonElement::Import {
                module: module.to_string(),
                alias,
            });
        }
    }

    /// 解析 from ... import 语句
    fn parse_from_import(&mut self, line: &str) {
        // from module import item1, item2
        let after_from = &line[5..];
        if let Some(pos) = after_from.find(" import ") {
            let module = after_from[..pos].trim();
            let items_str = &after_from[pos + 8..];
            let items: Vec<String> = items_str
                .split(',')
                .map(|s| s.trim().split(" as ").next().unwrap_or("").trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            self.elements.push(PythonElement::FromImport {
                module: module.to_string(),
                items,
            });
        }
    }

    /// 解析类定义
    fn parse_class_definition(&mut self, line: &str, _decorators: &[String]) -> String {
        // class ClassName(Base1, Base2):
        let after_class = &line[6..];
        let (name_and_bases, _) = after_class.split_once(':').unwrap_or((after_class, ""));

        let (name, bases) = if name_and_bases.contains('(') {
            let parts: Vec<&str> = name_and_bases.splitn(2, '(').collect();
            let name = parts[0].trim();
            let bases_str = parts.get(1).unwrap_or(&"").trim_end_matches(')');
            let bases: Vec<String> = bases_str
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            (name.to_string(), bases)
        } else {
            (name_and_bases.trim().to_string(), Vec::new())
        };

        // 建立继承关系
        for base in &bases {
            self.relations.push(PythonRelation::Inherits {
                child: name.clone(),
                parent: base.clone(),
            });
        }

        self.known_classes.insert(name.clone());
        self.elements.push(PythonElement::Class {
            name: name.clone(),
            start_line: 0,
            end_line: 0,
            docstring: None,
            bases,
        });

        name
    }

    /// 解析函数定义
    fn parse_function_definition(&mut self, line: &str) -> (String, Vec<String>, bool) {
        let is_async = line.starts_with("async def");
        let after_def = if is_async {
            &line[10..]
        } else {
            &line[4..]
        };

        let (name_and_params, _) = after_def.split_once(':').unwrap_or((after_def, ""));
        let (name, params) = if name_and_params.contains('(') {
            let parts: Vec<&str> = name_and_params.splitn(2, '(').collect();
            let name = parts[0].trim();
            let params_str = parts.get(1).unwrap_or(&"").trim_end_matches(')');
            let params: Vec<String> = params_str
                .split(',')
                .map(|s| {
                    s.trim()
                        .split(':')
                        .next()
                        .unwrap_or("")
                        .split('=')
                        .next()
                        .unwrap_or("")
                        .trim()
                        .to_string()
                })
                .filter(|s| !s.is_empty() && s != "self" && s != "cls")
                .collect();
            (name.to_string(), params)
        } else {
            (name_and_params.trim().to_string(), Vec::new())
        };

        self.known_functions.insert(name.clone());
        (name, params, is_async)
    }

    /// 提取文档字符串
    fn extract_docstring(&self, line: &str) -> Option<String> {
        let trimmed = line.trim();
        if trimmed.starts_with("\"\"\"") || trimmed.starts_with("'''") {
            let quote = if trimmed.starts_with("\"\"\"") { "\"\"\"" } else { "'''" };
            let content = trimmed[3..].trim();

            // 单行文档字符串
            if content.ends_with(quote) {
                return Some(content[..content.len()-3].trim().to_string());
            }

            // 多行文档字符串（简化处理，只取第一行）
            Some(content.to_string())
        } else {
            None
        }
    }

    /// 尝试解析全局变量
    fn try_parse_global_variable(&self, line: &str) -> Option<(String, Option<String>)> {
        // 简单的变量赋值：NAME = value
        if !line.contains('=') {
            return None;
        }

        // 排除函数调用和复杂表达式
        if line.contains('(') || line.contains('[') || line.contains('{') {
            return None;
        }

        let parts: Vec<&str> = line.splitn(2, '=').collect();
        if parts.len() != 2 {
            return None;
        }

        let name = parts[0].trim();
        let value = parts[1].trim();

        // 只处理全大写的变量名（常量）或简单变量
        if name.chars().all(|c| c.is_ascii_uppercase() || c == '_') {
            return Some((name.to_string(), Some(value.to_string())));
        }

        None
    }

    /// 将 Python 元素转换为认知素
    pub fn to_cogni_particles(&self, elements: &[PythonElement]) -> Vec<CogniParticle> {
        let mut particles = Vec::new();
        let mut next_id = 1u64;

        for element in elements {
            match element {
                PythonElement::Function { name, params, is_async, .. } => {
                    let prefix = if *is_async { "异步函数" } else { "函数" };
                    let id = next_id;
                    next_id += 1;
                    particles.push(CogniParticle::Entity {
                        id,
                        name: format!("{}:{}", prefix, name),
                    });

                    if !params.is_empty() {
                        particles.push(CogniParticle::Attribute {
                            target: id,
                            key: "参数".to_string(),
                            value: params.join(", "),
                        });
                    }
                }
                PythonElement::Class { name, bases, .. } => {
                    let id = next_id;
                    next_id += 1;
                    particles.push(CogniParticle::Entity {
                        id,
                        name: format!("类:{}", name),
                    });

                    if !bases.is_empty() {
                        particles.push(CogniParticle::Attribute {
                            target: id,
                            key: "继承自".to_string(),
                            value: bases.join(", "),
                        });
                    }
                }
                PythonElement::Import { module, alias } => {
                    let content = match alias {
                        Some(a) => format!("导入:{} as {}", module, a),
                        None => format!("导入:{}", module),
                    };
                    particles.push(CogniParticle::Entity {
                        id: next_id,
                        name: content,
                    });
                    next_id += 1;
                }
                PythonElement::FromImport { module, items } => {
                    particles.push(CogniParticle::Entity {
                        id: next_id,
                        name: format!("从{}导入:{}", module, items.join(", ")),
                    });
                    next_id += 1;
                }
                PythonElement::GlobalVariable { name, value } => {
                    let id = next_id;
                    next_id += 1;
                    particles.push(CogniParticle::Entity {
                        id,
                        name: format!("常量:{}", name),
                    });

                    if let Some(v) = value {
                        particles.push(CogniParticle::Attribute {
                            target: id,
                            key: "值".to_string(),
                            value: v.clone(),
                        });
                    }
                }
                PythonElement::Decorator { name } => {
                    particles.push(CogniParticle::Entity {
                        id: next_id,
                        name: format!("装饰器:{}", name),
                    });
                    next_id += 1;
                }
                PythonElement::Docstring { content } => {
                    particles.push(CogniParticle::Attribute {
                        target: 0, // 全局文档
                        key: "文档".to_string(),
                        value: content.clone(),
                    });
                }
            }
        }

        particles
    }

    /// 获取解析出的关系
    pub fn get_relations(&self) -> &[PythonRelation] {
        &self.relations
    }
}

/// 解析 Python 源代码文件，返回认知素和关系
///
/// 返回认知素列表和元素间的关系列表
pub fn parse_python_source_with_relations(source: &str) -> Result<(Vec<CogniParticle>, Vec<PythonRelation>), CognisError> {
    let mut parser = PythonSourceParser::new();
    let elements = parser.parse(source);
    let particles = parser.to_cogni_particles(&elements);
    let relations = parser.get_relations().to_vec();

    if particles.is_empty() {
        Err(CognisError::UnrecognizedFormat {
            sample: source.chars().take(100).collect(),
        })
    } else {
        Ok((particles, relations))
    }
}

/// 解析 Python 源代码文件（简化版）
pub fn parse_python_source(source: &str) -> Result<Vec<CogniParticle>, CognisError> {
    let mut parser = PythonSourceParser::new();
    let elements = parser.parse(source);
    let particles = parser.to_cogni_particles(&elements);

    if particles.is_empty() {
        Err(CognisError::UnrecognizedFormat {
            sample: source.chars().take(100).collect(),
        })
    } else {
        Ok(particles)
    }
}

/// 获取 Python 源代码统计信息
pub fn python_source_stats(source: &str) -> PythonSourceStats {
    let mut parser = PythonSourceParser::new();
    let elements = parser.parse(source);

    let mut stats = PythonSourceStats::default();
    for element in &elements {
        match element {
            PythonElement::Function { .. } => stats.functions += 1,
            PythonElement::Class { .. } => stats.classes += 1,
            PythonElement::Import { .. } | PythonElement::FromImport { .. } => stats.imports += 1,
            PythonElement::GlobalVariable { .. } => stats.variables += 1,
            PythonElement::Decorator { .. } => stats.decorators += 1,
            PythonElement::Docstring { .. } => stats.docstrings += 1,
        }
    }
    stats.lines = source.lines().count();

    stats
}

/// Python 源代码统计信息
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PythonSourceStats {
    /// 行数
    pub lines: usize,
    /// 函数数量
    pub functions: usize,
    /// 类数量
    pub classes: usize,
    /// 导入语句数量
    pub imports: usize,
    /// 全局变量数量
    pub variables: usize,
    /// 装饰器数量
    pub decorators: usize,
    /// 文档字符串数量
    pub docstrings: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_source_code_python() {
        // Python 代码应被检测
        assert!(is_source_code("def foo():\n    pass"));
        assert!(is_source_code("import os\nimport sys"));
        assert!(is_source_code(
            "class MyClass:\n    def __init__(self):\n        pass"
        ));
        assert!(is_source_code("from datetime import datetime"));
    }

    #[test]
    fn test_is_source_code_c_cpp() {
        // C/C++ 代码应被检测
        assert!(is_source_code(
            "#include <stdio.h>\nint main() { return 0; }"
        ));
        assert!(is_source_code("#define MAX 100"));
        assert!(is_source_code("std::cout << \"Hello\";"));
    }

    #[test]
    fn test_is_source_code_javascript() {
        // JavaScript 代码应被检测
        assert!(is_source_code("function hello() { console.log('Hello'); }"));
        assert!(is_source_code("const x = 10;\nlet y = 20;"));
        assert!(is_source_code("export default function() {}"));
    }

    #[test]
    fn test_is_source_code_rust() {
        // Rust 代码应被检测
        assert!(is_source_code("fn main() { println!(\"Hello\"); }"));
        assert!(is_source_code(
            "pub fn add(a: i32, b: i32) -> i32 { a + b }"
        ));
        assert!(is_source_code("struct Point { x: f64, y: f64 }"));
        assert!(is_source_code(
            "impl Point { fn new() -> Self { Self { x: 0.0, y: 0.0 } } }"
        ));
    }

    #[test]
    fn test_is_source_code_go() {
        // Go 代码应被检测
        assert!(is_source_code("package main\n\nfunc main() {}"));
        assert!(is_source_code("func add(a, b int) int { return a + b }"));
    }

    #[test]
    fn test_is_source_code_not_chinese_text() {
        // 中文文本不应被检测为源代码
        assert!(!is_source_code("蓝色钥匙放入凹槽"));
        assert!(!is_source_code("苹果是红色的水果"));
        assert!(!is_source_code("猫吃鱼，狗吃肉"));
        assert!(!is_source_code("这是一个测试句子。"));
    }

    #[test]
    fn test_is_source_code_not_plain_text() {
        // 普通文本不应被检测为源代码
        assert!(!is_source_code("Hello World"));
        assert!(!is_source_code("This is a plain text file."));
        assert!(!is_source_code(
            "The quick brown fox jumps over the lazy dog."
        ));
    }

    // ==================== Rust 源代码解析测试 ====================

    #[test]
    fn test_parse_rust_function() {
        let source = r#"
fn main() {
    println!("Hello");
}
"#;
        let result = parse_rust_source(source);
        assert!(result.is_ok());
        let particles = result.unwrap();
        assert!(!particles.is_empty());

        // 应该有函数实体
        let has_func = particles.iter().any(|p| {
            matches!(p, CogniParticle::Entity { name, .. } if name.starts_with("函数:"))
        });
        assert!(has_func);
    }

    #[test]
    fn test_parse_rust_pub_function() {
        let source = r#"
/// 这是一个公开函数
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
"#;
        let result = parse_rust_source(source);
        assert!(result.is_ok());
        let particles = result.unwrap();

        // 应该有函数实体和文档属性
        let has_func = particles.iter().any(|p| {
            matches!(p, CogniParticle::Entity { name, .. } if name == "函数:add")
        });
        assert!(has_func);

        let has_doc = particles.iter().any(|p| {
            matches!(p, CogniParticle::Attribute { key, .. } if key.starts_with("文档"))
        });
        assert!(has_doc);
    }

    #[test]
    fn test_parse_rust_struct() {
        let source = r#"
/// 点结构体
struct Point {
    x: f64,
    y: f64,
}
"#;
        let result = parse_rust_source(source);
        assert!(result.is_ok());
        let particles = result.unwrap();

        let has_struct = particles.iter().any(|p| {
            matches!(p, CogniParticle::Entity { name, .. } if name == "结构体:Point")
        });
        assert!(has_struct);
    }

    #[test]
    fn test_parse_rust_enum() {
        let source = r#"
enum Color {
    Red,
    Green,
    Blue,
}
"#;
        let result = parse_rust_source(source);
        assert!(result.is_ok());
        let particles = result.unwrap();

        let has_enum = particles.iter().any(|p| {
            matches!(p, CogniParticle::Entity { name, .. } if name == "枚举:Color")
        });
        assert!(has_enum);
    }

    #[test]
    fn test_parse_rust_module() {
        let source = r#"
mod parser;
pub mod canvas;
"#;
        let result = parse_rust_source(source);
        assert!(result.is_ok());
        let particles = result.unwrap();

        let modules: Vec<_> = particles
            .iter()
            .filter(|p| matches!(p, CogniParticle::Entity { name, .. } if name.starts_with("模块:")))
            .collect();
        assert!(modules.len() >= 2);
    }

    #[test]
    fn test_parse_rust_constant() {
        let source = r#"
const MAX_SIZE: usize = 1024;
pub const VERSION: &str = "1.0.0";
"#;
        let result = parse_rust_source(source);
        assert!(result.is_ok());
        let particles = result.unwrap();

        let constants: Vec<_> = particles
            .iter()
            .filter(|p| matches!(p, CogniParticle::Entity { name, .. } if name.starts_with("常量:")))
            .collect();
        assert!(constants.len() >= 2);
    }

    #[test]
    fn test_parse_rust_impl() {
        let source = r#"
impl Point {
    fn new() -> Self {
        Self { x: 0.0, y: 0.0 }
    }
}
"#;
        let result = parse_rust_source(source);
        assert!(result.is_ok());
        let particles = result.unwrap();

        let has_impl = particles.iter().any(|p| {
            matches!(p, CogniParticle::Entity { name, .. } if name.starts_with("Impl:"))
        });
        assert!(has_impl);
    }

    #[test]
    fn test_rust_source_stats() {
        let source = r#"
//! 模块文档
use std::collections::HashMap;

const MAX: usize = 100;

/// 点结构体
pub struct Point {
    x: f64,
    y: f64,
}

impl Point {
    pub fn new() -> Self {
        Self { x: 0.0, y: 0.0 }
    }
}

pub enum Status {
    Active,
    Inactive,
}
"#;
        let stats = rust_source_stats(source);
        assert!(stats.functions >= 1);
        assert!(stats.structs >= 1);
        assert!(stats.enums >= 1);
        assert!(stats.impls >= 1);
        assert!(stats.constants >= 1);
    }

    #[test]
    fn test_parse_rust_doc_comments() {
        let source = r#"
/// # 标题
/// 这是一个文档注释
/// - 列表项1
/// - 列表项2
pub fn example() {}
"#;
        let docs = parse_rust_doc_comments(source);
        assert!(!docs.is_empty());
    }

    #[test]
    fn test_rust_relation_extraction() {
        let source = r#"
const MAX_SIZE: usize = 100;

pub struct Processor {
    data: Vec<u8>,
}

impl Processor {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    pub fn process(&mut self, input: &str) -> String {
        let result = self.transform(input);
        result
    }

    fn transform(&self, input: &str) -> String {
        input.to_uppercase()
    }
}

pub fn run_processor() {
    let mut p = Processor::new();
    let output = p.process("hello");
    println!("{}", output);
}
"#;
        let result = parse_rust_source_with_relations(source);
        assert!(result.is_ok());
        let (particles, relations) = result.unwrap();

        // 应该提取到函数和结构体
        assert!(particles.iter().any(|p| {
            matches!(p, CogniParticle::Entity { name, .. } if name.contains("函数:"))
        }));
        assert!(particles.iter().any(|p| {
            matches!(p, CogniParticle::Entity { name, .. } if name.contains("结构体:"))
        }));

        // 应该提取到关系
        println!("提取的关系数: {}", relations.len());
        for rel in &relations {
            println!("  {:?}", rel);
        }

        // 应该有方法关系
        let has_method_of = relations.iter().any(|r| {
            matches!(r, RustRelation::MethodOf { .. })
        });
        assert!(has_method_of, "应该提取到方法关系");
    }
}
