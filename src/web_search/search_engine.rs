//! 搜索引擎统一接口
//!
//! 提供搜索引擎的统一创建和使用接口，
//! 支持本地知识库搜索和百度搜索。

use super::baidu_engine::{BaiduConfig, BaiduSearchEngine, LocalSearchEngine, SearchResult};
use std::sync::Arc;
use std::sync::RwLock;
use crate::probe::parser_generator::FactStore;

/// 搜索引擎配置
#[derive(Debug, Clone)]
pub struct SearchConfig {
    /// 搜索引擎类型："local" 或 "baidu"
    pub engine: String,
    /// 本地搜索最大结果数
    pub local_max_results: usize,
    /// 百度搜索最大结果数
    pub baidu_max_results: usize,
    /// 百度搜索冷却时间（秒）
    pub baidu_cooldown: u64,
    /// 是否优先使用百度百科
    pub prefer_baike: bool,
}

impl Default for SearchConfig {
    fn default() -> Self {
        Self {
            engine: "local".to_string(),
            local_max_results: 10,
            baidu_max_results: 5,
            baidu_cooldown: 3,
            prefer_baike: true,
        }
    }
}

impl SearchConfig {
    /// 从配置文件加载
    pub fn from_config() -> Self {
        // 尝试读取配置文件
        let config_content = std::fs::read_to_string("config/da_clock.toml")
            .unwrap_or_default();

        let mut config = Self::default();

        // 简单解析配置文件
        for line in config_content.lines() {
            let line = line.trim();

            if line.starts_with("engine = ") {
                let value = line.strip_prefix("engine = ").unwrap_or("");
                config.engine = value.trim_matches('"').to_string();
            } else if line.starts_with("local_max_results = ") {
                if let Ok(v) = line.strip_prefix("local_max_results = ").unwrap_or("").parse() {
                    config.local_max_results = v;
                }
            } else if line.starts_with("max_results = ") {
                if let Ok(v) = line.strip_prefix("max_results = ").unwrap_or("").parse() {
                    config.baidu_max_results = v;
                }
            } else if line.starts_with("cooldown_seconds = ") {
                if let Ok(v) = line.strip_prefix("cooldown_seconds = ").unwrap_or("").parse() {
                    config.baidu_cooldown = v;
                }
            } else if line.starts_with("prefer_baike = ") {
                if let Ok(v) = line.strip_prefix("prefer_baike = ").unwrap_or("").parse() {
                    config.prefer_baike = v;
                }
            }
        }

        config
    }
}

/// 搜索引擎 Trait
pub trait SearchEngine: Send + Sync {
    /// 执行搜索
    fn search(&mut self, query: &str) -> Vec<SearchResult>;

    /// 获取引擎名称
    fn name(&self) -> &str;
}

/// 本地搜索引擎包装
pub struct LocalSearchEngineWrapper {
    engine: LocalSearchEngine,
    knowledge: Arc<RwLock<FactStore>>,
}

impl LocalSearchEngineWrapper {
    /// 创建新的本地搜索引擎包装
    pub fn new(max_results: usize, knowledge: Arc<RwLock<FactStore>>) -> Self {
        Self {
            engine: LocalSearchEngine::new(max_results),
            knowledge,
        }
    }
}

impl SearchEngine for LocalSearchEngineWrapper {
    fn search(&mut self, query: &str) -> Vec<SearchResult> {
        println!("[本地搜索] 搜索知识库：{}", query);

        let knowledge = self.knowledge.read().unwrap();
        let mut results = Vec::new();

        // 在知识库中搜索相关内容
        for (id, content) in knowledge.facts() {
            if content.contains(query) {
                let result = SearchResult::new(
                    id.clone(),
                    format!("local://{}", id),
                    content.chars().take(500).collect(),
                    "local",
                );
                results.push(result);

                if results.len() >= self.engine.max_results {
                    break;
                }
            }
        }

        println!("[本地搜索] 找到 {} 条相关结果", results.len());
        results
    }

    fn name(&self) -> &str {
        "local"
    }
}

/// 百度搜索引擎包装
pub struct BaiduSearchEngineWrapper {
    engine: BaiduSearchEngine,
}

impl BaiduSearchEngineWrapper {
    /// 创建新的百度搜索引擎包装
    pub fn new(config: BaiduConfig) -> Self {
        Self {
            engine: BaiduSearchEngine::new(config),
        }
    }
}

impl SearchEngine for BaiduSearchEngineWrapper {
    fn search(&mut self, query: &str) -> Vec<SearchResult> {
        self.engine.search(query)
    }

    fn name(&self) -> &str {
        "baidu"
    }
}

/// 创建搜索引擎
///
/// 根据配置创建对应的搜索引擎实例
pub fn create_search_engine(
    config: &SearchConfig,
    knowledge: Option<Arc<RwLock<FactStore>>>,
) -> Box<dyn SearchEngine> {
    match config.engine.as_str() {
        "baidu" => {
            let baidu_config = BaiduConfig {
                max_results: config.baidu_max_results,
                cooldown_seconds: config.baidu_cooldown,
                prefer_baike: config.prefer_baike,
            };
            println!("[搜索引擎] 创建百度搜索引擎");
            Box::new(BaiduSearchEngineWrapper::new(baidu_config))
        }
        _ => {
            let knowledge = knowledge.unwrap_or_else(|| {
                Arc::new(RwLock::new(FactStore::default()))
            });
            println!("[搜索引擎] 创建本地搜索引擎");
            Box::new(LocalSearchEngineWrapper::new(config.local_max_results, knowledge))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_config_default() {
        let config = SearchConfig::default();
        assert_eq!(config.engine, "local");
        assert_eq!(config.local_max_results, 10);
        assert_eq!(config.baidu_max_results, 5);
    }

    #[test]
    fn test_create_local_engine() {
        let config = SearchConfig::default();
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let engine = create_search_engine(&config, Some(knowledge));
        assert_eq!(engine.name(), "local");
    }

    #[test]
    fn test_create_baidu_engine() {
        let config = SearchConfig {
            engine: "baidu".to_string(),
            ..Default::default()
        };
        let engine = create_search_engine(&config, None);
        assert_eq!(engine.name(), "baidu");
    }

    #[test]
    fn test_local_search_engine_wrapper() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));

        // 添加测试数据
        {
            let mut kb = knowledge.write().unwrap();
            kb.add_fact("test_1".to_string(), "量子纠缠是量子力学中的重要概念".to_string(), vec![]);
            kb.add_fact("test_2".to_string(), "人工智能正在快速发展".to_string(), vec![]);
        }

        let mut engine = LocalSearchEngineWrapper::new(10, knowledge);
        let results = engine.search("量子");

        assert_eq!(results.len(), 1);
        assert!(results[0].snippet.contains("量子"));
    }

    #[test]
    fn test_search_result_from_local() {
        let result = SearchResult::new(
            "test_id".to_string(),
            "local://test_id".to_string(),
            "测试内容".to_string(),
            "local",
        );

        assert_eq!(result.source_type, "local");
        assert_eq!(result.title, "test_id");
    }
}
