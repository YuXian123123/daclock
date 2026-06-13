//! 视频内容处理器
//!
//! 分析视频内容，提取特征，支持多模态理解。
//!
//! ## 核心功能
//!
//! - 视频格式识别：识别常见视频格式
//! - 视频元数据提取：提取时长、分辨率、编码等信息
//! - 关键帧提取：提取视频关键帧
//! - 视频内容描述：生成视频内容描述
//! - 字幕提取：提取视频字幕

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 视频格式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VideoFormat {
    /// MP4格式
    Mp4,

    /// WebM格式
    WebM,

    /// AVI格式
    Avi,

    /// MOV格式 (QuickTime)
    Mov,

    /// MKV格式 (Matroska)
    Mkv,

    /// FLV格式
    Flv,

    /// WMV格式
    Wmv,

    /// MPEG格式
    Mpeg,

    /// 3GP格式
    ThreeGp,

    /// 未知格式
    Unknown,
}

impl VideoFormat {
    /// 从文件扩展名推断格式
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_lowercase().as_str() {
            "mp4" | "m4v" => Self::Mp4,
            "webm" => Self::WebM,
            "avi" => Self::Avi,
            "mov" | "qt" => Self::Mov,
            "mkv" => Self::Mkv,
            "flv" => Self::Flv,
            "wmv" => Self::Wmv,
            "mpeg" | "mpg" => Self::Mpeg,
            "3gp" | "3g2" => Self::ThreeGp,
            _ => Self::Unknown,
        }
    }

    /// 从MIME类型推断格式
    pub fn from_mime(mime: &str) -> Self {
        match mime.to_lowercase().as_str() {
            "video/mp4" => Self::Mp4,
            "video/webm" => Self::WebM,
            "video/x-msvideo" => Self::Avi,
            "video/quicktime" => Self::Mov,
            "video/x-matroska" => Self::Mkv,
            "video/x-flv" => Self::Flv,
            "video/x-ms-wmv" => Self::Wmv,
            "video/mpeg" => Self::Mpeg,
            "video/3gpp" => Self::ThreeGp,
            _ => Self::Unknown,
        }
    }

    /// 获取MIME类型
    pub fn mime_type(&self) -> &'static str {
        match self {
            Self::Mp4 => "video/mp4",
            Self::WebM => "video/webm",
            Self::Avi => "video/x-msvideo",
            Self::Mov => "video/quicktime",
            Self::Mkv => "video/x-matroska",
            Self::Flv => "video/x-flv",
            Self::Wmv => "video/x-ms-wmv",
            Self::Mpeg => "video/mpeg",
            Self::ThreeGp => "video/3gpp",
            Self::Unknown => "application/octet-stream",
        }
    }

    /// 获取文件扩展名
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::WebM => "webm",
            Self::Avi => "avi",
            Self::Mov => "mov",
            Self::Mkv => "mkv",
            Self::Flv => "flv",
            Self::Wmv => "wmv",
            Self::Mpeg => "mpeg",
            Self::ThreeGp => "3gp",
            Self::Unknown => "bin",
        }
    }
}

/// 视频分辨率
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoResolution {
    /// 宽度（像素）
    pub width: u32,

    /// 高度（像素）
    pub height: u32,
}

impl VideoResolution {
    /// 创建新的分辨率
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// 判断是否为高清（720p及以上）
    pub fn is_hd(&self) -> bool {
        self.height >= 720
    }

    /// 判断是否为全高清（1080p及以上）
    pub fn is_full_hd(&self) -> bool {
        self.height >= 1080
    }

    /// 判断是否为4K
    pub fn is_4k(&self) -> bool {
        self.height >= 2160 || self.width >= 3840
    }

    /// 获取分辨率名称
    pub fn name(&self) -> &'static str {
        if self.is_4k() {
            "4K"
        } else if self.height >= 1440 {
            "2K"
        } else if self.is_full_hd() {
            "1080p"
        } else if self.is_hd() {
            "720p"
        } else if self.height >= 480 {
            "480p"
        } else if self.height >= 360 {
            "360p"
        } else {
            "低分辨率"
        }
    }
}

/// 视频编码
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VideoCodec {
    /// H.264/AVC
    H264,

    /// H.265/HEVC
    H265,

    /// VP8
    Vp8,

    /// VP9
    Vp9,

    /// AV1
    Av1,

    /// MPEG-2
    Mpeg2,

    /// MPEG-4
    Mpeg4,

    /// 未知
    Unknown,
}

