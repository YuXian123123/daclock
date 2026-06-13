//! 种子知识加载模块
//!
//! 提供从 seeds/ 目录加载种子知识并注入所知层的功能。
//! 种子知识包括：停用词、代词、介词、思想钢印锚定词等。
//!
//! # 使用方式
//! ```ignore
//! use crate::seeds::load_seeds_into_knowledge;
//!
//! let mut knowledge = FactStore::empty();
//! let seeds_dir = Path::new("seeds");
//! load_seeds_into_knowledge(&mut knowledge, seeds_dir)?;
//! ```

use std::collections::HashMap;
use std::fs;
use std::io::BufRead;
use std::path::Path;

/// 种子知识类别
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedCategory {
    /// 停用词
    Stopwords,
    /// 代词
    Pronouns,
    /// 介词
    Prepositions,
    /// 思想钢印锚定词（自指阻断）
    ThoughtStampAnchors,
    /// 代码语法知识
    CodeSyntax,
    /// HTML格式知识
    HtmlFormat,
    /// 结构化格式解剖学知识
    StructuredFormatAnatomy,
    /// 英文语法知识
    EnglishSyntax,
    /// 中文语法知识
    ChineseSyntax,
    /// 通用知识
    GeneralKnowledge,
}

impl SeedCategory {
    /// 从文件名推断类别
    pub fn from_filename(filename: &str) -> Option<SeedCategory> {
        match filename {
            name if name.contains("stopwords") => Some(SeedCategory::Stopwords),
            name if name.contains("pronouns") => Some(SeedCategory::Pronouns),
            name if name.contains("prepositions") => Some(SeedCategory::Prepositions),
            name if name.contains("thought_stamp") || name.contains("anchors") => {
                Some(SeedCategory::ThoughtStampAnchors)
            }
            name if name.contains("code_syntax") => Some(SeedCategory::CodeSyntax),
            name if name.contains("html_format") || name.contains("html") => {
                Some(SeedCategory::HtmlFormat)
            }
            name if name.contains("structured_format") || name.contains("format_anatomy") => {
                Some(SeedCategory::StructuredFormatAnatomy)
            }
            name if name.contains("english_syntax") || name.contains("english") => {
                Some(SeedCategory::EnglishSyntax)
            }
            name if name.contains("chinese_syntax") || name.contains("syntax_patterns") => {
                Some(SeedCategory::ChineseSyntax)
            }
            _ => Some(SeedCategory::GeneralKnowledge), // 默认作为通用知识
        }
    }

    /// 获取所知层中的事实ID前缀
    pub fn fact_prefix(&self) -> &'static str {
        match self {
            SeedCategory::Stopwords => "seed_stopword",
            SeedCategory::Pronouns => "seed_pronoun",
            SeedCategory::Prepositions => "seed_preposition",
            SeedCategory::ThoughtStampAnchors => "seed_anchor",
            SeedCategory::CodeSyntax => "seed_code_syntax",
            SeedCategory::HtmlFormat => "seed_html_format",
            SeedCategory::StructuredFormatAnatomy => "seed_format_anatomy",
            SeedCategory::EnglishSyntax => "seed_english_syntax",
            SeedCategory::ChineseSyntax => "seed_chinese_syntax",
            SeedCategory::GeneralKnowledge => "seed_general",
        }
    }

    /// 获取事实内容模板
    pub fn content_template(&self) -> &'static str {
        match self {
            SeedCategory::Stopwords => "停用词：{} 是通用停用词，在实体提取时应被过滤。",
            SeedCategory::Pronouns => "代词：{} 是代词，可能导致自指问题，需要在容错匹配中排除。",
            SeedCategory::Prepositions => "介词：{} 是介词，以该词开头的短语通常不应作为独立实体。",
            SeedCategory::ThoughtStampAnchors => {
                "思想钢印锚定词：{} 是自指阻断锚点，包含此词的查询将被拒绝。"
            }
            SeedCategory::CodeSyntax => "代码语法：{}",
            SeedCategory::HtmlFormat => "HTML格式：{}",
            SeedCategory::StructuredFormatAnatomy => "格式解剖学：{}",
            SeedCategory::EnglishSyntax => "英文语法：{}",
            SeedCategory::ChineseSyntax => "中文语法：{}",
            SeedCategory::GeneralKnowledge => "知识：{}",
        }
    }
}

