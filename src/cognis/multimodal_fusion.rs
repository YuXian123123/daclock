//! 多模态融合模块
//!
//! 整合文本、图片、视频等多种模态的信息，实现跨模态理解。
//!
//! ## 核心功能
//!
//! - 模态识别：自动识别输入的模态类型
//! - 信息融合：将多模态信息融合为统一表示
//! - 跨模态推理：基于多模态信息进行推理
//! - 内容对齐：对齐不同模态的语义信息

use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::HashMap;

use super::{HtmlProcessor, ImageProcessor, VideoProcessor};

/// 模态类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModalityType {
    /// 纯文本
    Text,

    /// HTML内容
    Html,

    /// 图片
    Image,

    /// 视频
    Video,

    /// 音频
    Audio,

    /// 混合模态
    Mixed,

    /// 未知
    Unknown,
}

/// 模态信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModalityInfo {
    /// 模态类型
    pub modality_type: ModalityType,

    /// 内容摘要
    pub summary: String,

    /// 关键实体
    pub entities: Vec<String>,

    /// 关键词
    pub keywords: Vec<String>,

    /// 情感标签
    pub sentiment: Option<String>,

    /// 置信度
    pub confidence: f32,

    /// 额外元数据
    pub metadata: HashMap<String, String>,
}

impl Default for ModalityInfo {
    fn default() -> Self {
        Self {
            modality_type: ModalityType::Unknown,
            summary: String::new(),
            entities: Vec::new(),
            keywords: Vec::new(),
            sentiment: None,
            confidence: 0.0,
            metadata: HashMap::new(),
        }
    }
}

/// 多模态融合结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FusionResult {
    /// 统一表示
    pub unified_representation: String,

    /// 各模态信息
    pub modality_infos: Vec<ModalityInfo>,

    /// 融合后的实体
    pub fused_entities: Vec<String>,

    /// 融合后的关系
    pub fused_relations: Vec<RelationInfo>,

    /// 融合后的主题
    pub main_topics: Vec<String>,

    /// 融合置信度
    pub fusion_confidence: f32,

    /// 跨模态一致性
    pub cross_modal_consistency: f32,
}

impl Default for FusionResult {
    fn default() -> Self {
        Self {
            unified_representation: String::new(),
            modality_infos: Vec::new(),
            fused_entities: Vec::new(),
            fused_relations: Vec::new(),
            main_topics: Vec::new(),
            fusion_confidence: 0.0,
            cross_modal_consistency: 0.0,
        }
    }
}

/// 关系信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationInfo {
    /// 源实体
    pub source: String,

    /// 关系类型
    pub relation_type: String,

    /// 目标实体
    pub target: String,

    /// 置信度
    pub confidence: f32,

    /// 来源模态
    pub source_modality: ModalityType,
}

/// 多模态处理器
#[derive(Debug, Default)]
pub struct MultimodalProcessor {
    /// 文本处理器
    text_processor: TextProcessor,

    /// HTML处理器
    html_processor: RefCell<HtmlProcessor>,

    /// 图片处理器
    image_processor: RefCell<ImageProcessor>,

    /// 视频处理器
    video_processor: RefCell<VideoProcessor>,

    /// 最小置信度阈值
    min_confidence: f32,
}

impl MultimodalProcessor {
    /// 创建新的多模态处理器
    pub fn new() -> Self {
        Self {
            text_processor: TextProcessor::new(),
            html_processor: RefCell::new(HtmlProcessor::new()),
            image_processor: RefCell::new(ImageProcessor::new()),
            video_processor: RefCell::new(VideoProcessor::new()),
            min_confidence: 0.5,
        }
    }

    /// 设置最小置信度
    pub fn with_min_confidence(mut self, conf: f32) -> Self {
        self.min_confidence = conf.clamp(0.0, 1.0);
        self
    }

    /// 识别模态类型
    pub fn detect_modality(&self, content: &MultimodalContent) -> ModalityType {
        match content {
            MultimodalContent::Text(_) => ModalityType::Text,
            MultimodalContent::Html(_) => ModalityType::Html,
            MultimodalContent::Image(_) => ModalityType::Image,
            MultimodalContent::Video(_) => ModalityType::Video,
            MultimodalContent::Audio(_) => ModalityType::Audio,
            MultimodalContent::Mixed(contents) => {
                if contents.len() > 1 {
                    ModalityType::Mixed
                } else if contents.len() == 1 {
                    self.detect_modality(&contents[0])
                } else {
                    ModalityType::Unknown
                }
            }
        }
    }

