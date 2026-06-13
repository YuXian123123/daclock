//! 图片内容处理器
//!
//! 分析图片内容，提取特征，支持多模态理解。
//!
//! ## 核心功能
//!
//! - 图片格式识别：识别常见图片格式
//! - 图片元数据提取：提取EXIF、尺寸等信息
//! - 图片特征描述：生成图片内容描述
//! - OCR支持：提取图片中的文字
//! - 图片分类：对图片进行分类

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 图片格式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ImageFormat {
    /// JPEG格式
    Jpeg,

    /// PNG格式
    Png,

    /// GIF格式
    Gif,

    /// BMP格式
    Bmp,

    /// WebP格式
    WebP,

    /// SVG格式
    Svg,

    /// TIFF格式
    Tiff,

    /// 未知格式
    Unknown,
}

impl ImageFormat {
    /// 从文件扩展名推断格式
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_lowercase().as_str() {
            "jpg" | "jpeg" => Self::Jpeg,
            "png" => Self::Png,
            "gif" => Self::Gif,
            "bmp" => Self::Bmp,
            "webp" => Self::WebP,
            "svg" => Self::Svg,
            "tiff" | "tif" => Self::Tiff,
            _ => Self::Unknown,
        }
    }

    /// 从MIME类型推断格式
    pub fn from_mime(mime: &str) -> Self {
        match mime.to_lowercase().as_str() {
            "image/jpeg" => Self::Jpeg,
            "image/png" => Self::Png,
            "image/gif" => Self::Gif,
            "image/bmp" => Self::Bmp,
            "image/webp" => Self::WebP,
            "image/svg+xml" => Self::Svg,
            "image/tiff" => Self::Tiff,
            _ => Self::Unknown,
        }
    }

    /// 获取MIME类型
    pub fn mime_type(&self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Gif => "image/gif",
            Self::Bmp => "image/bmp",
            Self::WebP => "image/webp",
            Self::Svg => "image/svg+xml",
            Self::Tiff => "image/tiff",
            Self::Unknown => "application/octet-stream",
        }
    }

    /// 获取文件扩展名
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::Gif => "gif",
            Self::Bmp => "bmp",
            Self::WebP => "webp",
            Self::Svg => "svg",
            Self::Tiff => "tiff",
            Self::Unknown => "bin",
        }
    }
}

/// 图片尺寸
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageSize {
    /// 宽度（像素）
    pub width: u32,

    /// 高度（像素）
    pub height: u32,
}

impl ImageSize {
    /// 创建新的尺寸
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// 计算宽高比
    pub fn aspect_ratio(&self) -> f64 {
        if self.height == 0 {
            return 0.0;
        }
        self.width as f64 / self.height as f64
    }

    /// 判断是否为横向
    pub fn is_landscape(&self) -> bool {
        self.width > self.height
    }

    /// 判断是否为纵向
    pub fn is_portrait(&self) -> bool {
        self.height > self.width
    }

    /// 判断是否为正方形
    pub fn is_square(&self) -> bool {
        self.width == self.height
    }

    /// 计算像素总数
    pub fn total_pixels(&self) -> u64 {
        self.width as u64 * self.height as u64
    }
}

/// 图片颜色模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ColorMode {
    /// RGB真彩色
    Rgb,

    /// RGBA带透明通道
    Rgba,

    /// 灰度图
    Grayscale,

    /// 灰度带透明
    GrayscaleAlpha,

    /// 索引色
    Indexed,

    /// CMYK
    Cmyk,

    /// 未知
    Unknown,
}

/// 图片元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageMetadata {
    /// 图片格式
    pub format: ImageFormat,

    /// 尺寸
    pub size: ImageSize,

    /// 颜色模式
    pub color_mode: ColorMode,

    /// 位深度
    pub bit_depth: u8,

    /// 文件大小（字节）
    pub file_size: u64,

    /// EXIF数据
    pub exif: HashMap<String, String>,

    /// 颜色数量（GIF/PNG-8）
    pub color_count: Option<u32>,

    /// 是否有透明通道
    pub has_alpha: bool,

    /// 是否为动画
    pub is_animated: bool,

    /// 帧数（动画图片）
    pub frame_count: Option<u32>,
}

