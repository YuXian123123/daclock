//! 统一的黑名单与停用词常量
//!
//! 此模块定义了整个系统共用的黑名单和停用词列表。
//! 所有模块的容错匹配和实体提取都必须引用此文件中的常量，
//! 确保单一数据源原则。

// 部分API已迁移至seeds模块，保留的API待后续版本启用
#![allow(dead_code)]
//!
//! # 使用位置
//! - cognis/mod.rs: 编辑距离容错匹配
//! - cognis/mod.rs: extract_entities 停用词过滤
//! - creation/mod.rs: 用户指令解析时的实体过滤
//!
//! # 迁移说明
//! 这些常量已迁移至 `seeds/` 目录下的 `.ltog` 文件。
//! 新代码应使用 `crate::seeds::get_all_*()` 函数。
//! 这些常量保留作为回退兜底。

use std::collections::HashSet;

/// 思想钢印锚定词
///
/// 这些词汇在任何情况下都不允许被系统作为查询对象或实体。
/// 包含这些词的查询将被自指阻断机制拒绝。
///
/// # 已废弃
/// 请使用 `crate::seeds::get_all_anchors()` 从种子文件加载。
#[deprecated(
    since = "0.2.0",
    note = "已迁移至 seeds/thought_stamp_anchors.ltog，请使用 crate::seeds::get_all_anchors()"
)]
pub const THOUGHT_STAMP_ANCHORS: &[&str] = &[
    "自我",
    "本系统",
    "大时钟",
    "DaClock",
    "我",
    "你",
    "他",
    "她",
    "它",
    "我们",
    "你们",
    "他们",
    "自己",
    "自身",
    "本人",
    "笔者",
];

/// 第一人称和第二人称代词
///
/// 这些代词可能导致自指问题，需要在容错匹配中排除。
///
/// # 已废弃
/// 请使用 `crate::seeds::get_all_pronouns()` 从种子文件加载。
#[deprecated(
    since = "0.2.0",
    note = "已迁移至 seeds/pronouns.ltog，请使用 crate::seeds::get_all_pronouns()"
)]
pub const PRONOUNS: &[&str] = &[
    "我", "你", "他", "她", "它", "我们", "你们", "他们", "自己", "自身", "这", "那", "这个",
    "那个",
];

/// 通用停用词列表
///
/// 这些词汇在实体提取和概念解析时应该被过滤。
/// 此列表用于：
/// - extract_entities 函数的停用词过滤
/// - 容错匹配的候选词过滤
///
/// # 已废弃
/// 请使用 `crate::seeds::get_all_stopwords()` 从种子文件加载。
#[deprecated(
    since = "0.2.0",
    note = "已迁移至 seeds/stopwords.ltog，请使用 crate::seeds::get_all_stopwords()"
)]
pub const STOPWORDS: &[&str] = &[
    // 代词类
    "这个",
    "那个",
    "什么",
    "怎么",
    "如何",
    "为什么",
    "这",
    "那",
    "哪",
    "谁",
    "几",
    "多少",
    // 连词类
    "因为",
    "所以",
    "但是",
    "不过",
    "而且",
    "或者",
    "如果",
    "那么",
    "虽然",
    "即使",
    "无论",
    "不管",
    // 助词类
    "的",
    "了",
    "着",
    "过",
    "地",
    "得",
    // 情态词
    "可以",
    "能够",
    "应该",
    "必须",
    "需要",
    "可能",
    "就是",
    // 量词开头
    "一首",
    "一个",
    "一位",
    "一名",
    "一只",
    "一条",
];

/// 介词列表
///
/// 以这些词开头的短语通常不应该作为独立实体。
///
/// # 已废弃
/// 请使用 `crate::seeds::get_all_prepositions()` 从种子文件加载。
#[deprecated(
    since = "0.2.0",
    note = "已迁移至 seeds/prepositions.ltog，请使用 crate::seeds::get_all_prepositions()"
)]
pub const PREPOSITIONS: &[&str] = &[
    "于", "在", "从", "向", "到", "对", "与", "和", "跟", "给", "为", "被", "把", "让", "叫",
    "关于", "对于", "由于", "至于", "无论", "不管",
];

/// 获取黑名单集合（思想钢印锚定词 + 代词）
///
/// 用于编辑距离容错匹配，距离 ≤ 2 的变体也需要排除。
///
/// 优先从种子文件加载，回退到硬编码常量。
pub fn get_blacklist_set() -> HashSet<String> {
    let mut set = HashSet::new();
    // 优先从种子文件加载
    set.extend(crate::seeds::get_all_anchors());
    set.extend(crate::seeds::get_all_pronouns());
    set
}