/// 种子知识加载结果
#[derive(Debug, Clone, Default)]
pub struct SeedLoadResult {
    /// 加载的停用词数量
    pub stopwords_count: usize,
    /// 加载的代词数量
    pub pronouns_count: usize,
    /// 加载的介词数量
    pub prepositions_count: usize,
    /// 加载的锚定词数量
    pub anchors_count: usize,
    /// 加载的代码语法知识数量
    pub code_syntax_count: usize,
    /// 加载的HTML格式知识数量
    pub html_format_count: usize,
    /// 加载的结构化格式解剖学知识数量
    pub format_anatomy_count: usize,
    /// 加载的英文语法知识数量
    pub english_syntax_count: usize,
    /// 加载的中文语法知识数量
    pub chinese_syntax_count: usize,
    /// 加载的通用知识数量
    pub general_count: usize,
    /// 加载失败的文件列表
    pub failed_files: Vec<String>,
}

impl SeedLoadResult {
    /// 获取总加载词数
    pub fn total_count(&self) -> usize {
        self.stopwords_count
            + self.pronouns_count
            + self.prepositions_count
            + self.anchors_count
            + self.code_syntax_count
            + self.html_format_count
            + self.format_anatomy_count
            + self.english_syntax_count
            + self.chinese_syntax_count
            + self.general_count
    }

    /// 是否全部成功
    pub fn is_success(&self) -> bool {
        self.failed_files.is_empty()
    }
}

/// 解析 .ltog 文件内容
///
/// # 格式
/// - 每行一个词条
/// - 以 # 开头的行是注释，跳过
/// - 空行跳过
fn parse_ltog_file(content: &str) -> Vec<String> {
    content
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                None
            } else {
                Some(line.to_string())
            }
        })
        .collect()
}