/// 音频编码
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AudioCodec {
    /// AAC
    Aac,

    /// MP3
    Mp3,

    /// Opus
    Opus,

    /// Vorbis
    Vorbis,

    /// FLAC
    Flac,

    /// WAV/PCM
    Pcm,

    /// 未知
    Unknown,
}

/// 视频元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoMetadata {
    /// 视频格式
    pub format: VideoFormat,

    /// 分辨率
    pub resolution: VideoResolution,

    /// 时长（秒）
    pub duration: f64,

    /// 帧率
    pub frame_rate: f64,

    /// 视频编码
    pub video_codec: VideoCodec,

    /// 音频编码
    pub audio_codec: AudioCodec,

    /// 文件大小（字节）
    pub file_size: u64,

    /// 比特率（kbps）
    pub bitrate: u32,

    /// 音频采样率
    pub audio_sample_rate: u32,

    /// 音频声道数
    pub audio_channels: u32,

    /// 是否有字幕
    pub has_subtitles: bool,

    /// 字幕语言列表
    pub subtitle_languages: Vec<String>,

    /// 创建时间
    pub creation_time: Option<String>,

    /// 位置信息
    pub location: Option<String>,
}

impl Default for VideoMetadata {
    fn default() -> Self {
        Self {
            format: VideoFormat::Unknown,
            resolution: VideoResolution::new(0, 0),
            duration: 0.0,
            frame_rate: 0.0,
            video_codec: VideoCodec::Unknown,
            audio_codec: AudioCodec::Unknown,
            file_size: 0,
            bitrate: 0,
            audio_sample_rate: 0,
            audio_channels: 0,
            has_subtitles: false,
            subtitle_languages: Vec::new(),
            creation_time: None,
            location: None,
        }
    }
}

/// 关键帧信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyFrame {
    /// 时间戳（秒）
    pub timestamp: f64,

    /// 帧序号
    pub frame_number: u64,

    /// 帧类型
    pub frame_type: KeyFrameType,

    /// 描述（可选）
    pub description: Option<String>,
}

/// 关键帧类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KeyFrameType {
    /// I帧（关键帧）
    IFrame,

    /// 场景切换
    SceneChange,

    /// 人脸出现
    FaceAppear,

    /// 文字出现
    TextAppear,

    /// 运动突变
    MotionChange,

    /// 自定义
    Custom,
}

/// 视频内容描述
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoDescription {
    /// 主要内容类型
    pub content_type: Option<String>,

    /// 场景描述
    pub scenes: Vec<SceneInfo>,

    /// 主要对象
    pub main_objects: Vec<String>,

    /// 主要人物
    pub main_people: Vec<String>,

    /// 动作描述
    pub actions: Vec<String>,

    /// 情感标签
    pub emotion_tags: Vec<String>,

    /// 文字内容（OCR）
    pub text_content: Vec<String>,

    /// 音频转写（ASR）
    pub audio_transcription: Option<String>,

    /// 视频质量评分
    pub quality_score: f32,
}

impl Default for VideoDescription {
    fn default() -> Self {
        Self {
            content_type: None,
            scenes: Vec::new(),
            main_objects: Vec::new(),
            main_people: Vec::new(),
            actions: Vec::new(),
            emotion_tags: Vec::new(),
            text_content: Vec::new(),
            audio_transcription: None,
            quality_score: 0.0,
        }
    }
}

/// 场景信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneInfo {
    /// 开始时间
    pub start_time: f64,

    /// 结束时间
    pub end_time: f64,

    /// 场景描述
    pub description: String,

    /// 场景标签
    pub tags: Vec<String>,
}

/// 视频分析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoAnalysisResult {
    /// 元数据
    pub metadata: VideoMetadata,

    /// 内容描述
    pub description: VideoDescription,

    /// 关键帧列表
    pub key_frames: Vec<KeyFrame>,

    /// 标签
    pub tags: Vec<String>,

    /// 置信度
    pub confidence: f32,

    /// 处理时间（毫秒）
    pub processing_time_ms: u64,
}

/// 视频处理器
#[derive(Debug, Default)]
pub struct VideoProcessor {
    /// 是否启用关键帧提取
    enable_keyframe_extraction: bool,

    /// 是否启用音频转写
    enable_audio_transcription: bool,

    /// 是否启用OCR
    enable_ocr: bool,

    /// 关键帧间隔（秒）
    keyframe_interval: f64,

    /// 最大处理时长（秒）
    max_duration: f64,
}

impl VideoProcessor {
    /// 创建新的视频处理器
    pub fn new() -> Self {
        Self {
            enable_keyframe_extraction: true,
            enable_audio_transcription: true,
            enable_ocr: true,
            keyframe_interval: 5.0,
            max_duration: 3600.0, // 1小时
        }
    }

