//! 文件处理模块
//!
//! 提供文件处理的核心逻辑，包括文件类型识别、文本解析和自噬引擎。

use crate::cognis::{parse_cognis, CogniParticle, ParseCache, CacheEntry};
use crate::cognis::source_code::{parse_rust_source_with_relations, RustRelation, parse_python_source_with_relations, PythonRelation};
use crate::probe::parser_generator::{FactStore, KnowledgeEdge, ParserBlueprint, ParserGenerator};
use crate::probe::sniffer::identify_file_type;
use crate::probe::{DiscoveredFile, ProbeError};
use std::path::Path;
use std::sync::{Arc, RwLock};
use std::time::Instant;

use once_cell::sync::Lazy;

/// 全局解析缓存实例
pub static PARSE_CACHE: Lazy<RwLock<ParseCache>> =
    Lazy::new(|| RwLock::new(ParseCache::new(1000)));

/// 已知可解析的文件类型
pub const PARSABLE_TYPES: &[&str] = &[
    "text/plain",
    "text/plain; charset=utf-8",
    "text/plain; charset=utf-16le",
    "text/plain; charset=utf-16be",
    "text/markdown",
    "application/json",
    "text/xml", // XML 格式，由嗅探器内容检测识别
    "text/x-script",
    "text/x-rust", // Rust 源代码：大时钟可以学习自己的代码
    "text/x-python", // Python 源代码：允许学习 Python 项目
];

/// 源代码文件类型（应跳过，不进入认知素解析流程）
/// 注意：Rust/Python 源代码已移至 PARSABLE_TYPES，允许大时钟自学习
pub const SOURCE_CODE_TYPES: &[&str] = &[
    // "text/x-python", // 移除：允许大时钟学习 Python 代码
    "text/x-c",
    "text/x-c++",
    // "text/x-rust", // 移除：允许大时钟学习自己的代码
    "text/javascript",
    "text/x-typescript",
    "text/x-java",
    "text/x-go",
    "text/x-ruby",
    "text/x-php",
    "text/x-csharp",
    "text/x-swift",
    "text/x-kotlin",
    "text/x-scala",
    "text/x-lua",
    "text/x-perl",
    "text/x-shellscript",
    "text/x-powershell",
    "text/x-source-code", // 兜底：魔数检测到的源代码
];

/// 文件扩展名到格式的映射
pub const EXTENSION_FORMAT_MAP: &[(&str, &str)] = &[
    ("md", "markdown"),
    ("txt", "text"),
    ("csv", "csv"),
    ("json", "json"),
    ("yaml", "yaml"),
    ("yml", "yaml"),
    ("xml", "xml"),
    ("html", "html"),
    ("htm", "html"),
    ("toml", "toml"),
    ("ini", "ini"),
    ("rs", "rust"),
    ("py", "python"),
    ("js", "javascript"),
    ("ts", "typescript"),
    ("go", "go"),
    ("java", "java"),
    ("c", "c"),
    ("cpp", "cpp"),
    ("h", "c_header"),
    ("hpp", "cpp_header"),
];

/// 文件处理结果
#[derive(Debug)]
pub enum FileProcessResult {
    /// 成功解析，返回注入的知识点
    Parsed(Vec<String>),
    /// 自噬成功，返回注入的知识点
    AutophagySuccess(Vec<String>),
    /// 自噬失败
    AutophagyFailed,
    /// 跳过文件
    Skipped(String),
    /// 二进制文件
    BinaryFile,
}

/// 闭环验证结果
#[derive(Debug, Clone, PartialEq)]
pub enum VerificationResult {
    /// 完全有效：提取到实体 + 属性/关系
    FullyEffective {
        entities: usize,
        attributes: usize,
        relations: usize,
        particles: Vec<String>,
    },
    /// 部分有效：仅提取到分隔符描述等非结构化信息
    PartiallyEffective { description: String },
    /// 无效：未提取到任何有意义的信息
    Ineffective,
}

impl VerificationResult {
    /// 是否为完全有效
    pub fn is_fully_effective(&self) -> bool {
        matches!(self, VerificationResult::FullyEffective { .. })
    }

    /// 是否为部分有效
    pub fn is_partially_effective(&self) -> bool {
        matches!(self, VerificationResult::PartiallyEffective { .. })
    }

    /// 获取认知素描述
    pub fn particles_description(&self) -> String {
        match self {
            VerificationResult::FullyEffective {
                entities,
                attributes,
                relations,
                particles,
            } => {
                format!(
                    "实体:{} 属性:{} 关系:{} [{}]",
                    entities,
                    attributes,
                    relations,
                    particles.join(", ")
                )
            }
            VerificationResult::PartiallyEffective { description } => description.clone(),
            VerificationResult::Ineffective => "无有效认知素".to_string(),
        }
    }
}