impl Default for ImageMetadata {
    fn default() -> Self {
        Self {
            format: ImageFormat::Unknown,
            size: ImageSize::new(0, 0),
            color_mode: ColorMode::Unknown,
            bit_depth: 8,
            file_size: 0,
            exif: HashMap::new(),
            color_count: None,
            has_alpha: false,
            is_animated: false,
            frame_count: None,
        }
    }
}

/// 图片内容描述
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageDescription {
    /// 主要对象
    pub main_objects: Vec<String>,

    /// 场景类型
    pub scene_type: Option<String>,

    /// 主色调
    pub dominant_colors: Vec<String>,

    /// 情感标签
    pub emotion_tags: Vec<String>,

    /// 文字内容（OCR）
    pub text_content: Vec<String>,

    /// 图片质量评分
    pub quality_score: f32,

    /// 是否为人脸图片
    pub has_faces: bool,

    /// 人脸数量
    pub face_count: u32,

    /// 是否包含文字
    pub has_text: bool,

    /// 是否为图表
    pub is_chart: bool,

    /// 图表类型（如果为图表）
    pub chart_type: Option<String>,
}

impl Default for ImageDescription {
    fn default() -> Self {
        Self {
            main_objects: Vec::new(),
            scene_type: None,
            dominant_colors: Vec::new(),
            emotion_tags: Vec::new(),
            text_content: Vec::new(),
            quality_score: 0.0,
            has_faces: false,
            face_count: 0,
            has_text: false,
            is_chart: false,
            chart_type: None,
        }
    }
}

/// 图片分析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageAnalysisResult {
    /// 元数据
    pub metadata: ImageMetadata,

    /// 内容描述
    pub description: ImageDescription,

    /// 标签
    pub tags: Vec<String>,

    /// 置信度
    pub confidence: f32,

    /// 处理时间（毫秒）
    pub processing_time_ms: u64,
}

/// 图片处理器
#[derive(Debug, Default)]
pub struct ImageProcessor {
    /// 是否启用OCR
    enable_ocr: bool,

    /// 是否启用人脸检测
    enable_face_detection: bool,

    /// 最大处理尺寸
    max_dimension: u32,

    /// 最小置信度阈值
    min_confidence: f32,
}

impl ImageProcessor {
    /// 创建新的图片处理器
    pub fn new() -> Self {
        Self {
            enable_ocr: true,
            enable_face_detection: true,
            max_dimension: 4096,
            min_confidence: 0.5,
        }
    }

    /// 设置是否启用OCR
    pub fn with_ocr(mut self, enable: bool) -> Self {
        self.enable_ocr = enable;
        self
    }

    /// 设置是否启用人脸检测
    pub fn with_face_detection(mut self, enable: bool) -> Self {
        self.enable_face_detection = enable;
        self
    }

    /// 设置最大处理尺寸
    pub fn with_max_dimension(mut self, dim: u32) -> Self {
        self.max_dimension = dim;
        self
    }

    /// 设置最小置信度
    pub fn with_min_confidence(mut self, conf: f32) -> Self {
        self.min_confidence = conf.clamp(0.0, 1.0);
        self
    }

    /// 分析图片数据
    pub fn analyze(&self, data: &[u8]) -> ImageAnalysisResult {
        let start = std::time::Instant::now();

        let mut result = ImageAnalysisResult {
            metadata: self.extract_metadata(data),
            description: ImageDescription::default(),
            tags: Vec::new(),
            confidence: 0.0,
            processing_time_ms: 0,
        };

        // 分析图片内容
        self.analyze_content(data, &mut result);

        result.processing_time_ms = start.elapsed().as_millis() as u64;
        result
    }

