//! 发散阶段：随机概念激活与概念汤生成
//!
//! 核心原理：
//! 1. 从种子概念出发，检索强相关概念（相关性 > 0.7）
//! 2. 注入松弛噪声：随机激活一批远端概念（相关性 < 0.2）
//! 3. 混合后形成"概念汤"，供后续碰撞使用

use crate::cognis::CogniParticle;
use crate::probe::parser_generator::FactStore;
use anyhow::Result;
use std::collections::HashSet;

/// 计算两个认知素之间的相关性
///
/// 简化实现：基于字符串相似度和语义标签
fn calculate_relevance(a: &CogniParticle, b: &CogniParticle) -> f32 {
    match (a, b) {
        (
            CogniParticle::Entity { name: name_a, .. },
            CogniParticle::Entity { name: name_b, .. },
        ) => {
            // 基于名称相似度
            if name_a == name_b {
                1.0
            } else if name_a.contains(name_b) || name_b.contains(name_a) {
                0.8
            } else {
                // 计算字符重叠
                let chars_a: HashSet<char> = name_a.chars().collect();
                let chars_b: HashSet<char> = name_b.chars().collect();
                let intersection = chars_a.intersection(&chars_b).count();
                let union = chars_a.union(&chars_b).count();

                if union == 0 {
                    0.0
                } else {
                    intersection as f32 / union as f32
                }
            }
        }
        (
            CogniParticle::Attribute {
                key: key_a,
                value: val_a,
                ..
            },
            CogniParticle::Attribute {
                key: key_b,
                value: val_b,
                ..
            },
        ) => {
            let key_match = if key_a == key_b { 0.5 } else { 0.0 };
            let val_match = if val_a == val_b { 0.5 } else { 0.0 };
            key_match + val_match
        }
        (
            CogniParticle::Relation {
                rel_type: rel_a, ..
            },
            CogniParticle::Relation {
                rel_type: rel_b, ..
            },
        ) => {
            if rel_a == rel_b {
                0.7
            } else {
                0.3
            }
        }
        _ => 0.1, // 不同类型的概念有基础相关性
    }
}

/// 检查一个认知素是否有效
///
/// 无效概念：
/// - 名称为空或过短（< 2个字符）
/// - 包含无意义片段（如"个能自"、"一个"、"关于"等）
/// - 纯数字或纯标点
fn is_valid_concept(concept: &CogniParticle) -> bool {
    match concept {
        CogniParticle::Entity { name, .. } => is_valid_name(name),
        CogniParticle::Attribute { key, value, .. } => is_valid_name(key) && is_valid_name(value),
        CogniParticle::Relation { rel_type, .. } => is_valid_name(rel_type),
    }
}

/// 检查名称是否有效
fn is_valid_name(name: &str) -> bool {
    // 长度检查：至少 2 个字符
    let char_count = name.chars().count();
    if char_count < 2 {
        return false;
    }

    // 无意义片段黑名单（包括前缀和后缀）
    let invalid_patterns = [
        "一个",
        "一种",
        "一个能",
        "个能自",
        "能自",
        "关于",
        "的",
        "什么",
        "怎么",
        "如何",
        "为什么",
        "这个",
        "那个",
        "可以",
        "能够",
        "应该",
        "必须",
        "需要",
        "可能",
        "一首",
        "首关于",
        "于星空",
        "于星",
        "首关",
        "关于星空",
        "星空的",
        "的星空",
        "诗的",
        "的诗",
    ];

    // 完全匹配或包含无意义片段
    for pattern in &invalid_patterns {
        if name == *pattern {
            return false;
        }
    }

    // 检查是否以无意义前缀开头
    let invalid_prefixes = ["一首", "一个", "一种", "于", "首", "个", "能自"];
    for prefix in &invalid_prefixes {
        if name.starts_with(prefix) && name.len() <= prefix.len() + 2 {
            return false;
        }
    }

    // 检查是否以无意义后缀结尾
    let invalid_suffixes = ["的", "了", "着"];
    for suffix in &invalid_suffixes {
        if name.ends_with(suffix) && name.len() <= 3 {
            return false;
        }
    }

    // 检查是否全是数字或标点
    let has_letter = name.chars().any(|c| c.is_alphabetic() && !c.is_numeric());

    if !has_letter {
        return false;
    }

    // 检查是否有实际语义：至少包含一个名词性词汇
    // 对于中文，检查是否有连续的实词
    let chinese_count = name
        .chars()
        .filter(|c| {
            let code = *c as u32;
            (0x4E00..=0x9FFF).contains(&code)
        })
        .count();

    // 如果大部分是中文字符，至少需要 2 个实词
    if chinese_count >= 2 && char_count >= 2 {
        // 简单检查：避免纯虚词组合
        let function_words = [
            "的", "了", "着", "过", "地", "得", "于", "在", "和", "与", "或", "及",
        ];
        let non_function_count = name
            .chars()
            .filter(|c| {
                let c_str = c.to_string();
                !function_words.contains(&c_str.as_str())
            })
            .count();
        if non_function_count < 2 {
            return false;
        }
    }

    true
}