    /// 设置是否启用关键帧提取
    pub fn with_keyframe_extraction(mut self, enable: bool) -> Self {
        self.enable_keyframe_extraction = enable;
        self
    }

    /// 设置是否启用音频转写
    pub fn with_audio_transcription(mut self, enable: bool) -> Self {
        self.enable_audio_transcription = enable;
        self
    }

    /// 设置关键帧间隔
    pub fn with_keyframe_interval(mut self, interval: f64) -> Self {
        self.keyframe_interval = interval.max(1.0);
        self
    }

    /// 分析视频数据
    pub fn analyze(&self, data: &[u8]) -> VideoAnalysisResult {
        let start = std::time::Instant::now();

        let mut result = VideoAnalysisResult {
            metadata: self.extract_metadata(data),
            description: VideoDescription::default(),
            key_frames: Vec::new(),
            tags: Vec::new(),
            confidence: 0.0,
            processing_time_ms: 0,
        };

        // 分析视频内容
        self.analyze_content(data, &mut result);

        // 提取关键帧（如果启用）
        if self.enable_keyframe_extraction {
            self.extract_keyframes(&mut result);
        }

        result.processing_time_ms = start.elapsed().as_millis() as u64;
        result
    }

    /// 提取元数据
    fn extract_metadata(&self, data: &[u8]) -> VideoMetadata {
        let mut metadata = VideoMetadata::default();
        metadata.file_size = data.len() as u64;

        // 识别视频格式
        metadata.format = self.detect_format(data);

        // 估算时长（基于文件大小）
        // 简化：假设平均比特率为 2Mbps
        if metadata.bitrate == 0 {
            metadata.bitrate = 2000; // 2Mbps
        }
        metadata.duration = (data.len() as f64 * 8.0) / (metadata.bitrate as f64 * 1000.0);

        metadata
    }

    /// 检测视频格式
    fn detect_format(&self, data: &[u8]) -> VideoFormat {
        if data.len() < 3 {
            return VideoFormat::Unknown;
        }

        // FLV: FLV signature (最短签名，优先检测)
        if &data[0..3] == b"FLV" {
            return VideoFormat::Flv;
        }

        // WebM/MKV: EBML header
        if data.len() >= 4 && data[0..4] == [0x1A, 0x45, 0xDF, 0xA3] {
            return VideoFormat::WebM;
        }

        // MP4: ftyp box at start
        if data.len() >= 8 && &data[4..8] == b"ftyp" {
            return VideoFormat::Mp4;
        }

        // AVI: RIFF....AVI
        if data.len() >= 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"AVI " {
            return VideoFormat::Avi;
        }

        // MOV/QuickTime: moov or mdat atom
        if data.len() >= 8 {
            let atom_type = &data[4..8];
            if atom_type == b"moov" || atom_type == b"mdat" || atom_type == b"wide" {
                return VideoFormat::Mov;
            }
        }

        VideoFormat::Unknown
    }

    /// 分析视频内容（简化版）
    fn analyze_content(&self, _data: &[u8], result: &mut VideoAnalysisResult) {
        let metadata = &result.metadata;

        // 根据时长生成标签
        if metadata.duration > 3600.0 {
            result.tags.push("长视频".to_string());
        } else if metadata.duration > 600.0 {
            result.tags.push("中长视频".to_string());
        } else if metadata.duration > 60.0 {
            result.tags.push("短视频".to_string());
        } else {
            result.tags.push("超短视频".to_string());
        }

        // 根据分辨率生成标签
        result.tags.push(format!("{}分辨率", metadata.resolution.name()));

        if metadata.resolution.is_4k() {
            result.tags.push("高清".to_string());
            result.description.quality_score = 0.9;
        } else if metadata.resolution.is_full_hd() {
            result.tags.push("高清".to_string());
            result.description.quality_score = 0.8;
        } else if metadata.resolution.is_hd() {
            result.tags.push("标清".to_string());
            result.description.quality_score = 0.6;
        } else {
            result.tags.push("低清".to_string());
            result.description.quality_score = 0.4;
        }

        // 根据格式生成标签
        result.tags.push(format!("{}格式", metadata.format.extension().to_uppercase()));

        // 设置基础置信度
        result.confidence = 0.5;
    }

    /// 提取关键帧（简化版）
    fn extract_keyframes(&self, result: &mut VideoAnalysisResult) {
        let duration = result.metadata.duration;
        let interval = self.keyframe_interval;

        // 按间隔生成关键帧
        let mut timestamp = 0.0;
        let mut frame_number = 0;

        while timestamp < duration {
            result.key_frames.push(KeyFrame {
                timestamp,
                frame_number,
                frame_type: KeyFrameType::IFrame,
                description: None,
            });
            timestamp += interval;
            frame_number += 1;
        }
    }