    /// 提取元数据
    fn extract_metadata(&self, data: &[u8]) -> ImageMetadata {
        let mut metadata = ImageMetadata::default();
        metadata.file_size = data.len() as u64;

        // 识别图片格式
        metadata.format = self.detect_format(data);

        // 提取尺寸（简化版）
        if let Some(size) = self.extract_size(data, metadata.format) {
            metadata.size = size;
        }

        // 检测是否有透明通道
        metadata.has_alpha = self.detect_alpha(data, metadata.format);

        metadata
    }

    /// 检测图片格式
    fn detect_format(&self, data: &[u8]) -> ImageFormat {
        if data.len() < 4 {
            return ImageFormat::Unknown;
        }

        // 检查文件头签名
        // JPEG: FF D8 FF
        if data[0] == 0xFF && data[1] == 0xD8 && data[2] == 0xFF {
            return ImageFormat::Jpeg;
        }

        // PNG: 89 50 4E 47
        if data[0] == 0x89 && data[1] == 0x50 && data[2] == 0x4E && data[3] == 0x47 {
            return ImageFormat::Png;
        }

        // GIF: 47 49 46 38
        if data[0] == 0x47 && data[1] == 0x49 && data[2] == 0x46 && data[3] == 0x38 {
            return ImageFormat::Gif;
        }

        // BMP: 42 4D
        if data[0] == 0x42 && data[1] == 0x4D {
            return ImageFormat::Bmp;
        }

        // WebP: 52 49 46 46 ... 57 45 42 50
        if data.len() >= 12 && data[0] == 0x52 && data[1] == 0x49 && data[2] == 0x46 && data[3] == 0x46
            && data[8] == 0x57 && data[9] == 0x45 && data[10] == 0x42 && data[11] == 0x50
        {
            return ImageFormat::WebP;
        }

        ImageFormat::Unknown
    }

    /// 提取图片尺寸（简化版）
    fn extract_size(&self, data: &[u8], format: ImageFormat) -> Option<ImageSize> {
        match format {
            ImageFormat::Png => {
                // PNG尺寸在IHDR块中（偏移16-24）
                if data.len() >= 24 {
                    let width = u32::from_be_bytes([data[16], data[17], data[18], data[19]]);
                    let height = u32::from_be_bytes([data[20], data[21], data[22], data[23]]);
                    return Some(ImageSize::new(width, height));
                }
            }
            ImageFormat::Gif => {
                // GIF尺寸在头部（偏移6-10）
                if data.len() >= 10 {
                    let width = u16::from_le_bytes([data[6], data[7]]) as u32;
                    let height = u16::from_le_bytes([data[8], data[9]]) as u32;
                    return Some(ImageSize::new(width, height));
                }
            }
            ImageFormat::Bmp => {
                // BMP尺寸在头部（偏移18-26）
                if data.len() >= 26 {
                    let width = u32::from_le_bytes([data[18], data[19], data[20], data[21]]);
                    let height = u32::from_le_bytes([data[22], data[23], data[24], data[25]]);
                    return Some(ImageSize::new(width, height));
                }
            }
            ImageFormat::Jpeg => {
                // JPEG尺寸需要解析标记，这里简化处理
                // 实际实现需要解析SOF标记
            }
            _ => {}
        }
        None
    }

    /// 检测是否有透明通道
    fn detect_alpha(&self, data: &[u8], format: ImageFormat) -> bool {
        match format {
            ImageFormat::Png => {
                // PNG的颜色类型在IHDR块中（偏移25）
                if data.len() >= 26 {
                    let color_type = data[25];
                    // 4 = 带alpha的灰度, 6 = 带alpha的RGB
                    return color_type == 4 || color_type == 6;
                }
                false
            }
            ImageFormat::Gif => {
                // GIF可能有透明色（通过全局颜色表标志位）
                if data.len() >= 11 {
                    let packed = data[10];
                    // 位7表示有全局颜色表，位0表示有透明色索引
                    return (packed & 0x01) != 0;
                }
                false
            }
            ImageFormat::WebP => true, // WebP通常支持透明
            _ => false,
        }
    }

