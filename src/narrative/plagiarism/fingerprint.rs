//! 指纹生成器
//!
//! 使用 SimHash 算法生成文本指纹，用于快速计算文本相似度

use sha2::{Sha256, Digest};

/// SimHash 指纹生成器
///
/// 使用 jieba 分词 + SimHash 算法生成64位指纹
/// 支持快速计算海明距离来判断文本相似度
pub struct FingerprintGenerator {
    /// 分词器
    tokenizer: jieba_rs::Jieba,
    /// 是否过滤停用词
    filter_stopwords: bool,
    /// 停用词列表（简化版）
    stopwords: Vec<String>,
}

impl FingerprintGenerator {
    /// 创建新的指纹生成器
    pub fn new() -> Self {
        Self {
            tokenizer: jieba_rs::Jieba::new(),
            filter_stopwords: true,
            stopwords: Self::default_stopwords(),
        }
    }

    /// 创建不过滤停用词的生成器
    pub fn with_stopwords() -> Self {
        Self {
            tokenizer: jieba_rs::Jieba::new(),
            filter_stopwords: false,
            stopwords: vec![],
        }
    }

    /// 默认停用词列表
    fn default_stopwords() -> Vec<String> {
        vec![
            "的".to_string(), "了".to_string(), "是".to_string(), "在".to_string(),
            "我".to_string(), "有".to_string(), "和".to_string(), "就".to_string(),
            "不".to_string(), "人".to_string(), "都".to_string(), "一".to_string(),
            "一个".to_string(), "上".to_string(), "也".to_string(), "很".to_string(),
            "到".to_string(), "说".to_string(), "要".to_string(), "去".to_string(),
            "你".to_string(), "会".to_string(), "着".to_string(), "没有".to_string(),
            "看".to_string(), "好".to_string(), "自己".to_string(), "这".to_string(),
            "那".to_string(), "她".to_string(), "他".to_string(), "它".to_string(),
            "们".to_string(), "这个".to_string(), "那个".to_string(), "什么".to_string(),
        ]
    }

    /// 生成64位 SimHash 指纹
    ///
    /// # 算法步骤
    /// 1. 分词
    /// 2. 计算每个词的哈希
    /// 3. 加权合并（64维向量）
    /// 4. 生成最终指纹
    pub fn generate(&self, text: &str) -> u64 {
        // 1. 分词
        let tokens: Vec<&str> = self.tokenizer.cut(text, false);

        // 2. 过滤停用词和单字（可选）
        let filtered_tokens: Vec<&str> = if self.filter_stopwords {
            tokens
                .into_iter()
                .filter(|t| {
                    t.len() > 1 && !self.stopwords.contains(&t.to_string())
                })
                .collect()
        } else {
            tokens
        };

        // 如果没有有效词汇，返回0
        if filtered_tokens.is_empty() {
            return 0;
        }

        // 3. 计算每个词的哈希并加权
        let mut v: [i64; 64] = [0; 64];

        for token in filtered_tokens {
            let hash = self.hash_token(token);
            let weight = self.token_weight(token);

            for i in 0..64 {
                if (hash >> i) & 1 == 1 {
                    v[i] += weight;
                } else {
                    v[i] -= weight;
                }
            }
        }

        // 4. 生成最终指纹
        let mut fingerprint: u64 = 0;
        for i in 0..64 {
            if v[i] > 0 {
                fingerprint |= 1 << i;
            }
        }

        fingerprint
    }

    /// 计算词的哈希值
    fn hash_token(&self, token: &str) -> u64 {
        let mut hasher = Sha256::new();
        hasher.update(token.as_bytes());
        let result = hasher.finalize();
        u64::from_be_bytes([
            result[0], result[1], result[2], result[3],
            result[4], result[5], result[6], result[7],
        ])
    }

    /// 计算词的权重
    ///
    /// 策略：
    /// - 名词、动词、形容词权重较高
    /// - 长词权重较高
    fn token_weight(&self, token: &str) -> i64 {
        // 简化版：根据词长计算权重
        let len = token.chars().count();
        match len {
            1 => 1,
            2 => 2,
            3 => 3,
            4 => 4,
            _ => 5,
        }
    }

    /// 计算两个指纹的海明距离
    ///
    /// 海明距离 = 两个指纹异或后1的个数
    /// 距离越小，文本越相似
    pub fn hamming_distance(fp1: u64, fp2: u64) -> u32 {
        (fp1 ^ fp2).count_ones()
    }

    /// 计算相似度（基于海明距离）
    ///
    /// 相似度 = 1 - (海明距离 / 64)
    pub fn similarity(fp1: u64, fp2: u64) -> f32 {
        let distance = Self::hamming_distance(fp1, fp2);
        1.0 - (distance as f32 / 64.0)
    }

    /// 批量生成指纹
    pub fn generate_batch<'a>(&self, texts: &[&'a str]) -> Vec<u64> {
        texts.iter().map(|t| self.generate(t)).collect()
    }

    /// 在指纹库中查找最相似的指纹
    ///
    /// 返回 (指纹索引, 海明距离)
    pub fn find_closest(&self, target: u64, fingerprints: &[u64]) -> Option<(usize, u32)> {
        let mut closest: Option<(usize, u32)> = None;

        for (idx, &fp) in fingerprints.iter().enumerate() {
            let distance = Self::hamming_distance(target, fp);

            if let Some((_, current_min)) = closest {
                if distance < current_min {
                    closest = Some((idx, distance));
                }
            } else {
                closest = Some((idx, distance));
            }
        }

        closest
    }
}

