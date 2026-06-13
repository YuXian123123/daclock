//! 噪声过滤模块
//!
//! 过滤认知素中的噪声实体，如纯标点、停用词、纯英文小写单词等。

use crate::cognis::CogniParticle;

/// 噪声实体过滤器
///
/// 过滤规则：
/// 1. 纯英文单词（除非看起来像专有名词：首字母大写）
/// 2. 纯标点/符号实体
/// 3. 长度 < 2 且不含中文字符的实体
/// 4. 匹配停用词列表的实体
pub fn filter_noise_particles(particles: Vec<CogniParticle>) -> Vec<CogniParticle> {
    let stopwords = crate::seeds::get_all_stopwords();
    let stopwords_set: std::collections::HashSet<&str> = stopwords.iter().map(|s| s.as_str()).collect();

    let original_count = particles.len();
    let filtered: Vec<CogniParticle> = particles
        .into_iter()
        .filter(|p| {
            match p {
                CogniParticle::Entity { name, .. } => {
                    // 过滤规则
                    if is_noise_entity(name, &stopwords_set) {
                        return false;
                    }
                }
                CogniParticle::Attribute { key, value, .. } => {
                    // 过滤键或值为噪声的属性
                    if is_noise_entity(key, &stopwords_set) || is_noise_entity(value, &stopwords_set) {
                        return false;
                    }
                }
                CogniParticle::Relation { source: _, target: _, rel_type, .. } => {
                    // 关系类型如果是噪声则过滤
                    // 注意：source 和 target 是 ID，不是字符串
                    if is_noise_entity(rel_type, &stopwords_set) {
                        return false;
                    }
                }
            }
            true
        })
        .collect();

    let filtered_count = original_count - filtered.len();
    if filtered_count > 0 {
        println!("[认知素过滤] 已移除 {} 条噪声认知素", filtered_count);
    }

    filtered
}

/// 判断一个字符串是否为噪声实体
fn is_noise_entity(s: &str, stopwords: &std::collections::HashSet<&str>) -> bool {
    let s = s.trim();

    // 空字符串过滤
    if s.is_empty() {
        return true;
    }

    // 规则1：纯标点/符号
    if s.chars().all(|c| !c.is_alphanumeric()) {
        return true;
    }

    // 规则2：长度 < 2 且不含中文
    let has_chinese = s.chars().any(crate::cognis::blacklist::is_cjk_character);
    if s.len() < 2 && !has_chinese {
        return true;
    }

    // 规则3：停用词匹配
    if stopwords.contains(s) {
        return true;
    }

    // 规则4：纯英文单词（除非看起来像专有名词）
    // 专有名词判断：首字母大写，其余小写，或全部大写（缩写）
    // 但首先检查是否在停用词列表中（包括首字母大写形式）
    if s.chars().all(|c| c.is_ascii_alphabetic() || c.is_whitespace()) {
        let trimmed = s.trim();
        // 单个英文单词
        if !trimmed.contains(' ') {
            // 先检查停用词（包括首字母大写形式）
            if stopwords.contains(trimmed) {
                return true;
            }

            // 检查是否为专有名词（首字母大写）
            let is_proper_noun = trimmed
                .chars()
                .next()
                .map(|first| first.is_uppercase())
                .unwrap_or(false)
                && trimmed
                    .chars()
                    .skip(1)
                    .all(|c| c.is_lowercase() || c.is_uppercase()); // 允许缩写如 "NASA"

            // 如果不是专有名词，则是噪声
            if !is_proper_noun {
                return true;
            }
        } else {
            // 多个英文单词组合，如果全部小写则是噪声
            if trimmed.chars().all(|c| c.is_lowercase() || c.is_whitespace()) {
                return true;
            }
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_noise_entities() {
        let stopwords = crate::seeds::get_all_stopwords();
        let stopwords_set: std::collections::HashSet<&str> = stopwords.iter().map(|s| s.as_str()).collect();

        // 测试纯标点符号被过滤
        assert!(is_noise_entity("...", &stopwords_set));
        assert!(is_noise_entity("---", &stopwords_set));
        assert!(is_noise_entity("!", &stopwords_set));

        // 测试单字符非中文被过滤
        assert!(is_noise_entity("a", &stopwords_set));
        assert!(is_noise_entity("X", &stopwords_set)); // 单字符即使是大小写也过滤

        // 测试停用词被过滤
        assert!(is_noise_entity("这个", &stopwords_set));
        assert!(is_noise_entity("什么", &stopwords_set));

        // 测试纯英文小写单词被过滤
        assert!(is_noise_entity("this", &stopwords_set));
        assert!(is_noise_entity("the", &stopwords_set));
        assert!(is_noise_entity("a partial copy", &stopwords_set));

        // 测试首字母大写的功能词被过滤（关键修复）
        assert!(is_noise_entity("This", &stopwords_set), "This 应该被过滤");
        assert!(is_noise_entity("That", &stopwords_set), "That 应该被过滤");
        assert!(is_noise_entity("The", &stopwords_set), "The 应该被过滤");
        assert!(is_noise_entity("These", &stopwords_set), "These 应该被过滤");
        assert!(is_noise_entity("Those", &stopwords_set), "Those 应该被过滤");
        assert!(is_noise_entity("There", &stopwords_set), "There 应该被过滤");
        assert!(is_noise_entity("When", &stopwords_set), "When 应该被过滤");
        assert!(is_noise_entity("What", &stopwords_set), "What 应该被过滤");
        assert!(is_noise_entity("Where", &stopwords_set), "Where 应该被过滤");
        assert!(is_noise_entity("Which", &stopwords_set), "Which 应该被过滤");
        assert!(is_noise_entity("While", &stopwords_set), "While 应该被过滤");

        // 测试专有名词不被过滤（首字母大写）
        assert!(!is_noise_entity("Apple", &stopwords_set));
        assert!(!is_noise_entity("Python", &stopwords_set));
        assert!(!is_noise_entity("NASA", &stopwords_set)); // 缩写

        // 测试中文实体不被过滤
        assert!(!is_noise_entity("苹果", &stopwords_set));
        assert!(!is_noise_entity("大时钟", &stopwords_set));
    }

    #[test]
    fn test_filter_noise_particles_integration() {
        // 创建包含噪声的混合文本
        let particles = vec![
            CogniParticle::Entity {
                id: 1,
                name: "苹果".to_string(),
            },
            CogniParticle::Entity {
                id: 2,
                name: "this".to_string(), // 噪声
            },
            CogniParticle::Entity {
                id: 3,
                name: "香蕉".to_string(),
            },
        ];

        let filtered = filter_noise_particles(particles);

        // 应该过滤掉 "this"
        assert_eq!(filtered.len(), 2);
        let names: Vec<&str> = filtered
            .iter()
            .filter_map(|p| match p {
                CogniParticle::Entity { name, .. } => Some(name.as_str()),
                _ => None,
            })
            .collect();
        assert!(names.contains(&"苹果"));
        assert!(names.contains(&"香蕉"));
        assert!(!names.contains(&"this"));
    }
}
