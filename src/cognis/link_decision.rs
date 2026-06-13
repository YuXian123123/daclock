//! 链接决策器模块
//!
//! 在打开任何链接之前，使用三天才决策系统判断：
//! 1. 链接是否有效（格式验证）
//! 2. 链接是否可访问（可达性检查）
//! 3. 是否值得学习（价值评估）

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// 三天才裁决结果
#[derive(Debug, Clone)]
pub struct LinkVerdict {
    /// 是否应该打开
    pub should_open: bool,
    /// 黑塔评分（创新性）
    pub innovation_score: f32,
    /// 螺丝咕姆评分（可信度）
    pub credibility_score: f32,
    /// 拉蒂奥评分（优雅度）
    pub elegance_score: f32,
    /// 综合评分
    pub total_score: f32,
    /// 决策理由
    pub reason: String,
    /// 警告信息
    pub warnings: Vec<String>,
}

/// 链接验证状态
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LinkStatus {
    /// 未验证
    Unverified,
    /// 格式有效
    FormatValid,
    /// 域名可信
    DomainTrusted,
    /// 可访问
    Accessible,
    /// 无法访问
    Inaccessible(String),
    /// 被拒绝
    Rejected(String),
}

/// 已知可信域名
const TRUSTED_DOMAINS: &[&str] = &[
    "developer.mozilla.org",
    "mdn.io",
    "javascript.info",
    "w3schools.com",
    "stackoverflow.com",
    "github.com",
    "npmjs.com",
    "react.dev",
    "vuejs.org",
    "angular.io",
    "rust-lang.org",
    "python.org",
    "go.dev",
];

/// 已知危险/低质量域名
const BLOCKED_DOMAINS: &[&str] = &[
    "spam.com",
    "malware.com",
    "phishing.com",
];

/// 链接决策器
pub struct LinkDecisionEngine {
    /// 已验证的链接缓存
    verified_links: HashMap<String, LinkStatus>,
    /// 最小评分阈值
    score_threshold: f32,
}

impl LinkDecisionEngine {
    /// 创建新的链接决策引擎
    pub fn new() -> Self {
        Self {
            verified_links: HashMap::new(),
            score_threshold: 0.6, // 60%阈值
        }
    }

    /// 三天才裁决：判断是否应该学习这个链接
    pub fn should_learn(&self, url: &str, title: &str, category: &str) -> LinkVerdict {
        let mut warnings = Vec::new();

        // Step 1: 格式验证
        if !self.is_valid_url_format(url) {
            return LinkVerdict {
                should_open: false,
                innovation_score: 0.0,
                credibility_score: 0.0,
                elegance_score: 0.0,
                total_score: 0.0,
                reason: "URL格式无效".to_string(),
                warnings: vec!["URL格式不正确".to_string()],
            };
        }

        // Step 2: 域名检查
        let domain = self.extract_domain(url);
        if let Some(blocked_reason) = self.is_blocked_domain(&domain) {
            return LinkVerdict {
                should_open: false,
                innovation_score: 0.0,
                credibility_score: 0.0,
                elegance_score: 0.0,
                total_score: 0.0,
                reason: blocked_reason,
                warnings: vec![format!("域名 {} 在黑名单中", domain)],
            };
        }

        // Step 3: 三天才评分

        // 黑塔（创新天才）：评估学习价值和创新性
        let innovation_score = self.evaluate_innovation(url, title, category);
        if innovation_score < 0.3 {
            warnings.push(format!("黑塔：学习价值较低 ({:.2})", innovation_score));
        }

        // 螺丝咕姆（安全天才）：评估可信度和安全性
        let credibility_score = self.evaluate_credibility(&domain, url);
        if credibility_score < 0.5 {
            warnings.push(format!("螺丝咕姆：可信度存疑 ({:.2})", credibility_score));
        }

        // 拉蒂奥（优雅天才）：评估知识结构的优雅度
        let elegance_score = self.evaluate_elegance(title, category);
        if elegance_score < 0.4 {
            warnings.push(format!("拉蒂奥：知识结构不够清晰 ({:.2})", elegance_score));
        }

        // 综合评分（加权平均）
        let total_score = innovation_score * 0.3 + credibility_score * 0.4 + elegance_score * 0.3;

        // 决策
        let should_open = total_score >= self.score_threshold;

        let reason = if should_open {
            format!(
                "通过三天才裁决 (评分: {:.2} >= 阈值: {:.2})",
                total_score, self.score_threshold
            )
        } else {
            format!(
                "未通过三天才裁决 (评分: {:.2} < 阈值: {:.2})",
                total_score, self.score_threshold
            )
        };

        LinkVerdict {
            should_open,
            innovation_score,
            credibility_score,
            elegance_score,
            total_score,
            reason,
            warnings,
        }
    }