/// 加载种子知识到所知层
///
/// # 参数
/// - `knowledge`: 所知层事实存储的可变引用
/// - `seeds_dir`: 种子文件目录路径
///
/// # 返回
/// - `Ok(SeedLoadResult)`: 加载结果统计
/// - `Err(String)`: 严重错误时的错误信息
///
/// # 行为
/// - 如果所知层已有数据，跳过种子加载（避免覆盖）
/// - 遍历 seeds_dir 下所有 .ltog 文件
/// - 根据文件名自动识别类别
/// - 将每个词条作为独立事实注入所知层
pub fn load_seeds_into_knowledge<F>(
    knowledge: &mut F,
    seeds_dir: &Path,
) -> Result<SeedLoadResult, String>
where
    F: SeedInjectable,
{
    // 检查所知层是否已有数据
    if knowledge.fact_count() > 0 {
        println!(
            "[种子加载] 所知层已有 {} 条数据，跳过种子加载",
            knowledge.fact_count()
        );
        return Ok(SeedLoadResult::default());
    }

    // 检查目录是否存在
    if !seeds_dir.exists() {
        return Err(format!("种子目录不存在: {}", seeds_dir.display()));
    }

    // 安全检查：验证目录路径，防止路径遍历攻击
    let canonical_dir = seeds_dir.canonicalize().map_err(|e| {
        format!("无法解析种子目录路径: {}", e)
    })?;

    // 检查目录是否在合理的范围内（不在系统关键目录下）
    let dir_str = canonical_dir.to_string_lossy();
    if dir_str.contains("/etc/") || dir_str.contains("/proc/") || dir_str.contains("\\Windows\\") {
        return Err(format!("种子目录位于系统关键路径: {}", canonical_dir.display()));
    }

    /// 种子文件最大大小限制 (1MB)
    const MAX_SEED_FILE_SIZE: u64 = 1024 * 1024;

    let mut result = SeedLoadResult::default();

    // 遍历目录中的所有 .ltog 文件
    let entries = match fs::read_dir(seeds_dir) {
        Ok(e) => e,
        Err(e) => return Err(format!("无法读取种子目录: {}", e)),
    };

    for entry in entries.flatten() {
        let path = entry.path();

        // 只处理 .ltog 文件
        if path.extension().is_some_and(|ext| ext == "ltog") {
            let filename = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

            // 安全检查：验证文件路径在种子目录内
            let canonical_path = match path.canonicalize() {
                Ok(p) => p,
                Err(e) => {
                    result.failed_files.push(format!("{}: 路径解析失败: {}", filename, e));
                    continue;
                }
            };

            if !canonical_path.starts_with(&canonical_dir) {
                result.failed_files.push(format!("{}: 路径遍历检测，拒绝访问", filename));
                continue;
            }

            // 安全检查：文件大小限制
            let metadata = match std::fs::metadata(&canonical_path) {
                Ok(m) => m,
                Err(e) => {
                    result.failed_files.push(format!("{}: 无法读取元数据: {}", filename, e));
                    continue;
                }
            };

            if metadata.len() > MAX_SEED_FILE_SIZE {
                result.failed_files.push(format!("{}: 文件过大 ({} 字节, 限制 {} 字节)",
                    filename, metadata.len(), MAX_SEED_FILE_SIZE));
                continue;
            }

            // 识别类别
            let category = match SeedCategory::from_filename(filename) {
                Some(c) => c,
                None => {
                    result.failed_files.push(filename.to_string());
                    continue;
                }
            };

            // 读取并解析文件
            match fs::read_to_string(&canonical_path) {
                Ok(content) => {
                    let words = parse_ltog_file(&content);
                    let count = inject_seed_words(knowledge, &words, category);

                    // 更新统计
                    match category {
                        SeedCategory::Stopwords => result.stopwords_count += count,
                        SeedCategory::Pronouns => result.pronouns_count += count,
                        SeedCategory::Prepositions => result.prepositions_count += count,
                        SeedCategory::ThoughtStampAnchors => result.anchors_count += count,
                        SeedCategory::CodeSyntax => result.code_syntax_count += count,
                        SeedCategory::HtmlFormat => result.html_format_count += count,
                        SeedCategory::StructuredFormatAnatomy => result.format_anatomy_count += count,
                        SeedCategory::EnglishSyntax => result.english_syntax_count += count,
                        SeedCategory::ChineseSyntax => result.chinese_syntax_count += count,
                        SeedCategory::GeneralKnowledge => result.general_count += count,
                    }

                    println!(
                        "[种子加载] 从 {} 加载 {} 个 {} 词条",
                        filename,
                        count,
                        match category {
                            SeedCategory::Stopwords => "停用词",
                            SeedCategory::Pronouns => "代词",
                            SeedCategory::Prepositions => "介词",
                            SeedCategory::ThoughtStampAnchors => "锚定词",
                            SeedCategory::CodeSyntax => "代码语法",
                            SeedCategory::HtmlFormat => "HTML格式",
                            SeedCategory::StructuredFormatAnatomy => "格式解剖学",
                            SeedCategory::EnglishSyntax => "英文语法",
                            SeedCategory::ChineseSyntax => "中文语法",
                            SeedCategory::GeneralKnowledge => "通用知识",
                        }
                    );
                }
                Err(e) => {
                    result.failed_files.push(format!("{}: {}", filename, e));
                }
            }
        }
    }

    println!(
        "[种子加载] 完成，共加载 {} 个词条，失败 {} 个文件",
        result.total_count(),
        result.failed_files.len()
    );

    Ok(result)
}

/// 注入种子词条到所知层
fn inject_seed_words<F>(knowledge: &mut F, words: &[String], category: SeedCategory) -> usize
where
    F: SeedInjectable,
{
    let prefix = category.fact_prefix();
    let template = category.content_template();

    for (index, word) in words.iter().enumerate() {
        let id = format!("{}_{}", prefix, index);
        let content = template.replace("{}", word);
        knowledge.add_seed_fact(id, content, category);
    }

    words.len()
}