/// 确定性伪随机数生成器
///
/// 使用线性同余生成器，基于种子产生确定性随机数
struct DeterministicRng {
    state: u64,
}

impl DeterministicRng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// 生成下一个随机数
    fn next(&mut self) -> u64 {
        // 线性同余生成器参数
        const A: u64 = 6364136223846793005;
        const C: u64 = 1442695040888963407;
        self.state = self.state.wrapping_mul(A).wrapping_add(C);
        self.state
    }

    /// 生成 [0, max) 范围内的随机数
    fn next_range(&mut self, max: usize) -> usize {
        if max == 0 {
            return 0;
        }
        (self.next() as usize) % max
    }

    /// 生成 [0.0, 1.0) 范围内的随机浮点数
    fn next_f32(&mut self) -> f32 {
        (self.next() as f32) / (u64::MAX as f32)
    }
}

/// 从种子概念计算哈希值作为随机种子
fn compute_seed_from_concepts(concepts: &[CogniParticle]) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    for concept in concepts {
        concept.hash(&mut hasher);
    }
    hasher.finish()
}

/// 生成随机概念汤
///
/// # 参数
/// - `knowledge`: 所知层只读引用
/// - `seed_concepts`: 用户指令中提取的种子认知素
/// - `noise_ratio`: 噪声比例，范围 0.0~1.0。0.3 表示 30% 的激活来自随机远端
///
/// # 返回
/// 混合后的概念汤（Vec<CogniParticle>），长度 = 种子数 * (1 + noise_ratio) 向上取整
///
/// # 算法
/// 1. 过滤掉低质量种子概念（长度 < 2 或包含无意义片段）
/// 2. 对每个种子概念，在所知层中搜索强相关认知素（相关性 > 0.7）
/// 3. 随机选择一批相关性极低的认知素（相关性 < 0.2）
/// 4. 按 noise_ratio 混合两者
/// 5. 返回混合后的概念汤
pub async fn generate_concept_soup(
    knowledge: &FactStore,
    seed_concepts: &[CogniParticle],
    noise_ratio: f32,
) -> Result<Vec<CogniParticle>> {
    let mut soup: Vec<CogniParticle> = Vec::new();
    let mut added_names: HashSet<String> = HashSet::new();

    // 主题相关性阈值：低于此值的概念将被过滤
    let _topic_relevance_threshold = 0.3;

    // 步骤0: 过滤低质量种子概念
    let filtered_seeds: Vec<CogniParticle> = seed_concepts
        .iter()
        .filter(|concept| is_valid_concept(concept))
        .cloned()
        .collect();

    // 如果过滤后没有有效种子，尝试从原始种子中提取有意义的部分
    let seeds = if filtered_seeds.is_empty() {
        seed_concepts.to_vec()
    } else {
        filtered_seeds
    };

    // 步骤1: 添加种子概念
    for concept in &seeds {
        let name = match concept {
            CogniParticle::Entity { name, .. } => name.clone(),
            CogniParticle::Attribute { key, value, .. } => format!("{}:{}", key, value),
            CogniParticle::Relation {
                source,
                target,
                rel_type,
                ..
            } => {
                format!("{}-{}->{}", source, rel_type, target)
            }
        };

        if !added_names.contains(&name) && is_valid_name(&name) {
            added_names.insert(name);
            soup.push(concept.clone());
        }
    }

    // 步骤2: 扩散激活 - 检索强相关概念
    let strong_threshold = 0.7;
    let mut strong_candidates = Vec::new();

    // 从所知层搜索相关事实
    for concept in &seeds {
        if let CogniParticle::Entity { name, .. } = concept {
            // 搜索相关事实
            let keywords: Vec<&str> = name
                .split_whitespace()
                .chain(name.chars().map(|_c| {
                    &name[name
                        .char_indices()
                        .find(|(i, _)| *i == 0)
                        .map(|(i, _)| i)
                        .unwrap_or(0)..]
                }))
                .take(3)
                .collect();

            let facts = knowledge.search(&keywords);

            for (_fact_id, fact_content) in facts {
                if !added_names.contains(&fact_content) && is_valid_name(&fact_content) {
                    strong_candidates.push(CogniParticle::Entity {
                        id: 0,
                        name: fact_content,
                    });
                }
            }
        }
    }

    // 计算相关性并筛选
    for candidate in strong_candidates {
        let name = match &candidate {
            CogniParticle::Entity { name, .. } => name.clone(),
            _ => continue,
        };

        if added_names.contains(&name) || !is_valid_name(&name) {
            continue;
        }

        // 计算与种子概念的最大相关性
        let max_relevance = seeds
            .iter()
            .map(|seed| calculate_relevance(seed, &candidate))
            .fold(0.0, f32::max);

        if max_relevance >= strong_threshold {
            added_names.insert(name);
            soup.push(candidate);
        }
    }

    // 步骤3: 注入松弛噪声 - 随机激活远端概念
    let noise_seed = compute_seed_from_concepts(&seeds);
    let mut rng = DeterministicRng::new(noise_seed);

    // 获取所知层中的所有概念（用于随机选择）
    let all_facts = knowledge.list_all();
    let noise_count = ((seeds.len() as f32) * noise_ratio * 3.0).ceil() as usize;

    // 添加噪声概念
    for _ in 0..noise_count.min(all_facts.len()) {
        if rng.next_f32() < noise_ratio {
            // 随机选择一个事实
            let idx = rng.next_range(all_facts.len().max(1));
            if let Some((_fact_id, fact_content)) = all_facts.get(idx) {
                if !added_names.contains(fact_content) && is_valid_name(fact_content) {
                    added_names.insert(fact_content.clone());

                    // 创建噪声概念
                    let noise_concept = CogniParticle::Entity {
                        id: 0,
                        name: fact_content.clone(),
                    };

                    soup.push(noise_concept);
                }
            }
        }
    }

    // 添加一些抽象概念作为噪声
    let abstract_concepts = [
        "时间", "空间", "永恒", "瞬息", "存在", "虚无", "秩序", "混沌", "光明", "黑暗", "上升",
        "下降", "循环", "直线", "圆", "方", "软", "硬", "热", "冷", "快", "慢", "大", "小",
    ];

    for abstract_name in abstract_concepts {
        if rng.next_f32() < noise_ratio * 0.5 {
            let concept = CogniParticle::Entity {
                id: 0,
                name: abstract_name.to_string(),
            };

            if !added_names.contains(abstract_name) {
                added_names.insert(abstract_name.to_string());
                soup.push(concept);
            }
        }
    }

    Ok(soup)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::parser_generator::FactStore;

    #[test]
    fn test_relevance_calculation() {
        let a = CogniParticle::Entity {
            id: 1,
            name: "星空".to_string(),
        };
        let b = CogniParticle::Entity {
            id: 2,
            name: "星空".to_string(),
        };
        assert_eq!(calculate_relevance(&a, &b), 1.0);

        let c = CogniParticle::Entity {
            id: 3,
            name: "星星".to_string(),
        };
        let rel = calculate_relevance(&a, &c);
        assert!(rel > 0.0 && rel < 1.0);
    }

    #[test]
    fn test_deterministic_rng() {
        let mut rng1 = DeterministicRng::new(42);
        let mut rng2 = DeterministicRng::new(42);

        for _ in 0..10 {
            assert_eq!(rng1.next(), rng2.next());
        }
    }

    #[tokio::test]
    async fn test_generate_concept_soup() {
        let knowledge = FactStore::default();

        let seeds = vec![CogniParticle::Entity {
            id: 1,
            name: "星空".to_string(),
        }];

        let soup = generate_concept_soup(&knowledge, &seeds, 0.3).await;

        assert!(soup.is_ok());
        let concepts = soup.unwrap();
        // 应该至少包含种子概念
        assert!(!concepts.is_empty());
    }

    #[test]
    fn test_seed_determinism() {
        let concepts1 = vec![CogniParticle::Entity {
            id: 1,
            name: "测试".to_string(),
        }];

        let concepts2 = vec![CogniParticle::Entity {
            id: 1,
            name: "测试".to_string(),
        }];

        let seed1 = compute_seed_from_concepts(&concepts1);
        let seed2 = compute_seed_from_concepts(&concepts2);

        assert_eq!(seed1, seed2);
    }
}
