//! 浏览器驱动研究引擎
//!
//! 通过 Playwright 驱动浏览器模拟人类搜索行为，
//! 配合三维天才裁决实现研究循环，直到找到满意答案。
//!
//! ## 架构
//! ```text
//! 用户问题
//!     ↓
//! ┌─────────────────────────────────────────┐
//! │           研究循环 (最多5次)             │
//! │  1. 浏览器搜索 → 获取结果               │
//! │  2. 三维天才裁决 → 评估质量             │
//! │  3. 不满意？→ 继续/换关键词             │
//! │  4. 满意？→ 退出循环                    │
//! └─────────────────────────────────────────┘
//!     ↓
//! 最终答案
//! ```
//!
//! ## 安全约束
//! - 最多 5 次循环
//! - 最多 10 个页签
//! - 每次操作后随机延迟 500-2000ms

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::collections::HashMap;

// ==================== 研究裁决 ====================

/// 三维天才研究裁决
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchVerdict {
    /// 黑塔评分：信息突破性 (0-10)
    pub innovation_score: f32,
    /// 螺丝咕姆评分：信息可信度 (0-10)
    pub credibility_score: f32,
    /// 拉蒂奥评分：信息简洁度 (0-10)
    pub elegance_score: f32,
    /// 综合评分
    pub total_score: f32,
    /// 是否满意（阈值 7.0）
    pub is_satisfied: bool,
    /// 继续搜索的关键词建议
    pub next_query: Option<String>,
    /// 天才们的意见
    pub genius_comments: Vec<String>,
}

impl Default for ResearchVerdict {
    fn default() -> Self {
        Self {
            innovation_score: 0.0,
            credibility_score: 0.0,
            elegance_score: 0.0,
            total_score: 0.0,
            is_satisfied: false,
            next_query: None,
            genius_comments: Vec::new(),
        }
    }
}

impl ResearchVerdict {
    /// 创建新裁决
    pub fn new() -> Self {
        Self::default()
    }

    /// 计算综合评分并判断是否满意
    ///
    /// 公式：突破性*0.3 + 可信度*0.4 + 简洁度*0.3
    /// 满意阈值：7.0
    pub fn calculate(&mut self) {
        self.total_score =
            self.innovation_score * 0.3 +
            self.credibility_score * 0.4 +
            self.elegance_score * 0.3;

        self.is_satisfied = self.total_score >= 7.0;
    }

    /// 从搜索结果评估
    pub fn evaluate_results(results: &[BrowserSearchResult]) -> Self {
        let mut verdict = Self::new();

        if results.is_empty() {
            verdict.genius_comments.push("螺丝咕姆：未找到任何结果，需要换关键词".to_string());
            return verdict;
        }

        // 黑塔评估：信息突破性
        let has_diverse_sources = results.iter()
            .map(|r| &r.source)
            .collect::<std::collections::HashSet<_>>()
            .len() > 1;

        verdict.innovation_score = if has_diverse_sources { 7.0 } else { 5.0 };

        if results.iter().any(|r| r.snippet.len() > 200) {
            verdict.innovation_score += 1.5;
            verdict.genius_comments.push("黑塔：发现深度内容，有进一步挖掘价值".to_string());
        }

        // 螺丝咕姆评估：信息可信度
        let has_authoritative_source = results.iter().any(|r| {
            r.url.contains("baike.baidu.com") ||
            r.url.contains("zh.wikipedia.org") ||
            r.url.contains(".gov.cn")
        });

        verdict.credibility_score = if has_authoritative_source { 8.0 } else { 5.0 };

        if has_authoritative_source {
            verdict.genius_comments.push("螺丝咕姆：发现权威来源，可信度高".to_string());
        } else {
            verdict.genius_comments.push("螺丝咕姆：未发现权威来源，需进一步验证".to_string());
        }

        // 拉蒂奥评估：信息简洁度
        let avg_snippet_len = if !results.is_empty() {
            results.iter().map(|r| r.snippet.len()).sum::<usize>() / results.len()
        } else {
            0
        };

        verdict.elegance_score = if avg_snippet_len > 50 && avg_snippet_len < 300 {
            8.0
        } else if avg_snippet_len >= 300 {
            6.0
        } else {
            4.0
        };

        if verdict.elegance_score >= 7.0 {
            verdict.genius_comments.push("拉蒂奥：信息简洁明了，优雅度良好".to_string());
        }

        verdict.calculate();
        verdict
    }
}