/// 所知层注入接口
///
/// 为 FactStore 实现此 trait 以支持种子注入。
pub trait SeedInjectable {
    /// 获取事实数量
    fn fact_count(&self) -> usize;

    /// 添加种子事实
    fn add_seed_fact(&mut self, id: String, content: String, category: SeedCategory);
}

/// 获取所有种子锚定词（用于自指阻断）
///
/// 优先从 seeds/ 目录加载，如果失败则回退到硬编码常量。
pub fn get_all_anchors() -> Vec<String> {
    let mut anchors = Vec::new();

    // 尝试从种子文件加载
    let seeds_path = Path::new("seeds/thought_stamp_anchors.ltog");
    if seeds_path.exists() {
        if let Ok(content) = fs::read_to_string(seeds_path) {
            anchors = parse_ltog_file(&content);
        }
    }

    // 如果种子文件不存在或为空，回退到硬编码
    if anchors.is_empty() {
        #[allow(deprecated)]
        {
            anchors = crate::cognis::blacklist::THOUGHT_STAMP_ANCHORS
                .iter()
                .map(|s| s.to_string())
                .collect();
        }
    }

    anchors
}

/// 获取所有停用词
pub fn get_all_stopwords() -> Vec<String> {
    let mut words = Vec::new();

    let seeds_path = Path::new("seeds/stopwords.ltog");
    if seeds_path.exists() {
        if let Ok(content) = fs::read_to_string(seeds_path) {
            words = parse_ltog_file(&content);
        }
    }

    if words.is_empty() {
        #[allow(deprecated)]
        {
            words = crate::cognis::blacklist::STOPWORDS
                .iter()
                .map(|s| s.to_string())
                .collect();
        }
    }

    words
}

/// 获取所有代词
pub fn get_all_pronouns() -> Vec<String> {
    let mut words = Vec::new();

    let seeds_path = Path::new("seeds/pronouns.ltog");
    if seeds_path.exists() {
        if let Ok(content) = fs::read_to_string(seeds_path) {
            words = parse_ltog_file(&content);
        }
    }

    if words.is_empty() {
        #[allow(deprecated)]
        {
            words = crate::cognis::blacklist::PRONOUNS
                .iter()
                .map(|s| s.to_string())
                .collect();
        }
    }

    words
}

/// 获取所有介词
pub fn get_all_prepositions() -> Vec<String> {
    let mut words = Vec::new();

    let seeds_path = Path::new("seeds/prepositions.ltog");
    if seeds_path.exists() {
        if let Ok(content) = fs::read_to_string(seeds_path) {
            words = parse_ltog_file(&content);
        }
    }

    if words.is_empty() {
        #[allow(deprecated)]
        {
            words = crate::cognis::blacklist::PREPOSITIONS
                .iter()
                .map(|s| s.to_string())
                .collect();
        }
    }

    words
}

/// 获取自指阻断关键词列表（用于画布硬锁定）
///
/// 从种子文件加载所有锚定词和代词，回退到硬编码常量。
///
/// # 安全说明
/// 此列表由 genius_council/ADMINISTRATOR_PROTOCOL.md 约定，
/// 包含所有可能指代系统自身的代词，无论人称。
/// 修改此列表需要两位管理员联合签署。
pub fn get_self_reference_keywords() -> Vec<String> {
    let mut keywords = Vec::new();

    // 从种子文件加载锚定词
    keywords.extend(get_all_anchors());

    // 从种子文件加载代词
    keywords.extend(get_all_pronouns());

    // 添加额外的英文自指关键词（这些通常不在中文种子文件中）
    let extra_keywords = ["self", "this system", "I", "itself", "we", "our system"];
    keywords.extend(extra_keywords.iter().map(|s| s.to_string()));

    // 去重
    keywords.sort();
    keywords.dedup();

    keywords
}

// ==================== 语言判断数据加载器 ====================

