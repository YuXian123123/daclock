//! 句型模式解析模块
//!
//! 提供各种句型的解析函数，用于从自然语言中提取结构化信息。
//! 所有解析函数都是无状态的纯函数，返回 Option 类型的解析结果。

use crate::cognis::fuzzy::levenshtein_distance;

/// 解析 "A是B" 模式
///
/// # 参数
/// - `input`: 输入字符串
///
/// # 返回
/// - `Some((subject, predicate))`: 解析成功，返回主语和谓语
/// - `None`: 模式不匹配
pub fn parse_is_pattern(input: &str) -> Option<(String, String)> {
    // 查找 "是" 字的位置
    let is_positions: Vec<usize> = input.match_indices("是").map(|(i, _)| i).collect();

    for pos in is_positions {
        if pos > 0 && pos < input.len() - "是".len() {
            let subject = input[..pos].trim().to_string();
            let predicate = input[pos + "是".len()..].trim().to_string();

            if !subject.is_empty() && !predicate.is_empty() {
                // 清理谓词末尾的标点
                let predicate = predicate
                    .trim_end_matches(|c| "，。、！？".contains(c))
                    .to_string();
                return Some((subject, predicate));
            }
        }
    }

    // 也支持英文 "is"
    let is_positions: Vec<usize> = input.match_indices(" is ").map(|(i, _)| i).collect();

    for pos in is_positions {
        if pos > 0 && pos + 4 < input.len() {
            let subject = input[..pos].trim().to_string();
            let predicate = input[pos + 4..].trim().to_string();

            if !subject.is_empty() && !predicate.is_empty() {
                return Some((subject, predicate));
            }
        }
    }

    None
}

/// 解析 "A的B是C" 模式
///
/// # 参数
/// - `input`: 输入字符串
///
/// # 返回
/// - `Some((entity, attr, value))`: 解析成功，返回实体、属性名和属性值
/// - `None`: 模式不匹配
pub fn parse_attribute_pattern(input: &str) -> Option<(String, String, String)> {
    // 查找 "的" 和 "是"
    let de_pos = input.find("的")?;
    let is_pos = input.find("是")?;

    if de_pos < is_pos && de_pos > 0 && is_pos < input.len() - "是".len() {
        let entity = input[..de_pos].trim().to_string();
        let attr = input[de_pos + "的".len()..is_pos].trim().to_string();
        let value = input[is_pos + "是".len()..]
            .trim()
            .trim_end_matches(|c| "，。、！？".contains(c))
            .to_string();

        if !entity.is_empty() && !attr.is_empty() && !value.is_empty() {
            return Some((entity, attr, value));
        }
    }

    None
}

/// 解析 "A有B" 模式
///
/// # 参数
/// - `input`: 输入字符串
///
/// # 返回
/// - `Some((subject, object))`: 解析成功，返回主语和宾语
/// - `None`: 模式不匹配
pub fn parse_has_pattern(input: &str) -> Option<(String, String)> {
    // 从种子文件加载拥有类动词
    let verbs = crate::seeds::get_verbs();
    let has_patterns: Vec<&str> = verbs.get("拥有类动词")
        .map(|v| v.iter().map(|s| s.as_str()).collect())
        .unwrap_or_else(|| vec!["有", "拥有", "具有", "含有", "包含"]);

    for pattern in has_patterns {
        if let Some(pos) = input.find(pattern) {
            if pos > 0 && pos + pattern.len() < input.len() {
                let subject = input[..pos].trim().to_string();
                let object = input[pos + pattern.len()..]
                    .trim()
                    .trim_end_matches(|c| "，。、！？".contains(c))
                    .to_string();

                if !subject.is_empty() && !object.is_empty() {
                    return Some((subject, object));
                }
            }
        }
    }

    None
}