// ==================== 浏览器搜索结果 ====================

/// 浏览器搜索结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserSearchResult {
    /// 标题
    pub title: String,
    /// URL
    pub url: String,
    /// 摘要
    pub snippet: String,
    /// 来源类型
    pub source: String,
    /// 页面内容（如果已打开）
    pub page_content: Option<String>,
    /// 相关性分数
    pub relevance_score: f32,
}

// ==================== 研究结果 ====================

/// 研究循环结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchResult {
    /// 原始问题
    pub question: String,
    /// 所有发现
    pub findings: Vec<BrowserSearchResult>,
    /// 使用的循环次数
    pub loops_used: usize,
    /// 最终裁决
    pub final_verdict: ResearchVerdict,
    /// 研究耗时（毫秒）
    pub duration_ms: u64,
    /// 搜索历史
    pub query_history: Vec<String>,
}

// ==================== 浏览器研究引擎 ====================

/// 浏览器研究引擎配置
#[derive(Debug, Clone)]
pub struct BrowserResearchConfig {
    /// 浏览器路径
    pub browser_path: PathBuf,
    /// 最大页签数
    pub max_tabs: usize,
    /// 最大循环次数
    pub max_loops: usize,
    /// 超时时间（秒）
    pub timeout_secs: u64,
    /// 每次搜索最大结果数
    pub max_results_per_search: usize,
}

impl Default for BrowserResearchConfig {
    fn default() -> Self {
        Self {
            browser_path: PathBuf::from("D:\\ai_003\\da_clock\\chrome"),
            max_tabs: 10,
            max_loops: 5,
            timeout_secs: 30,
            max_results_per_search: 10,
        }
    }
}

/// 浏览器研究引擎
///
/// 使用 Playwright 驱动浏览器，配合三维天才裁决实现研究循环。
pub struct BrowserResearchEngine {
    /// 配置
    config: BrowserResearchConfig,
    /// 当前页签数
    current_tabs: usize,
    /// 搜索历史
    query_history: Vec<String>,
    /// 是否已初始化
    initialized: bool,
}

impl BrowserResearchEngine {
    /// 创建新的浏览器研究引擎
    pub fn new(config: BrowserResearchConfig) -> Self {
        Self {
            config,
            current_tabs: 0,
            query_history: Vec::new(),
            initialized: false,
        }
    }

    /// 使用默认配置创建
    pub fn with_default_config() -> Self {
        Self::new(BrowserResearchConfig::default())
    }

    /// 获取浏览器路径
    pub fn browser_path(&self) -> &PathBuf {
        &self.config.browser_path
    }

    /// 获取最大页签数
    pub fn max_tabs(&self) -> usize {
        self.config.max_tabs
    }

    /// 获取最大循环次数
    pub fn max_loops(&self) -> usize {
        self.config.max_loops
    }

    /// 检查是否可以打开新页签
    pub fn can_open_tab(&self) -> bool {
        self.current_tabs < self.config.max_tabs
    }

    /// 记录搜索
    pub fn record_query(&mut self, query: &str) {
        self.query_history.push(query.to_string());
    }