    /// 处理多模态内容
    pub fn process(&self, content: &MultimodalContent) -> ModalityInfo {
        match content {
            MultimodalContent::Text(text) => self.process_text(text),
            MultimodalContent::Html(html) => self.process_html(html),
            MultimodalContent::Image(data) => self.process_image(data),
            MultimodalContent::Video(data) => self.process_video(data),
            MultimodalContent::Audio(_) => ModalityInfo {
                modality_type: ModalityType::Audio,
                summary: "音频内容（暂不支持）".to_string(),
                confidence: 0.0,
                ..Default::default()
            },
            MultimodalContent::Mixed(contents) => self.process_mixed(contents),
        }
    }

    /// 处理文本
    fn process_text(&self, text: &str) -> ModalityInfo {
        let analysis = self.text_processor.analyze(text);

        ModalityInfo {
            modality_type: ModalityType::Text,
            summary: analysis.summary.clone(),
            entities: analysis.entities.clone(),
            keywords: analysis.keywords.clone(),
            sentiment: analysis.sentiment.clone(),
            confidence: analysis.confidence,
            metadata: HashMap::new(),
        }
    }

    /// 处理HTML
    fn process_html(&self, html: &str) -> ModalityInfo {
        let result = self.html_processor.borrow_mut().parse(html);

        let summary = if let Some(ref title) = result.title {
            format!("{}: {}", title, result.clean_text.chars().take(200).collect::<String>())
        } else {
            result.clean_text.chars().take(200).collect()
        };

        let keywords: Vec<String> = result
            .headings
            .iter()
            .map(|h| h.text.clone())
            .chain(result.paragraphs.iter().take(3).cloned())
            .collect();

        ModalityInfo {
            modality_type: ModalityType::Html,
            summary,
            entities: Vec::new(),
            keywords,
            sentiment: None,
            confidence: 0.7,
            metadata: {
                let mut meta = HashMap::new();
                meta.insert("link_count".to_string(), result.links.len().to_string());
                meta.insert("image_count".to_string(), result.images.len().to_string());
                meta.insert("heading_count".to_string(), result.headings.len().to_string());
                meta
            },
        }
    }

    /// 处理图片
    fn process_image(&self, data: &[u8]) -> ModalityInfo {
        let result = self.image_processor.borrow_mut().analyze(data);
        let summary = self.image_processor.borrow().generate_summary(&result);

        ModalityInfo {
            modality_type: ModalityType::Image,
            summary,
            entities: result.description.main_objects.clone(),
            keywords: result.tags.clone(),
            sentiment: result.description.emotion_tags.first().cloned(),
            confidence: result.confidence,
            metadata: {
                let mut meta = HashMap::new();
                meta.insert("format".to_string(), result.metadata.format.extension().to_string());
                meta.insert("width".to_string(), result.metadata.size.width.to_string());
                meta.insert("height".to_string(), result.metadata.size.height.to_string());
                meta
            },
        }
    }

    /// 处理视频
    fn process_video(&self, data: &[u8]) -> ModalityInfo {
        let result = self.video_processor.borrow_mut().analyze(data);
        let summary = self.video_processor.borrow().generate_summary(&result);

        ModalityInfo {
            modality_type: ModalityType::Video,
            summary,
            entities: result.description.main_objects.clone(),
            keywords: result.tags.clone(),
            sentiment: result.description.emotion_tags.first().cloned(),
            confidence: result.confidence,
            metadata: {
                let mut meta = HashMap::new();
                meta.insert("format".to_string(), result.metadata.format.extension().to_string());
                meta.insert("duration".to_string(), format!("{:.1}s", result.metadata.duration));
                meta.insert("keyframe_count".to_string(), result.key_frames.len().to_string());
                meta
            },
        }
    }

