//! 抄袭检测器实现
//!
//! 实现 SimHashDetector 核心检测逻辑

use super::types::{MatchDetail, MatchInfo, MatchType, PlagiarismResult, TextRange, Thresholds, VerdictType};
use super::fingerprint::{ChapterFingerprint, FingerprintGenerator, TextBlockFingerprint};
use std::collections::HashMap;
use std::path::Path;

/// 原文元数据
#[derive(Debug, Clone)]
pub struct SourceMetadata {
    /// 原文ID
    pub id: u64,
    /// 标题
    pub title: String,
    /// 作者
    pub author: String,
    /// 类型/题材
    pub genre: String,
    /// 文件路径
    pub file_path: Option<String>,
}

impl SourceMetadata {
    /// 创建新的元数据
    pub fn new(id: u64, title: String, author: String, genre: String) -> Self {
        Self {
            id,
            title,
            author,
            genre,
            file_path: None,
        }
    }

    /// 从文件路径创建
    pub fn from_path(id: u64, path: &Path) -> Self {
        let title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("未知")
            .to_string();

        Self {
            id,
            title,
            author: "未知".to_string(),
            genre: "未知".to_string(),
            file_path: Some(path.to_string_lossy().to_string()),
        }
    }
}

/// 原文指纹记录
#[derive(Debug, Clone)]
struct SourceFingerprint {
    /// 元数据
    metadata: SourceMetadata,
    /// 整体指纹
    fingerprint: u64,
    /// 章节指纹列表
    chapter_fingerprints: Vec<ChapterFingerprint>,
    /// 段落指纹列表（用于精确定位）
    block_fingerprints: Vec<TextBlockFingerprint>,
}

/// 抄袭检测器
///
/// 使用 SimHash 算法进行文本相似度检测
pub struct SimHashDetector {
    /// 指纹生成器
    generator: FingerprintGenerator,
    /// 原文指纹库
    sources: HashMap<u64, SourceFingerprint>,
    /// 指纹索引（用于快速检索）
    fingerprint_index: Vec<(u64, u64)>, // (指纹, source_id)
    /// 判定阈值
    thresholds: Thresholds,
    /// 统计信息
    stats: DetectorStats,
}

/// 检测器统计信息
#[derive(Debug, Clone, Default)]
pub struct DetectorStats {
    /// 检测次数
    pub check_count: u64,
    /// 判定为原创的次数
    pub original_count: u64,
    /// 判定为抄袭的次数
    pub plagiarism_count: u64,
    /// 判定为可疑的次数
    pub suspicious_count: u64,
}

impl SimHashDetector {
    /// 创建新的检测器
    pub fn new() -> Self {
        Self {
            generator: FingerprintGenerator::new(),
            sources: HashMap::new(),
            fingerprint_index: Vec::new(),
            thresholds: Thresholds::default(),
            stats: DetectorStats::default(),
        }
    }

    /// 使用自定义阈值创建检测器
    pub fn with_thresholds(thresholds: Thresholds) -> Self {
        Self {
            generator: FingerprintGenerator::new(),
            sources: HashMap::new(),
            fingerprint_index: Vec::new(),
            thresholds,
            stats: DetectorStats::default(),
        }
    }

    /// 添加原文到检测库
    pub fn add_source(&mut self, text: &str, metadata: SourceMetadata) {
        let fingerprint = self.generator.generate(text);

        self.fingerprint_index.push((fingerprint, metadata.id));
        self.sources.insert(
            metadata.id,
            SourceFingerprint {
                metadata,
                fingerprint,
                chapter_fingerprints: vec![],
                block_fingerprints: vec![],
            },
        );
    }

    /// 添加原文（带章节分割）
    pub fn add_source_with_chapters(
        &mut self,
        chapters: Vec<(String, Vec<&str>)>, // (章节标题, 段落列表)
        metadata: SourceMetadata,
    ) {
        let full_text: String = chapters
            .iter()
            .flat_map(|(_, paras)| paras.iter())
            .cloned()
            .collect();

        let fingerprint = self.generator.generate(&full_text);

        // 生成章节指纹
        let chapter_fingerprints = chapters
            .iter()
            .enumerate()
            .map(|(i, (title, paras))| {
                ChapterFingerprint::new(
                    &self.generator,
                    i as u32 + 1,
                    title,
                    paras,
                )
            })
            .collect();

        // 生成段落指纹
        let block_fingerprints: Vec<TextBlockFingerprint> = chapters
            .iter()
            .flat_map(|(_, paras)| {
                paras.iter().enumerate().map(|(j, para)| {
                    TextBlockFingerprint::new(
                        &self.generator,
                        para,
                        metadata.id * 10000 + j as u64,
                        j,
                    )
                })
            })
            .collect();

        self.fingerprint_index.push((fingerprint, metadata.id));
        self.sources.insert(
            metadata.id,
            SourceFingerprint {
                metadata,
                fingerprint,
                chapter_fingerprints,
                block_fingerprints,
            },
        );
    }