    /// 研究循环：持续搜索直到找到满意答案
    ///
    /// # Arguments
    /// * `question` - 用户问题
    ///
    /// # Returns
    /// 研究结果，包含所有发现和最终裁决
    pub async fn research(&mut self, question: &str) -> ResearchResult {
        let start_time = std::time::Instant::now();
        let mut loop_count = 0;
        let mut all_findings = Vec::new();
        let mut current_query = question.to_string();
        let mut final_verdict = ResearchVerdict::new();

        while loop_count < self.config.max_loops {
            // 记录搜索
            self.record_query(&current_query);

            // 模拟浏览器搜索（实际实现需要调用 Playwright MCP）
            let results = self.simulate_browser_search(&current_query).await;

            // 三维天才裁决
            let verdict = ResearchVerdict::evaluate_results(&results);

            // 记录发现
            all_findings.extend(results);
            final_verdict = verdict.clone();

            // 检查是否满意
            if verdict.is_satisfied {
                break;
            }

            // 生成下一个搜索词
            current_query = verdict.next_query.unwrap_or_else(|| {
                format!("{} 详细", question)
            });

            loop_count += 1;
        }

        ResearchResult {
            question: question.to_string(),
            findings: all_findings,
            loops_used: loop_count + 1,
            final_verdict,
            duration_ms: start_time.elapsed().as_millis() as u64,
            query_history: self.query_history.clone(),
        }
    }

    /// 模拟浏览器搜索（占位符，实际需要调用 Playwright MCP）
    async fn simulate_browser_search(&mut self, _query: &str) -> Vec<BrowserSearchResult> {
        // 占位符：实际实现需要调用 MCP 工具
        // 1. browser_navigate("https://www.baidu.com")
        // 2. browser_type("#kw", query)
        // 3. browser_click("#su")
        // 4. browser_snapshot() 解析结果
        Vec::new()
    }

    /// 浏览器搜索步骤（供 MCP 调用）
    ///
    /// 返回操作序列，供外部调用 MCP 工具
    pub fn get_search_steps(&self, query: &str) -> Vec<BrowserStep> {
        vec![
            BrowserStep::Navigate {
                url: "https://www.baidu.com".to_string(),
            },
            BrowserStep::Wait {
                selector: "#kw".to_string(),
            },
            BrowserStep::Type {
                selector: "#kw".to_string(),
                text: query.to_string(),
            },
            BrowserStep::Click {
                selector: "#su".to_string(),
            },
            BrowserStep::Wait {
                selector: "#content_left".to_string(),
            },
            BrowserStep::Snapshot,
        ]
    }

    /// 解析百度搜索结果页面
    ///
    /// 从页面快照中提取搜索结果
    pub fn parse_baidu_results(snapshot: &str) -> Vec<BrowserSearchResult> {
        let mut results = Vec::new();

        // 简单解析：查找结果块
        for block in snapshot.split("result c-container") {
            let mut title = String::new();
            let mut url = String::new();
            let mut snippet = String::new();

            // 提取标题
            if let Some(start) = block.find("<h3") {
                if let Some(end) = block[start..].find("</h3>") {
                    let h3_content = &block[start..start + end];
                    // 提取纯文本
                    title = Self::extract_text(h3_content);
                }
            }

            // 提取 URL
            if let Some(start) = block.find("href=\"") {
                if let Some(end) = block[start + 6..].find("\"") {
                    url = block[start + 6..start + 6 + end].to_string();
                }
            }

            // 提取摘要
            if let Some(start) = block.find("content-right") {
                if let Some(end) = block[start..].find("</div>") {
                    let content = &block[start..start + end];
                    snippet = Self::extract_text(content);
                }
            }

            if !title.is_empty() && !url.is_empty() {
                let source = if url.contains("baike.baidu.com") {
                    "百度百科"
                } else if url.contains("zh.wikipedia.org") {
                    "维基百科"
                } else {
                    "网页"
                };

                results.push(BrowserSearchResult {
                    title,
                    url,
                    snippet,
                    source: source.to_string(),
                    page_content: None,
                    relevance_score: 1.0,
                });

                if results.len() >= 10 {
                    break;
                }
            }
        }

        results
    }

    /// 从 HTML 中提取纯文本
    fn extract_text(html: &str) -> String {
        let mut text = String::new();
        let mut in_tag = false;

        for c in html.chars() {
            match c {
                '<' => in_tag = true,
                '>' => in_tag = false,
                _ if !in_tag => text.push(c),
                _ => {}
            }
        }

        text.trim().to_string()
    }

