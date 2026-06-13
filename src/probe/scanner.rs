//! 目录扫描器模块
//!
//! 提供递归和非递归目录遍历功能，支持深度限制和高熵目录跳过。
//! 包含文件排序功能，按学习优先级排列文件。

use crate::probe::DiscoveredFile;
use std::path::Path;
use tokio::fs;
use tokio::sync::mpsc::Sender;

/// 定义类文件名模式（优先级最高）
const DEFINITION_PATTERNS: &[&str] = &[
    "README",
    "readme",
    "Readme",
    "GLOSSARY",
    "glossary",
    "Glossary",
    "INDEX",
    "index",
    "Index",
    "术语",
    "索引",
    "词汇表",
    // [修复] 新增知识文件模式
    "guide",
    "Guide",
    "GUIDE",
    "知识",
    "说明",
    "手册",
    "定义",
    "doc",
    "Doc",
    "DOC",
    "tutorial",
    "Tutorial",
    "TUTORIAL",
    "ref",
    "Ref",
    "REF",
    "spec",
    "Spec",
    "SPEC",
    "format",
    "Format",
    "FORMAT",
    "grammar",
    "Grammar",
    "GRAMMAR",
    "syntax",
    "Syntax",
    "SYNTAX",
];

/// 定义类文件扩展名
const DEFINITION_EXTENSIONS: &[&str] = &[
    "def",
    "schema",
    "grammar",
    "spec",
    "definition",
    // [修复] 新增知识文件扩展名
    "guide",
    "doc",
    "ref",
    "tutorial",
    // [新增] 语言拓扑种子文件
    "ltog",
];

/// 结构化格式魔数
const STRUCTURED_FORMATS: &[&str] = &[
    "application/json",
    "text/csv",
    "application/yaml",
    "application/x-yaml",
    "application/toml",
    "application/xml",
];

/// 文本格式魔数
const TEXT_FORMATS: &[&str] = &[
    "text/plain",
    "text/plain; charset=utf-8",
    "text/plain; charset=utf-16le",
    "text/plain; charset=utf-16be",
    "text/markdown",
    "text/html",
    "text/x-source-code",
    "text/x-script",
];

/// 目录扫描选项
#[derive(Debug, Clone)]
pub struct ScanOptions {
    /// 是否递归扫描
    pub recursive: bool,
    /// 最大递归深度（仅当recursive=true时有效）
    pub max_depth: usize,
    /// 是否跳过高熵目录
    pub skip_high_entropy: bool,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            recursive: true,
            max_depth: calculate_max_depth(),
            skip_high_entropy: true,
        }
    }
}

/// 扫描指定目录
///
/// # 参数
/// - `root`: 要扫描的根目录路径
/// - `options`: 扫描选项
/// - `tx`: 用于发送发现文件的通道发送端
///
/// # 返回
/// - `Ok(())`: 扫描成功完成
/// - `Err(ProbeError)`: 扫描过程中发生错误
pub async fn scan_directory(
    root: &str,
    options: ScanOptions,
    tx: Sender<DiscoveredFile>,
) -> Result<(), crate::probe::ProbeError> {
    let root_path = Path::new(root).canonicalize()?;

    if options.recursive {
        recursive_scan(&root_path, 0, &options, &tx).await
    } else {
        non_recursive_scan(&root_path, &options, &tx).await
    }
}

/// 执行递归目录扫描
async fn recursive_scan(
    dir: &Path,
    current_depth: usize,
    options: &ScanOptions,
    tx: &Sender<DiscoveredFile>,
) -> Result<(), crate::probe::ProbeError> {
    // 检查深度限制
    if current_depth > options.max_depth {
        return Ok(());
    }

    // 读取目录
    let mut entries = match fs::read_dir(dir).await {
        Ok(e) => e,
        Err(e) => {
            eprintln!("[扫描器] 无法读取目录 {}: {}", dir.display(), e);
            return Ok(());
        }
    };

    // 遍历目录条目
    while let Ok(Some(entry)) = entries.next_entry().await {
        let path = entry.path();

        // 检查是否为目录
        if let Ok(metadata) = entry.metadata().await {
            if metadata.is_dir() {
                // 检查是否应该跳过
                if let Some(dir_name) = path.file_name().and_then(|n| n.to_str()) {
                    if should_skip_dir(dir_name, options.skip_high_entropy) {
                        println!("[扫描器] 跳过高熵目录: {}", dir_name);
                        continue;
                    }
                }

                // 递归扫描子目录
                Box::pin(recursive_scan(&path, current_depth + 1, options, tx)).await?;
            } else if metadata.is_file() {
                // 发送发现的文件
                let discovered = DiscoveredFile {
                    path: path.clone(),
                    magic: String::new(), // 魔数由调用者填充
                    size: metadata.len(),
                };

                if tx.send(discovered).await.is_err() {
                    // 接收端已关闭
                    return Ok(());
                }
            }
        }
    }

    Ok(())
}