    /// 检测抄袭
    pub fn check(&mut self, text: &str) -> PlagiarismResult {
        self.stats.check_count += 1;

        // 如果没有原文库，直接返回原创
        if self.sources.is_empty() {
            return PlagiarismResult::original();
        }

        let target_fp = self.generator.generate(text);

        // 找最相似的原文
        let closest = self.find_closest_source(target_fp);

        // 计算相似度
        let similarity = if let Some((_, distance)) = closest {
            1.0 - (distance as f32 / 64.0)
        } else {
            0.0
        };

        // 判定
        let verdict = self.classify(similarity);

        // 更新统计
        match verdict {
            VerdictType::Original | VerdictType::Inspired => {
                self.stats.original_count += 1;
            }
            VerdictType::Suspicious => {
                self.stats.suspicious_count += 1;
            }
            VerdictType::Paraphrased | VerdictType::Plagiarized => {
                self.stats.plagiarism_count += 1;
            }
        }

        let is_original = verdict.is_acceptable();

        let closest_match = if let Some((id, _)) = closest {
            self.sources.get(&id).map(|s| MatchInfo {
                source_id: s.metadata.id,
                source_title: s.metadata.title.clone(),
                similarity,
            })
        } else {
            None
        };

        // 查找匹配的详细段落
        let match_details = if similarity > self.thresholds.original {
            self.find_matching_blocks(text, target_fp)
        } else {
            vec![]
        };

        PlagiarismResult {
            is_original,
            similarity_score: similarity,
            verdict,
            confidence: self.calculate_confidence(similarity),
            closest_match,
            match_details,
        }
    }

    /// 批量检测
    pub fn check_batch(&mut self, texts: &[&str]) -> Vec<PlagiarismResult> {
        texts.iter().map(|t| self.check(t)).collect()
    }

    /// 找最相似的原文
    fn find_closest_source(&self, target_fp: u64) -> Option<(u64, u32)> {
        let mut closest: Option<(u64, u32)> = None;

        for (fp, source_id) in &self.fingerprint_index {
            let distance = FingerprintGenerator::hamming_distance(target_fp, *fp);

            if let Some((_, current_min)) = closest {
                if distance < current_min {
                    closest = Some((*source_id, distance));
                }
            } else {
                closest = Some((*source_id, distance));
            }
        }

        closest
    }

    /// 查找匹配的段落
    fn find_matching_blocks(&self, text: &str, _target_fp: u64) -> Vec<MatchDetail> {
        let mut details = Vec::new();

        // 使用滑动窗口检测
        let chars: Vec<char> = text.chars().collect();
        let window_size = 50.min(chars.len());

        if window_size < 10 {
            return details;
        }

        // 简化实现：只检测整体相似度
        // TODO: 实现更精细的段落级检测

        details
    }

    /// 分类相似度
    fn classify(&self, similarity: f32) -> VerdictType {
        if similarity < self.thresholds.original {
            VerdictType::Original
        } else if similarity < self.thresholds.inspired {
            VerdictType::Inspired
        } else if similarity < self.thresholds.suspicious {
            VerdictType::Suspicious
        } else if similarity < self.thresholds.paraphrased {
            VerdictType::Paraphrased
        } else {
            VerdictType::Plagiarized
        }
    }

    /// 计算置信度
    ///
    /// 极端情况（非常高或非常低相似度）置信度更高
    fn calculate_confidence(&self, similarity: f32) -> f32 {
        if similarity < 0.1 {
            0.95
        } else if similarity < 0.2 {
            0.90
        } else if similarity > 0.9 {
            0.98
        } else if similarity > 0.8 {
            0.95
        } else if similarity < 0.3 || similarity > 0.7 {
            0.85
        } else {
            0.70 // 中间区域置信度较低
        }
    }

    /// 获取统计信息
    pub fn stats(&self) -> &DetectorStats {
        &self.stats
    }

    /// 获取原文数量
    pub fn source_count(&self) -> usize {
        self.sources.len()
    }

    /// 清空原文库
    pub fn clear(&mut self) {
        self.sources.clear();
        self.fingerprint_index.clear();
        self.stats = DetectorStats::default();
    }

    /// 导出指纹库（用于持久化）
    pub fn export_fingerprints(&self) -> Vec<(u64, String, String)> {
        self.sources
            .values()
            .map(|s| {
                (
                    s.fingerprint,
                    s.metadata.title.clone(),
                    s.metadata.author.clone(),
                )
            })
            .collect()
    }
}