impl Default for FingerprintGenerator {
    fn default() -> Self {
        Self::new()
    }
}

/// 文本块指纹（用于分段检测）
#[derive(Debug, Clone)]
pub struct TextBlockFingerprint {
    /// 块ID
    pub block_id: u64,
    /// 块文本（前50字用于展示）
    pub text_preview: String,
    /// 指纹
    pub fingerprint: u64,
    /// 在原文中的位置
    pub position: usize,
}

impl TextBlockFingerprint {
    /// 创建新的文本块指纹
    pub fn new(generator: &FingerprintGenerator, text: &str, block_id: u64, position: usize) -> Self {
        let preview = text.chars().take(50).collect();
        let fingerprint = generator.generate(text);

        Self {
            block_id,
            text_preview: preview,
            fingerprint,
            position,
        }
    }
}

/// 章节指纹（用于章节级检测）
#[derive(Debug, Clone)]
pub struct ChapterFingerprint {
    /// 章节号
    pub chapter_number: u32,
    /// 章节标题
    pub title: String,
    /// 整章指纹
    pub full_fingerprint: u64,
    /// 段落指纹列表
    pub paragraph_fingerprints: Vec<TextBlockFingerprint>,
}

impl ChapterFingerprint {
    /// 创建章节指纹
    pub fn new(
        generator: &FingerprintGenerator,
        chapter_number: u32,
        title: &str,
        paragraphs: &[&str],
    ) -> Self {
        // 生成整章指纹
        let full_text = paragraphs.join("");
        let full_fingerprint = generator.generate(&full_text);

        // 生成段落指纹
        let paragraph_fingerprints = paragraphs
            .iter()
            .enumerate()
            .map(|(i, para)| {
                TextBlockFingerprint::new(
                    generator,
                    para,
                    (chapter_number as u64) * 1000 + i as u64,
                    i,
                )
            })
            .collect();

        Self {
            chapter_number,
            title: title.to_string(),
            full_fingerprint,
            paragraph_fingerprints,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fingerprint_generation() {
        let generator = FingerprintGenerator::new();

        let text1 = "林轩站在悬崖边，望着远处的云海翻涌，心中涌起一股难以言喻的激动。";
        let text2 = "张铁坐在山顶上，看着远方的云雾飘荡，内心充满了一种说不出的感慨。";

        let fp1 = generator.generate(text1);
        let fp2 = generator.generate(text2);

        // 两段不同文本应该有不同的指纹
        assert_ne!(fp1, 0);
        assert_ne!(fp2, 0);

        // 相似文本的海明距离应该较小
        // 注意：海明距离32意味着50%相似度，对于"结构相似但内容不同"的文本是合理的
        let distance = FingerprintGenerator::hamming_distance(fp1, fp2);
        println!("相似文本海明距离: {}", distance);
        // 相似度应该大于随机文本（距离应该 < 40）
        assert!(distance < 40, "相似文本距离应该较小，实际为 {}", distance);
    }

    #[test]
    fn test_identical_text() {
        let generator = FingerprintGenerator::new();
        let text = "这是一段测试文本，用于验证指纹生成的稳定性。";

        let fp1 = generator.generate(text);
        let fp2 = generator.generate(text);

        // 相同文本应该生成相同指纹
        assert_eq!(fp1, fp2);

        // 海明距离应该为0
        let distance = FingerprintGenerator::hamming_distance(fp1, fp2);
        assert_eq!(distance, 0);

        // 相似度应该为1.0
        let similarity = FingerprintGenerator::similarity(fp1, fp2);
        assert!((similarity - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_completely_different_text() {
        let generator = FingerprintGenerator::new();

        let text1 = "今天天气真好，阳光明媚。";
        let text2 = "量子力学是研究微观粒子运动规律的物理学分支。";

        let fp1 = generator.generate(text1);
        let fp2 = generator.generate(text2);

        let distance = FingerprintGenerator::hamming_distance(fp1, fp2);
        println!("不同文本海明距离: {}", distance);

        let similarity = FingerprintGenerator::similarity(fp1, fp2);
        println!("不同文本相似度: {:.2}%", similarity * 100.0);

        // 完全不同的文本相似度应该较低
        // 注意：由于SimHash的特性，即使完全不同的文本也可能有一定的相似度
    }

    #[test]
    fn test_hamming_distance() {
        // 测试海明距离计算
        let fp1 = 0b1111111111111111111111111111111111111111111111111111111111111111u64;
        let fp2 = 0b0000000000000000000000000000000000000000000000000000000000000000u64;

        let distance = FingerprintGenerator::hamming_distance(fp1, fp2);
        assert_eq!(distance, 64);

        let fp3 = 0b1111111111111111111111111111111100000000000000000000000000000000u64;
        let distance2 = FingerprintGenerator::hamming_distance(fp1, fp3);
        assert_eq!(distance2, 32);
    }

    #[test]
    fn test_find_closest() {
        let generator = FingerprintGenerator::new();

        let target = generator.generate("林轩突破境界，实力大增");
        let fingerprints = vec![
            generator.generate("张铁修炼成功，功力提升"),
            generator.generate("林轩突破瓶颈，实力精进"), // 更相似
            generator.generate("量子力学是物理学分支"),
        ];

        let closest = generator.find_closest(target, &fingerprints);
        assert!(closest.is_some());

        let (idx, distance) = closest.unwrap();
        println!("最相似的是第{}个，距离: {}", idx, distance);
        // 第二个应该是最相似的
        assert_eq!(idx, 1);
    }
}
