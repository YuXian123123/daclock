//! 知识获取探针系统模块
//!
//! 此模块用于探测、嗅探和解析文件系统中的知识。
//! 包含六个核心组件：
//! 1. scanner - 目录扫描器，递归/非递归遍历目录
//! 2. sniffer - 文件魔数检测器，识别文件类型
//! 3. parser_loader - WASM解析器加载器，动态加载解析模块
//! 4. parser_generator - 自噬式解析器生成器，自动生成未知格式的解析器
//! 5. templates - 解析器代码模板库
//! 6. deep_codegen - 深度代码生成器，模板失败时的智能推理
//! 7. explore - 对话式自动递归学习，递归扫描并学习文件
//! 8. syntax_evolution - 语法进化模块，探索后自动发现语法公式

pub mod deep_codegen;
pub mod explore;
pub mod file_processor;
pub mod parser_generator;
pub mod parser_loader;
pub mod scanner;
pub mod sniffer;
pub mod syntax_evolution;
pub mod templates;

use std::path::PathBuf;
use thiserror::Error;

/// 发现的文件信息
#[derive(Debug, Clone, PartialEq)]
pub struct DiscoveredFile {
    /// 文件路径
    pub path: PathBuf,
    /// 文件魔数类型
    pub magic: String,
    /// 文件大小（字节）
    pub size: u64,
}

// 重新导出 scanner 模块的排序功能

/// 探针模块错误类型
#[derive(Error, Debug)]
pub enum ProbeError {
    #[error("IO错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("WASM模块错误: {0}")]
    Wasm(String),

    #[error("系统信息错误: {0}")]
    SysInfo(String),

    #[error("解析错误: {0}")]
    Parse(String),

    #[error("YAML错误: {0}")]
    Yaml(String),
}

impl From<wasmtime::Error> for ProbeError {
    fn from(err: wasmtime::Error) -> Self {
        ProbeError::Wasm(err.to_string())
    }
}

impl From<serde_yaml::Error> for ProbeError {
    fn from(err: serde_yaml::Error) -> Self {
        ProbeError::Yaml(err.to_string())
    }
}

// 注意: anyhow::Error 可以通过 to_string() 转换，但为了避免冲突，
// 直接使用 ProbeError::Wasm(err.to_string()) 来处理 wasmtime::Error
