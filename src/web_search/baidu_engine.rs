//! 百度搜索引擎模块
//!
//! 实现百度搜索和百度百科摘要获取功能：
//! - 优先获取百度百科词条摘要
//! - 支持普通网页搜索
//! - 冷却时间控制，避免触发反爬机制
//! - 内容过滤，通过思想钢印审查

use chrono::{DateTime, Utc};
use scraper::{Selector, Html};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use sha2::{Sha256, Digest};

/// 搜索结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    /// 标题
    pub title: String,
    /// URL
    pub url: String,
    /// 摘要
    pub snippet: String,
    /// 来源类型："baike" 或 "web" 或 "local"
    pub source_type: String,
    /// 内容哈希
    pub content_hash: String,
    /// 获取时间
    pub retrieved_at: DateTime<Utc>,
}

impl SearchResult {
    /// 创建新的搜索结果
    pub fn new(title: String, url: String, snippet: String, source_type: &str) -> Self {
        let content_hash = Self::compute_hash(&title, &url, &snippet);
        Self {
            title,
            url,
            snippet,
            source_type: source_type.to_string(),
            content_hash,
            retrieved_at: Utc::now(),
        }
    }

    /// 计算内容哈希
    fn compute_hash(title: &str, url: &str, snippet: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(title.as_bytes());
        hasher.update(url.as_bytes());
        hasher.update(snippet.as_bytes());
        format!("{:x}", hasher.finalize())[..16].to_string()
    }
}

/// 百度搜索引擎配置
#[derive(Debug, Clone)]
pub struct BaiduConfig {
    /// 最大搜索结果数
    pub max_results: usize,
    /// 冷却时间（秒）
    pub cooldown_seconds: u64,
    /// 是否优先使用百度百科
    pub prefer_baike: bool,
}

impl Default for BaiduConfig {
    fn default() -> Self {
        Self {
            max_results: 5,
            cooldown_seconds: 3,
            prefer_baike: true,
        }
    }
}

/// 百度搜索引擎
pub struct BaiduSearchEngine {
    /// 最大结果数
    pub max_results: usize,
    /// 冷却时间
    cooldown: Duration,
    /// 上次请求时间
    last_request: Option<Instant>,
    /// 是否优先使用百度百科
    prefer_baike: bool,
}

impl BaiduSearchEngine {
    /// 创建新的百度搜索引擎
    pub fn new(config: BaiduConfig) -> Self {
        Self {
            max_results: config.max_results,
            cooldown: Duration::from_secs(config.cooldown_seconds),
            last_request: None,
            prefer_baike: config.prefer_baike,
        }
    }

    /// 执行 HTTP GET 请求
    fn http_get(&self, url: &str) -> Option<String> {
        match ureq::get(url)
            .set("User-Agent", "Mozilla/5.0 (Linux; Android 10; Mobile) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/91.0.4472.120 Mobile Safari/537.36")
            .timeout(std::time::Duration::from_secs(30))
            .call()
        {
            Ok(response) => {
                if response.status() == 200 {
                    response.into_string().ok()
                } else {
                    println!("[百度搜索] HTTP 状态码: {}", response.status());
                    None
                }
            }
            Err(e) => {
                println!("[百度搜索] 请求失败: {}", e);
                None
            }
        }
    }

    /// 执行搜索
    ///
    /// 如果 prefer_baike 为 true，先尝试百度百科
    /// 然后执行普通网页搜索
    pub fn search(&mut self, query: &str) -> Vec<SearchResult> {
        // 检查冷却时间
        if !self.check_cooldown() {
            println!("[百度搜索] 冷却中，跳过搜索");
            return Vec::new();
        }

        let mut results = Vec::new();

        // 优先尝试百度百科
        if self.prefer_baike {
            if let Some(baike_result) = self.fetch_baike_summary(query) {
                println!("[百度搜索] 百度百科命中：{}", query);
                results.push(baike_result);
                self.update_last_request();
            }
        }

        // 执行普通网页搜索
        if results.len() < self.max_results {
            let web_results = self.search_baidu_web(query);
            let remaining = self.max_results - results.len();
            results.extend(web_results.into_iter().take(remaining));
        }

        // 过滤结果
        results.into_iter()
            .filter(|r| self.is_safe_content(&r.snippet))
            .collect()
    }