    /// 分析图片内容（简化版）
    fn analyze_content(&self, _data: &[u8], result: &mut ImageAnalysisResult) {
        // 简化版：基于元数据生成基本描述
        let metadata = &result.metadata;

        // 根据尺寸生成标签
        if metadata.size.is_landscape() {
            result.tags.push("横向图片".to_string());
        } else if metadata.size.is_portrait() {
            result.tags.push("纵向图片".to_string());
        } else if metadata.size.is_square() {
            result.tags.push("正方形图片".to_string());
        }

        // 根据分辨率分类
        let megapixels = metadata.size.total_pixels() as f64 / 1_000_000.0;
        if megapixels > 10.0 {
            result.tags.push("高分辨率".to_string());
            result.description.quality_score = 0.9;
        } else if megapixels > 5.0 {
            result.tags.push("中等分辨率".to_string());
            result.description.quality_score = 0.7;
        } else if megapixels > 1.0 {
            result.tags.push("标准分辨率".to_string());
            result.description.quality_score = 0.5;
        } else {
            result.tags.push("低分辨率".to_string());
            result.description.quality_score = 0.3;
        }

        // 根据格式生成标签
        result.tags.push(format!("{}格式", metadata.format.extension().to_uppercase()));

        if metadata.has_alpha {
            result.tags.push("透明背景".to_string());
        }

        // 设置基础置信度
        result.confidence = 0.5;
    }

    /// 从URL或路径加载图片
    pub fn load_from_path(&self, _path: &str) -> Option<Vec<u8>> {
        // 占位：实际实现需要文件I/O
        None
    }

    /// 生成图片摘要
    pub fn generate_summary(&self, result: &ImageAnalysisResult) -> String {
        let mut parts = Vec::new();

        // 格式和尺寸
        parts.push(format!(
            "{} x {} 像素的{}图片",
            result.metadata.size.width,
            result.metadata.size.height,
            result.metadata.format.extension().to_uppercase()
        ));

        // 文件大小
        let size_kb = result.metadata.file_size / 1024;
        if size_kb > 1024 {
            parts.push(format!("文件大小: {:.1} MB", size_kb as f64 / 1024.0));
        } else {
            parts.push(format!("文件大小: {} KB", size_kb));
        }

        // 主要对象
        if !result.description.main_objects.is_empty() {
            parts.push(format!("主要内容: {}", result.description.main_objects.join(", ")));
        }

        // 场景类型
        if let Some(ref scene) = result.description.scene_type {
            parts.push(format!("场景: {}", scene));
        }

        // 文字内容
        if !result.description.text_content.is_empty() {
            parts.push(format!("包含文字: {}", result.description.text_content.join("; ")));
        }

        parts.join("。")
    }
}

impl std::fmt::Display for ImageFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Jpeg => write!(f, "JPEG"),
            Self::Png => write!(f, "PNG"),
            Self::Gif => write!(f, "GIF"),
            Self::Bmp => write!(f, "BMP"),
            Self::WebP => write!(f, "WebP"),
            Self::Svg => write!(f, "SVG"),
            Self::Tiff => write!(f, "TIFF"),
            Self::Unknown => write!(f, "未知"),
        }
    }
}

/// 便捷函数：分析图片
pub fn analyze_image(data: &[u8]) -> ImageAnalysisResult {
    let processor = ImageProcessor::new();
    processor.analyze(data)
}

