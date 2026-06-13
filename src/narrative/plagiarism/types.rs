//! 抄袭检测类型定义
//!
//! 定义抄袭检测的核心数据结构

use std::fmt;

/// 抄袭检测最终结果
#[derive(Debug, Clone)]
pub struct PlagiarismResult {
    /// 是否原创
    pub is_original: bool,
    /// 综合相似度（0.0-1.0）
    pub similarity_score: f32,
    /// 判定类型
    pub verdict: VerdictType,
    /// 置信度（0.0-1.0）
    pub confidence: f32,
    /// 最相似原文
    pub closest_match: Option<MatchInfo>,
    /// 匹配详情
    pub match_details: Vec<MatchDetail>,
}

impl PlagiarismResult {
    /// 创建原创结果
    pub fn original() -> Self {
        Self {
            is_original: true,
            similarity_score: 0.0,
            verdict: VerdictType::Original,
            confidence: 0.95,
            closest_match: None,
            match_details: vec![],
        }
    }

    /// 创建抄袭结果
    pub fn plagiarized(similarity: f32, closest: MatchInfo) -> Self {
        Self {
            is_original: false,
            similarity_score: similarity,
            verdict: VerdictType::Plagiarized,
            confidence: 0.95,
            closest_match: Some(closest),
            match_details: vec![],
        }
    }
}

impl fmt::Display for PlagiarismResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = if self.is_original { "✅ 原创" } else { "❌ 抄袭" };
        writeln!(f, "判定: {}", status)?;
        writeln!(f, "相似度: {:.2}%", self.similarity_score * 100.0)?;
        writeln!(f, "类型: {:?}", self.verdict)?;
        writeln!(f, "置信度: {:.2}%", self.confidence * 100.0)?;
        if let Some(ref closest) = self.closest_match {
            writeln!(f, "最相似原文: {} ({:.2}%)", closest.source_title, closest.similarity * 100.0)?;
        }
        Ok(())
    }
}

/// 判定类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerdictType {
    /// 原创（相似度 < 20%）
    Original,
    /// 灵感借鉴（相似度 20%-40%）
    Inspired,
    /// 可疑（相似度 40%-60%，需人工复核）
    Suspicious,
    /// 改写抄袭（相似度 60%-80%）
    Paraphrased,
    /// 直接抄袭（相似度 > 80%）
    Plagiarized,
}

impl VerdictType {
    /// 根据相似度判定类型
    pub fn from_similarity(similarity: f32) -> Self {
        if similarity < 0.2 {
            VerdictType::Original
        } else if similarity < 0.4 {
            VerdictType::Inspired
        } else if similarity < 0.6 {
            VerdictType::Suspicious
        } else if similarity < 0.8 {
            VerdictType::Paraphrased
        } else {
            VerdictType::Plagiarized
        }
    }

    /// 是否可以接受（原创或灵感借鉴）
    pub fn is_acceptable(&self) -> bool {
        matches!(self, VerdictType::Original | VerdictType::Inspired)
    }

    /// 是否需要人工复核
    pub fn needs_review(&self) -> bool {
        matches!(self, VerdictType::Suspicious)
    }

    /// 是否是抄袭
    pub fn is_plagiarism(&self) -> bool {
        matches!(self, VerdictType::Paraphrased | VerdictType::Plagiarized)
    }
}

impl fmt::Display for VerdictType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VerdictType::Original => write!(f, "原创"),
            VerdictType::Inspired => write!(f, "灵感借鉴"),
            VerdictType::Suspicious => write!(f, "可疑"),
            VerdictType::Paraphrased => write!(f, "改写抄袭"),
            VerdictType::Plagiarized => write!(f, "直接抄袭"),
        }
    }
}

/// 匹配信息
#[derive(Debug, Clone)]
pub struct MatchInfo {
    /// 原文ID
    pub source_id: u64,
    /// 原文标题
    pub source_title: String,
    /// 相似度
    pub similarity: f32,
}

/// 匹配详情
#[derive(Debug, Clone)]
pub struct MatchDetail {
    /// 匹配类型
    pub match_type: MatchType,
    /// 匹配的文本范围
    pub ranges: Vec<TextRange>,
    /// 该类型的相似度
    pub similarity: f32,
}

/// 匹配类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchType {
    /// 字面匹配（直接复制）
    Literal,
    /// 结构匹配（句式/段落结构相似）
    Structural,
    /// 语义匹配（意思相近但表达不同）
    Semantic,
}

impl fmt::Display for MatchType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MatchType::Literal => write!(f, "字面匹配"),
            MatchType::Structural => write!(f, "结构匹配"),
            MatchType::Semantic => write!(f, "语义匹配"),
        }
    }
}

/// 文本范围
#[derive(Debug, Clone)]
pub struct TextRange {
    /// 起始位置
    pub start: usize,
    /// 结束位置
    pub end: usize,
    /// 匹配的文本
    pub text: String,
}

impl TextRange {
    /// 创建新的文本范围
    pub fn new(start: usize, end: usize, text: String) -> Self {
        Self { start, end, text }
    }

    /// 获取长度
    pub fn len(&self) -> usize {
        self.end - self.start
    }

    /// 是否为空
    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }
}

/// 判定阈值配置
#[derive(Debug, Clone)]
pub struct Thresholds {
    /// 原始/原创阈值 (< 此值为原创)
    pub original: f32,
    /// 灵感借鉴阈值
    pub inspired: f32,
    /// 可疑阈值
    pub suspicious: f32,
    /// 改写抄袭阈值
    pub paraphrased: f32,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            original: 0.2,
            inspired: 0.4,
            suspicious: 0.6,
            paraphrased: 0.8,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verdict_from_similarity() {
        assert_eq!(VerdictType::from_similarity(0.1), VerdictType::Original);
        assert_eq!(VerdictType::from_similarity(0.3), VerdictType::Inspired);
        assert_eq!(VerdictType::from_similarity(0.5), VerdictType::Suspicious);
        assert_eq!(VerdictType::from_similarity(0.7), VerdictType::Paraphrased);
        assert_eq!(VerdictType::from_similarity(0.9), VerdictType::Plagiarized);
    }

    #[test]
    fn test_verdict_is_acceptable() {
        assert!(VerdictType::Original.is_acceptable());
        assert!(VerdictType::Inspired.is_acceptable());
        assert!(!VerdictType::Suspicious.is_acceptable());
        assert!(!VerdictType::Paraphrased.is_acceptable());
        assert!(!VerdictType::Plagiarized.is_acceptable());
    }

    #[test]
    fn test_plagiarism_result_display() {
        let result = PlagiarismResult::original();
        let display = format!("{}", result);
        assert!(display.contains("原创"));
    }
}
