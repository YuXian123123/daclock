//! 模糊匹配模块
//!
//! 提供 Levenshtein 编辑距离计算和模糊匹配功能。

/// Levenshtein 距离计算
///
/// 计算两个字符串之间的编辑距离（插入、删除、替换）
pub fn levenshtein_distance(a: &str, b: &str) -> usize {
    let a_len = a.chars().count();
    let b_len = b.chars().count();

    if a_len == 0 {
        return b_len;
    }
    if b_len == 0 {
        return a_len;
    }

    // 使用动态规划计算编辑距离
    let mut matrix = vec![vec![0; b_len + 1]; a_len + 1];

    // 初始化边界
    for i in 0..=a_len {
        matrix[i][0] = i;
    }
    for j in 0..=b_len {
        matrix[0][j] = j;
    }

    // 填充矩阵
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();

    for i in 1..=a_len {
        for j in 1..=b_len {
            let cost = if a_chars[i - 1] == b_chars[j - 1] {
                0
            } else {
                1
            };
            matrix[i][j] = std::cmp::min(
                std::cmp::min(
                    matrix[i - 1][j] + 1, // 删除
                    matrix[i][j - 1] + 1, // 插入
                ),
                matrix[i - 1][j - 1] + cost, // 替换
            );
        }
    }

    matrix[a_len][b_len]
}

/// 模糊匹配：在候选列表中找到最接近的匹配
///
/// # 参数
/// - `input`: 输入字符串
/// - `candidates`: 候选字符串列表
/// - `max_distance`: 最大允许的编辑距离
///
/// # 返回
/// - `Some((matched, distance))`: 找到的最佳匹配及其编辑距离
/// - `None`: 没有找到符合距离限制的匹配
pub fn fuzzy_match(
    input: &str,
    candidates: &[&str],
    max_distance: usize,
) -> Option<(String, usize)> {
    let input_lower = input.to_lowercase();

    candidates
        .iter()
        .filter_map(|candidate| {
            let dist = levenshtein_distance(&input_lower, &candidate.to_lowercase());
            if dist <= max_distance {
                Some((candidate.to_string(), dist))
            } else {
                None
            }
        })
        .min_by_key(|(_, dist)| *dist)
}

/// 模糊匹配修正记录
#[derive(Debug, Clone, PartialEq)]
pub struct FuzzyMatchCorrection {
    /// 原始输入
    pub original: String,
    /// 修正后的值
    pub corrected: String,
    /// 编辑距离
    pub distance: usize,
    /// 修正类型
    pub correction_type: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_levenshtein_distance() {
        assert_eq!(levenshtein_distance("", ""), 0);
        assert_eq!(levenshtein_distance("a", ""), 1);
        assert_eq!(levenshtein_distance("", "a"), 1);
        assert_eq!(levenshtein_distance("abc", "abc"), 0);
        assert_eq!(levenshtein_distance("abc", "abd"), 1);
        assert_eq!(levenshtein_distance("kitten", "sitting"), 3);
    }

    #[test]
    fn test_fuzzy_match() {
        let candidates = vec!["苹果", "香蕉", "橙子"];

        // 精确匹配
        let result = fuzzy_match("苹果", &candidates, 0);
        assert_eq!(result, Some(("苹果".to_string(), 0)));

        // 模糊匹配
        let result = fuzzy_match("平果", &candidates, 1);
        assert_eq!(result, Some(("苹果".to_string(), 1)));

        // 无匹配
        let result = fuzzy_match("西瓜", &candidates, 1);
        assert!(result.is_none());
    }
}
