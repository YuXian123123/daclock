//! 抄袭检测模块
//!
//! 实现三层抄袭检测架构：
//! 1. 快速指纹过滤（SimHash）
//! 2. 结构相似度分析（利用现有解析器）
//! 3. 深度语义检测（MinHash + LSH）
//!
//! 三维裁决标准：
//! - 相似度 < 20%: 原创
//! - 相似度 20%-40%: 灵感借鉴
//! - 相似度 40%-60%: 可疑（需人工复核）
//! - 相似度 60%-80%: 改写抄袭
//! - 相似度 > 80%: 直接抄袭

pub mod types;
pub mod fingerprint;
pub mod detector;

pub use types::{PlagiarismResult, VerdictType, MatchInfo, MatchDetail, MatchType, TextRange};
pub use fingerprint::FingerprintGenerator;
pub use detector::{SimHashDetector, SourceMetadata};