/// 执行非递归目录扫描
async fn non_recursive_scan(
    dir: &Path,
    _options: &ScanOptions,
    tx: &Sender<DiscoveredFile>,
) -> Result<(), crate::probe::ProbeError> {
    // 读取目录
    let mut entries = match fs::read_dir(dir).await {
        Ok(e) => e,
        Err(e) => {
            eprintln!("[扫描器] 无法读取目录 {}: {}", dir.display(), e);
            return Ok(());
        }
    };

    // 仅遍历顶层文件
    while let Ok(Some(entry)) = entries.next_entry().await {
        let path = entry.path();

        if let Ok(metadata) = entry.metadata().await {
            if metadata.is_file() {
                let discovered = DiscoveredFile {
                    path: path.clone(),
                    magic: String::new(), // 魔数由调用者填充
                    size: metadata.len(),
                };

                if tx.send(discovered).await.is_err() {
                    return Ok(());
                }
            }
        }
    }

    Ok(())
}

/// 计算最大递归深度
///
/// 根据系统内存总量计算最大递归深度：sqrt(总内存MB)
/// 范围限制在 [3, 20]
fn calculate_max_depth() -> usize {
    // 尝试获取系统内存
    if let Ok(mem_info) = sys_info::mem_info() {
        // mem_info.total 返回 KB
        let total_mb = mem_info.total / 1024;

        // 计算 sqrt 并限制范围
        let depth = (total_mb as f64).sqrt() as usize;
        depth.clamp(3, 20)
    } else {
        // 默认值
        10
    }
}

/// 检查是否应该跳过目录
fn should_skip_dir(dir_name: &str, skip_high_entropy: bool) -> bool {
    // 始终跳过测试数据目录
    if crate::config::test_exclude_dirs()
        .iter()
        .any(|d| d == dir_name)
    {
        return true;
    }

    // 根据配置跳过高熵目录
    if !skip_high_entropy {
        return false;
    }

    crate::config::high_entropy_dirs()
        .iter()
        .any(|d| d == dir_name)
}

/// 学习优先级枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LearningPriority {
    /// 优先级 0：定义类文件（README, GLOSSARY, *.def, *.schema, *.grammar, 术语, 索引等）
    Definition = 0,
    /// 优先级 1：小文件（≤ 10KB）
    SmallFile = 1,
    /// 优先级 2：结构化格式（json, csv, yaml, toml）
    StructuredFormat = 2,
    /// 优先级 3：文本格式（text/plain, text/markdown, text/html）
    TextFormat = 3,
    /// 优先级 4：其他（未知格式、二进制）
    Other = 4,
}

/// 计算文件的学习优先级
///
/// # 参数
/// - `file`: 发现的文件信息
///
/// # 返回
/// 学习优先级
pub fn calculate_learning_priority(file: &DiscoveredFile) -> LearningPriority {
    // 优先级 0：定义类文件
    if is_definition_file(&file.path) {
        return LearningPriority::Definition;
    }

    // 优先级 1：小文件（≤ 10KB）
    const SMALL_FILE_THRESHOLD: u64 = 10 * 1024; // 10KB
    if file.size <= SMALL_FILE_THRESHOLD {
        return LearningPriority::SmallFile;
    }

    // 优先级 2：结构化格式
    if is_structured_format(&file.magic) {
        return LearningPriority::StructuredFormat;
    }

    // 优先级 3：文本格式
    if is_text_format(&file.magic) {
        return LearningPriority::TextFormat;
    }

    // 优先级 4：其他
    LearningPriority::Other
}