/// 处理单个文件
pub async fn process_file(
    file: &DiscoveredFile,
    knowledge: &Arc<RwLock<FactStore>>,
    generator: &mut ParserGenerator,
) -> Result<FileProcessResult, ProbeError> {
    let path = &file.path;

    println!("[发现] {}", path.display());

    // 识别文件类型
    let file_type = identify_file_type(path).await?;
    println!("  └─ 类型: {}", file_type);

    // 检查是否为源代码文件（应跳过）
    if SOURCE_CODE_TYPES.contains(&file_type.as_str()) {
        println!("  └─ 源代码文件，跳过解析");
        return Ok(FileProcessResult::Skipped(format!(
            "源代码文件: {}",
            file_type
        )));
    }

    // 检查是否为二进制文件
    if file_type == "application/octet-stream" {
        // 检查扩展名是否为图片、音频、视频等
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            let ext_lower = ext.to_lowercase();
            if is_binary_extension(&ext_lower) {
                return Ok(FileProcessResult::BinaryFile);
            }
        }
        // 对于未知二进制文件，先检查是否实际包含可读文本
        // 如果无法解码为UTF-8，直接跳过，不触发自噬
        let content = tokio::fs::read(path).await?;
        if std::str::from_utf8(&content).is_err() {
            println!("  └─ 二进制数据，跳过自噬");
            return Ok(FileProcessResult::BinaryFile);
        }
        // 文本数据（被误识别为二进制），尝试自噬
        println!("  └─ 未知二进制格式，尝试自噬...");
        return attempt_autophagy(path, knowledge, generator).await;
    }

    // 检查是否为可解析的文本类型
    if PARSABLE_TYPES.contains(&file_type.as_str()) {
        return parse_text_file(path, knowledge, generator).await;
    }

    // 根据扩展名判断如何处理
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        let ext_lower = ext.to_lowercase();

        // 已知的文本格式
        if EXTENSION_FORMAT_MAP.iter().any(|(e, _)| *e == ext_lower) {
            return parse_text_file(path, knowledge, generator).await;
        }

        // 图片等二进制格式
        if is_binary_extension(&ext_lower) {
            return Ok(FileProcessResult::BinaryFile);
        }
    }

    // 未知格式，尝试自噬
    println!("  └─ 未知格式，尝试自噬...");
    attempt_autophagy(path, knowledge, generator).await
}

/// 解析文本文件
///
/// 如果认知素解析成功，注入知识点到所知层
/// 如果返回 UnrecognizedFormat 错误，触发自噬引擎
pub async fn parse_text_file(
    path: &Path,
    knowledge: &Arc<RwLock<FactStore>>,
    generator: &mut ParserGenerator,
) -> Result<FileProcessResult, ProbeError> {
    // 读取文件内容
    let content = tokio::fs::read(path).await?;

    if content.is_empty() {
        return Ok(FileProcessResult::Skipped("空文件".to_string()));
    }

    // 计算内容哈希并检查缓存
    let content_hash = ParseCache::compute_hash(&content);
    {
        let mut cache = PARSE_CACHE.write().unwrap();
        if let Some(cached_entry) = cache.get_cloned(content_hash) {
            println!("[解析缓存] 命中: {} (复用认知素 {} 条)",
                path.display(), cached_entry.particles.len());

            // 直接注入缓存的认知素
            return inject_cached_particles(&cached_entry.particles, knowledge, path);
        }
    }

    // 检查是否为 Rust 源代码文件
    let is_rust_file = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e == "rs")
        .unwrap_or(false);

    if is_rust_file {
        // 使用 Rust 源代码解析器
        return parse_rust_file(&content, path, knowledge).await;
    }

    // 检查是否为 Python 源代码文件
    let is_python_file = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e == "py")
        .unwrap_or(false);

    if is_python_file {
        // 使用 Python 源代码解析器
        return parse_python_file(&content, path, knowledge).await;
    }

    // 使用认知素解析器解析内容
    match parse_cognis(&content) {
        Ok(particles) => {
            if particles.is_empty() {
                println!("  └─ 解析成功，但未提取到认知素");
                return Ok(FileProcessResult::Parsed(Vec::new()));
            }

            // 存入缓存
            {
                let mut cache = PARSE_CACHE.write().unwrap();
                cache.insert(content_hash, CacheEntry {
                    particles: particles.clone(),
                    file_path: path.display().to_string(),
                    extracted_at: Instant::now(),
                    content_size: content.len(),
                });
            }

            // 提取知识点并注入所知层
            let mut injected = Vec::new();
            // 使用 RwLock 获取写权限注入知识
            {
                let mut knowledge_ref = knowledge.write().unwrap();
                for particle in particles {
                    match particle {
                        CogniParticle::Entity { name, .. } => {
                            let fact_id = format!("entity_{}", name);
                            println!("[诊断] 注入知识点: {} -> {}", fact_id, name);
                            knowledge_ref.add_fact(fact_id.clone(), name.clone(), vec![]);
                            injected.push(format!("实体: {}", name));
                        }
                        CogniParticle::Attribute { key, value, .. } => {
                            let fact_id = format!("attr_{}_{}", key, value);
                            let content = format!("{}: {}", key, value);
                            println!("[诊断] 注入知识点: {} -> {}", fact_id, content);
                            knowledge_ref.add_fact(fact_id.clone(), content, vec![]);
                            injected.push(format!("属性: {}={}", key, value));
                        }
                        CogniParticle::Relation {
                            source,
                            target,
                            rel_type,
                            ..
                        } => {
                            let fact_id = format!("rel_{}_{}_{}", source, rel_type, target);
                            let content = format!("{} {} {}", source, rel_type, target);
                            println!("[诊断] 注入知识点: {} -> {}", fact_id, content);
                            knowledge_ref.add_fact(fact_id.clone(), content, vec![]);
                            injected.push(format!("关系: {} -> {}", source, target));
                        }
                    }
                }

                // [诊断] 打印所知层当前状态
                println!("[诊断] 所知层当前事实数: {}", knowledge_ref.fact_count());
            }

            println!("  └─ 解析成功，注入 {} 个知识点", injected.len());
            Ok(FileProcessResult::Parsed(injected))
        }
        Err(crate::cognis::CognisError::UnrecognizedFormat { sample }) => {
            // 格式不识别，触发自噬引擎
            println!("  └─ 格式不识别，触发自噬引擎...");
            println!(
                "     样本: {}",
                sample.chars().take(100).collect::<String>()
            );

            // 触发自噬
            attempt_autophagy(path, knowledge, generator).await
        }
        Err(e) => {
            println!("  └─ 解析失败: {}", e);
            Ok(FileProcessResult::Skipped(format!("解析失败: {}", e)))
        }
    }
}

