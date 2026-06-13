//! 大时钟配置模块
//!
//! 提供统一的配置加载和管理接口。
//! 配置从 config/da_clock.toml 文件加载，如果文件不存在则使用默认值。

// 部分配置API待后续版本启用
#![allow(dead_code)]

use std::path::Path;
use std::sync::OnceLock;

/// 全局配置实例
static CONFIG: OnceLock<Config> = OnceLock::new();

/// 大时钟配置结构体
#[derive(Debug, Clone)]
#[derive(Default)]
pub struct Config {
    /// 画布配置
    pub canvas: CanvasConfig,
    /// 创造引擎配置
    pub creation: CreationConfig,
    /// 探针配置
    pub probe: ProbeConfig,
    /// 认知素解析器配置
    pub cognis: CognisConfig,
}

/// 画布配置
#[derive(Debug, Clone)]
pub struct CanvasConfig {
    /// 最大推理深度
    pub max_depth: usize,
    /// 并行分支阈值
    pub parallel_branch_threshold: f64,
    /// 默认置信度阈值
    pub default_confidence_threshold: f64,
    /// 最大并行分支数
    pub max_parallel_branches: usize,
}

impl Default for CanvasConfig {
    fn default() -> Self {
        Self {
            max_depth: 10,
            parallel_branch_threshold: 0.7,
            default_confidence_threshold: 0.7,
            max_parallel_branches: 3,
        }
    }
}

/// 创造引擎配置
#[derive(Debug, Clone)]
pub struct CreationConfig {
    /// 噪声比例
    pub noise_ratio: f64,
    /// 强相关性阈值
    pub strong_threshold: f64,
    /// 默认关系因子
    pub default_relation_factor: f64,
}

impl Default for CreationConfig {
    fn default() -> Self {
        Self {
            noise_ratio: 0.3,
            strong_threshold: 0.7,
            default_relation_factor: 0.5,
        }
    }
}

/// 探针配置
#[derive(Debug, Clone)]
pub struct ProbeConfig {
    /// 小文件阈值（字节）
    pub small_file_threshold: u64,
    /// 高熵目录列表
    pub high_entropy_dirs: Vec<String>,
    /// 测试数据排除目录
    pub test_exclude_dirs: Vec<String>,
}

impl Default for ProbeConfig {
    fn default() -> Self {
        Self {
            small_file_threshold: 10 * 1024, // 10KB
            high_entropy_dirs: vec![
                ".git".to_string(),
                "node_modules".to_string(),
                "target".to_string(),
                "__pycache__".to_string(),
                "dist".to_string(),
                "build".to_string(),
                "out".to_string(),
                ".cache".to_string(),
                ".npm".to_string(),
                ".cargo".to_string(),
                "vendor".to_string(),
                "third_party".to_string(),
                ".venv".to_string(),
                "venv".to_string(),
            ],
            test_exclude_dirs: vec![
                "test".to_string(),
                "tests".to_string(),
                "fuzz".to_string(),
                "corpus".to_string(),
                "testdata".to_string(),
                "test_data".to_string(),
                "testfixtures".to_string(),
                "__tests__".to_string(),
            ],
        }
    }
}

/// 认知素解析器配置
#[derive(Debug, Clone)]
pub struct CognisConfig {
    /// 最小解析成功比例阈值
    pub min_parse_success_ratio: f64,
    /// 最大编辑距离
    pub max_edit_distance: usize,
}

impl Default for CognisConfig {
    fn default() -> Self {
        Self {
            min_parse_success_ratio: 0.5,
            max_edit_distance: 2,
        }
    }
}


impl Config {
    /// 加载配置文件
    ///
    /// 尝试从 config/da_clock.toml 加载配置。
    /// 如果文件不存在或解析失败，返回默认配置。
    pub fn load() -> Self {
        let config_path = Path::new("config/da_clock.toml");

        if !config_path.exists() {
            return Self::default();
        }

        match std::fs::read_to_string(config_path) {
            Ok(content) => Self::parse_toml(&content),
            Err(_) => Self::default(),
        }
    }