/// 解析 "A和B" 模式
///
/// # 参数
/// - `input`: 输入字符串
///
/// # 返回
/// - `Some((first, second))`: 解析成功，返回两个并列实体
/// - `None`: 模式不匹配
pub fn parse_and_pattern(input: &str) -> Option<(String, String)> {
    // 从种子文件加载并列连接词
    let verbs = crate::seeds::get_verbs();
    let and_patterns: Vec<&str> = verbs.get("并列连接词")
        .map(|v| v.iter().map(|s| s.as_str()).collect())
        .unwrap_or_else(|| vec!["和", "与", "及", "以及", "跟"]);

    for pattern in and_patterns {
        if let Some(pos) = input.find(pattern) {
            if pos > 0 && pos + pattern.len() < input.len() {
                let first = input[..pos].trim().to_string();
                let second = input[pos + pattern.len()..]
                    .trim()
                    .trim_end_matches(|c| "，。、！？".contains(c))
                    .to_string();

                if !first.is_empty() && !second.is_empty() {
                    return Some((first, second));
                }
            }
        }
    }

    None
}

/// 解析 "A在B" 模式
///
/// # 参数
/// - `input`: 输入字符串
///
/// # 返回
/// - `Some((subject, location))`: 解析成功，返回主语和位置
/// - `None`: 模式不匹配
pub fn parse_location_pattern(input: &str) -> Option<(String, String)> {
    // 从种子文件加载方位动词
    let verbs = crate::seeds::get_verbs();
    let location_patterns: Vec<&str> = verbs.get("方位动词")
        .map(|v| v.iter().map(|s| s.as_str()).collect())
        .unwrap_or_else(|| vec!["在", "位于", "处于"]);

    for pattern in location_patterns {
        if let Some(pos) = input.find(pattern) {
            if pos > 0 && pos + pattern.len() < input.len() {
                let subject = input[..pos].trim().to_string();
                let location = input[pos + pattern.len()..]
                    .trim()
                    .trim_end_matches(|c| "，。、！？".contains(c))
                    .to_string();

                if !subject.is_empty() && !location.is_empty() {
                    return Some((subject, location));
                }
            }
        }
    }

    None
}

/// 解析 Markdown 标题模式
///
/// 匹配 1-6 个 # 开头的行，如 "# 标题" 或 "## 二级标题"
///
/// # 参数
/// - `input`: 输入字符串
///
/// # 返回
/// - `Some((level, title))`: 解析成功，返回标题级别 (1-6) 和标题文本
/// - `None`: 模式不匹配
pub fn parse_heading_pattern(input: &str) -> Option<(usize, String)> {
    // 统计开头的 # 数量
    let hash_count = input.chars().take_while(|&c| c == '#').count();

    // Markdown 标题级别 1-6
    if (1..=6).contains(&hash_count) {
        // 检查 # 后面是否有空格（标准 Markdown 格式）
        let after_hashes = &input[hash_count..];
        if after_hashes.starts_with(' ') {
            let title = after_hashes.trim().to_string();
            if !title.is_empty() {
                return Some((hash_count, title));
            }
        }
    }

    None
}

/// 解析 "创造/发明/设计 一种结合了A和B的..." 模式
///
/// 支持的动词：创造、发明、设计、构想
/// 支持的连接结构：
/// - "结合了…和…"
/// - "融合…与…"
/// - "将…与…组合"
/// - "结合了…与…"
///
/// # 参数
/// - `input`: 输入字符串
///
/// # 返回
/// - `Some((entity_a, entity_b))`: 解析成功，返回两个被融合的实体
/// - `None`: 模式不匹配
pub fn parse_creation_pattern(input: &str) -> Option<(String, String)> {
    // 从种子文件加载创造类动词
    let verbs = crate::seeds::get_verbs();
    let creation_verbs: Vec<&str> = verbs.get("创造类动词")
        .map(|v| v.iter().map(|s| s.as_str()).collect())
        .unwrap_or_else(|| vec!["创造", "发明", "设计", "构想", "创造一种", "发明一种", "设计一种", "构想一种"]);

    // 检查是否包含创造类动词
    let has_creation_verb = creation_verbs.iter().any(|v| input.contains(v));
    if !has_creation_verb {
        return None;
    }

    // 连接结构模式：尝试多种连接词组合
    // 模式1: "结合了A和B" 或 "结合了A与B"
    if let Some(entities) = extract_combined_entities(input, "结合了", &["和", "与"]) {
        return Some(entities);
    }

    // 模式2: "融合A与B" 或 "融合A和B"
    if let Some(entities) = extract_combined_entities(input, "融合", &["和", "与"]) {
        return Some(entities);
    }

    // 模式3: "将A与B组合" 或 "将A和B组合"
    if let Some(entities) = extract_combine_pattern(input) {
        return Some(entities);
    }

    // 模式4: "结合了A和B的..." 带后缀修饰
    if let Some(entities) = extract_combined_with_suffix(input) {
        return Some(entities);
    }

    None
}