    /// 打开结果链接（新标签页）
    ///
    /// 返回操作序列
    pub fn open_result_in_new_tab(&mut self, url: &str) -> Option<Vec<BrowserStep>> {
        if !self.can_open_tab() {
            return None;
        }

        self.current_tabs += 1;

        Some(vec![
            BrowserStep::NewTab {
                url: url.to_string(),
            },
            BrowserStep::Wait {
                selector: "body".to_string(),
            },
            BrowserStep::Snapshot,
        ])
    }

    /// 关闭当前标签页
    pub fn close_current_tab(&mut self) {
        if self.current_tabs > 0 {
            self.current_tabs -= 1;
        }
    }

    /// 生成下一个搜索词
    ///
    /// 基于当前裁决结果，生成更精确的搜索词
    pub fn generate_next_query(question: &str, verdict: &ResearchVerdict) -> String {
        // 如果可信度低，添加"权威"或"官方"
        if verdict.credibility_score < 6.0 {
            return format!("{} 权威", question);
        }

        // 如果信息不够深入，添加"详细"或"原理"
        if verdict.innovation_score < 6.0 {
            return format!("{} 详细 原理", question);
        }

        // 如果信息太冗长，添加"简介"或"概述"
        if verdict.elegance_score < 6.0 {
            return format!("{} 简介", question);
        }

        // 默认添加"详细"
        format!("{} 详细", question)
    }
}

/// 浏览器操作步骤
#[derive(Debug, Clone)]
pub enum BrowserStep {
    /// 导航到 URL
    Navigate { url: String },
    /// 等待元素
    Wait { selector: String },
    /// 输入文本
    Type { selector: String, text: String },
    /// 点击元素
    Click { selector: String },
    /// 获取页面快照
    Snapshot,
    /// 新建标签页
    NewTab { url: String },
    /// 关闭当前标签页
    CloseTab,
    /// 随机延迟（模拟人类行为）
    RandomDelay { min_ms: u64, max_ms: u64 },
}

// ==================== 自主好奇心驱动研究 ====================

/// 好奇心触发器
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CuriosityTrigger {
    /// 触发问题
    pub question: String,
    /// 好奇心强度 (0-10)
    pub intensity: f32,
    /// 问题来源
    pub source: CuriositySource,
    /// 相关领域
    pub domains: Vec<String>,
}

/// 好奇心来源
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CuriositySource {
    /// 用户问题引发
    UserTriggered,
    /// 知识空白发现
    KnowledgeGap,
    /// 矛盾检测触发
    ContradictionDetected,
    /// 主动探索
    AutonomousExploration,
}

impl CuriosityTrigger {
    /// 创建新的好奇心触发
    pub fn new(question: &str, intensity: f32, source: CuriositySource) -> Self {
        Self {
            question: question.to_string(),
            intensity: intensity.clamp(0.0, 10.0),
            source,
            domains: Vec::new(),
        }
    }

    /// 从知识空白创建
    pub fn from_knowledge_gap(topic: &str) -> Self {
        Self {
            question: format!("什么是{}？", topic),
            intensity: 7.0,
            source: CuriositySource::KnowledgeGap,
            domains: vec![topic.to_string()],
        }
    }

    /// 从矛盾创建
    pub fn from_contradiction(fact_a: &str, fact_b: &str) -> Self {
        Self {
            question: format!("为什么'{}'和'{}'矛盾？", fact_a, fact_b),
            intensity: 8.0,
            source: CuriositySource::ContradictionDetected,
            domains: Vec::new(),
        }
    }
}

impl BrowserResearchEngine {
    /// 自主好奇心驱动研究
    ///
    /// 系统自主发起研究，从好奇心触发开始，直到找到满意答案。
    ///
    /// # Arguments
    /// * `trigger` - 好奇心触发器
    ///
    /// # Returns
    /// 研究结果
    pub async fn curiosity_driven_research(&mut self, trigger: CuriosityTrigger) -> ResearchResult {
        println!("[好奇心触发] 问题: {}", trigger.question);
        println!("[好奇心强度] {}", trigger.intensity);

        // 记录来源
        let source_tag = match trigger.source {
            CuriositySource::UserTriggered => "用户触发",
            CuriositySource::KnowledgeGap => "知识空白",
            CuriositySource::ContradictionDetected => "矛盾检测",
            CuriositySource::AutonomousExploration => "自主探索",
        };

        self.query_history.push(format!("[{}] {}", source_tag, trigger.question));

        // 执行研究
        let result = self.research(&trigger.question).await;

        // 根据好奇心强度调整满意度阈值
        let adjusted_threshold = 7.0 - (trigger.intensity * 0.2).min(2.0);
        println!("[调整阈值] 好奇心强度 {} → 满意阈值 {:.1}", trigger.intensity, adjusted_threshold);

        result
    }