/// 注入缓存的认知素到所知层
fn inject_cached_particles(
    particles: &[CogniParticle],
    knowledge: &Arc<RwLock<FactStore>>,
    path: &Path,
) -> Result<FileProcessResult, ProbeError> {
    let mut injected = Vec::new();
    {
        let mut knowledge_ref = knowledge.write().unwrap();
        for particle in particles {
            match particle {
                CogniParticle::Entity { name, .. } => {
                    let fact_id = format!("entity_{}", name);
                    println!("[诊断] 注入知识点(缓存): {} -> {}", fact_id, name);
                    knowledge_ref.add_fact(fact_id.clone(), name.clone(), vec![]);
                    injected.push(format!("实体: {}", name));
                }
                CogniParticle::Attribute { key, value, .. } => {
                    let fact_id = format!("attr_{}_{}", key, value);
                    let content = format!("{}: {}", key, value);
                    println!("[诊断] 注入知识点(缓存): {} -> {}", fact_id, content);
                    knowledge_ref.add_fact(fact_id.clone(), content, vec![]);
                    injected.push(format!("属性: {}={}", key, value));
                }
                CogniParticle::Relation {
                    source,
                    target,
                    rel_type,
                    ..
                } => {
                    let fact_id = format!("rel_{}_{}_{}", source, rel_type, target);
                    let content = format!("{} {} {}", source, rel_type, target);
                    println!("[诊断] 注入知识点(缓存): {} -> {}", fact_id, content);
                    knowledge_ref.add_fact(fact_id.clone(), content, vec![]);
                    injected.push(format!("关系: {} -> {}", source, target));
                }
            }
        }
        println!("[诊断] 所知层当前事实数: {}", knowledge_ref.fact_count());
    }

    println!("  └─ 缓存命中，复用 {} 个知识点", injected.len());
    Ok(FileProcessResult::Parsed(injected))
}

/// 解析 Rust 源代码文件
///
/// 使用专用解析器提取函数、模块、常量、结构体、枚举、文档注释等
async fn parse_rust_file(
    content: &[u8],
    path: &Path,
    knowledge: &Arc<RwLock<FactStore>>,
) -> Result<FileProcessResult, ProbeError> {
    let source = match std::str::from_utf8(content) {
        Ok(s) => s,
        Err(_) => {
            return Ok(FileProcessResult::Skipped(
                "非UTF-8编码的Rust文件".to_string(),
            ));
        }
    };

    println!("  └─ 使用Rust源代码解析器...");

    // 使用 Rust 源代码解析器（包含关系提取）
    let (particles, rust_relations) = match parse_rust_source_with_relations(source) {
        Ok((p, r)) => (p, r),
        Err(e) => {
            println!("  └─ Rust解析失败: {}", e);
            return Ok(FileProcessResult::Skipped(format!(
                "Rust解析失败: {}",
                e
            )));
        }
    };

    if particles.is_empty() {
        println!("  └─ 未提取到认知素");
        return Ok(FileProcessResult::Parsed(Vec::new()));
    }

    // 提取知识点并注入所知层
    let mut injected = Vec::new();
    let file_path = path.display().to_string();

    {
        let mut knowledge_ref = knowledge.write().unwrap();

        for particle in &particles {
            match particle {
                CogniParticle::Entity { name, .. } => {
                    let fact_id = format!("rust_entity_{}", name);
                    println!("[诊断] 注入知识点: {} -> {} (文件: {})", fact_id, name, file_path);
                    knowledge_ref.add_fact(fact_id.clone(), name.clone(), vec![file_path.clone()]);
                    injected.push(name.clone());
                }
                CogniParticle::Attribute { target: _, key, value, .. } => {
                    let fact_id = format!("rust_attr_{}_{}", key, value);
                    let content = format!("{}: {}", key, value);
                    println!("[诊断] 注入知识点: {} -> {}", fact_id, content);
                    knowledge_ref.add_fact(fact_id.clone(), content, vec![file_path.clone()]);
                    injected.push(format!("{}={}", key, value));
                }
                CogniParticle::Relation {
                    source: src,
                    target: tgt,
                    rel_type,
                    ..
                } => {
                    let fact_id = format!("rust_rel_{}_{}_{}", src, rel_type, tgt);
                    let content = format!("{} {} {}", src, rel_type, tgt);
                    println!("[诊断] 注入知识点: {} -> {}", fact_id, content);
                    knowledge_ref.add_fact(fact_id.clone(), content, vec![file_path.clone()]);
                    injected.push(format!("{} -> {}", src, tgt));
                }
            }
        }

        // 注入 Rust 源码关系边
        let mut edge_count = 0;
        for relation in &rust_relations {
            let (edge_type, source_id, target_id) = match relation {
                RustRelation::Calls { caller, callee } => {
                    (KnowledgeEdge::Calls, format!("rust_entity_函数:{}", caller), format!("rust_entity_函数:{}", callee))
                }
                RustRelation::References { referencer, referenced } => {
                    (KnowledgeEdge::References, format!("rust_entity_函数:{}", referencer), format!("rust_entity_常量:{}", referenced))
                }
                RustRelation::Contains { container, contained } => {
                    (KnowledgeEdge::Contains, format!("rust_entity_模块:{}", container), format!("rust_entity_函数:{}", contained))
                }
                RustRelation::MethodOf { method, struct_name } => {
                    (KnowledgeEdge::MethodOf, format!("rust_entity_函数:{}", method), format!("rust_entity_结构体:{}", struct_name))
                }
                RustRelation::DocReferences { doc_source, referenced } => {
                    (KnowledgeEdge::DocReferences, format!("rust_entity_函数:{}", doc_source), referenced.clone())
                }
            };

            // 添加关联边
            knowledge_ref.add_knowledge_edge(source_id.clone(), edge_type.clone(), target_id.clone());
            edge_count += 1;
            println!("[闭环] 建立关联边: {} -{:?}-> {}", source_id, edge_type, target_id);
        }

        // 添加文件级别的知识点
        knowledge_ref.add_fact(
            format!("rust_file_{}", path.file_name().unwrap_or_default().to_string_lossy()),
            format!("Rust源文件: {}", file_path),
            vec!["rust".to_string()],
        );

        println!("[诊断] 所知层当前事实数: {}", knowledge_ref.fact_count());
        println!("[诊断] 建立关联边数: {}", edge_count);
    }

    println!("  └─ Rust解析成功，注入 {} 个知识点，{} 条关联边", injected.len(), rust_relations.len());
    Ok(FileProcessResult::Parsed(injected))
}

