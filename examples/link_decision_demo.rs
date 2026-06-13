//! 演示链接决策引擎：三天才裁决系统
//!
//! 在打开任何链接之前，系统会：
//! 1. 验证URL格式
//! 2. 检查域名是否可信
//! 3. 三天才评分（黑塔、螺丝咕姆、拉蒂奥）
//! 4. 综合裁决是否应该学习

use std::collections::{HashMap, VecDeque, HashSet};

mod link_decision_standalone {
    use std::collections::HashMap;

    /// 三天才裁决结果
    #[derive(Debug, Clone)]
    pub struct LinkVerdict {
        pub should_open: bool,
        pub innovation_score: f32,
        pub credibility_score: f32,
        pub elegance_score: f32,
        pub total_score: f32,
        pub reason: String,
        pub warnings: Vec<String>,
    }

    const TRUSTED_DOMAINS: &[&str] = &[
        "developer.mozilla.org",
        "javascript.info",
        "w3schools.com",
        "github.com",
        "react.dev",
    ];

    const BLOCKED_DOMAINS: &[&str] = &["spam.com", "malware.com"];

    pub struct LinkDecisionEngine {
        score_threshold: f32,
    }

    impl LinkDecisionEngine {
        pub fn new() -> Self {
            Self { score_threshold: 0.6 }
        }