    /// 获取百度百科摘要
    ///
    /// 访问移动版百度百科页面获取词条摘要
    fn fetch_baike_summary(&mut self, keyword: &str) -> Option<SearchResult> {
        let url = format!(
            "https://baike.baidu.com/item/{}",
            urlencoding::encode(keyword)
        );

        println!("[百度搜索] 尝试百度百科：{}", url);

        let html = self.http_get(&url)?;
        self.parse_baike_page(&html, &url, keyword)
    }

    /// 解析百度百科页面
    fn parse_baike_page(&self, html: &str, url: &str, keyword: &str) -> Option<SearchResult> {
        let document = Html::parse_document(html);

        // 尝试选择器：标题
        let title_selector = Selector::parse("h1, .lemmaTitle, .title").ok()?;
        let title = document
            .select(&title_selector)
            .next()
            .map(|el| el.text().collect::<String>())
            .unwrap_or_else(|| keyword.to_string())
            .trim()
            .to_string();

        // 尝试选择器：摘要内容
        let summary_selector = Selector::parse(".lemma-summary, .summary, .para").ok()?;
        let snippet = document
            .select(&summary_selector)
            .next()
            .map(|el| {
                el.text()
                    .collect::<String>()
                    .chars()
                    .take(500)
                    .collect::<String>()
            })
            .unwrap_or_default()
            .trim()
            .to_string();

        if snippet.is_empty() {
            return None;
        }

        Some(SearchResult::new(
            title,
            url.to_string(),
            snippet,
            "baike",
        ))
    }

    /// 执行百度网页搜索
    ///
    /// 使用百度搜索的网页搜索接口
    fn search_baidu_web(&mut self, query: &str) -> Vec<SearchResult> {
        let url = format!(
            "https://www.baidu.com/s?wd={}",
            urlencoding::encode(query)
        );

        println!("[百度搜索] 执行网页搜索：{}", query);

        match self.http_get(&url) {
            Some(html) => {
                self.update_last_request();
                self.parse_baidu_search_results(&html)
            }
            None => Vec::new(),
        }
    }

    /// 解析百度搜索结果页面
    fn parse_baidu_search_results(&self, html: &str) -> Vec<SearchResult> {
        let document = Html::parse_document(html);
        let mut results = Vec::new();

        // 搜索结果容器选择器
        let result_selector = match Selector::parse(".result, .c-container") {
            Ok(s) => s,
            Err(_) => return results,
        };

        for element in document.select(&result_selector).take(self.max_results) {
            // 提取标题
            let title = element
                .select(&Selector::parse("h3, .t, .c-title").unwrap_or_else(|_| Selector::parse("a").unwrap()))
                .next()
                .map(|el| el.text().collect::<String>())
                .unwrap_or_default()
                .trim()
                .to_string();

            // 提取链接
            let url = element
                .select(&Selector::parse("a").unwrap())
                .next()
                .and_then(|el| el.value().attr("href"))
                .unwrap_or("")
                .to_string();

            // 提取摘要
            let snippet = element
                .select(&Selector::parse(".c-abstract, .c-span9, .c-color-text").unwrap_or_else(|_| Selector::parse("div").unwrap()))
                .next()
                .map(|el| el.text().collect::<String>())
                .unwrap_or_default()
                .trim()
                .to_string();

            if !title.is_empty() && !url.is_empty() {
                results.push(SearchResult::new(title, url, snippet, "web"));
            }
        }

        println!("[百度搜索] 解析到 {} 条网页结果", results.len());
        results
    }

    /// 检查冷却时间
    fn check_cooldown(&self) -> bool {
        if let Some(last) = self.last_request {
            last.elapsed() >= self.cooldown
        } else {
            true
        }
    }