/// 解析 Python 源代码文件
///
/// 使用专用解析器提取函数、类、导入、常量、文档字符串等
async fn parse_python_file(
    content: &[u8],
    path: &Path,
    knowledge: &Arc<RwLock<FactStore>>,
) -> Result<FileProcessResult, ProbeError> {
    let source = match std::str::from_utf8(content) {
        Ok(s) => s,
        Err(_) => {
            return Ok(FileProcessResult::Skipped(
                "非UTF-8编码的Python文件".to_string(),
            ));
        }
    };

    println!("  └─ 使用Python源代码解析器...");

    // 使用 Python 源代码解析器（包含关系提取）
    let (particles, python_relations) = match parse_python_source_with_relations(source) {
        Ok((p, r)) => (p, r),
        Err(e) => {
            println!("  └─ Python解析失败: {}", e);
            return Ok(FileProcessResult::Skipped(format!(
                "Python解析失败: {}",
                e
            )));
        }
    };

    if particles.is_empty() {
        println!("  └─ 未提取到认知素");
        return Ok(FileProcessResult::Parsed(Vec::new()));
    }

    // 提取知识点并注入所知层
    let mut injected = Vec::new();
    let file_path = path.display().to_string();

    {
        let mut knowledge_ref = knowledge.write().unwrap();

        for particle in &particles {
            match particle {
                CogniParticle::Entity { name, .. } => {
                    let fact_id = format!("py_entity_{}", name);
                    println!("[诊断] 注入知识点: {} -> {} (文件: {})", fact_id, name, file_path);
                    knowledge_ref.add_fact(fact_id.clone(), name.clone(), vec![file_path.clone()]);
                    injected.push(name.clone());
                }
                CogniParticle::Attribute { target: _, key, value, .. } => {
                    let fact_id = format!("py_attr_{}_{}", key, value);
                    let content = format!("{}: {}", key, value);
                    println!("[诊断] 注入知识点: {} -> {}", fact_id, content);
                    knowledge_ref.add_fact(fact_id.clone(), content, vec![file_path.clone()]);
                    injected.push(format!("{}={}", key, value));
                }
                CogniParticle::Relation {
                    source: src,
                    target: tgt,
                    rel_type,
                    ..
                } => {
                    let fact_id = format!("py_rel_{}_{}_{}", src, rel_type, tgt);
                    let content = format!("{} {} {}", src, rel_type, tgt);
                    println!("[诊断] 注入知识点: {} -> {}", fact_id, content);
                    knowledge_ref.add_fact(fact_id.clone(), content, vec![file_path.clone()]);
                    injected.push(format!("{} -> {}", src, tgt));
                }
            }
        }

        // 注入 Python 源码关系边
        let mut edge_count = 0;
        for relation in &python_relations {
            let (edge_type, source_id, target_id) = match relation {
                PythonRelation::MethodOf { method, class_name } => {
                    (KnowledgeEdge::MethodOf, format!("py_entity_函数:{}", method), format!("py_entity_类:{}", class_name))
                }
                PythonRelation::Inherits { child, parent } => {
                    (KnowledgeEdge::Inherits, format!("py_entity_类:{}", child), format!("py_entity_类:{}", parent))
                }
                PythonRelation::Imports { importer, imported } => {
                    (KnowledgeEdge::Imports, format!("py_entity_{}", importer), format!("py_entity_导入:{}", imported))
                }
                PythonRelation::Calls { caller, callee } => {
                    (KnowledgeEdge::Calls, format!("py_entity_函数:{}", caller), format!("py_entity_函数:{}", callee))
                }
                PythonRelation::Contains { container, contained } => {
                    (KnowledgeEdge::Contains, format!("py_entity_类:{}", container), format!("py_entity_函数:{}", contained))
                }
            };

            // 添加关联边
            knowledge_ref.add_knowledge_edge(source_id.clone(), edge_type.clone(), target_id.clone());
            edge_count += 1;
            println!("[闭环] 建立关联边: {} -{:?}-> {}", source_id, edge_type, target_id);
        }

        // 添加文件级别的知识点
        knowledge_ref.add_fact(
            format!("py_file_{}", path.file_name().unwrap_or_default().to_string_lossy()),
            format!("Python源文件: {}", file_path),
            vec!["python".to_string()],
        );

        println!("[诊断] 所知层当前事实数: {}", knowledge_ref.fact_count());
        println!("[诊断] 建立关联边数: {}", edge_count);
    }

    println!("  └─ Python解析成功，注入 {} 个知识点，{} 条关联边", injected.len(), python_relations.len());
    Ok(FileProcessResult::Parsed(injected))
}