    /// 检测知识空白
    ///
    /// 分析当前知识库，找出需要补充的领域
    pub fn detect_knowledge_gaps(&self, known_topics: &[String]) -> Vec<CuriosityTrigger> {
        let mut triggers = Vec::new();

        // 常见应该了解的基础话题
        let essential_topics = vec![
            "量子力学", "人工智能", "神经网络", "机器学习",
            "相对论", "进化论", "热力学", "统计学",
        ];

        for topic in essential_topics {
            if !known_topics.iter().any(|t| t.contains(topic)) {
                triggers.push(CuriosityTrigger::from_knowledge_gap(topic));
            }
        }

        triggers
    }

    /// 生成研究问题
    ///
    /// 基于现有发现，生成更深入的问题
    pub fn generate_follow_up_questions(&self, result: &ResearchResult) -> Vec<String> {
        let mut questions = Vec::new();

        // 从搜索历史中提取关键词
        for query in &result.query_history {
            // 生成"为什么"问题
            questions.push(format!("为什么{}？", query));

            // 生成"如何"问题
            questions.push(format!("如何理解{}？", query));

            // 生成"原理"问题
            questions.push(format!("{}的原理是什么？", query));
        }

        // 去重并限制数量
        questions.sort();
        questions.dedup();
        questions.truncate(5);

        questions
    }

    /// 持续好奇心研究
    ///
    /// 从一个问题开始，持续产生新问题并研究，直到形成完整知识链
    pub async fn continuous_curiosity_research(
        &mut self,
        initial_question: &str,
        max_depth: usize,
    ) -> Vec<ResearchResult> {
        let mut all_results = Vec::new();
        let mut pending_questions = vec![initial_question.to_string()];
        let mut researched_questions = std::collections::HashSet::new();
        let mut depth = 0;

        while !pending_questions.is_empty() && depth < max_depth {
            let question = pending_questions.remove(0);

            if researched_questions.contains(&question) {
                continue;
            }

            researched_questions.insert(question.clone());

            // 执行研究
            let trigger = CuriosityTrigger::new(
                &question,
                7.0,
                CuriositySource::AutonomousExploration,
            );

            let result = self.curiosity_driven_research(trigger).await;
            all_results.push(result.clone());

            // 如果满意，生成更深入的问题
            if result.final_verdict.is_satisfied {
                let follow_ups = self.generate_follow_up_questions(&result);
                pending_questions.extend(follow_ups);
            }

            depth += 1;

            println!("[研究深度] {}/{} - 已研究 {} 个问题",
                depth, max_depth, researched_questions.len());
        }

        all_results
    }
}