    /// 验证URL格式是否有效
    pub fn is_valid_url_format(&self, url: &str) -> bool {
        if url.is_empty() {
            return true; // 允许空URL（内部课题）
        }

        // 检查基本格式
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return false;
        }

        // 尝试解析URL
        match url::Url::parse(url) {
            Ok(parsed) => {
                // 检查是否有有效的host
                parsed.host_str().is_some()
            }
            Err(_) => false,
        }
    }

    /// 提取域名
    fn extract_domain(&self, url: &str) -> String {
        if url.is_empty() {
            return String::new();
        }

        url::Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.to_string()))
            .unwrap_or_default()
    }

    /// 检查是否在黑名单中
    fn is_blocked_domain(&self, domain: &str) -> Option<String> {
        if domain.is_empty() {
            return None;
        }

        for blocked in BLOCKED_DOMAINS {
            if domain.contains(blocked) {
                return Some(format!("域名 {} 在黑名单中", domain));
            }
        }
        None
    }

    /// 检查是否是可信域名
    fn is_trusted_domain(&self, domain: &str) -> bool {
        if domain.is_empty() {
            return true; // 内部课题默认可信
        }

        TRUSTED_DOMAINS.iter().any(|trusted| domain.contains(trusted))
    }

    /// 黑塔评分：创新性和学习价值
    fn evaluate_innovation(&self, url: &str, title: &str, category: &str) -> f32 {
        let mut score = 0.5_f32; // 基础分

        // 关键词加分（高价值主题）
        let high_value_keywords = [
            "async", "promise", "闭包", "原型", "模块", "class", "函数",
            "安全", "性能", "优化", "架构", "设计模式",
        ];
        for keyword in &high_value_keywords {
            if title.to_lowercase().contains(keyword) {
                score += 0.1;
            }
        }

        // 分类价值
        match category {
            "JavaScript" => score += 0.15,
            "WebAPI" => score += 0.1,
            "CSS" => score += 0.05,
            "HTML" => score += 0.05,
            _ => {}
        }

        // MDN加分
        if url.contains("developer.mozilla.org") {
            score += 0.1;
        }

        score.min(1.0_f32)
    }

    /// 螺丝咕姆评分：可信度和安全性
    fn evaluate_credibility(&self, domain: &str, url: &str) -> f32 {
        let mut score = 0.3_f32; // 基础分

        // 可信域名高分
        if self.is_trusted_domain(domain) {
            score += 0.5;
        }

        // HTTPS加分
        if url.starts_with("https://") {
            score += 0.1;
        }

        // 官方文档加分
        if url.contains("/docs/") || url.contains("/guide/") || url.contains("/tutorial/") {
            score += 0.1;
        }

        score.min(1.0_f32)
    }

    /// 拉蒂奥评分：优雅度和知识结构
    fn evaluate_elegance(&self, title: &str, category: &str) -> f32 {
        let mut score = 0.5_f32; // 基础分

        // 标题质量
        if !title.is_empty() {
            score += 0.1;
        }

        // 标题长度适中
        if title.len() >= 2 && title.len() <= 30 {
            score += 0.1;
        }

        // 分类清晰
        if !category.is_empty() {
            score += 0.1;
        }

        // 主题完整性
        let complete_keywords = ["基础", "入门", "指南", "教程", "参考"];
        for keyword in &complete_keywords {
            if title.contains(keyword) {
                score += 0.1;
                break;
            }
        }

        score.min(1.0_f32)
    }

    /// 获取链接状态
    pub fn get_link_status(&self, url: &str) -> LinkStatus {
        self.verified_links
            .get(url)
            .cloned()
            .unwrap_or(LinkStatus::Unverified)
    }

    /// 记录链接状态
    pub fn record_link_status(&mut self, url: &str, status: LinkStatus) {
        self.verified_links.insert(url.to_string(), status);
    }

    /// 获取统计信息
    pub fn stats(&self) -> DecisionEngineStats {
        let total = self.verified_links.len();
        let accessible = self.verified_links.values()
            .filter(|s| matches!(s, LinkStatus::Accessible))
            .count();
        let rejected = self.verified_links.values()
            .filter(|s| matches!(s, LinkStatus::Rejected(_)))
            .count();

        DecisionEngineStats {
            total_verified: total,
            accessible_count: accessible,
            rejected_count: rejected,
            trusted_domains: TRUSTED_DOMAINS.len(),
            blocked_domains: BLOCKED_DOMAINS.len(),
        }
    }
}