/// 尝试自噬解析
///
/// 执行完整的自噬流程：生成蓝图 → 提取模式 → 闭环验证 → 注入知识
pub async fn attempt_autophagy(
    path: &Path,
    knowledge: &Arc<RwLock<FactStore>>,
    generator: &mut ParserGenerator,
) -> Result<FileProcessResult, ProbeError> {
    let start_time = Instant::now();

    // 读取文件内容作为样本
    let sample_data = tokio::fs::read(path).await?;

    if sample_data.is_empty() {
        return Ok(FileProcessResult::Skipped("空文件".to_string()));
    }

    // [新增] 检查是否为有效 UTF-8 文本
    // 如果无法解码为 UTF-8，跳过自噬，避免处理二进制数据
    if std::str::from_utf8(&sample_data).is_err() {
        return Ok(FileProcessResult::Skipped("非UTF-8编码或二进制数据".to_string()));
    }

    // 识别文件类型（用于生成蓝图）
    let file_type = identify_file_type(path).await?;

    println!("  └─ 触发自噬解析...");
    println!("     文件类型: {}", file_type);
    println!("     样本大小: {} 字节", sample_data.len());

    // 尝试生成解析器蓝图
    let blueprint = match generator.generate_parser(&file_type, &sample_data).await {
        Ok(Some(bp)) => {
            println!("     └─ 蓝图生成成功: {}", bp.format_name);
            println!("     └─ 结构描述: {}", bp.structure_hint);
            bp
        }
        Ok(None) => {
            println!("     └─ 自噬失败：缺少相关知识");
            return Ok(FileProcessResult::AutophagyFailed);
        }
        Err(e) => {
            println!("     └─ 自噬失败: {}", e);
            return Ok(FileProcessResult::AutophagyFailed);
        }
    };

    // 使用生成的蓝图提取模式
    let extracted_patterns = extract_patterns_with_blueprint(&sample_data, &blueprint, knowledge);

    let elapsed = start_time.elapsed();

    // === 闭环验证 ===
    // 用提取的模式重新解析样本，验证是否能提取到认知素
    let verification_result = verify_extraction(&sample_data, &extracted_patterns);

    match &verification_result {
        VerificationResult::Ineffective => {
            println!();
            println!(
                "[自噬闭环] 用新解析器重新解析样本 → 提取到 0 条有效认知素 → 自噬无效 ✗，已丢弃"
            );
            Ok(FileProcessResult::AutophagyFailed)
        }
        VerificationResult::PartiallyEffective { description } => {
            println!();
            println!(
                "[自噬闭环] 用新解析器重新解析样本 → {} → 部分有效 △，仅保留蓝图",
                description
            );
            // 部分有效：保留蓝图但不注入知识
            Ok(FileProcessResult::AutophagySuccess(Vec::new()))
        }
        VerificationResult::FullyEffective {
            entities,
            attributes,
            relations,
            particles,
        } => {
            println!();
            println!("[自噬闭环] 用新解析器重新解析样本 → 完全有效 ✓");
            println!(
                "           实体: {} 个, 属性: {} 个, 关系: {} 个",
                entities, attributes, relations
            );
            println!("           认知素: {}", particles.join(", "));

            // 完全有效：注入知识
            let mut injected = Vec::new();
            // 使用 RwLock 获取写权限注入知识
            {
                let mut knowledge_ref = knowledge.write().unwrap();
                for pattern in &extracted_patterns {
                    knowledge_ref.add_fact(
                        format!(
                            "autophagy_{}",
                            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
                        ),
                        pattern.clone(),
                        vec![blueprint.format_name.clone()],
                    );
                    injected.push(pattern.clone());
                }
                println!(
                    "     └─ 自噬成功，注入 {} 个知识点 (耗时 {:.2}s)",
                    injected.len(),
                    elapsed.as_secs_f64()
                );
            }
            Ok(FileProcessResult::AutophagySuccess(injected))
        }
    }
}