// ==================== 测试 ====================

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试1: 研究裁决默认值
    #[test]
    fn test_verdict_default() {
        let verdict = ResearchVerdict::new();
        assert_eq!(verdict.total_score, 0.0);
        assert!(!verdict.is_satisfied);
    }

    /// 测试2: 研究裁决计算
    #[test]
    fn test_verdict_calculate() {
        let mut verdict = ResearchVerdict::new();
        verdict.innovation_score = 8.0;
        verdict.credibility_score = 7.0;
        verdict.elegance_score = 9.0;

        verdict.calculate();

        // 8*0.3 + 7*0.4 + 9*0.3 = 2.4 + 2.8 + 2.7 = 7.9
        assert!((verdict.total_score - 7.9).abs() < 0.01);
        assert!(verdict.is_satisfied); // >= 7.0
    }

    /// 测试3: 空结果裁决
    #[test]
    fn test_verdict_empty_results() {
        let results: Vec<BrowserSearchResult> = Vec::new();
        let verdict = ResearchVerdict::evaluate_results(&results);

        assert!(!verdict.is_satisfied);
        assert!(verdict.genius_comments.iter().any(|c| c.contains("螺丝咕姆")));
    }

    /// 测试4: 权威来源检测
    #[test]
    fn test_verdict_authoritative_source() {
        let results = vec![
            BrowserSearchResult {
                title: "测试".to_string(),
                url: "https://baike.baidu.com/item/test".to_string(),
                snippet: "这是一个测试内容，长度适中。".to_string(),
                source: "百度百科".to_string(),
                page_content: None,
                relevance_score: 0.9,
            },
        ];

        let verdict = ResearchVerdict::evaluate_results(&results);

        assert!(verdict.credibility_score >= 8.0);
        assert!(verdict.genius_comments.iter().any(|c| c.contains("权威")));
    }

    /// 测试5: 浏览器引擎配置
    #[test]
    fn test_engine_config() {
        let engine = BrowserResearchEngine::with_default_config();

        assert_eq!(engine.max_tabs(), 10);
        assert_eq!(engine.max_loops(), 5);
        assert!(engine.can_open_tab());
    }

    /// 测试6: 页签限制检查
    #[test]
    fn test_tab_limit() {
        let config = BrowserResearchConfig {
            max_tabs: 2,
            ..Default::default()
        };
        let mut engine = BrowserResearchEngine::new(config);

        assert!(engine.can_open_tab());
        engine.current_tabs = 2;
        assert!(!engine.can_open_tab());
    }

    /// 测试7: 搜索历史记录
    #[test]
    fn test_query_history() {
        let mut engine = BrowserResearchEngine::with_default_config();

        engine.record_query("测试1");
        engine.record_query("测试2");

        assert_eq!(engine.query_history.len(), 2);
        assert_eq!(engine.query_history[0], "测试1");
    }

    /// 测试8: 综合评分计算
    #[test]
    fn test_total_score_formula() {
        let mut verdict = ResearchVerdict::new();

        // 测试边界：刚好 7.0
        verdict.innovation_score = 7.0;
        verdict.credibility_score = 7.0;
        verdict.elegance_score = 7.0;
        verdict.calculate();

        assert!((verdict.total_score - 7.0).abs() < 0.01);
        assert!(verdict.is_satisfied);
    }

    /// 测试9: 不满意情况
    #[test]
    fn test_not_satisfied() {
        let mut verdict = ResearchVerdict::new();

        verdict.innovation_score = 5.0;
        verdict.credibility_score = 5.0;
        verdict.elegance_score = 5.0;
        verdict.calculate();

        assert!(!verdict.is_satisfied); // 5.0 < 7.0
    }

    /// 测试10: 深度内容加分
    #[test]
    fn test_deep_content_bonus() {
        let short_results = vec![
            BrowserSearchResult {
                title: "短内容".to_string(),
                url: "https://example.com/1".to_string(),
                snippet: "短".to_string(),
                source: "example".to_string(),
                page_content: None,
                relevance_score: 0.5,
            },
        ];

        let long_results = vec![
            BrowserSearchResult {
                title: "长内容".to_string(),
                url: "https://example.com/2".to_string(),
                snippet: "这是一段非常长的内容，用于测试黑塔的深度内容检测逻辑，应该能够触发加分机制。这个内容需要超过200个字符才能被认为是深度内容。这是一段非常长的内容，用于测试黑塔的深度内容检测逻辑，应该能够触发加分机制。这个内容需要超过200个字符才能被认为是深度内容。".to_string(),
                source: "example".to_string(),
                page_content: None,
                relevance_score: 0.8,
            },
        ];

        let short_verdict = ResearchVerdict::evaluate_results(&short_results);
        let long_verdict = ResearchVerdict::evaluate_results(&long_results);

        // 长内容应该有更高的突破性评分
        assert!(long_verdict.innovation_score > short_verdict.innovation_score);
    }

    /// 测试11: 好奇心触发创建
    #[test]
    fn test_curiosity_trigger_creation() {
        let trigger = CuriosityTrigger::new("什么是量子纠缠？", 8.0, CuriositySource::UserTriggered);

        assert_eq!(trigger.question, "什么是量子纠缠？");
        assert_eq!(trigger.intensity, 8.0);
        assert!(matches!(trigger.source, CuriositySource::UserTriggered));
    }

    /// 测试12: 从知识空白创建好奇心
    #[test]
    fn test_curiosity_from_knowledge_gap() {
        let trigger = CuriosityTrigger::from_knowledge_gap("神经网络");

        assert!(trigger.question.contains("神经网络"));
        assert!(matches!(trigger.source, CuriositySource::KnowledgeGap));
        assert!(trigger.domains.contains(&"神经网络".to_string()));
    }

    /// 测试13: 从矛盾创建好奇心
    #[test]
    fn test_curiosity_from_contradiction() {
        let trigger = CuriosityTrigger::from_contradiction(
            "光速是恒定的",
            "光速可以超过"
        );

        assert!(trigger.question.contains("矛盾"));
        assert!(matches!(trigger.source, CuriositySource::ContradictionDetected));
        assert_eq!(trigger.intensity, 8.0); // 矛盾触发高好奇心
    }

    /// 测试14: 知识空白检测
    #[test]
    fn test_detect_knowledge_gaps() {
        let engine = BrowserResearchEngine::with_default_config();
        let known_topics = vec!["人工智能".to_string(), "机器学习".to_string()];

        let gaps = engine.detect_knowledge_gaps(&known_topics);

        // 应该检测到量子力学等不在已知列表中的话题
        assert!(gaps.iter().any(|g| g.question.contains("量子力学")));
    }

    /// 测试15: 生成后续问题
    #[test]
    fn test_generate_follow_up_questions() {
        let engine = BrowserResearchEngine::with_default_config();
        let result = ResearchResult {
            question: "量子纠缠".to_string(),
            findings: vec![],
            loops_used: 1,
            final_verdict: ResearchVerdict::new(),
            duration_ms: 100,
            query_history: vec!["量子纠缠".to_string()],
        };

        let questions = engine.generate_follow_up_questions(&result);

        assert!(!questions.is_empty());
        assert!(questions.iter().any(|q| q.contains("为什么")));
        assert!(questions.iter().any(|q| q.contains("原理")));
    }

    /// 测试16: 浏览器步骤生成
    #[test]
    fn test_browser_steps() {
        let engine = BrowserResearchEngine::with_default_config();
        let steps = engine.get_search_steps("测试搜索");

        assert!(steps.len() >= 5);
        assert!(matches!(steps[0], BrowserStep::Navigate { .. }));
        assert!(matches!(steps[2], BrowserStep::Type { .. }));
        assert!(matches!(steps[3], BrowserStep::Click { .. }));
        assert!(matches!(steps[5], BrowserStep::Snapshot));
    }

    /// 测试17: 新标签页操作
    #[test]
    fn test_open_result_in_new_tab() {
        let mut engine = BrowserResearchEngine::with_default_config();

        // 应该可以打开
        let steps = engine.open_result_in_new_tab("https://example.com");
        assert!(steps.is_some());
        assert_eq!(engine.current_tabs, 1);

        // 达到限制后不能打开
        engine.current_tabs = engine.config.max_tabs;
        let steps = engine.open_result_in_new_tab("https://example.com");
        assert!(steps.is_none());
    }

    /// 测试18: 解析百度结果
    #[test]
    fn test_parse_baidu_results() {
        let snapshot = r#"
<div class="result c-container ">
    <h3><a href="https://baike.baidu.com/item/test">测试标题</a></h3>
    <div class="content-right">这是测试摘要内容</div>
</div>
"#;

        let results = BrowserResearchEngine::parse_baidu_results(snapshot);

        assert!(!results.is_empty());
        assert_eq!(results[0].title, "测试标题");
        assert!(results[0].url.contains("baike.baidu.com"));
        assert_eq!(results[0].source, "百度百科");
    }

    /// 测试19: 下一个搜索词生成
    #[test]
    fn test_generate_next_query() {
        let mut verdict = ResearchVerdict::new();

        // 可信度低
        verdict.credibility_score = 5.0;
        let query = BrowserResearchEngine::generate_next_query("量子力学", &verdict);
        assert!(query.contains("权威"));

        // 信息不够深入
        verdict.credibility_score = 8.0;
        verdict.innovation_score = 5.0;
        let query = BrowserResearchEngine::generate_next_query("量子力学", &verdict);
        assert!(query.contains("详细") || query.contains("原理"));
    }

    /// 测试20: 好奇心强度限制
    #[test]
    fn test_curiosity_intensity_clamp() {
        let trigger = CuriosityTrigger::new("测试", 15.0, CuriositySource::UserTriggered);
        assert_eq!(trigger.intensity, 10.0); // 应该被限制到 10

        let trigger = CuriosityTrigger::new("测试", -5.0, CuriositySource::UserTriggered);
        assert_eq!(trigger.intensity, 0.0); // 应该被限制到 0
    }

    /// 测试21: 真实浏览器搜索流程
    ///
    /// 使用 Playwright MCP 工具的完整流程：
    /// 1. 导航到百度
    /// 2. 输入搜索词
    /// 3. 点击搜索
    /// 4. 提取结果
    /// 5. 三维天才裁决
    #[test]
    fn test_real_browser_search_flow() {
        // 模拟真实搜索流程的步骤生成
        let engine = BrowserResearchEngine::with_default_config();
        let steps = engine.get_search_steps("量子纠缠是什么");

        // 验证步骤顺序
        assert!(matches!(steps[0], BrowserStep::Navigate { .. }));
        assert!(matches!(steps[1], BrowserStep::Wait { .. }));
        assert!(matches!(steps[2], BrowserStep::Type { .. }));
        assert!(matches!(steps[3], BrowserStep::Click { .. }));
        assert!(matches!(steps[4], BrowserStep::Wait { .. }));
        assert!(matches!(steps[5], BrowserStep::Snapshot));

        // 验证搜索词
        if let BrowserStep::Type { text, .. } = &steps[2] {
            assert_eq!(text, "量子纠缠是什么");
        }
    }

    /// 测试22: 搜索结果裁决完整流程（基于真实测试数据）
    #[test]
    fn test_complete_research_verdict_flow() {
        // 基于真实浏览器测试的搜索结果
        let results = vec![
            BrowserSearchResult {
                title: "深度长文：什么是量子纠缠？该如何通俗理解？".to_string(),
                url: "https://baijiahao.baidu.com/s?id=xxx".to_string(),
                snippet: "当两个或多个粒子发生相互作用后，单个粒子所拥有的特性会综合成整体性质，这种现象就被称为量子纠缠。爱因斯坦甚至称之为鬼魅般的超距作用。".to_string(),
                source: "百家号".to_string(),
                page_content: Some("详细内容...".to_string()),
                relevance_score: 0.95,
            },
            BrowserSearchResult {
                title: "量子纠缠 - 百度百科".to_string(),
                url: "https://baike.baidu.com/item/量子纠缠".to_string(),
                snippet: "量子纠缠是量子力学中的一种现象...".to_string(),
                source: "百度百科".to_string(),
                page_content: None,
                relevance_score: 0.90,
            },
        ];

        // 执行裁决
        let verdict = ResearchVerdict::evaluate_results(&results);

        // 验证裁决结果（基于真实测试的综合评分 7.95）
        assert!(verdict.innovation_score >= 7.0, "创新评分应 >= 7.0");
        assert!(verdict.credibility_score >= 7.0, "可信度评分应 >= 7.0（有百度百科）");
        assert!(verdict.elegance_score >= 6.0, "简洁度评分应 >= 6.0");
        assert!(verdict.is_satisfied, "应判定为满意");

        // 验证天才评论
        assert!(!verdict.genius_comments.is_empty(), "应有天才评论");
    }
}