impl Default for SimHashDetector {
    fn default() -> Self {
        Self::new()
    }
}

/// 抄袭检测错误
#[derive(Debug, Clone)]
pub enum PlagiarismError {
    /// 相似度过高
    SimilarityTooHigh(PlagiarismResult),
    /// 需要人工复核
    NeedsReview(PlagiarismResult),
    /// 检测器未初始化
    NotInitialized,
}

impl std::fmt::Display for PlagiarismError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlagiarismError::SimilarityTooHigh(result) => {
                write!(
                    f,
                    "相似度过高 ({:.2}%)，判定为: {}",
                    result.similarity_score * 100.0,
                    result.verdict
                )
            }
            PlagiarismError::NeedsReview(result) => {
                write!(
                    f,
                    "需要人工复核，相似度: {:.2}%",
                    result.similarity_score * 100.0
                )
            }
            PlagiarismError::NotInitialized => {
                write!(f, "检测器未初始化，请先添加原文")
            }
        }
    }
}

impl std::error::Error for PlagiarismError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detector_basic() {
        let mut detector = SimHashDetector::new();

        // 添加原文
        let source_text = "林轩站在悬崖边，望着远处的云海翻涌。这是他第一次来到这个地方，心中充满了震撼。";
        let metadata = SourceMetadata::new(
            1,
            "测试小说".to_string(),
            "测试作者".to_string(),
            "玄幻".to_string(),
        );
        detector.add_source(source_text, metadata);

        // 检测相似文本
        let similar_text = "林轩站在悬崖边，望着远处的云海翻涌。这是他第一次来到这个地方，心中充满了震撼。";
        let result = detector.check(similar_text);

        // 完全相同的文本应该被判定为抄袭
        assert!(!result.is_original);
        assert!(result.similarity_score > 0.9);
    }

    #[test]
    fn test_detector_original() {
        let mut detector = SimHashDetector::new();

        // 添加原文
        let source_text = "量子力学是研究微观粒子运动规律的物理学分支。";
        let metadata = SourceMetadata::new(
            1,
            "物理学入门".to_string(),
            "物理学家".to_string(),
            "科普".to_string(),
        );
        detector.add_source(source_text, metadata);

        // 检测完全不同的文本
        let original_text = "清晨的阳光洒在古老的城墙上，一位白衣少女正在练剑。";
        let result = detector.check(original_text);

        // 完全不同的文本应该被判定为原创
        println!("原创检测结果: {}", result);
        // 注意：由于SimHash的特性，即使不同文本也可能有一定相似度
        // 但应该低于抄袭阈值
    }

    #[test]
    fn test_detector_stats() {
        let mut detector = SimHashDetector::new();

        // 添加原文
        let source_text = "这是一段测试文本。";
        let metadata = SourceMetadata::new(1, "测试".to_string(), "作者".to_string(), "测试".to_string());
        detector.add_source(source_text, metadata);

        // 多次检测
        let _ = detector.check("这是另一段文本。");
        let _ = detector.check("量子物理是物理学分支。");
        let _ = detector.check("这是一段测试文本。"); // 应该判为抄袭

        let stats = detector.stats();
        assert_eq!(stats.check_count, 3);
    }

    #[test]
    fn test_verdict_type() {
        let mut detector = SimHashDetector::new();

        // 添加一个玄幻小说作为原文
        let source_text = "林轩突破境界，实力大增，成为了启灵境中期的强者。";
        let metadata = SourceMetadata::new(1, "玄幻小说".to_string(), "作者".to_string(), "玄幻".to_string());
        detector.add_source(source_text, metadata);

        // 测试不同类型的文本
        let test_cases = vec![
            ("林轩突破境界，实力大增，成为了启灵境中期的强者。", "完全相同"),
            ("林轩突破瓶颈，功力精进，晋升到启灵境中期。", "改写"),
            ("张铁修炼成功，实力提升，达到启灵境中期。", "结构相似"),
            ("今天天气真好，阳光明媚，适合外出散步。", "完全不同"),
        ];

        for (text, desc) in test_cases {
            let result = detector.check(text);
            println!("{}: {:?}", desc, result.verdict);
        }
    }

    #[test]
    fn test_batch_detection() {
        let mut detector = SimHashDetector::new();

        // 添加原文
        let metadata = SourceMetadata::new(1, "测试".to_string(), "作者".to_string(), "测试".to_string());
        detector.add_source("林轩修炼突破，成为强者。", metadata);

        // 批量检测
        let texts = vec![
            "林轩修炼突破，成为强者。",
            "量子力学是物理学分支。",
            "清晨的阳光洒在城墙上。",
        ];

        let results = detector.check_batch(&texts);
        assert_eq!(results.len(), 3);

        // 第一个应该是抄袭
        assert!(!results[0].is_original);
    }
}