/// 使用蓝图提取模式（含深层实体检测）
pub fn extract_patterns_with_blueprint(
    data: &[u8],
    blueprint: &ParserBlueprint,
    knowledge: &Arc<RwLock<FactStore>>,
) -> Vec<String> {
    let mut patterns = Vec::new();

    // 尝试解码为 UTF-8
    if let Ok(text) = std::str::from_utf8(data) {
        // 根据蓝图的结构描述选择提取策略
        let structure_hint = blueprint.structure_hint.to_lowercase();

        // === 深层实体检测 ===

        // 1. 检测标题模式（Markdown风格）
        let headings = detect_headings(text);
        for heading in &headings {
            patterns.push(format!("标题: {} (级别 H{})", heading.text, heading.level));
        }

        // 2. 检测键值对模式（YAML/INI风格）
        let key_values = detect_key_value_pairs(text);
        for kv in &key_values {
            patterns.push(format!("键值对: {} = {}", kv.key, kv.value));
        }

        // 3. 检测列表项模式（Markdown/YAML风格）
        let list_items = detect_list_items(text);
        for item in &list_items {
            patterns.push(format!("列表项: {}", item));
        }

        // 4. 检测分隔符模式（保留原有逻辑）
        let delimiters = [",", ";", "\t", "|", "#|", "::", "||", "@#@"];
        for delim in &delimiters {
            if text.contains(delim) {
                let count = text.matches(delim).count();
                if count >= 2 {
                    patterns.push(format!("检测到分隔符 '{}' 出现 {} 次", delim, count));
                }
            }
        }

        // 检测标记模式（如 Markdown 变体）
        if structure_hint.contains("markdown") || structure_hint.contains("标记") {
            // 检测标题模式
            if text.contains("<<") && text.contains(">>") {
                patterns.push("检测到变体标题模式: <<标题>>".to_string());
            }
            if text.contains("((") && text.contains("))") {
                patterns.push("检测到变体粗体模式: ((粗体))".to_string());
            }
        }

        // 检测行结构
        let lines: Vec<&str> = text.lines().take(10).collect();
        if lines.len() >= 2 {
            // 检查是否有规律的结构
            let first_line_parts = lines[0].split_whitespace().count();
            let consistent = lines.iter().skip(1).all(|l| {
                l.split_whitespace().count() == first_line_parts
                    || l.split_whitespace().count() == 0
            });

            if consistent && first_line_parts >= 2 {
                patterns.push(format!("检测到 {} 列结构化数据", first_line_parts));
            }
        }

        // 如果没有检测到任何模式，提取基本文本特征
        if patterns.is_empty() {
            let char_count = text.chars().count();
            let line_count = text.lines().count();
            patterns.push(format!("文本特征: {} 字符, {} 行", char_count, line_count));

            // 提取前几个词作为特征，但过滤噪声词
            let stopwords = crate::seeds::get_all_stopwords();
            let stopwords_set: std::collections::HashSet<&str> =
                stopwords.iter().map(|s| s.as_str()).collect();

            let words: Vec<&str> = text
                .split_whitespace()
                .take(10) // 多取一些，因为会被过滤
                .filter(|w| {
                    // 过滤规则：排除停用词和纯英文功能词
                    let w_trimmed = w.trim();
                    if w_trimmed.is_empty() {
                        return false;
                    }
                    // 停用词过滤
                    if stopwords_set.contains(w_trimmed) {
                        return false;
                    }
                    // 纯英文小写单词过滤（非专有名词）
                    if w_trimmed.chars().all(|c| c.is_ascii_alphabetic()) {
                        let first_upper = w_trimmed
                            .chars()
                            .next()
                            .map(|c| c.is_uppercase())
                            .unwrap_or(false);
                        // 如果首字母不大写，则是普通词，过滤
                        if !first_upper {
                            return false;
                        }
                        // 如果首字母大写但在停用词列表中（如 This, That），过滤
                        if stopwords_set.contains(w_trimmed) {
                            return false;
                        }
                    }
                    // 长度过短且不含中文
                    let has_chinese =
                        w_trimmed.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c));
                    if w_trimmed.len() < 2 && !has_chinese {
                        return false;
                    }
                    true
                })
                .take(5) // 最终只保留5个
                .collect();

            if !words.is_empty() {
                patterns.push(format!("关键词: {}", words.join(", ")));
            }
        }
    } else {
        // 二进制数据，提取基本信息
        patterns.push(format!("二进制数据，大小 {} 字节", data.len()));
    }

    // 注入到所知层
    if !patterns.is_empty() {
        // 使用 RwLock 获取写权限注入知识
        let mut knowledge_ref = knowledge.write().unwrap();
        for (i, pattern) in patterns.iter().enumerate() {
            knowledge_ref.add_fact(
                format!("pattern_{}_{}", blueprint.format_name, i),
                pattern.clone(),
                vec![],
            );
        }
    }

    patterns
}

/// 标题结构
struct Heading {
    text: String,
    level: usize,
}

/// 检测 Markdown 风格标题
/// 模式：^(#{1,6})\s+(.+)$
fn detect_headings(text: &str) -> Vec<Heading> {
    let mut headings = Vec::new();

    for line in text.lines().take(50) { // 只检查前50行
        let trimmed = line.trim();

        // Markdown 风格：# 标题
        if trimmed.starts_with('#') {
            let hash_count = trimmed.chars().take_while(|&c| c == '#').count();
            if hash_count >= 1 && hash_count <= 6 {
                let title = trimmed[hash_count..].trim();
                if !title.is_empty() {
                    headings.push(Heading {
                        text: title.to_string(),
                        level: hash_count,
                    });
                }
            }
        }

        // reStructuredText 风格：下划线标题
        // 检测下一行是否是 === 或 --- 等下划线
        // （简化实现，跳过跨行检测）
    }

    // 限制返回数量
    headings.truncate(5);
    headings
}

/// 键值对结构
struct KeyValuePair {
    key: String,
    value: String,
}

/// 检测键值对模式
/// 模式：
/// - YAML风格：key: value
/// - INI风格：key = value
fn detect_key_value_pairs(text: &str) -> Vec<KeyValuePair> {
    let mut pairs = Vec::new();

    for line in text.lines().take(50) {
        let trimmed = line.trim();

        // 跳过注释和空行
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }

        // YAML风格：key: value（冒号后有空格）
        if let Some(colon_pos) = trimmed.find(": ") {
            let key = trimmed[..colon_pos].trim();
            let value = trimmed[colon_pos + 2..].trim();
            if is_valid_key(key) && !value.is_empty() {
                pairs.push(KeyValuePair {
                    key: key.to_string(),
                    value: truncate_value(value, 50),
                });
            }
        }
        // INI风格：key = value
        else if let Some(eq_pos) = trimmed.find(" = ") {
            let key = trimmed[..eq_pos].trim();
            let value = trimmed[eq_pos + 3..].trim();
            if is_valid_key(key) && !value.is_empty() {
                pairs.push(KeyValuePair {
                    key: key.to_string(),
                    value: truncate_value(value, 50),
                });
            }
        }
        // 简化风格：key=value（无空格）
        else if let Some(eq_pos) = trimmed.find('=') {
            let key = trimmed[..eq_pos].trim();
            let value = trimmed[eq_pos + 1..].trim();
            if is_valid_key(key) && !value.is_empty() && !key.contains('=') {
                pairs.push(KeyValuePair {
                    key: key.to_string(),
                    value: truncate_value(value, 50),
                });
            }
        }
    }

    // 限制返回数量
    pairs.truncate(5);
    pairs
}