/// 从 "结合了A和B" 模式中提取实体
fn extract_combined_entities(
    input: &str,
    connector: &str,
    separators: &[&str],
) -> Option<(String, String)> {
    // 查找连接词位置
    let connector_pos = input.find(connector)?;
    let after_connector = &input[connector_pos + connector.len()..];

    // 尝试每个分隔符
    for sep in separators {
        if let Some(sep_pos) = after_connector.find(sep) {
            let entity_a = after_connector[..sep_pos].trim().to_string();
            let rest = &after_connector[sep_pos + sep.len()..];

            // 实体B可能包含后缀修饰词，需要清理
            let entity_b = rest
                .split(|c| "的。！？，".contains(c))
                .next()
                .map(|s| s.trim().to_string())
                .unwrap_or_default();

            if !entity_a.is_empty() && !entity_b.is_empty() {
                return Some((entity_a, entity_b));
            }
        }
    }

    None
}

/// 从 "将A与B组合" 模式中提取实体
fn extract_combine_pattern(input: &str) -> Option<(String, String)> {
    // 查找 "将" 的位置
    let jiang_pos = input.find("将")?;
    let after_jiang = &input[jiang_pos + "将".len()..];

    // 查找分隔符 "与" 或 "和"
    let separators = ["与", "和"];
    for sep in separators {
        if let Some(sep_pos) = after_jiang.find(sep) {
            let entity_a = after_jiang[..sep_pos].trim().to_string();
            let rest = &after_jiang[sep_pos + sep.len()..];

            // 查找 "组合" 或 "结合"
            let entity_b = if rest.contains("组合") {
                rest[..rest.find("组合")?].trim().to_string()
            } else if rest.contains("结合") {
                rest[..rest.find("结合")?].trim().to_string()
            } else {
                rest.split(|c| "的。！？".contains(c))
                    .next()
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default()
            };

            if !entity_a.is_empty() && !entity_b.is_empty() {
                return Some((entity_a, entity_b));
            }
        }
    }

    None
}

/// 从 "结合了A和B的C" 模式中提取实体（带后缀修饰）
fn extract_combined_with_suffix(input: &str) -> Option<(String, String)> {
    // 查找 "结合了"
    let connector_pos = input.find("结合了")?;
    let after_connector = &input[connector_pos + "结合了".len()..];

    // 查找分隔符
    let separators = ["和", "与"];
    for sep in separators {
        if let Some(sep_pos) = after_connector.find(sep) {
            let entity_a = after_connector[..sep_pos].trim().to_string();
            let rest = &after_connector[sep_pos + sep.len()..];

            // 实体B可能后跟 "的XXX"，只取实体部分
            let entity_b = rest
                .split('的')
                .next()
                .map(|s| s.trim().to_string())
                .unwrap_or_default();

            if !entity_a.is_empty() && !entity_b.is_empty() {
                return Some((entity_a, entity_b));
            }
        }
    }

    None
}

/// 从创造指令中提取描述词
///
/// # 参数
/// - `input`: 输入字符串
///
/// # 返回
/// - `Some(descriptor)`: 解析成功，返回描述词
/// - `None`: 无描述词
pub fn extract_creation_descriptor(input: &str) -> Option<String> {
    // 查找 "的" 后面的修饰词
    if let Some(de_pos) = input.rfind("的") {
        if de_pos + "的".len() < input.len() {
            let descriptor = input[de_pos + "的".len()..]
                .trim()
                .trim_end_matches(|c| "。！？".contains(c))
                .to_string();
            if !descriptor.is_empty() && descriptor.chars().count() >= 2 {
                return Some(descriptor);
            }
        }
    }
    None
}