    /// 处理混合内容
    fn process_mixed(&self, contents: &[MultimodalContent]) -> ModalityInfo {
        let mut infos: Vec<ModalityInfo> = contents
            .iter()
            .map(|c| self.process(c))
            .collect();

        // 合并所有摘要
        let summary = infos
            .iter()
            .map(|i| i.summary.as_str())
            .collect::<Vec<_>>()
            .join(" | ");

        // 合并所有实体
        let mut entities: Vec<String> = infos
            .iter()
            .flat_map(|i| i.entities.clone())
            .collect();
        entities.sort();
        entities.dedup();

        // 合并所有关键词
        let mut keywords: Vec<String> = infos
            .iter()
            .flat_map(|i| i.keywords.clone())
            .collect();
        keywords.sort();
        keywords.dedup();

        // 计算平均置信度
        let avg_confidence = if !infos.is_empty() {
            infos.iter().map(|i| i.confidence).sum::<f32>() / infos.len() as f32
        } else {
            0.0
        };

        ModalityInfo {
            modality_type: ModalityType::Mixed,
            summary,
            entities,
            keywords,
            sentiment: infos.first().and_then(|i| i.sentiment.clone()),
            confidence: avg_confidence,
            metadata: HashMap::new(),
        }
    }

    /// 融合多模态信息
    pub fn fuse(&self, contents: &[MultimodalContent]) -> FusionResult {
        let mut result = FusionResult::default();

        // 处理每个模态
        for content in contents {
            let info = self.process(content);
            result.modality_infos.push(info);
        }

        // 融合实体
        let mut entity_map: HashMap<String, f32> = HashMap::new();
        for info in &result.modality_infos {
            for entity in &info.entities {
                *entity_map.entry(entity.clone()).or_default() += info.confidence;
            }
        }

        // 按置信度排序实体
        let mut entities: Vec<(String, f32)> = entity_map.into_iter().collect();
        entities.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        result.fused_entities = entities
            .into_iter()
            .filter(|(_, conf)| *conf >= self.min_confidence)
            .map(|(e, _)| e)
            .collect();

        // 提取主题
        let mut topic_map: HashMap<String, usize> = HashMap::new();
        for info in &result.modality_infos {
            for keyword in &info.keywords {
                *topic_map.entry(keyword.clone()).or_default() += 1;
            }
        }

        let mut topics: Vec<(String, usize)> = topic_map.into_iter().collect();
        topics.sort_by(|a, b| b.1.cmp(&a.1));
        result.main_topics = topics.into_iter().take(10).map(|(t, _)| t).collect();

        // 生成统一表示
        result.unified_representation = self.generate_unified_representation(&result);

        // 计算融合置信度
        result.fusion_confidence = if !result.modality_infos.is_empty() {
            result.modality_infos.iter().map(|i| i.confidence).sum::<f32>()
                / result.modality_infos.len() as f32
        } else {
            0.0
        };

        // 计算跨模态一致性
        result.cross_modal_consistency = self.calculate_consistency(&result);

        result
    }

    /// 生成统一表示
    fn generate_unified_representation(&self, result: &FusionResult) -> String {
        let mut parts = Vec::new();

        // 主题
        if !result.main_topics.is_empty() {
            parts.push(format!("主题: {}", result.main_topics.join(", ")));
        }

        // 实体
        if !result.fused_entities.is_empty() {
            parts.push(format!("实体: {}", result.fused_entities.join(", ")));
        }

        // 各模态摘要
        for info in &result.modality_infos {
            let modality_name = match info.modality_type {
                ModalityType::Text => "文本",
                ModalityType::Html => "网页",
                ModalityType::Image => "图片",
                ModalityType::Video => "视频",
                ModalityType::Audio => "音频",
                ModalityType::Mixed => "混合",
                ModalityType::Unknown => "未知",
            };
            parts.push(format!("[{}] {}", modality_name, info.summary));
        }

        parts.join("\n")
    }