    /// 生成视频摘要
    pub fn generate_summary(&self, result: &VideoAnalysisResult) -> String {
        let mut parts = Vec::new();

        // 格式和分辨率
        parts.push(format!(
            "{} {}视频",
            result.metadata.resolution.name(),
            result.metadata.format.extension().to_uppercase()
        ));

        // 时长
        let duration = result.metadata.duration;
        if duration >= 3600.0 {
            let hours = (duration / 3600.0) as u32;
            let mins = ((duration % 3600.0) / 60.0) as u32;
            parts.push(format!("时长: {}小时{}分钟", hours, mins));
        } else if duration >= 60.0 {
            let mins = (duration / 60.0) as u32;
            let secs = (duration % 60.0) as u32;
            parts.push(format!("时长: {}分{}秒", mins, secs));
        } else {
            parts.push(format!("时长: {:.1}秒", duration));
        }

        // 文件大小
        let size_mb = result.metadata.file_size / (1024 * 1024);
        if size_mb > 1024 {
            parts.push(format!("文件大小: {:.1} GB", size_mb as f64 / 1024.0));
        } else {
            parts.push(format!("文件大小: {} MB", size_mb));
        }

        // 关键帧数量
        if !result.key_frames.is_empty() {
            parts.push(format!("关键帧: {} 个", result.key_frames.len()));
        }

        // 主要内容
        if let Some(ref content_type) = result.description.content_type {
            parts.push(format!("内容类型: {}", content_type));
        }

        // 音频转写
        if let Some(ref transcription) = result.description.audio_transcription {
            parts.push(format!("音频内容: {}", transcription));
        }

        parts.join("。")
    }
}

impl std::fmt::Display for VideoFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Mp4 => write!(f, "MP4"),
            Self::WebM => write!(f, "WebM"),
            Self::Avi => write!(f, "AVI"),
            Self::Mov => write!(f, "MOV"),
            Self::Mkv => write!(f, "MKV"),
            Self::Flv => write!(f, "FLV"),
            Self::Wmv => write!(f, "WMV"),
            Self::Mpeg => write!(f, "MPEG"),
            Self::ThreeGp => write!(f, "3GP"),
            Self::Unknown => write!(f, "未知"),
        }
    }
}

/// 便捷函数：分析视频
pub fn analyze_video(data: &[u8]) -> VideoAnalysisResult {
    let processor = VideoProcessor::new();
    processor.analyze(data)
}