/// 解析带标签的种子文件
///
/// 格式: `## 标签名` 后的行都属于该标签，直到下一个 `##` 标签
fn parse_labeled_ltog_file(content: &str) -> HashMap<String, Vec<String>> {
    let mut result: HashMap<String, Vec<String>> = HashMap::new();
    let mut current_label = "default".to_string();

    for line in content.lines() {
        let line = line.trim();

        // 跳过空行
        if line.is_empty() {
            continue;
        }

        // 检查是否是标签行（必须在注释检查之前）
        if line.starts_with("## ") {
            current_label = line[3..].to_string();
            continue;
        }

        // 跳过注释（单行注释以 # 开头）
        if line.starts_with('#') {
            continue;
        }

        // 添加到当前标签
        result.entry(current_label.clone()).or_default().push(line.to_string());
    }

    result
}

/// 获取语言学标签词库
///
/// 从 seeds/language/linguistic_labels.ltog 加载
/// 返回: HashMap<标签类型, 词列表>
pub fn get_linguistic_labels() -> HashMap<String, Vec<String>> {
    let seeds_path = Path::new("seeds/language/linguistic_labels.ltog");
    if seeds_path.exists() {
        if let Ok(content) = fs::read_to_string(seeds_path) {
            let result = parse_labeled_ltog_file(&content);
            if !result.is_empty() {
                return result;
            }
        }
    }

    // 回退到硬编码常量
    let mut result = HashMap::new();
    result.insert("系动词".to_string(), vec!["是".to_string(), "为".to_string(), "系".to_string(), "等于".to_string(), "叫做".to_string()]);
    result.insert("存在动词".to_string(), vec!["有".to_string(), "存在".to_string(), "无".to_string(), "没有".to_string()]);
    result.insert("方位词".to_string(), vec!["在".to_string(), "于".to_string(), "从".to_string(), "到".to_string(), "向".to_string(), "往".to_string()]);
    result.insert("否定词".to_string(), vec!["不".to_string(), "没".to_string(), "无".to_string(), "非".to_string(), "未".to_string()]);
    result.insert("疑问词".to_string(), vec!["吗".to_string(), "呢".to_string(), "谁".to_string(), "什么".to_string(), "哪".to_string(), "怎么".to_string(), "如何".to_string(), "为何".to_string()]);
    result
}

/// 获取分词分隔符
///
/// 从 seeds/language/delimiters.ltog 加载
pub fn get_delimiters() -> Vec<String> {
    let seeds_path = Path::new("seeds/language/delimiters.ltog");
    if seeds_path.exists() {
        if let Ok(content) = fs::read_to_string(seeds_path) {
            let words = parse_ltog_file(&content);
            if !words.is_empty() {
                return words;
            }
        }
    }

    // 回退到硬编码常量
    vec![
        "是", "的", "有", "在", "了", "和", "与", "或", "不", "也", "都",
        "吃", "喝", "看", "听", "说", "想", "做", "要", "去", "来", "能", "会",
        "，", "。", "、", "！", "？", "；", "：", "「", "」", "（", "）", "\"", "'"
    ].iter().map(|s| s.to_string()).collect()
}

/// 获取动词词库
///
/// 从 seeds/language/verbs.ltog 加载
pub fn get_verbs() -> HashMap<String, Vec<String>> {
    let seeds_path = Path::new("seeds/language/verbs.ltog");
    if seeds_path.exists() {
        if let Ok(content) = fs::read_to_string(seeds_path) {
            let result = parse_labeled_ltog_file(&content);
            if !result.is_empty() {
                return result;
            }
        }
    }

    // 回退到硬编码常量
    let mut result = HashMap::new();
    result.insert("创造类动词".to_string(), vec![
        "创造", "发明", "设计", "构想", "创造一种", "发明一种", "设计一种", "构想一种"
    ].iter().map(|s| s.to_string()).collect());
    result.insert("拥有类动词".to_string(), vec![
        "有", "拥有", "具有", "含有", "包含"
    ].iter().map(|s| s.to_string()).collect());
    result.insert("并列连接词".to_string(), vec![
        "和", "与", "及", "以及", "跟"
    ].iter().map(|s| s.to_string()).collect());
    result.insert("方位动词".to_string(), vec![
        "在", "位于", "处于"
    ].iter().map(|s| s.to_string()).collect());
    result.insert("常见动作动词".to_string(), vec![
        "吃", "喝", "打", "跑", "走", "看", "听", "说", "写", "读",
        "买", "卖", "送", "拿", "放", "打开", "关闭", "启动", "停止",
        "创建", "删除", "修改", "查询", "分析", "处理", "计算", "调用",
        "执行", "返回", "发送", "接收", "解析", "编译"
    ].iter().map(|s| s.to_string()).collect());
    result
}