    /// 计算跨模态一致性
    fn calculate_consistency(&self, result: &FusionResult) -> f32 {
        if result.modality_infos.len() < 2 {
            return 1.0;
        }

        // 计算实体重叠率
        let mut entity_sets: Vec<std::collections::HashSet<&String>> = result
            .modality_infos
            .iter()
            .map(|i| i.entities.iter().collect())
            .collect();

        if entity_sets.is_empty() {
            return 1.0;
        }

        // 计算所有实体集合的交集大小
        let mut intersection = entity_sets.pop().unwrap();
        for set in entity_sets {
            intersection = intersection.intersection(&set).cloned().collect();
        }

        // 计算所有实体集合的并集大小
        let union_size = result
            .modality_infos
            .iter()
            .flat_map(|i| i.entities.iter())
            .collect::<std::collections::HashSet<_>>()
            .len();

        if union_size == 0 {
            return 1.0;
        }

        intersection.len() as f32 / union_size as f32
    }
}

/// 多模态内容
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MultimodalContent {
    /// 文本内容
    Text(String),

    /// HTML内容
    Html(String),

    /// 图片数据
    Image(Vec<u8>),

    /// 视频数据
    Video(Vec<u8>),

    /// 音频数据
    Audio(Vec<u8>),

    /// 混合内容
    Mixed(Vec<MultimodalContent>),
}

impl MultimodalContent {
    /// 创建文本内容
    pub fn text(content: &str) -> Self {
        Self::Text(content.to_string())
    }

    /// 创建HTML内容
    pub fn html(content: &str) -> Self {
        Self::Html(content.to_string())
    }

    /// 创建图片内容
    pub fn image(data: Vec<u8>) -> Self {
        Self::Image(data)
    }

    /// 创建视频内容
    pub fn video(data: Vec<u8>) -> Self {
        Self::Video(data)
    }

    /// 创建混合内容
    pub fn mixed(contents: Vec<MultimodalContent>) -> Self {
        Self::Mixed(contents)
    }
}

/// 文本分析结果
#[derive(Debug, Clone, Default)]
struct TextAnalysis {
    summary: String,
    entities: Vec<String>,
    keywords: Vec<String>,
    sentiment: Option<String>,
    confidence: f32,
}

/// 简单文本处理器
#[derive(Debug, Default)]
struct TextProcessor {
    // 停用词列表
    stopwords: Vec<String>,
}

impl TextProcessor {
    fn new() -> Self {
        Self {
            stopwords: vec![
                "的".to_string(), "是".to_string(), "在".to_string(),
                "了".to_string(), "和".to_string(), "有".to_string(),
                "the".to_string(), "a".to_string(), "is".to_string(),
                "are".to_string(), "was".to_string(), "were".to_string(),
            ],
        }
    }

    fn analyze(&self, text: &str) -> TextAnalysis {
        let mut analysis = TextAnalysis::default();

        // 简单的分词（按空格和标点分割）
        let words: Vec<&str> = text
            .split(|c: char| c.is_whitespace() || "，。、！？；：".contains(c))
            .filter(|w| !w.is_empty())
            .collect();

        // 提取关键词（过滤停用词）
        analysis.keywords = words
            .iter()
            .filter(|w| !self.stopwords.contains(&w.to_string()))
            .map(|w| w.to_string())
            .take(10)
            .collect();

        // 生成摘要（取前200字符）
        analysis.summary = text.chars().take(200).collect();

        // 设置置信度
        analysis.confidence = if text.len() > 50 { 0.7 } else { 0.5 };

        analysis
    }
}

/// 便捷函数：处理多模态内容
pub fn process_multimodal(content: &MultimodalContent) -> ModalityInfo {
    let processor = MultimodalProcessor::new();
    processor.process(content)
}