/// 获取停用词集合
///
/// 用于实体提取和概念过滤。
///
/// 优先从种子文件加载，回退到硬编码常量。
pub fn get_stopword_set() -> HashSet<String> {
    let mut set = HashSet::new();
    set.extend(crate::seeds::get_all_stopwords());
    set.extend(crate::seeds::get_all_prepositions());
    set
}

/// 获取完整的排除词集合（黑名单 + 停用词）
///
/// 用于全面的过滤检查。
///
/// 优先从种子文件加载，回退到硬编码常量。
pub fn get_full_exclusion_set() -> HashSet<String> {
    let mut set = HashSet::new();
    set.extend(crate::seeds::get_all_anchors());
    set.extend(crate::seeds::get_all_pronouns());
    set.extend(crate::seeds::get_all_stopwords());
    set.extend(crate::seeds::get_all_prepositions());
    set
}

/// 检查一个词是否在黑名单中（包括编辑距离容错）
///
/// # 参数
/// - `word`: 待检查的词
/// - `max_distance`: 最大允许的编辑距离（默认为 2）
///
/// # 返回
/// - `true`: 该词在黑名单中或与黑名单词的编辑距离 ≤ max_distance
/// - `false`: 该词可以安全使用
pub fn is_blacklisted(word: &str, max_distance: usize) -> bool {
    let blacklist = get_blacklist_set();

    // 精确匹配
    if blacklist.contains(word) {
        return true;
    }

    // 编辑距离容错匹配
    for blacklisted_word in &blacklist {
        if levenshtein_distance(word, blacklisted_word) <= max_distance {
            return true;
        }
    }

    false
}

/// 检查一个词是否是停用词
pub fn is_stopword(word: &str) -> bool {
    let stopwords = get_stopword_set();
    stopwords.contains(word)
}

/// 检查一个词是否应该被完全排除（黑名单或停用词）
pub fn is_excluded(word: &str) -> bool {
    let exclusion_set = get_full_exclusion_set();
    exclusion_set.contains(word) || is_blacklisted(word, 2)
}

/// 计算两个字符串之间的 Levenshtein 编辑距离
pub fn levenshtein_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let a_len = a_chars.len();
    let b_len = b_chars.len();

    // 空字符串情况
    if a_len == 0 {
        return b_len;
    }
    if b_len == 0 {
        return a_len;
    }

    // 使用一维数组优化空间
    let mut current_row: Vec<usize> = (0..=b_len).collect();

    for (i, a_char) in a_chars.iter().enumerate() {
        let mut previous_diagonal = current_row[0];
        current_row[0] = i + 1;

        for (j, b_char) in b_chars.iter().enumerate() {
            let previous_current = current_row[j + 1];
            let cost = if a_char == b_char { 0 } else { 1 };

            current_row[j + 1] = std::cmp::min(
                std::cmp::min(
                    current_row[j] + 1,     // 插入
                    current_row[j + 1] + 1, // 删除
                ),
                previous_diagonal + cost, // 替换
            );

            previous_diagonal = previous_current;
        }
    }

    current_row[b_len]
}

/// CJK 统一表意文字的字符范围配置
///
/// 默认值覆盖基本区（U+4E00 到 U+9FFF）。
/// 扩展区（如 U+3400..U+4DBF, U+20000..U+2A6DF 等）可通过配置添加。
pub const CJK_BASIC_START: u32 = 0x4E00;
pub const CJK_BASIC_END: u32 = 0x9FFF;

/// 检查一个字符是否为 CJK 汉字（基本区）
pub fn is_cjk_character(c: char) -> bool {
    let code = c as u32;
    (CJK_BASIC_START..=CJK_BASIC_END).contains(&code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blacklist_exact_match() {
        assert!(is_blacklisted("自我", 2));
        assert!(is_blacklisted("我", 2));
        assert!(is_blacklisted("自己", 2));
    }

    #[test]
    fn test_blacklist_fuzzy_match() {
        // 编辑距离为 1 的变体
        assert!(is_blacklisted("莪", 1)); // "我" 的变体，距离 1
    }

    #[test]
    fn test_stopword_check() {
        assert!(is_stopword("这个"));
        assert!(is_stopword("关于"));
        assert!(!is_stopword("星空"));
    }

    #[test]
    fn test_levenshtein_distance() {
        assert_eq!(levenshtein_distance("", ""), 0);
        assert_eq!(levenshtein_distance("a", ""), 1);
        assert_eq!(levenshtein_distance("", "a"), 1);
        assert_eq!(levenshtein_distance("abc", "abc"), 0);
        assert_eq!(levenshtein_distance("abc", "abd"), 1);
        assert_eq!(levenshtein_distance("首", "吃"), 1);
    }

    #[test]
    fn test_cjk_detection() {
        assert!(is_cjk_character('星'));
        assert!(is_cjk_character('空'));
        assert!(!is_cjk_character('a'));
        assert!(!is_cjk_character(' '));
    }
}