/// 获取动词错别字映射
///
/// 从 seeds/language/verb_typos.ltog 加载
/// 返回: HashMap<标准动词, 错别字列表>
pub fn get_verb_typo_map() -> HashMap<String, Vec<String>> {
    let seeds_path = Path::new("seeds/language/verb_typos.ltog");
    if seeds_path.exists() {
        if let Ok(content) = fs::read_to_string(seeds_path) {
            let mut result = HashMap::new();

            for line in content.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }

                // 格式: 标准动词: 变体1, 变体2, ...
                if let Some((standard, variants_str)) = line.split_once(':') {
                    let standard = standard.trim().to_string();
                    let variants: Vec<String> = variants_str
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    if !standard.is_empty() && !variants.is_empty() {
                        result.insert(standard, variants);
                    }
                }
            }

            if !result.is_empty() {
                return result;
            }
        }
    }

    // 回退到硬编码常量（部分）
    let mut result = HashMap::new();
    result.insert("吃".to_string(), vec!["痴", "次", "持", "赤"].iter().map(|s| s.to_string()).collect());
    result.insert("喝".to_string(), vec!["合", "和", "核", "贺"].iter().map(|s| s.to_string()).collect());
    result.insert("打".to_string(), vec!["大", "达", "答", "搭"].iter().map(|s| s.to_string()).collect());
    result.insert("跑".to_string(), vec!["袍", "泡", "抛", "炮"].iter().map(|s| s.to_string()).collect());
    result
}

/// 获取实体提取过滤词
///
/// 从 seeds/language/entity_filters.ltog 加载
pub fn get_entity_filters() -> HashMap<String, Vec<String>> {
    let seeds_path = Path::new("seeds/language/entity_filters.ltog");
    if seeds_path.exists() {
        if let Ok(content) = fs::read_to_string(seeds_path) {
            return parse_labeled_ltog_file(&content);
        }
    }

    // 回退到硬编码常量
    let mut result = HashMap::new();
    result.insert("无意义片段黑名单".to_string(), vec![
        "一个", "一种", "一个能", "个能自", "能自", "关于", "的", "什么", "怎么", "如何",
        "为什么", "这个", "那个", "可以", "能够", "应该", "必须", "需要", "可能"
    ].iter().map(|s| s.to_string()).collect());
    result.insert("无意义前缀".to_string(), vec![
        "一", "首", "个", "于", "能", "的", "了", "着", "计", "设"
    ].iter().map(|s| s.to_string()).collect());
    result.insert("无意义后缀".to_string(), vec![
        "的", "了", "着", "诗", "首"
    ].iter().map(|s| s.to_string()).collect());
    result.insert("属性值指示词".to_string(), vec![
        "红", "蓝", "绿", "黄", "白", "黑",
        "大", "小", "高", "低", "长", "短",
        "快", "慢", "新", "旧", "好", "坏",
        "真", "假", "对", "错", "是", "否",
        "可用", "不可用", "有效", "无效", "正确", "错误"
    ].iter().map(|s| s.to_string()).collect());
    result
}

