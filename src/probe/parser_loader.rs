//! WASM解析器加载器模块
//!
//! 动态加载和管理WASM格式的解析器模块。
//! 支持蓝图匹配与验证功能。

// 预留功能模块
#![allow(dead_code)]

use crate::probe::parser_generator::ParserBlueprint;
use crate::probe::ProbeError;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tokio::fs;
use wasmtime::Engine;

/// WASM解析器加载器
pub struct ParserLoader {
    engine: Engine,
    parsers_dir: PathBuf,
    /// 蓝图缓存（格式名 -> 蓝图）
    blueprints: HashMap<String, ParserBlueprint>,
}

impl ParserLoader {
    /// 创建新的解析器加载器
    ///
    /// # 参数
    /// - `parsers_dir`: 解析器WASM文件所在的目录
    ///
    /// # 返回
    /// - `Ok(ParserLoader)`: 加载器实例
    /// - `Err(ProbeError)`: 创建过程中发生错误
    pub fn new(parsers_dir: &str) -> Result<Self, ProbeError> {
        let engine = Engine::default();
        let parsers_dir = Path::new(parsers_dir).to_path_buf();

        Ok(Self {
            engine,
            parsers_dir,
            blueprints: HashMap::new(),
        })
    }

    /// 加载所有解析器
    ///
    /// 扫描parsers_dir目录下的所有.wasm文件并加载
    ///
    /// # 返回
    /// - `Ok(usize)`: 成功加载的解析器数量
    /// - `Err(ProbeError)`: 加载过程中发生错误
    pub async fn load_all(&mut self) -> Result<usize, ProbeError> {
        // 创建解析器目录（如果不存在）
        if !self.parsers_dir.exists() {
            fs::create_dir_all(&self.parsers_dir).await?;
            println!("创建解析器目录: {}", self.parsers_dir.display());
            return Ok(0);
        }

        let mut count = 0;

        // 扫描目录
        let mut entries = fs::read_dir(&self.parsers_dir).await?;

        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();

            // 只处理.wasm文件
            if path.extension().is_some_and(|ext| ext == "wasm") {
                if let Some(filename) = path.file_stem() {
                    let parser_name = filename.to_string_lossy().to_string();

                    // 尝试匹配蓝图
                    if let Some(blueprint) = self.match_parser_with_blueprint(&parser_name) {
                        println!(
                            "[自噬] 发现外部解析器 \"{}.wasm\"，匹配到蓝图 \"{}\"，启用。",
                            parser_name, blueprint.format_name
                        );
                    } else {
                        println!(
                            "[自噬] 发现外部解析器 \"{}.wasm\"，无匹配蓝图。",
                            parser_name
                        );
                    }

                    count += 1;
                }
            }
        }

        Ok(count)
    }

    /// 加载蓝图
    ///
    /// 从parsers/generated/目录加载所有蓝图文件
    ///
    /// # 返回
    /// - `Ok(usize)`: 成功加载的蓝图数量
    /// - `Err(ProbeError)`: 加载过程中发生错误
    pub async fn load_blueprints(&mut self) -> Result<usize, ProbeError> {
        let generated_dir = self.parsers_dir.join("generated");

        if !generated_dir.exists() {
            fs::create_dir_all(&generated_dir).await?;
            return Ok(0);
        }

        let mut count = 0;
        let mut entries = fs::read_dir(&generated_dir).await?;

        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();

            if path
                .extension()
                .is_some_and(|ext| ext == "yaml" || ext == "yml")
            {
                match self.load_blueprint(&path).await {
                    Ok(blueprint) => {
                        self.blueprints
                            .insert(blueprint.format_name.clone(), blueprint);
                        count += 1;
                    }
                    Err(e) => {
                        eprintln!("[警告] 加载蓝图失败 {}: {}", path.display(), e);
                    }
                }
            }
        }

        println!("[自噬] 加载了 {} 个蓝图", count);
        Ok(count)
    }

    /// 加载单个蓝图
    async fn load_blueprint(&self, path: &Path) -> Result<ParserBlueprint, ProbeError> {
        let content = fs::read_to_string(path).await?;
        let blueprint: ParserBlueprint = serde_yaml::from_str(&content)?;
        Ok(blueprint)
    }

    /// 当加载一个外部解析器 .wasm 时，检查是否存在匹配的蓝图
    ///
    /// # 参数
    /// - `parser_name`: 解析器名称（不含扩展名）
    ///
    /// # 返回
    /// - `Some(ParserBlueprint)`: 找到匹配的蓝图
    /// - `None`: 未找到匹配的蓝图
    pub fn match_parser_with_blueprint(&self, parser_name: &str) -> Option<ParserBlueprint> {
        // 查找格式名匹配的蓝图
        if let Some(blueprint) = self.blueprints.get(parser_name) {
            return Some(blueprint.clone());
        }

        // 尝试更宽松的匹配（忽略大小写）
        for (name, blueprint) in &self.blueprints {
            if name.to_lowercase() == parser_name.to_lowercase() {
                return Some(blueprint.clone());
            }
        }

        None
    }

    /// 获取已加载的蓝图数量
    pub fn blueprint_count(&self) -> usize {
        self.blueprints.len()
    }

    /// 获取引擎引用
    pub fn engine(&self) -> &Engine {
        &self.engine
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parser_loader_creation() {
        let loader = ParserLoader::new("parsers");
        assert!(loader.is_ok());
    }

    #[tokio::test]
    async fn test_load_blueprints_empty_dir() {
        let mut loader = ParserLoader::new("/tmp/test_parsers").unwrap();
        let count = loader.load_blueprints().await.unwrap();
        assert_eq!(count, 0);
    }
}