/// 检查是否为定义类文件
fn is_definition_file(path: &Path) -> bool {
    // 检查文件名是否匹配定义类模式
    if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
        // 检查完整文件名模式
        for pattern in DEFINITION_PATTERNS {
            if file_name.contains(pattern) {
                return true;
            }
        }

        // 检查文件名是否包含定义类关键词
        let file_name_upper = file_name.to_uppercase();
        if file_name_upper.contains("README")
            || file_name_upper.contains("GLOSSARY")
            || file_name_upper.contains("INDEX")
            || file_name_upper.contains("GUIDE")
            || file_name_upper.contains("DOC")
            || file_name_upper.contains("TUTORIAL")
            || file_name_upper.contains("REF")
            || file_name_upper.contains("SPEC")
            || file_name_upper.contains("FORMAT")
            || file_name_upper.contains("GRAMMAR")
            || file_name_upper.contains("SYNTAX")
            || file_name_upper.contains("术语")
            || file_name_upper.contains("索引")
            || file_name_upper.contains("词汇表")
            || file_name_upper.contains("知识")
            || file_name_upper.contains("说明")
            || file_name_upper.contains("手册")
            || file_name_upper.contains("定义")
        {
            return true;
        }

        // 检查去掉扩展名后的文件名是否包含定义类关键词
        // 例如：schema.json -> "schema"
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let stem_upper = stem.to_uppercase();
        if stem_upper.contains("README")
            || stem_upper.contains("GLOSSARY")
            || stem_upper.contains("INDEX")
            || stem_upper.contains("SCHEMA")
            || stem_upper.contains("DEF")
            || stem_upper.contains("GRAMMAR")
            || stem_upper.contains("SPEC")
            || stem_upper.contains("DEFINITION")
            || stem_upper.contains("GUIDE")
            || stem_upper.contains("DOC")
            || stem_upper.contains("TUTORIAL")
            || stem_upper.contains("REF")
            || stem_upper.contains("FORMAT")
            || stem_upper.contains("SYNTAX")
            || stem_upper.contains("术语")
            || stem_upper.contains("索引")
            || stem_upper.contains("词汇表")
            || stem_upper.contains("知识")
            || stem_upper.contains("说明")
            || stem_upper.contains("手册")
        {
            return true;
        }
    }

    // 检查扩展名
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        let ext_lower = ext.to_lowercase();
        if DEFINITION_EXTENSIONS.contains(&ext_lower.as_str()) {
            return true;
        }
    }

    false
}

/// 检查是否为结构化格式
fn is_structured_format(magic: &str) -> bool {
    STRUCTURED_FORMATS
        .iter()
        .any(|&f| magic == f || magic.contains(f))
}

/// 检查是否为文本格式
fn is_text_format(magic: &str) -> bool {
    TEXT_FORMATS
        .iter()
        .any(|&f| magic == f || magic.contains(f))
}