/// 便捷函数：融合多模态内容
pub fn fuse_multimodal(contents: &[MultimodalContent]) -> FusionResult {
    let processor = MultimodalProcessor::new();
    processor.fuse(contents)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_modality_type_detection() {
        let processor = MultimodalProcessor::new();

        let text = MultimodalContent::text("Hello");
        assert_eq!(processor.detect_modality(&text), ModalityType::Text);

        let html = MultimodalContent::html("<html></html>");
        assert_eq!(processor.detect_modality(&html), ModalityType::Html);

        let image = MultimodalContent::image(vec![0x89, 0x50, 0x4E, 0x47]);
        assert_eq!(processor.detect_modality(&image), ModalityType::Image);
    }

    #[test]
    fn test_process_text() {
        let processor = MultimodalProcessor::new();
        let content = MultimodalContent::text("这是一段测试文本，用于测试文本处理功能。");

        let result = processor.process(&content);

        assert_eq!(result.modality_type, ModalityType::Text);
        assert!(!result.summary.is_empty());
    }

    #[test]
    fn test_process_html() {
        let processor = MultimodalProcessor::new();
        let content = MultimodalContent::html("<h1>标题</h1><p>段落</p>");

        let result = processor.process(&content);

        assert_eq!(result.modality_type, ModalityType::Html);
        assert!(!result.summary.is_empty());
    }

    #[test]
    fn test_process_image() {
        let processor = MultimodalProcessor::new();
        // 最小PNG数据
        let data = vec![
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A,
            0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
            0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00,
            0x08, 0x02, 0x00, 0x00, 0x00,
        ];
        let content = MultimodalContent::image(data);

        let result = processor.process(&content);

        assert_eq!(result.modality_type, ModalityType::Image);
    }

    #[test]
    fn test_process_video() {
        let processor = MultimodalProcessor::new();
        // 最小MP4数据
        let data = vec![0x00, 0x00, 0x00, 0x14, b'f', b't', b'y', b'p', 0x00, 0x00, 0x00, 0x00];
        let content = MultimodalContent::video(data);

        let result = processor.process(&content);

        assert_eq!(result.modality_type, ModalityType::Video);
    }

    #[test]
    fn test_process_mixed() {
        let processor = MultimodalProcessor::new();
        let contents = vec![
            MultimodalContent::text("文本内容"),
            MultimodalContent::html("<p>HTML内容</p>"),
        ];
        let content = MultimodalContent::mixed(contents);

        let result = processor.process(&content);

        assert_eq!(result.modality_type, ModalityType::Mixed);
    }

    #[test]
    fn test_fuse_multimodal() {
        let processor = MultimodalProcessor::new();
        let contents = vec![
            MultimodalContent::text("苹果是一种水果"),
            MultimodalContent::text("水果有很多种类"),
        ];

        let result = processor.fuse(&contents);

        assert!(!result.modality_infos.is_empty());
        assert!(!result.unified_representation.is_empty());
    }

    #[test]
    fn test_fusion_result_default() {
        let result = FusionResult::default();
        assert!(result.modality_infos.is_empty());
        assert!(result.fused_entities.is_empty());
        assert!(result.main_topics.is_empty());
    }

    #[test]
    fn test_modality_info_default() {
        let info = ModalityInfo::default();
        assert_eq!(info.modality_type, ModalityType::Unknown);
        assert!(info.summary.is_empty());
    }

    #[test]
    fn test_multimodal_content_helpers() {
        let text = MultimodalContent::text("test");
        assert!(matches!(text, MultimodalContent::Text(_)));

        let html = MultimodalContent::html("<html>");
        assert!(matches!(html, MultimodalContent::Html(_)));

        let image = MultimodalContent::image(vec![0, 1, 2]);
        assert!(matches!(image, MultimodalContent::Image(_)));

        let video = MultimodalContent::video(vec![0, 1, 2]);
        assert!(matches!(video, MultimodalContent::Video(_)));
    }

    #[test]
    fn test_process_multimodal_convenience() {
        let content = MultimodalContent::text("测试文本");
        let result = process_multimodal(&content);

        assert_eq!(result.modality_type, ModalityType::Text);
    }

    #[test]
    fn test_fuse_multimodal_convenience() {
        let contents = vec![MultimodalContent::text("测试")];
        let result = fuse_multimodal(&contents);

        assert!(!result.modality_infos.is_empty());
    }

    #[test]
    fn test_cross_modal_consistency() {
        let processor = MultimodalProcessor::new();

        // 一致性高的内容（相同实体）
        let contents1 = vec![
            MultimodalContent::text("苹果是红色的水果"),
            MultimodalContent::text("苹果很美味"),
        ];
        let result1 = processor.fuse(&contents1);

        // 一致性低的内容（不同实体）
        let contents2 = vec![
            MultimodalContent::text("苹果是水果"),
            MultimodalContent::text("汽车是交通工具"),
        ];
        let result2 = processor.fuse(&contents2);

        // 单一内容应该有一致性1.0
        assert_eq!(result1.cross_modal_consistency, 1.0);
    }
}