/// 便捷函数：检测图片格式
pub fn detect_image_format(data: &[u8]) -> ImageFormat {
    let processor = ImageProcessor::new();
    processor.detect_format(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_format_from_extension() {
        assert_eq!(ImageFormat::from_extension("jpg"), ImageFormat::Jpeg);
        assert_eq!(ImageFormat::from_extension("png"), ImageFormat::Png);
        assert_eq!(ImageFormat::from_extension("gif"), ImageFormat::Gif);
    }

    #[test]
    fn test_image_format_from_mime() {
        assert_eq!(ImageFormat::from_mime("image/jpeg"), ImageFormat::Jpeg);
        assert_eq!(ImageFormat::from_mime("image/png"), ImageFormat::Png);
    }

    #[test]
    fn test_image_format_mime_type() {
        assert_eq!(ImageFormat::Jpeg.mime_type(), "image/jpeg");
        assert_eq!(ImageFormat::Png.mime_type(), "image/png");
    }

    #[test]
    fn test_image_format_extension() {
        assert_eq!(ImageFormat::Jpeg.extension(), "jpg");
        assert_eq!(ImageFormat::Png.extension(), "png");
    }

    #[test]
    fn test_image_size_new() {
        let size = ImageSize::new(800, 600);
        assert_eq!(size.width, 800);
        assert_eq!(size.height, 600);
    }

    #[test]
    fn test_image_size_aspect_ratio() {
        let size = ImageSize::new(800, 600);
        let ratio = size.aspect_ratio();
        assert!((ratio - 1.333).abs() < 0.01);
    }

    #[test]
    fn test_image_size_orientation() {
        let landscape = ImageSize::new(800, 600);
        assert!(landscape.is_landscape());
        assert!(!landscape.is_portrait());

        let portrait = ImageSize::new(600, 800);
        assert!(portrait.is_portrait());
        assert!(!portrait.is_landscape());

        let square = ImageSize::new(600, 600);
        assert!(square.is_square());
    }

    #[test]
    fn test_image_size_total_pixels() {
        let size = ImageSize::new(1920, 1080);
        assert_eq!(size.total_pixels(), 2_073_600);
    }

    #[test]
    fn test_image_processor_new() {
        let processor = ImageProcessor::new();
        assert!(processor.enable_ocr);
        assert!(processor.enable_face_detection);
    }

    #[test]
    fn test_image_processor_detect_format_jpeg() {
        let processor = ImageProcessor::new();
        // JPEG文件头
        let data = vec![0xFF, 0xD8, 0xFF, 0xE0];
        assert_eq!(processor.detect_format(&data), ImageFormat::Jpeg);
    }

    #[test]
    fn test_image_processor_detect_format_png() {
        let processor = ImageProcessor::new();
        // PNG文件头
        let data = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
        assert_eq!(processor.detect_format(&data), ImageFormat::Png);
    }

    #[test]
    fn test_image_processor_detect_format_gif() {
        let processor = ImageProcessor::new();
        // GIF文件头
        let data = vec![0x47, 0x49, 0x46, 0x38, 0x39, 0x61];
        assert_eq!(processor.detect_format(&data), ImageFormat::Gif);
    }

    #[test]
    fn test_image_processor_detect_format_bmp() {
        let processor = ImageProcessor::new();
        // BMP文件头
        let data = vec![0x42, 0x4D, 0x00, 0x00];
        assert_eq!(processor.detect_format(&data), ImageFormat::Bmp);
    }

    #[test]
    fn test_image_processor_detect_format_webp() {
        let processor = ImageProcessor::new();
        // WebP文件头
        let data = vec![
            0x52, 0x49, 0x46, 0x46, 0x00, 0x00, 0x00, 0x00,
            0x57, 0x45, 0x42, 0x50,
        ];
        assert_eq!(processor.detect_format(&data), ImageFormat::WebP);
    }

    #[test]
    fn test_image_processor_extract_size_png() {
        let processor = ImageProcessor::new();
        // 构造最小PNG数据（包含IHDR）
        let mut data = vec![
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, // PNG签名
            0x00, 0x00, 0x00, 0x0D, // IHDR长度
            0x49, 0x48, 0x44, 0x52, // IHDR类型
            0x00, 0x00, 0x03, 0x20, // 宽度 = 800
            0x00, 0x00, 0x02, 0x58, // 高度 = 600
            0x08, 0x02, // 位深度和颜色类型
            0x00, 0x00, 0x00, // 压缩、滤波、隔行
        ];

        let size = processor.extract_size(&data, ImageFormat::Png);
        assert!(size.is_some());
        let size = size.unwrap();
        assert_eq!(size.width, 800);
        assert_eq!(size.height, 600);
    }

    #[test]
    fn test_image_processor_extract_size_gif() {
        let processor = ImageProcessor::new();
        // 构造最小GIF数据
        let data = vec![
            0x47, 0x49, 0x46, 0x38, 0x39, 0x61, // GIF89a签名
            0x20, 0x03, // 宽度 = 800 (小端)
            0x58, 0x02, // 高度 = 600 (小端)
        ];

        let size = processor.extract_size(&data, ImageFormat::Gif);
        assert!(size.is_some());
        let size = size.unwrap();
        assert_eq!(size.width, 800);
        assert_eq!(size.height, 600);
    }

    #[test]
    fn test_image_processor_analyze() {
        let processor = ImageProcessor::new();
        // 构造最小PNG数据
        let data = vec![
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A,
            0x00, 0x00, 0x00, 0x0D,
            0x49, 0x48, 0x44, 0x52,
            0x00, 0x00, 0x03, 0x20,
            0x00, 0x00, 0x02, 0x58,
            0x08, 0x02,
            0x00, 0x00, 0x00,
        ];

        let result = processor.analyze(&data);

        assert_eq!(result.metadata.format, ImageFormat::Png);
        assert_eq!(result.metadata.size.width, 800);
        assert_eq!(result.metadata.size.height, 600);
        assert!(!result.tags.is_empty());
    }

    #[test]
    fn test_image_processor_generate_summary() {
        let processor = ImageProcessor::new();
        let data = vec![
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A,
            0x00, 0x00, 0x00, 0x0D,
            0x49, 0x48, 0x44, 0x52,
            0x00, 0x00, 0x03, 0x20,
            0x00, 0x00, 0x02, 0x58,
            0x08, 0x02,
            0x00, 0x00, 0x00,
        ];

        let result = processor.analyze(&data);
        let summary = processor.generate_summary(&result);

        assert!(summary.contains("800"));
        assert!(summary.contains("600"));
        assert!(summary.contains("PNG"));
    }

    #[test]
    fn test_image_metadata_default() {
        let metadata = ImageMetadata::default();
        assert_eq!(metadata.format, ImageFormat::Unknown);
        assert_eq!(metadata.size.width, 0);
        assert_eq!(metadata.size.height, 0);
    }

    #[test]
    fn test_image_description_default() {
        let desc = ImageDescription::default();
        assert!(desc.main_objects.is_empty());
        assert!(desc.scene_type.is_none());
        assert_eq!(desc.quality_score, 0.0);
    }

    #[test]
    fn test_analyze_image_convenience() {
        let data = vec![
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A,
            0x00, 0x00, 0x00, 0x0D,
            0x49, 0x48, 0x44, 0x52,
            0x00, 0x00, 0x01, 0x00,
            0x00, 0x00, 0x01, 0x00,
            0x08, 0x02,
            0x00, 0x00, 0x00,
        ];

        let result = analyze_image(&data);
        assert_eq!(result.metadata.format, ImageFormat::Png);
    }

    #[test]
    fn test_detect_image_format_convenience() {
        let data = vec![0xFF, 0xD8, 0xFF, 0xE0];
        assert_eq!(detect_image_format(&data), ImageFormat::Jpeg);
    }
}