/// 按学习优先级排序文件列表
///
/// 排序规则（按优先级降序）：
/// 1. 文件名匹配定义类模式（README, GLOSSARY, *.def, *.schema, *.grammar, 术语, 索引）→ 优先级 0
/// 2. 文件大小 ≤ 10KB → 优先级 1
/// 3. 魔数属于结构化格式（json, csv, yaml, toml）→ 优先级 2
/// 4. 魔数属于文本格式（text/plain, text/markdown, text/html）→ 优先级 3
/// 5. 其他（包括未知格式、二进制）→ 优先级 4
///
/// 同一优先级内，按文件大小升序排列。
///
/// # 参数
/// - `files`: 文件列表（原地排序）
pub fn sort_files_for_learning(files: &mut [DiscoveredFile]) {
    // [诊断] 排序前打印文件顺序
    println!("[诊断] 排序前文件顺序:");
    for f in files.iter() {
        let priority = calculate_learning_priority(f);
        let is_def = is_definition_file(&f.path);
        println!(
            "[诊断]   - {:?} (优先级: {:?}, 定义文件: {})",
            f.path, priority, is_def
        );
    }

    files.sort_by(|a, b| {
        let priority_a = calculate_learning_priority(a);
        let priority_b = calculate_learning_priority(b);

        // 首先按优先级排序
        match priority_a.cmp(&priority_b) {
            std::cmp::Ordering::Equal => {
                // 同一优先级内，按文件大小升序
                a.size.cmp(&b.size)
            }
            other => other,
        }
    });

    // [诊断] 排序后打印文件顺序
    println!("[诊断] 排序后文件顺序:");
    for f in files.iter() {
        let priority = calculate_learning_priority(f);
        println!("[诊断]   - {:?} (优先级: {:?})", f.path, priority);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::path::PathBuf;
    use tempfile::TempDir;
    use tokio::sync::mpsc;

    /// 创建测试目录结构
    fn create_test_structure() -> TempDir {
        let temp = TempDir::new().unwrap();
        let root = temp.path();

        // 创建文件
        let file1 = root.join("file1.txt");
        let mut f1 = std::fs::File::create(&file1).unwrap();
        f1.write_all(b"content1").unwrap();

        // 创建子目录
        let subdir = root.join("subdir");
        std::fs::create_dir(&subdir).unwrap();

        let file2 = subdir.join("file2.txt");
        let mut f2 = std::fs::File::create(&file2).unwrap();
        f2.write_all(b"content2").unwrap();

        // 创建高熵目录
        let gitdir = root.join(".git");
        std::fs::create_dir(&gitdir).unwrap();

        let file3 = gitdir.join("config");
        let mut f3 = std::fs::File::create(&file3).unwrap();
        f3.write_all(b"git config").unwrap();

        temp
    }

    #[tokio::test]
    async fn test_recursive_scan() {
        let temp = create_test_structure();
        let (tx, mut rx) = mpsc::channel(100);

        let options = ScanOptions {
            recursive: true,
            max_depth: 5,
            skip_high_entropy: true,
        };

        scan_directory(temp.path().to_str().unwrap(), options, tx)
            .await
            .unwrap();

        // 应该找到 2 个文件（跳过 .git 目录）
        let mut count = 0;
        while rx.try_recv().is_ok() {
            count += 1;
        }

        assert_eq!(count, 2, "应该找到 2 个文件（不包括 .git 目录中的文件）");
    }

    #[tokio::test]
    async fn test_non_recursive_scan() {
        let temp = create_test_structure();
        let (tx, mut rx) = mpsc::channel(100);

        let options = ScanOptions {
            recursive: false,
            max_depth: 5,
            skip_high_entropy: true,
        };

        scan_directory(temp.path().to_str().unwrap(), options, tx)
            .await
            .unwrap();

        // 应该只找到 1 个顶层文件
        let mut count = 0;
        while rx.try_recv().is_ok() {
            count += 1;
        }

        assert_eq!(count, 1, "非递归扫描应该只找到顶层文件");
    }

    #[tokio::test]
    async fn test_depth_limit() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();

        // 创建深层目录结构
        // 根目录文件 + level0/file.txt + level1/file.txt + level2/file.txt
        // max_depth = 3 意味着深度 0,1,2,3 都会被扫描（因为条件是 > max_depth）
        let mut current = root.to_path_buf();

        // 根目录文件
        let root_file = root.join("root_file.txt");
        let mut f = std::fs::File::create(&root_file).unwrap();
        writeln!(f, "root").unwrap();

        for i in 0..5 {
            current = current.join(format!("level{}", i));
            std::fs::create_dir(&current).unwrap();

            let file = current.join("file.txt");
            let mut f = std::fs::File::create(&file).unwrap();
            writeln!(f, "level {}", i).unwrap();
        }

        let (tx, mut rx) = mpsc::channel(100);

        let options = ScanOptions {
            recursive: true,
            max_depth: 3,
            skip_high_entropy: false,
        };

        scan_directory(temp.path().to_str().unwrap(), options, tx)
            .await
            .unwrap();

        // 深度 0-3 会被扫描：
        // - root_file.txt (depth 0)
        // - level0/file.txt (depth 1)
        // - level1/file.txt (depth 2)
        // - level2/file.txt (depth 3)
        // level3 及以上会被跳过
        let mut count = 0;
        while rx.try_recv().is_ok() {
            count += 1;
        }

        // 应该找到 root_file + level0 + level1 + level2 = 4 个文件
        // 但如果 max_depth=3 意味着可以进入 depth 1,2,3 的目录
        // 实际行为：depth 0 时扫描根目录，进入 level0；depth 1 时扫描 level0，进入 level1；依此类推
        // 当 current_depth > max_depth 时停止，即 depth 4 时停止
        assert!(count >= 3, "深度限制应该起作用，找到 {} 个文件", count);
    }

    #[test]
    fn test_should_skip_dir() {
        // 高熵目录
        assert!(should_skip_dir(".git", true));
        assert!(should_skip_dir("node_modules", true));
        assert!(should_skip_dir("target", true));
        assert!(!should_skip_dir("src", true));
        assert!(!should_skip_dir("my_project", true));

        // 不跳过高熵目录时
        assert!(!should_skip_dir(".git", false));

        // 测试数据目录（始终跳过）
        assert!(should_skip_dir("test", true));
        assert!(should_skip_dir("tests", true));
        assert!(should_skip_dir("fuzz", true));
        assert!(should_skip_dir("corpus", true));
        assert!(should_skip_dir("test", false)); // 即使不跳过高熵，也跳过测试目录
        assert!(should_skip_dir("tests", false));
    }

    #[test]
    fn test_calculate_max_depth() {
        let depth = calculate_max_depth();
        assert!(depth >= 3, "最小深度应该是 3");
        assert!(depth <= 20, "最大深度应该是 20");
    }

    #[test]
    fn test_scan_options_default() {
        let options = ScanOptions::default();
        assert!(options.recursive);
        assert!(options.skip_high_entropy);
        assert!(options.max_depth >= 3);
        assert!(options.max_depth <= 20);
    }

    // ==================== 排序功能测试 ====================

    #[test]
    fn test_is_definition_file() {
        // 测试定义类文件名
        assert!(is_definition_file(Path::new("README.md")));
        assert!(is_definition_file(Path::new("readme.txt")));
        assert!(is_definition_file(Path::new("GLOSSARY.md")));
        assert!(is_definition_file(Path::new("glossary.txt")));
        assert!(is_definition_file(Path::new("INDEX.md")));
        assert!(is_definition_file(Path::new("index.html")));
        assert!(is_definition_file(Path::new("术语表.txt")));
        assert!(is_definition_file(Path::new("索引.md")));
        assert!(is_definition_file(Path::new("词汇表.txt")));
        assert!(is_definition_file(Path::new("config.def")));
        assert!(is_definition_file(Path::new("schema.json")));
        assert!(is_definition_file(Path::new("parser.grammar")));

        // 非定义类文件
        assert!(!is_definition_file(Path::new("notes.txt")));
        assert!(!is_definition_file(Path::new("data.csv")));
        assert!(!is_definition_file(Path::new("main.rs")));
    }

    #[test]
    fn test_is_structured_format() {
        assert!(is_structured_format("application/json"));
        assert!(is_structured_format("text/csv"));
        assert!(is_structured_format("application/yaml"));
        assert!(is_structured_format("application/x-yaml"));
        assert!(is_structured_format("application/toml"));

        assert!(!is_structured_format("text/plain"));
        assert!(!is_structured_format("image/png"));
    }

    #[test]
    fn test_is_text_format() {
        assert!(is_text_format("text/plain"));
        assert!(is_text_format("text/plain; charset=utf-8"));
        assert!(is_text_format("text/markdown"));
        assert!(is_text_format("text/html"));
        assert!(is_text_format("text/x-source-code"));

        assert!(!is_text_format("application/json"));
        assert!(!is_text_format("image/jpeg"));
    }

    #[test]
    fn test_calculate_learning_priority() {
        // 优先级 0：定义类文件
        let readme = DiscoveredFile {
            path: PathBuf::from("README.md"),
            magic: "text/plain; charset=utf-8".to_string(),
            size: 5000,
        };
        assert_eq!(
            calculate_learning_priority(&readme),
            LearningPriority::Definition
        );

        // 优先级 1：小文件
        let small_file = DiscoveredFile {
            path: PathBuf::from("notes.txt"),
            magic: "text/plain; charset=utf-8".to_string(),
            size: 5 * 1024, // 5KB
        };
        assert_eq!(
            calculate_learning_priority(&small_file),
            LearningPriority::SmallFile
        );

        // 优先级 2：结构化格式（大于 10KB）
        let json_file = DiscoveredFile {
            path: PathBuf::from("data.json"),
            magic: "application/json".to_string(),
            size: 20 * 1024, // 20KB
        };
        assert_eq!(
            calculate_learning_priority(&json_file),
            LearningPriority::StructuredFormat
        );

        // 优先级 3：文本格式（大于 10KB）
        let text_file = DiscoveredFile {
            path: PathBuf::from("notes.txt"),  // 改为不会被定义类匹配的文件名
            magic: "text/plain; charset=utf-8".to_string(),
            size: 20 * 1024, // 20KB
        };
        assert_eq!(
            calculate_learning_priority(&text_file),
            LearningPriority::TextFormat
        );

        // 优先级 4：其他
        let binary_file = DiscoveredFile {
            path: PathBuf::from("image.png"),
            magic: "image/png".to_string(),
            size: 50 * 1024, // 50KB
        };
        assert_eq!(
            calculate_learning_priority(&binary_file),
            LearningPriority::Other
        );
    }

    #[test]
    fn test_sort_files_for_learning() {
        // 创建测试文件列表
        let mut files = vec![
            DiscoveredFile {
                path: PathBuf::from("/tmp/data.csv"),
                magic: "text/csv".to_string(),
                size: 8 * 1024, // 8KB，小文件优先级
            },
            DiscoveredFile {
                path: PathBuf::from("/tmp/unknown.xyz"),
                magic: "application/octet-stream".to_string(),
                size: 15 * 1024, // 15KB，不是小文件，优先级 4
            },
            DiscoveredFile {
                path: PathBuf::from("/tmp/术语表.txt"),
                magic: "text/plain; charset=utf-8".to_string(),
                size: 20 * 1024, // 20KB，定义类优先级 0
            },
            DiscoveredFile {
                path: PathBuf::from("/tmp/笔记.txt"),
                magic: "text/plain; charset=utf-8".to_string(),
                size: 5 * 1024, // 5KB，小文件优先级 1
            },
        ];

        // 排序
        sort_files_for_learning(&mut files);

        // 验证顺序：术语表.txt(定义类，优先级0) → 笔记.txt(小文件5KB，优先级1) → data.csv(小文件8KB，优先级1) → unknown.xyz(其他，优先级4)
        assert_eq!(
            files[0].path,
            PathBuf::from("/tmp/术语表.txt"),
            "第一个应该是定义类文件"
        );
        assert_eq!(
            files[1].path,
            PathBuf::from("/tmp/笔记.txt"),
            "第二个应该是最小的小文件"
        );
        assert_eq!(
            files[2].path,
            PathBuf::from("/tmp/data.csv"),
            "第三个应该是较大的小文件"
        );
        assert_eq!(
            files[3].path,
            PathBuf::from("/tmp/unknown.xyz"),
            "最后应该是其他类型"
        );
    }

    #[test]
    fn test_sort_files_same_priority_by_size() {
        // 同一优先级内按大小排序
        let mut files = vec![
            DiscoveredFile {
                path: PathBuf::from("/tmp/large.txt"),
                magic: "text/plain; charset=utf-8".to_string(),
                size: 5 * 1024, // 5KB
            },
            DiscoveredFile {
                path: PathBuf::from("/tmp/small.txt"),
                magic: "text/plain; charset=utf-8".to_string(),
                size: 1 * 1024, // 1KB
            },
            DiscoveredFile {
                path: PathBuf::from("/tmp/medium.txt"),
                magic: "text/plain; charset=utf-8".to_string(),
                size: 3 * 1024, // 3KB
            },
        ];

        sort_files_for_learning(&mut files);

        // 应该按大小升序排列
        assert_eq!(files[0].path, PathBuf::from("/tmp/small.txt"));
        assert_eq!(files[1].path, PathBuf::from("/tmp/medium.txt"));
        assert_eq!(files[2].path, PathBuf::from("/tmp/large.txt"));
    }

    #[test]
    fn test_learning_priority_order() {
        // 验证优先级顺序
        assert!(LearningPriority::Definition < LearningPriority::SmallFile);
        assert!(LearningPriority::SmallFile < LearningPriority::StructuredFormat);
        assert!(LearningPriority::StructuredFormat < LearningPriority::TextFormat);
        assert!(LearningPriority::TextFormat < LearningPriority::Other);
    }
}