        pub fn should_learn(&self, url: &str, title: &str, category: &str) -> LinkVerdict {
            let mut warnings = Vec::new();

            // Step 1: 格式验证
            if !url.is_empty() && !url.starts_with("http://") && !url.starts_with("https://") {
                return LinkVerdict {
                    should_open: false,
                    innovation_score: 0.0,
                    credibility_score: 0.0,
                    elegance_score: 0.0,
                    total_score: 0.0,
                    reason: "❌ URL格式无效".to_string(),
                    warnings: vec!["URL必须以http://或https://开头".to_string()],
                };
            }

            // Step 2: 域名检查
            let domain = self.extract_domain(url);
            for blocked in BLOCKED_DOMAINS {
                if domain.contains(blocked) {
                    return LinkVerdict {
                        should_open: false,
                        innovation_score: 0.0,
                        credibility_score: 0.0,
                        elegance_score: 0.0,
                        total_score: 0.0,
                        reason: format!("❌ 域名 {} 在黑名单中", domain),
                        warnings: vec!["危险域名".to_string()],
                    };
                }
            }

            // Step 3: 三天才评分
            let innovation_score = self.evaluate_innovation(url, title, category);
            let credibility_score = self.evaluate_credibility(&domain, url);
            let elegance_score = self.evaluate_elegance(title, category);

            if innovation_score < 0.3 {
                warnings.push(format!("⚠️ 黑塔：学习价值较低 ({:.2})", innovation_score));
            }
            if credibility_score < 0.5 {
                warnings.push(format!("⚠️ 螺丝咕姆：可信度存疑 ({:.2})", credibility_score));
            }
            if elegance_score < 0.4 {
                warnings.push(format!("⚠️ 拉蒂奥：知识结构不够清晰 ({:.2})", elegance_score));
            }

            let total_score = innovation_score * 0.3 + credibility_score * 0.4 + elegance_score * 0.3;
            let should_open = total_score >= self.score_threshold;

            let reason = if should_open {
                format!("✅ 通过三天才裁决 (评分: {:.2} >= 阈值: {:.2})", total_score, self.score_threshold)
            } else {
                format!("❌ 未通过三天才裁决 (评分: {:.2} < 阈值: {:.2})", total_score, self.score_threshold)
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

        fn extract_domain(&self, url: &str) -> String {
            if url.is_empty() { return String::new(); }
            url.replace("https://", "")
                .replace("http://", "")
                .split('/')
                .next()
                .unwrap_or("")
                .to_string()
        }

        fn evaluate_innovation(&self, url: &str, title: &str, category: &str) -> f32 {
            let mut score = 0.5_f32;
            let keywords = ["async", "promise", "闭包", "模块", "class", "函数", "性能", "架构"];
            for kw in &keywords {
                if title.to_lowercase().contains(kw) { score += 0.1; }
            }
            match category {
                "JavaScript" => score += 0.15,
                "WebAPI" => score += 0.1,
                _ => {}
            }
            if url.contains("developer.mozilla.org") { score += 0.1; }
            score.min(1.0_f32)
        }

        fn evaluate_credibility(&self, domain: &str, url: &str) -> f32 {
            let mut score = 0.3_f32;
            if TRUSTED_DOMAINS.iter().any(|t| domain.contains(t)) { score += 0.5; }
            if url.starts_with("https://") { score += 0.1; }
            if url.contains("/docs/") || url.contains("/guide/") { score += 0.1; }
            score.min(1.0_f32)
        }

        fn evaluate_elegance(&self, title: &str, category: &str) -> f32 {
            let mut score = 0.5_f32;
            if !title.is_empty() { score += 0.1; }
            if title.len() >= 2 && title.len() <= 30 { score += 0.1; }
            if !category.is_empty() { score += 0.1; }
            score.min(1.0_f32)
        }
    }
}

use link_decision_standalone::{LinkDecisionEngine, LinkVerdict};

fn main() {
    println!("╔════════════════════════════════════════════════════════════╗");
    println!("║        链接决策引擎 - 三天才裁决系统演示                   ║");
    println!("╚════════════════════════════════════════════════════════════╝\n");

    let engine = LinkDecisionEngine::new();

    // 测试用例
    let test_cases = vec![
        // (URL, 标题, 分类, 预期结果)
        ("https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Functions", "函数", "JavaScript", true),
        ("https://developer.mozilla.org/zh-CN/docs/Web/JavaScript/Guide/Promise", "Promise异步编程", "JavaScript", true),
        ("https://javascript.info/closure", "闭包详解", "JavaScript", true),
        ("https://w3schools.com/js/js_arrays.asp", "数组方法", "JavaScript", true),
        ("https://random-blog.com/post/123", "JavaScript入门", "JavaScript", false),
        ("https://spam.com/malicious", "恶意内容", "Unknown", false),
        ("invalid-url", "无效链接", "Test", false),
        ("", "内部课题（无URL）", "JavaScript", true),
        ("http://insecure-site.com/page", "不安全的HTTP链接", "Test", false),
    ];

    println!("【三天才裁决测试】\n");
    println!("评分公式: 总分 = 创新性×0.3 + 可信度×0.4 + 优雅度×0.3");
    println!("阈值: 0.60\n");

    for (i, (url, title, category, expected)) in test_cases.iter().enumerate() {
        println!("═════════════════════════════════════════════════════════════");
        println!("测试 {}: {}", i + 1, title);
        println!("─────────────────────────────────────────────────────────────");

        let verdict = engine.should_learn(url, title, category);

        println!("URL: {}", if url.is_empty() { "(内部课题)" } else { url });
        println!("分类: {}", category);
        println!();
        println!("┌─────────────────────────────────────────────────────────┐");
        println!("│ 三天才评分                                              │");
        println!("├─────────────────────────────────────────────────────────┤");
        println!("│ 🏰 黑塔（创新性）:    {:.2}                              │", verdict.innovation_score);
        println!("│ 🔧 螺丝咕姆（可信度）: {:.2}                              │", verdict.credibility_score);
        println!("│ 📐 拉蒂奥（优雅度）:  {:.2}                              │", verdict.elegance_score);
        println!("├─────────────────────────────────────────────────────────┤");
        println!("│ 📊 综合评分:          {:.2}                              │", verdict.total_score);
        println!("└─────────────────────────────────────────────────────────┘");
        println!();

        if !verdict.warnings.is_empty() {
            println!("⚠️ 警告:");
            for warning in &verdict.warnings {
                println!("   {}", warning);
            }
            println!();
        }

        println!("裁决: {}", verdict.reason);

        let status = if verdict.should_open == *expected {
            "✅ 符合预期"
        } else {
            "❌ 不符合预期"
        };
        println!("验证: {}", status);
        println!();
    }

    println!("═════════════════════════════════════════════════════════════");
    println!("总结:");
    println!("  - 系统会在打开链接前进行三天才裁决");
    println!("  - 黑塔评估学习价值和创新性");
    println!("  - 螺丝咕姆评估可信度和安全性");
    println!("  - 拉蒂奥评估知识结构的优雅度");
    println!("  - 只有综合评分 >= 0.6 才会打开链接学习");
    println!("═════════════════════════════════════════════════════════════");
}