/// 便捷函数：检测视频格式
pub fn detect_video_format(data: &[u8]) -> VideoFormat {
    let processor = VideoProcessor::new();
    processor.detect_format(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_video_format_from_extension() {
        assert_eq!(VideoFormat::from_extension("mp4"), VideoFormat::Mp4);
        assert_eq!(VideoFormat::from_extension("webm"), VideoFormat::WebM);
        assert_eq!(VideoFormat::from_extension("avi"), VideoFormat::Avi);
    }

    #[test]
    fn test_video_format_from_mime() {
        assert_eq!(VideoFormat::from_mime("video/mp4"), VideoFormat::Mp4);
        assert_eq!(VideoFormat::from_mime("video/webm"), VideoFormat::WebM);
    }

    #[test]
    fn test_video_format_mime_type() {
        assert_eq!(VideoFormat::Mp4.mime_type(), "video/mp4");
        assert_eq!(VideoFormat::WebM.mime_type(), "video/webm");
    }

    #[test]
    fn test_video_format_extension() {
        assert_eq!(VideoFormat::Mp4.extension(), "mp4");
        assert_eq!(VideoFormat::WebM.extension(), "webm");
    }

    #[test]
    fn test_video_resolution_new() {
        let res = VideoResolution::new(1920, 1080);
        assert_eq!(res.width, 1920);
        assert_eq!(res.height, 1080);
    }

    #[test]
    fn test_video_resolution_classification() {
        assert!(VideoResolution::new(3840, 2160).is_4k());
        assert!(VideoResolution::new(1920, 1080).is_full_hd());
        assert!(VideoResolution::new(1280, 720).is_hd());
        assert!(!VideoResolution::new(640, 480).is_hd());
    }

    #[test]
    fn test_video_resolution_name() {
        assert_eq!(VideoResolution::new(3840, 2160).name(), "4K");
        assert_eq!(VideoResolution::new(1920, 1080).name(), "1080p");
        assert_eq!(VideoResolution::new(1280, 720).name(), "720p");
        assert_eq!(VideoResolution::new(640, 480).name(), "480p");
    }

    #[test]
    fn test_video_processor_new() {
        let processor = VideoProcessor::new();
        assert!(processor.enable_keyframe_extraction);
        assert!(processor.enable_audio_transcription);
        assert!(processor.enable_ocr);
    }

    #[test]
    fn test_video_processor_detect_format_mp4() {
        let processor = VideoProcessor::new();
        // MP4文件头（ftyp box）
        let data = vec![0x00, 0x00, 0x00, 0x14, b'f', b't', b'y', b'p', 0x00, 0x00, 0x00, 0x00];
        assert_eq!(processor.detect_format(&data), VideoFormat::Mp4);
    }

    #[test]
    fn test_video_processor_detect_format_webm() {
        let processor = VideoProcessor::new();
        // WebM/MKV文件头（EBML）
        let data = vec![0x1A, 0x45, 0xDF, 0xA3, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(processor.detect_format(&data), VideoFormat::WebM);
    }

    #[test]
    fn test_video_processor_detect_format_avi() {
        let processor = VideoProcessor::new();
        // AVI文件头
        let data = vec![b'R', b'I', b'F', b'F', 0x00, 0x00, 0x00, 0x00, b'A', b'V', b'I', b' '];
        assert_eq!(processor.detect_format(&data), VideoFormat::Avi);
    }

    #[test]
    fn test_video_processor_detect_format_flv() {
        let processor = VideoProcessor::new();
        // FLV文件头
        let data = vec![b'F', b'L', b'V', 0x00];
        assert_eq!(processor.detect_format(&data), VideoFormat::Flv);
    }

    #[test]
    fn test_video_processor_analyze() {
        let processor = VideoProcessor::new();
        // 构造最小MP4数据
        let data = vec![0x00, 0x00, 0x00, 0x14, b'f', b't', b'y', b'p', 0x00, 0x00, 0x00, 0x00];

        let result = processor.analyze(&data);

        assert_eq!(result.metadata.format, VideoFormat::Mp4);
        assert!(!result.tags.is_empty());
    }

    #[test]
    fn test_video_processor_generate_summary() {
        let processor = VideoProcessor::new();
        let data = vec![0x00, 0x00, 0x00, 0x14, b'f', b't', b'y', b'p', 0x00, 0x00, 0x00, 0x00];

        let result = processor.analyze(&data);
        let summary = processor.generate_summary(&result);

        assert!(summary.contains("MP4"));
    }

    #[test]
    fn test_video_metadata_default() {
        let metadata = VideoMetadata::default();
        assert_eq!(metadata.format, VideoFormat::Unknown);
        assert_eq!(metadata.duration, 0.0);
    }

    #[test]
    fn test_video_description_default() {
        let desc = VideoDescription::default();
        assert!(desc.scenes.is_empty());
        assert!(desc.main_objects.is_empty());
    }

    #[test]
    fn test_keyframe_creation() {
        let frame = KeyFrame {
            timestamp: 5.0,
            frame_number: 150,
            frame_type: KeyFrameType::IFrame,
            description: Some("关键帧".to_string()),
        };

        assert_eq!(frame.timestamp, 5.0);
        assert_eq!(frame.frame_number, 150);
    }

    #[test]
    fn test_analyze_video_convenience() {
        let data = vec![0x00, 0x00, 0x00, 0x14, b'f', b't', b'y', b'p', 0x00, 0x00, 0x00, 0x00];
        let result = analyze_video(&data);
        assert_eq!(result.metadata.format, VideoFormat::Mp4);
    }

    #[test]
    fn test_detect_video_format_convenience() {
        let data = vec![0x00, 0x00, 0x00, 0x14, b'f', b't', b'y', b'p', 0x00, 0x00, 0x00, 0x00];
        assert_eq!(detect_video_format(&data), VideoFormat::Mp4);
    }

    #[test]
    fn test_video_processor_keyframe_extraction() {
        let processor = VideoProcessor::new()
            .with_keyframe_interval(2.0);

        let mut result = VideoAnalysisResult {
            metadata: VideoMetadata {
                duration: 10.0,
                ..Default::default()
            },
            description: VideoDescription::default(),
            key_frames: Vec::new(),
            tags: Vec::new(),
            confidence: 0.0,
            processing_time_ms: 0,
        };

        processor.extract_keyframes(&mut result);

        // 10秒视频，2秒间隔，应该有5-6个关键帧
        assert!(result.key_frames.len() >= 5);
    }
}