    /// 解析 TOML 配置内容
    fn parse_toml(content: &str) -> Self {
        let mut config = Self::default();

        // 简单的 TOML 解析（不使用外部 crate）
        for line in content.lines() {
            let line = line.trim();

            // 跳过注释和空行
            if line.starts_with('#') || line.is_empty() || line.starts_with('[') {
                continue;
            }

            // 解析 key = value
            if let Some((key, value)) = line.split_once('=') {
                let key = key.trim();
                let value = value.trim();

                match key {
                    // Canvas 配置
                    "max_depth" => {
                        if let Ok(v) = value.parse() {
                            config.canvas.max_depth = v;
                        }
                    }
                    "parallel_branch_threshold" => {
                        if let Ok(v) = value.parse() {
                            config.canvas.parallel_branch_threshold = v;
                        }
                    }
                    "default_confidence_threshold" => {
                        if let Ok(v) = value.parse() {
                            config.canvas.default_confidence_threshold = v;
                        }
                    }
                    "max_parallel_branches" => {
                        if let Ok(v) = value.parse() {
                            config.canvas.max_parallel_branches = v;
                        }
                    }
                    // Creation 配置
                    "noise_ratio" => {
                        if let Ok(v) = value.parse() {
                            config.creation.noise_ratio = v;
                        }
                    }
                    "strong_threshold" => {
                        if let Ok(v) = value.parse() {
                            config.creation.strong_threshold = v;
                        }
                    }
                    "default_relation_factor" => {
                        if let Ok(v) = value.parse() {
                            config.creation.default_relation_factor = v;
                        }
                    }
                    // Probe 配置
                    "small_file_threshold" => {
                        if let Ok(v) = value.parse() {
                            config.probe.small_file_threshold = v;
                        }
                    }
                    // Cognis 配置
                    "min_parse_success_ratio" => {
                        if let Ok(v) = value.parse() {
                            config.cognis.min_parse_success_ratio = v;
                        }
                    }
                    "max_edit_distance" => {
                        if let Ok(v) = value.parse() {
                            config.cognis.max_edit_distance = v;
                        }
                    }
                    _ => {}
                }
            }
        }

        config
    }

    /// 获取全局配置实例
    pub fn global() -> &'static Config {
        CONFIG.get_or_init(Config::load)
    }

    /// 重新加载配置
    ///
    /// 用于运行时热重载配置。
    pub fn reload() -> &'static Config {
        // 注意：OnceLock 不支持真正的重新加载
        // 这里返回当前配置，实际应用中可能需要使用 RwLock
        CONFIG.get_or_init(Config::load)
    }
}

// 便捷访问函数

/// 获取画布最大推理深度
pub fn max_depth() -> usize {
    Config::global().canvas.max_depth
}

/// 获取并行分支阈值
pub fn parallel_branch_threshold() -> f64 {
    Config::global().canvas.parallel_branch_threshold
}

/// 获取噪声比例
pub fn noise_ratio() -> f64 {
    Config::global().creation.noise_ratio
}

/// 获取强相关性阈值
pub fn strong_threshold() -> f64 {
    Config::global().creation.strong_threshold
}

/// 获取小文件阈值
pub fn small_file_threshold() -> u64 {
    Config::global().probe.small_file_threshold
}

/// 获取高熵目录列表
pub fn high_entropy_dirs() -> &'static [String] {
    // 使用静态变量缓存
    static HIGH_ENTROPY_DIRS: OnceLock<Vec<String>> = OnceLock::new();
    HIGH_ENTROPY_DIRS.get_or_init(|| Config::global().probe.high_entropy_dirs.clone())
}

/// 获取测试数据排除目录列表
pub fn test_exclude_dirs() -> &'static [String] {
    static TEST_EXCLUDE_DIRS: OnceLock<Vec<String>> = OnceLock::new();
    TEST_EXCLUDE_DIRS.get_or_init(|| Config::global().probe.test_exclude_dirs.clone())
}

/// 获取最小解析成功比例
pub fn min_parse_success_ratio() -> f64 {
    Config::global().cognis.min_parse_success_ratio
}

/// 获取最大编辑距离
pub fn max_edit_distance() -> usize {
    Config::global().cognis.max_edit_distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.canvas.max_depth, 10);
        assert_eq!(config.creation.noise_ratio, 0.3);
        assert_eq!(config.probe.small_file_threshold, 10240);
        assert_eq!(config.cognis.min_parse_success_ratio, 0.5);
    }

    #[test]
    fn test_global_config() {
        let config = Config::global();
        assert!(config.canvas.max_depth > 0);
        assert!(config.creation.noise_ratio > 0.0);
    }

    #[test]
    fn test_convenience_functions() {
        assert!(max_depth() > 0);
        assert!(noise_ratio() > 0.0);
        assert!(small_file_threshold() > 0);
        assert!(min_parse_success_ratio() > 0.0);
    }

    #[test]
    fn test_parse_toml() {
        let content = r#"
[canvas]
max_depth = 15

[creation]
noise_ratio = 0.5

[cognis]
min_parse_success_ratio = 0.6
"#;
        let config = Config::parse_toml(content);
        assert_eq!(config.canvas.max_depth, 15);
        assert_eq!(config.creation.noise_ratio, 0.5);
        assert_eq!(config.cognis.min_parse_success_ratio, 0.6);
    }
}