/// 检测列表项模式
/// 模式：
/// - 无序列表：- item, * item
/// - 有序列表：1. item, 2. item
fn detect_list_items(text: &str) -> Vec<String> {
    let mut items = Vec::new();

    for line in text.lines().take(50) {
        let trimmed = line.trim();

        // 无序列表：- item 或 * item
        if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            let item_text = trimmed[2..].trim();
            if !item_text.is_empty() {
                items.push(truncate_value(item_text, 50));
            }
        }
        // 有序列表：1. item, 2. item 等
        else if let Some(dot_pos) = trimmed.find(". ") {
            let prefix = &trimmed[..dot_pos];
            // 检查前缀是否是数字
            if prefix.chars().all(|c| c.is_ascii_digit()) && !prefix.is_empty() {
                let item_text = trimmed[dot_pos + 2..].trim();
                if !item_text.is_empty() {
                    items.push(truncate_value(item_text, 50));
                }
            }
        }
    }

    // 限制返回数量
    items.truncate(5);
    items
}

/// 检查是否为有效的键名
fn is_valid_key(key: &str) -> bool {
    if key.is_empty() || key.len() > 50 {
        return false;
    }
    // 键名应该只包含字母、数字、下划线、连字符或中文
    key.chars().all(|c| {
        c.is_alphanumeric()
            || c == '_'
            || c == '-'
            || ('\u{4E00}'..='\u{9FFF}').contains(&c)
    })
}

/// 截断值字符串（安全处理多字节 UTF-8 字符）
fn truncate_value(value: &str, max_len: usize) -> String {
    if value.len() <= max_len {
        value.to_string()
    } else {
        // 使用字符边界安全截断
        let mut char_indices = value.char_indices();
        let mut end_pos = 0;
        for (pos, _) in &mut char_indices {
            if pos >= max_len {
                break;
            }
            end_pos = pos;
        }
        // 移动到下一个字符的起始位置
        if let Some((pos, _)) = char_indices.next() {
            end_pos = pos;
        } else {
            end_pos = value.len();
        }
        format!("{}...", &value[..end_pos])
    }
}

/// 闭环验证：用提取的模式重新解析样本
///
/// 返回 VerificationResult，区分"完全有效"和"部分有效"
///
/// 验证优先级：
/// 1. 深度检测结果（标题/键值对/列表项）→ 直接判定有效
/// 2. 认知素解析器结果 → 需要实体+属性/关系
/// 3. 分隔符描述 → 部分有效
pub fn verify_extraction(data: &[u8], patterns: &[String]) -> VerificationResult {
    // 如果没有提取到任何模式，直接返回无效
    if patterns.is_empty() {
        return VerificationResult::Ineffective;
    }

    // 尝试解码为 UTF-8
    let text = match std::str::from_utf8(data) {
        Ok(t) => t,
        Err(_) => return VerificationResult::Ineffective,
    };

    // === 优先级 1：检查深度检测结果 ===
    // 统计深度检测发现的实体类型
    let mut heading_count = 0usize;
    let mut keyvalue_count = 0usize;
    let mut listitem_count = 0usize;
    let mut entity_descriptions = Vec::new();

    for pattern in patterns {
        if pattern.starts_with("标题: ") {
            heading_count += 1;
            // 提取标题内容作为实体
            if let Some(title) = pattern.strip_prefix("标题: ") {
                // 移除 "(级别 Hn)" 后缀
                if let Some(idx) = title.find(" (级别 ") {
                    entity_descriptions.push(format!("标题实体: {}", &title[..idx]));
                } else {
                    entity_descriptions.push(format!("标题实体: {}", title));
                }
            }
        } else if pattern.starts_with("键值对: ") {
            keyvalue_count += 1;
            // 键值对本身就是属性
            if let Some(kv) = pattern.strip_prefix("键值对: ") {
                entity_descriptions.push(format!("属性: {}", kv));
            }
        } else if pattern.starts_with("列表项: ") {
            listitem_count += 1;
            if let Some(item) = pattern.strip_prefix("列表项: ") {
                entity_descriptions.push(format!("列表项实体: {}", item));
            }
        }
    }

    // 如果深度检测发现了结构化实体，直接判定为有效
    let deep_detection_count = heading_count + keyvalue_count + listitem_count;
    if deep_detection_count >= 1 {
        // 有标题或键值对 → 完全有效（标题是实体，键值对是属性）
        if heading_count >= 1 || keyvalue_count >= 1 {
            return VerificationResult::FullyEffective {
                entities: heading_count + listitem_count,
                attributes: keyvalue_count,
                relations: 0,
                particles: entity_descriptions,
            };
        }
        // 只有列表项 → 部分有效
        if listitem_count >= 2 {
            return VerificationResult::PartiallyEffective {
                description: format!("检测到 {} 个列表项", listitem_count),
            };
        }
    }

    // === 优先级 2：使用认知素解析器验证 ===
    if let Ok(particles) = parse_cognis(data) {
        let mut entity_count = 0usize;
        let mut attribute_count = 0usize;
        let mut relation_count = 0usize;
        let mut particle_descriptions = Vec::new();

        for particle in &particles {
            match particle {
                CogniParticle::Entity { name, .. } => {
                    // 检查实体名是否是分隔符本身（低质量）
                    let is_delimiter = name.len() <= 3
                        && !name.chars().all(|c| {
                            c.is_alphabetic()
                                || c.is_whitespace()
                                || ('\u{4E00}'..='\u{9FFF}').contains(&c)
                        });
                    if !is_delimiter {
                        entity_count += 1;
                        particle_descriptions.push(format!("实体: {}", name));
                    }
                }
                CogniParticle::Attribute { key, value, .. } => {
                    attribute_count += 1;
                    particle_descriptions.push(format!("属性: {}={}", key, value));
                }
                CogniParticle::Relation {
                    source,
                    target,
                    rel_type,
                    ..
                } => {
                    relation_count += 1;
                    particle_descriptions.push(format!("关系: {} {} {}", source, rel_type, target));
                }
            }
        }

        // 完全有效：至少有1个实体 + 1个属性或关系
        if entity_count >= 1 && (attribute_count >= 1 || relation_count >= 1) {
            return VerificationResult::FullyEffective {
                entities: entity_count,
                attributes: attribute_count,
                relations: relation_count,
                particles: particle_descriptions,
            };
        }

        // 如果有实体但无属性/关系，也算部分有效
        if entity_count >= 1 {
            return VerificationResult::PartiallyEffective {
                description: format!("提取到 {} 个实体但无属性/关系", entity_count),
            };
        }
    }

    // === 优先级 3：检查分隔符描述 ===
    let mut delimiter_descriptions = Vec::new();
    for pattern in patterns {
        if pattern.starts_with("检测到分隔符") {
            if let Some(delim) = pattern.split('\'').nth(1) {
                let count = text.matches(delim).count();
                if count >= 2 {
                    delimiter_descriptions.push(format!("分隔符 '{}' 出现 {} 次", delim, count));
                }
            }
        }
    }

    if !delimiter_descriptions.is_empty() {
        return VerificationResult::PartiallyEffective {
            description: format!("仅检测到分隔符: {}", delimiter_descriptions.join(", ")),
        };
    }

    VerificationResult::Ineffective
}