impl Default for LinkDecisionEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// 决策引擎统计
#[derive(Debug, Clone)]
pub struct DecisionEngineStats {
    pub total_verified: usize,
    pub accessible_count: usize,
    pub rejected_count: usize,
    pub trusted_domains: usize,
    pub blocked_domains: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_url_format() {
        let engine = LinkDecisionEngine::new();

        assert!(engine.is_valid_url_format("https://developer.mozilla.org/docs/Web/JavaScript"));
        assert!(engine.is_valid_url_format("http://example.com/path"));
        assert!(!engine.is_valid_url_format("invalid-url"));
        assert!(!engine.is_valid_url_format("ftp://unsupported.com"));
        assert!(engine.is_valid_url_format("")); // 空URL允许（内部课题）
    }

    #[test]
    fn test_should_learn_mdn_link() {
        let engine = LinkDecisionEngine::new();

        let verdict = engine.should_learn(
            "https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Functions",
            "函数",
            "JavaScript"
        );

        assert!(verdict.should_open, "MDN链接应该通过: {}", verdict.reason);
        assert!(verdict.credibility_score >= 0.8, "MDN应该有高可信度");
        assert!(verdict.total_score >= 0.6, "综合评分应该通过阈值");
    }

    #[test]
    fn test_should_reject_blocked_domain() {
        let engine = LinkDecisionEngine::new();

        let verdict = engine.should_learn(
            "https://spam.com/malicious",
            "恶意内容",
            "Unknown"
        );

        assert!(!verdict.should_open, "黑名单域名应该被拒绝");
        assert!(verdict.warnings.iter().any(|w| w.contains("黑名单")));
    }

    #[test]
    fn test_should_reject_invalid_format() {
        let engine = LinkDecisionEngine::new();

        let verdict = engine.should_learn(
            "not-a-valid-url",
            "测试",
            "Test"
        );

        assert!(!verdict.should_open, "无效格式应该被拒绝");
        assert!(verdict.reason.contains("格式无效"));
    }

    #[test]
    fn test_innovation_score_high_value_keywords() {
        let engine = LinkDecisionEngine::new();

        // 高价值关键词应该加分
        let high_value = engine.should_learn(
            "https://example.com/async",
            "async/await异步编程",
            "JavaScript"
        );

        let low_value = engine.should_learn(
            "https://example.com/basic",
            "基础介绍",
            "Test"
        );

        assert!(high_value.innovation_score > low_value.innovation_score);
    }

    #[test]
    fn test_credibility_score_trusted_domains() {
        let engine = LinkDecisionEngine::new();

        // 可信域名应该有更高的可信度分数
        let trusted = engine.should_learn(
            "https://developer.mozilla.org/docs",
            "MDN文档",
            "JavaScript"
        );

        let untrusted = engine.should_learn(
            "https://random-blog.com/post",
            "博客文章",
            "JavaScript"
        );

        assert!(trusted.credibility_score > untrusted.credibility_score);
    }

    #[test]
    fn test_internal_topic_allowed() {
        let engine = LinkDecisionEngine::new();

        // 内部课题（无URL）应该被允许
        let verdict = engine.should_learn(
            "",
            "闭包的内部实现",
            "JavaScript"
        );

        assert!(verdict.should_open, "内部课题应该被允许");
    }

    #[test]
    fn test_decision_engine_stats() {
        let mut engine = LinkDecisionEngine::new();

        engine.record_link_status("https://example.com/1", LinkStatus::Accessible);
        engine.record_link_status("https://example.com/2", LinkStatus::Accessible);
        engine.record_link_status("https://example.com/3", LinkStatus::Rejected("测试".to_string()));

        let stats = engine.stats();
        assert_eq!(stats.total_verified, 3);
        assert_eq!(stats.accessible_count, 2);
        assert_eq!(stats.rejected_count, 1);
    }

    #[test]
    fn test_trinity_genius_weights() {
        let engine = LinkDecisionEngine::new();

        // 验证权重：创新30% + 可信度40% + 优雅30%
        let verdict = engine.should_learn(
            "https://developer.mozilla.org/docs/Web/JavaScript",
            "JavaScript指南",
            "JavaScript"
        );

        let expected_total = verdict.innovation_score * 0.3
            + verdict.credibility_score * 0.4
            + verdict.elegance_score * 0.3;

        assert!(
            (verdict.total_score - expected_total).abs() < 0.01,
            "总分应该等于加权平均"
        );
    }
}