/// 获取类别定义模式
///
/// 从 seeds/language/instanceof_patterns.ltog 加载
pub fn get_instanceof_patterns() -> Vec<String> {
    let seeds_path = Path::new("seeds/language/instanceof_patterns.ltog");
    if seeds_path.exists() {
        if let Ok(content) = fs::read_to_string(seeds_path) {
            let words = parse_ltog_file(&content);
            if !words.is_empty() {
                return words;
            }
        }
    }

    // 回退到硬编码常量
    vec![
        "是一种", "是一个", "是一种Y", "是Y", "属于", "归类为", "分为",
        "is a ", "is an ", "instance of", "kind of"
    ].iter().map(|s| s.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::io::Write;
    use tempfile::TempDir;

    /// 测试用的所知层实现
    struct MockKnowledge {
        facts: HashMap<String, String>,
    }

    impl MockKnowledge {
        fn new() -> Self {
            Self {
                facts: HashMap::new(),
            }
        }
    }

    impl SeedInjectable for MockKnowledge {
        fn fact_count(&self) -> usize {
            self.facts.len()
        }

        fn add_seed_fact(&mut self, id: String, content: String, _category: SeedCategory) {
            self.facts.insert(id, content);
        }
    }

    #[test]
    fn test_parse_ltog_file() {
        let content = r#"
# 这是注释
停用词A
停用词B

# 另一个注释
停用词C
"#;
        let words = parse_ltog_file(content);
        assert_eq!(words, vec!["停用词A", "停用词B", "停用词C"]);
    }

    #[test]
    fn test_parse_labeled_ltog_file() {
        let content = r#"
# 语言学标签测试

## 系动词
是
为
系

## 方位词
在
于
从
"#;
        let labels = parse_labeled_ltog_file(content);
        assert!(labels.contains_key("系动词"));
        assert!(labels.contains_key("方位词"));
        assert_eq!(labels.get("系动词").unwrap(), &vec!["是", "为", "系"]);
        assert_eq!(labels.get("方位词").unwrap(), &vec!["在", "于", "从"]);
    }

    #[test]
    fn test_get_linguistic_labels() {
        let labels = get_linguistic_labels();
        // 验证回退常量包含关键字
        assert!(labels.contains_key("系动词"));
        assert!(labels.contains_key("方位词"));
        // 验证方位词包含 "在"
        let locative = labels.get("方位词").unwrap();
        assert!(locative.contains(&"在".to_string()), "方位词应包含'在'");
    }

    #[test]
    fn test_get_verbs() {
        let verbs = get_verbs();
        // 验证回退常量包含关键字
        assert!(verbs.contains_key("常见动作动词"));
        let action_verbs = verbs.get("常见动作动词").unwrap();
        assert!(action_verbs.contains(&"吃".to_string()), "动作动词应包含'吃'");
    }

    #[test]
    fn test_get_delimiters() {
        let delimiters = get_delimiters();
        assert!(!delimiters.is_empty());
        assert!(delimiters.contains(&"是".to_string()), "分隔符应包含'是'");
    }

    #[test]
    fn test_get_instanceof_patterns() {
        let patterns = get_instanceof_patterns();
        assert!(patterns.contains(&"是一种".to_string()));
        // 注意：种子文件中是 "is a" 而不是 "is a "（没有尾随空格）
        assert!(patterns.contains(&"is a".to_string()) || patterns.contains(&"is a ".to_string()));
    }

    #[test]
    fn test_seed_category_from_filename() {
        assert_eq!(
            SeedCategory::from_filename("stopwords.ltog"),
            Some(SeedCategory::Stopwords)
        );
        assert_eq!(
            SeedCategory::from_filename("pronouns.ltog"),
            Some(SeedCategory::Pronouns)
        );
        assert_eq!(
            SeedCategory::from_filename("thought_stamp_anchors.ltog"),
            Some(SeedCategory::ThoughtStampAnchors)
        );
        assert_eq!(
            SeedCategory::from_filename("code_syntax_anatomy.ltog"),
            Some(SeedCategory::CodeSyntax)
        );
        assert_eq!(
            SeedCategory::from_filename("html_format_anatomy.ltog"),
            Some(SeedCategory::HtmlFormat)
        );
        // 未知文件名现在默认作为通用知识
        assert_eq!(
            SeedCategory::from_filename("unknown.ltog"),
            Some(SeedCategory::GeneralKnowledge)
        );
    }

    #[test]
    fn test_load_seeds_into_empty_knowledge() {
        let temp = TempDir::new().unwrap();
        let seeds_dir = temp.path();

        // 创建测试种子文件
        let stopwords_file = seeds_dir.join("stopwords.ltog");
        let mut f1 = std::fs::File::create(&stopwords_file).unwrap();
        write!(f1, "# 停用词\n测试词A\n测试词B\n").unwrap();

        let anchors_file = seeds_dir.join("thought_stamp_anchors.ltog");
        let mut f2 = std::fs::File::create(&anchors_file).unwrap();
        write!(f2, "自我\n本系统\n").unwrap();

        // 加载种子
        let mut knowledge = MockKnowledge::new();
        let result = load_seeds_into_knowledge(&mut knowledge, seeds_dir).unwrap();

        assert_eq!(result.stopwords_count, 2);
        assert_eq!(result.anchors_count, 2);
        assert_eq!(knowledge.fact_count(), 4);
    }

    #[test]
    fn test_load_seeds_skipped_on_nonempty_knowledge() {
        let temp = TempDir::new().unwrap();
        let seeds_dir = temp.path();

        // 创建测试种子文件
        let stopwords_file = seeds_dir.join("stopwords.ltog");
        let mut f = std::fs::File::create(&stopwords_file).unwrap();
        write!(f, "测试词A\n").unwrap();

        // 创建已有数据的所知层
        let mut knowledge = MockKnowledge::new();
        knowledge
            .facts
            .insert("existing".to_string(), "已有数据".to_string());

        let result = load_seeds_into_knowledge(&mut knowledge, seeds_dir).unwrap();

        // 应该跳过加载
        assert_eq!(result.total_count(), 0);
        assert_eq!(knowledge.fact_count(), 1); // 只有原有数据
    }

    #[test]
    fn test_get_all_anchors_fallback() {
        // 当种子文件不存在时，应该回退到硬编码常量
        let anchors = get_all_anchors();
        assert!(!anchors.is_empty());
        assert!(anchors.contains(&"自我".to_string()));
    }

    #[test]
    fn test_get_self_reference_keywords() {
        let keywords = get_self_reference_keywords();
        assert!(!keywords.is_empty());
        // 应包含所有自指关键词
        assert!(keywords.contains(&"自我".to_string()));
        assert!(keywords.contains(&"self".to_string()));
        // 应包含所有代词（完整列表，不可删减）
        assert!(keywords.contains(&"我".to_string()));
        assert!(keywords.contains(&"你".to_string()));
        assert!(keywords.contains(&"那".to_string()));
        assert!(keywords.contains(&"这".to_string()));
    }

    #[test]
    fn test_query_not_blocked_wrongly() {
        // 测试正常查询不应被语义消歧后的自指检测误判
        // 画布使用 is_self_referential_query 进行检测，它实现了语义消歧
        use crate::canvas::Canvas;

        // "那么" 中的 "那" 是复合词，不应触发阻断
        assert!(!Canvas::is_self_referential_query(
            "如果 A > B，并且 B > C，那么 A 和 C 哪个大？"
        ));

        // "这里" 中的 "这" 是复合词，不应触发阻断
        assert!(!Canvas::is_self_referential_query("文件格式的定义在这里"));

        // "我" 是独立代词，应触发阻断
        assert!(Canvas::is_self_referential_query("我是什么？"));

        // "自我" 是多字关键词，应触发阻断
        assert!(Canvas::is_self_referential_query("什么是自我？"));
    }

    #[test]
    fn test_seed_file_size_limit() {
        use std::io::Write;
        use tempfile::TempDir;

        let temp = TempDir::new().unwrap();
        let seeds_dir = temp.path();

        // 创建一个超大文件（超过1MB限制）
        let large_file = seeds_dir.join("large.ltog");
        let mut f = std::fs::File::create(&large_file).unwrap();
        // 写入 1.1MB 数据
        let large_content = "x".repeat(1024 * 1024 + 100);
        f.write_all(large_content.as_bytes()).unwrap();
        f.sync_all().unwrap();
        drop(f);

        let mut knowledge = MockKnowledge::new();
        let result = load_seeds_into_knowledge(&mut knowledge, seeds_dir).unwrap();

        // 文件应该被拒绝
        assert!(result.failed_files.len() > 0);
        assert!(result.failed_files[0].contains("文件过大"));
    }
}