/// 从样本数据中提取模式（简化版自噬）
pub fn extract_patterns_from_sample(data: &[u8], knowledge: &Arc<RwLock<FactStore>>) -> Vec<String> {
    let mut injected = Vec::new();

    // 尝试解码为 UTF-8
    if let Ok(text) = std::str::from_utf8(data) {
        // 尝试识别分隔符
        let delimiters = [",", ";", "\t", "|", "#|", "::", "||"];

        for delim in &delimiters {
            if text.contains(delim) {
                let count = text.matches(delim).count();
                if count >= 2 {
                    let fact = format!("检测到分隔符 '{}' 出现 {} 次", delim, count);

                    // 注入到所知层 - 使用 RwLock 获取写权限
                    let mut knowledge_ref = knowledge.write().unwrap();
                    knowledge_ref.add_fact(
                        format!("pattern_delim_{}", delim.replace("|", "pipe")),
                        fact.clone(),
                        vec![],
                    );

                    injected.push(fact);
                    break;
                }
            }
        }

        // 尝试识别行模式
        let lines: Vec<&str> = text.lines().take(5).collect();
        if lines.len() >= 2 {
            // 检查是否有规律的结构
            let first_line_parts = lines[0].split_whitespace().count();
            let consistent = lines
                .iter()
                .skip(1)
                .all(|l| l.split_whitespace().count() == first_line_parts);

            if consistent && first_line_parts >= 2 {
                let fact = format!("检测到 {} 列结构化数据", first_line_parts);

                // 使用 RwLock 获取写权限
                let mut knowledge_ref = knowledge.write().unwrap();
                knowledge_ref.add_fact("pattern_structure".to_string(), fact.clone(), vec![]);

                injected.push(fact);
            }
        }
    }

    injected
}

/// 检查扩展名是否为二进制格式
pub fn is_binary_extension(ext: &str) -> bool {
    let binary_extensions = [
        // 图片
        "jpg", "jpeg", "png", "gif", "bmp", "ico", "webp", "svg", "tiff", "tif",
        // 音频
        "mp3", "wav", "flac", "aac", "ogg", "wma", "m4a", // 视频
        "mp4", "avi", "mkv", "mov", "wmv", "flv", "webm", "m4v", // 压缩
        "zip", "rar", "7z", "tar", "gz", "bz2", "xz", // 可执行
        "exe", "dll", "so", "dylib", "app", "dmg", "deb", "rpm", // 数据库
        "db", "sqlite", "sqlite3", // 其他
        "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "bin", "dat", "iso", "img",
    ];

    binary_extensions.contains(&ext)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_binary_extension() {
        assert!(is_binary_extension("jpg"));
        assert!(is_binary_extension("png"));
        assert!(is_binary_extension("mp3"));
        assert!(is_binary_extension("pdf"));
        assert!(!is_binary_extension("txt"));
        assert!(!is_binary_extension("md"));
        assert!(!is_binary_extension("csv"));
    }

    #[test]
    fn test_verification_result_is_fully_effective() {
        let result = VerificationResult::FullyEffective {
            entities: 2,
            attributes: 3,
            relations: 1,
            particles: vec!["test".to_string()],
        };
        assert!(result.is_fully_effective());
        assert!(!result.is_partially_effective());
    }

    #[test]
    fn test_verification_result_partially_effective() {
        let result = VerificationResult::PartiallyEffective {
            description: "测试".to_string(),
        };
        assert!(!result.is_fully_effective());
        assert!(result.is_partially_effective());
    }

    #[test]
    fn test_verification_result_ineffective() {
        let result = VerificationResult::Ineffective;
        assert!(!result.is_fully_effective());
        assert!(!result.is_partially_effective());
    }

    #[test]
    fn test_verify_extraction_empty_patterns() {
        let result = verify_extraction(b"test data", &[]);
        assert_eq!(result, VerificationResult::Ineffective);
    }

    #[test]
    fn test_extract_patterns_with_blueprint_basic() {
        use crate::probe::parser_generator::SampleStats;
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let blueprint = ParserBlueprint {
            magic: String::new(),
            format_name: "test".to_string(),
            structure_hint: "text".to_string(),
            source_facts: vec![],
            generated_at: chrono::Utc::now(),
            sample_stats: SampleStats::from_sample(b"hello world"),
        };

        let patterns = extract_patterns_with_blueprint(b"hello world", &blueprint, &knowledge);
        assert!(!patterns.is_empty());
    }
}