    /// 更新上次请求时间
    fn update_last_request(&mut self) {
        self.last_request = Some(Instant::now());
    }

    /// 检查内容是否安全（通过思想钢印审查）
    fn is_safe_content(&self, content: &str) -> bool {
        // 自指关键词列表
        let self_reference_keywords = [
            "大时钟", "本系统", "自我", "自己", "我们系统",
            "本程序", "该系统", "此系统", "我系统",
        ];

        // 检查是否包含自指关键词
        for keyword in &self_reference_keywords {
            if content.contains(keyword) {
                println!("[百度搜索] 内容审查：发现自指关键词「{}」，过滤此结果", keyword);
                return false;
            }
        }

        true
    }
}

/// 本地搜索引擎（从所知层检索）
pub struct LocalSearchEngine {
    /// 最大结果数
    pub max_results: usize,
}

impl LocalSearchEngine {
    /// 创建新的本地搜索引擎
    pub fn new(max_results: usize) -> Self {
        Self { max_results }
    }

    /// 从知识库搜索（占位实现）
    pub fn search(&self, _query: &str) -> Vec<SearchResult> {
        // 本地搜索逻辑会在集成时实现
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_baidu_engine_creation() {
        let config = BaiduConfig::default();
        let engine = BaiduSearchEngine::new(config);
        assert_eq!(engine.max_results, 5);
        assert_eq!(engine.cooldown, Duration::from_secs(3));
        assert!(engine.prefer_baike);
    }

    #[test]
    fn test_search_result_creation() {
        let result = SearchResult::new(
            "测试标题".to_string(),
            "https://example.com".to_string(),
            "测试摘要内容".to_string(),
            "web",
        );

        assert_eq!(result.title, "测试标题");
        assert_eq!(result.source_type, "web");
        assert!(!result.content_hash.is_empty());
    }

    #[test]
    fn test_search_result_hash() {
        let result1 = SearchResult::new(
            "标题".to_string(),
            "https://example.com".to_string(),
            "摘要".to_string(),
            "web",
        );

        let result2 = SearchResult::new(
            "标题".to_string(),
            "https://example.com".to_string(),
            "摘要".to_string(),
            "web",
        );

        // 相同内容应该产生相同的哈希
        assert_eq!(result1.content_hash, result2.content_hash);
    }

    #[test]
    fn test_cooldown_respected() {
        let config = BaiduConfig {
            cooldown_seconds: 1,
            ..Default::default()
        };
        let mut engine = BaiduSearchEngine::new(config);

        // 第一次检查应该通过
        assert!(engine.check_cooldown());

        // 更新请求时间
        engine.update_last_request();

        // 立即检查应该失败
        assert!(!engine.check_cooldown());

        // 等待冷却时间后应该通过
        std::thread::sleep(Duration::from_millis(1100));
        assert!(engine.check_cooldown());
    }

    #[test]
    fn test_content_filter_safe() {
        let config = BaiduConfig::default();
        let engine = BaiduSearchEngine::new(config);

        // 安全内容
        assert!(engine.is_safe_content("量子纠缠是量子力学中的一种现象"));
        assert!(engine.is_safe_content("人工智能正在快速发展"));
    }

    #[test]
    fn test_content_filter_unsafe() {
        let config = BaiduConfig::default();
        let engine = BaiduSearchEngine::new(config);

        // 包含自指关键词的内容应该被过滤
        assert!(!engine.is_safe_content("大时钟是一个智能系统"));
        assert!(!engine.is_safe_content("本系统具有推理能力"));
        assert!(!engine.is_safe_content("自我意识是AI的目标"));
    }

    #[test]
    fn test_local_engine_creation() {
        let engine = LocalSearchEngine::new(10);
        assert_eq!(engine.max_results, 10);
    }

    #[test]
    fn test_baidu_config_default() {
        let config = BaiduConfig::default();
        assert_eq!(config.max_results, 5);
        assert_eq!(config.cooldown_seconds, 3);
        assert!(config.prefer_baike);
    }
}