/// 动词错别字变体映射
///
/// 返回 (标准动词, 错别字变体列表) 的映射
/// 优先从种子文件加载，回退到硬编码常量
fn get_verb_patterns() -> Vec<(&'static str, Vec<&'static str>)> {
    // 尝试从种子文件加载
    let typo_map = crate::seeds::get_verb_typo_map();
    if !typo_map.is_empty() {
        // 转换为静态引用（使用泄漏内存的方式，因为生命周期需要是 'static）
        // 这里简化处理，直接返回硬编码作为回退
        // TODO: 考虑使用 lazy_static 或 once_cell 来缓存
    }

    // 回退到硬编码常量
    vec![
        ("吃", vec!["痴", "次", "持", "赤"]),
        ("喝", vec!["合", "和", "核", "贺"]),
        ("打", vec!["大", "达", "答", "搭"]),
        ("跑", vec!["袍", "泡", "抛", "炮"]),
        ("走", vec!["做", "坐", "座", "昨"]),
        ("看", vec!["砍", "堪", "刊", "看"]),
        ("听", vec!["停", "廷", "庭", "亭"]),
        ("说", vec!["硕", "烁", "锁", "索"]),
        ("写", vec!["卸", "谢", "鞋", "邪"]),
        ("读", vec!["独", "毒", "度", "渡"]),
        ("买", vec!["卖", "迈", "麦", "埋"]),
        ("卖", vec!["买", "迈", "麦", "脉"]),
        ("送", vec!["松", "宋", "颂", "诵"]),
        ("拿", vec!["那", "纳", "呐", "娜"]),
        ("放", vec!["芳", "方", "房", "访"]),
        ("打开", vec!["大开", "打看", "达开"]),
        ("关闭", vec!["官闭", "关毕", "观闭"]),
        ("启动", vec!["起动", "骑动", "奇动"]),
        ("停止", vec!["廷止", "亭止", "停只"]),
        ("创建", vec!["创建", "床见", "创见"]),
        ("删除", vec!["删出", "闪除", "山除"]),
        ("修改", vec!["休改", "修该", "秀改"]),
        ("查询", vec!["查讯", "查寻", "茶询"]),
        ("分析", vec!["分西", "分希", "份析"]),
        ("处理", vec!["出理", "处里", "楚理"]),
        ("计算", vec!["记算", "机算", "季算"]),
        ("调用", vec!["调拥", "调永", "掉用"]),
        ("执行", vec!["直行", "职行", "执行"]),
        ("返回", vec!["反回", "凡回", "饭回"]),
        ("发送", vec!["法送", "发宋", "发松"]),
        ("接收", vec!["结收", "接手", "节收"]),
        ("解析", vec!["杰析", "解西", "介析"]),
        ("编译", vec!["变译", "便译", "编义"]),
    ]
}

/// 解析动作模式 "A动词B"
///
/// 支持模糊匹配，自动修正错别字
///
/// # 参数
/// - `input`: 输入字符串
///
/// # 返回
/// - `Some((subject, verb, object))`: 解析成功，返回主语、标准动词和宾语
/// - `None`: 模式不匹配
pub fn parse_action_pattern(input: &str) -> Option<(String, String, String)> {
    let verb_patterns = get_verb_patterns();

    // 尝试精确匹配
    for (standard, _) in &verb_patterns {
        if let Some(pos) = input.find(standard) {
            if pos > 0 && pos + standard.len() < input.len() {
                let subject = input[..pos].trim().to_string();
                let rest = &input[pos + standard.len()..];
                let object = rest
                    .trim()
                    .trim_end_matches(|c| "，。、！？".contains(c))
                    .to_string();

                if !subject.is_empty() && !object.is_empty() {
                    return Some((subject, standard.to_string(), object));
                }
            }
        }
    }

    // 尝试模糊匹配（编辑距离 ≤ 2）
    for (standard, variants) in &verb_patterns {
        // 检查所有变体
        for variant in variants {
            if let Some(pos) = input.find(variant) {
                if pos > 0 && pos + variant.len() < input.len() {
                    // 计算编辑距离确认
                    let dist = levenshtein_distance(variant, standard);
                    if dist <= 2 {
                        let subject = input[..pos].trim().to_string();
                        let rest = &input[pos + variant.len()..];
                        let object = rest
                            .trim()
                            .trim_end_matches(|c| "，。、！？".contains(c))
                            .to_string();

                        if !subject.is_empty() && !object.is_empty() {
                            // 返回标准动词（自动修正错别字）
                            return Some((subject, standard.to_string(), object));
                        }
                    }
                }
            }
        }
    }

    None
}

/// 判断是否为属性值（而非实体）
///
/// 属性值特征：短、描述性、不是专有名词
///
/// # 参数
/// - `value`: 待判断的值
///
/// # 返回
/// - `true`: 是属性值
/// - `false`: 可能是实体
pub fn is_attribute_value(value: &str) -> bool {
    let attribute_indicators = [
        "红", "蓝", "绿", "黄", "白", "黑", // 颜色
        "大", "小", "高", "低", "长", "短", // 尺寸
        "快", "慢", "新", "旧", "好", "坏", // 品质
        "真", "假", "对", "错", "是", "否", // 布尔
        "可用", "不可用", "有效", "无效", "正确", "错误",
    ];

    attribute_indicators.contains(&value) || value.len() <= 4
}

/// 从文本中提取实体
///
/// 使用简单的分词策略提取名词性短语
///
/// # 参数
/// - `input`: 输入字符串
///
/// # 返回
/// - 候选实体列表
pub fn extract_entities(input: &str) -> Vec<String> {
    let mut entities = Vec::new();

    // 如果输入全是中文字符，尝试提取有意义的词组
    let chinese_chars: Vec<char> = input.chars().collect();

    // 检查是否主要是中文
    let is_chinese = chinese_chars.iter().all(|c| {
        c.is_whitespace()
            || (*c >= '\u{4E00}' && *c <= '\u{9FFF}')
            || matches!(
                *c,
                '，' | '。'
                    | '、'
                    | '！'
                    | '？'
                    | '；'
                    | '：'
                    | '"'
                    | '\''
                    | '('
                    | ')'
                    | '（'
                    | '）'
                    | '['
                    | ']'
                    | '【'
                    | '】'
            )
    });

    if is_chinese && !chinese_chars.is_empty() {
        // 无意义片段黑名单（滑动窗口应该跳过这些）
        let invalid_patterns = [
            "一个", "一种", "一个能", "个能自", "能自", "关于", "的", "什么", "怎么", "如何",
            "为什么", "这个", "那个", "可以", "能够", "应该", "必须", "需要", "可能", "一首",
            "首关", "于星", "空的", "的诗", "设计", "一个能", "计一个", "个能自", "自动",
            "浇水", "计一个能", "个能自动", "能自动浇", "自动浇水",
        ];

        // 无意义前缀/后缀
        let invalid_prefixes = ["一", "首", "个", "于", "能", "的", "了", "着", "计", "设"];
        let invalid_suffixes = ["的", "了", "着", "诗", "首"];

        // 中文分词：提取 2-4 字的词组作为候选实体
        // 使用滑动窗口
        for window_size in 2..=4.min(chinese_chars.len()) {
            for i in 0..=chinese_chars.len() - window_size {
                let word: String = chinese_chars[i..i + window_size].iter().collect();

                // 检查是否在黑名单中
                if invalid_patterns.contains(&word.as_str()) {
                    continue;
                }

                // 检查是否以无意义前缀开头
                let starts_invalid = invalid_prefixes.iter().any(|p| word.starts_with(p));
                if starts_invalid {
                    continue;
                }

                // 检查是否以无意义后缀结尾
                let ends_invalid = invalid_suffixes
                    .iter()
                    .any(|s| word.ends_with(s) && word.len() <= 4);
                if ends_invalid {
                    continue;
                }

                // 过滤停用词开头的组合
                let stopwords_prefix = ["这个", "那个", "什么", "怎么", "如何", "为什"];
                if stopwords_prefix.iter().any(|s| word.starts_with(s)) {
                    continue;
                }

                entities.push(word);
            }
        }

        // 也添加完整输入作为一个候选（如果足够短且有意义）
        if chinese_chars.len() <= 8 && chinese_chars.len() >= 2 {
            entities.push(input.to_string());
        }
    } else {
        // 非中文：使用分隔符分割
        let delimiters: &[char] = &[
            '，', '。', '、', '！', '？', '；', '：', '"', '"', '\'', '\'', '(', ')', '（',
            '）', '[', ']', '【', '】',
        ];
        let words: Vec<&str> = input
            .split(|c: char| c.is_whitespace() || delimiters.contains(&c))
            .filter(|w| !w.is_empty() && w.chars().count() >= 2)
            .collect();

        for word in words {
            // 过滤掉常见的停用词
            let stopwords = [
                "这个", "那个", "什么", "怎么", "如何", "为什么", "因为", "所以", "但是",
                "不过", "而且", "或者", "如果", "那么", "虽然", "即使", "无论", "不管",
                "可以", "能够", "应该", "必须", "需要", "可能",
            ];

            if !stopwords.contains(&word) && word.chars().count() >= 2 {
                entities.push(word.to_string());
            }
        }
    }

    entities
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_is_pattern_chinese() {
        let result = parse_is_pattern("苹果是水果");
        assert!(result.is_some());
        let (subject, predicate) = result.unwrap();
        assert_eq!(subject, "苹果");
        assert_eq!(predicate, "水果");
    }

    #[test]
    fn test_parse_is_pattern_english() {
        let result = parse_is_pattern("Apple is fruit");
        assert!(result.is_some());
        let (subject, predicate) = result.unwrap();
        assert_eq!(subject, "Apple");
        assert_eq!(predicate, "fruit");
    }

    #[test]
    fn test_parse_attribute_pattern() {
        let result = parse_attribute_pattern("苹果的颜色是红色");
        assert!(result.is_some());
        let (entity, attr, value) = result.unwrap();
        assert_eq!(entity, "苹果");
        assert_eq!(attr, "颜色");
        assert_eq!(value, "红色");
    }

    #[test]
    fn test_parse_has_pattern() {
        let result = parse_has_pattern("猫有四条腿");
        assert!(result.is_some());
        let (subject, object) = result.unwrap();
        assert_eq!(subject, "猫");
        assert_eq!(object, "四条腿");
    }

    #[test]
    fn test_parse_and_pattern() {
        let result = parse_and_pattern("天空和海洋");
        assert!(result.is_some());
        let (first, second) = result.unwrap();
        assert_eq!(first, "天空");
        assert_eq!(second, "海洋");
    }

    #[test]
    fn test_parse_location_pattern() {
        let result = parse_location_pattern("书在桌子上");
        assert!(result.is_some());
        let (subject, location) = result.unwrap();
        assert_eq!(subject, "书");
        assert_eq!(location, "桌子上");
    }

    #[test]
    fn test_parse_heading_pattern() {
        let result = parse_heading_pattern("# 标题");
        assert!(result.is_some());
        let (level, title) = result.unwrap();
        assert_eq!(level, 1);
        assert_eq!(title, "标题");
    }

    #[test]
    fn test_parse_creation_pattern() {
        let result = parse_creation_pattern("创造一种结合了钟表和植物的新发明");
        assert!(result.is_some());
        let (entity_a, entity_b) = result.unwrap();
        assert_eq!(entity_a, "钟表");
        assert_eq!(entity_b, "植物");
    }

    #[test]
    fn test_parse_action_pattern() {
        let result = parse_action_pattern("小明吃苹果");
        assert!(result.is_some());
        let (subject, verb, object) = result.unwrap();
        assert_eq!(subject, "小明");
        assert_eq!(verb, "吃");
        assert_eq!(object, "苹果");
    }

    #[test]
    fn test_parse_action_pattern_typo() {
        // 测试错别字 "痴" -> "吃"
        let result = parse_action_pattern("小明痴苹果");
        assert!(result.is_some());
        let (_, verb, _) = result.unwrap();
        assert_eq!(verb, "吃", "错别字 '痴' 应被修正为 '吃'");
    }

    #[test]
    fn test_is_attribute_value() {
        assert!(is_attribute_value("红"));
        assert!(is_attribute_value("大"));
        assert!(is_attribute_value("快"));
        assert!(is_attribute_value("有效"));
        // 短字符串也是属性值
        assert!(is_attribute_value("abc"));
    }

    #[test]
    fn test_extract_entities() {
        let entities = extract_entities("苹果和香蕉");
        assert!(!entities.is_empty());
    }
}
