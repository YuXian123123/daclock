//! 三天才决策系统 - 全面演示
//!
//! 展示三天才决策如何渗透到系统的任何角落

mod trinity_standalone {
    use std::collections::HashMap;

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Genius {
        BlackTower,
        Screwllum,
        Latio,
    }

    impl std::fmt::Display for Genius {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                Genius::BlackTower => write!(f, "🏰 黑塔"),
                Genius::Screwllum => write!(f, "🔧 螺丝咕姆"),
                Genius::Latio => write!(f, "📐 拉蒂奥"),
            }
        }
    }

    #[derive(Debug, Clone, PartialEq)]
    pub enum DecisionDomain {
        OpenLink,
        NetworkRequest,
        DownloadFile,
        ReadFile,
        WriteFile,
        DeleteFile,
        ExecuteScript,
        LearnKnowledge,
        AddToKnowledge,
        DeleteKnowledge,
        ParseText,
        ExtractEntity,
        CreateRelation,
        ExploreDirectory,
        DiscoverTopic,
        ExecuteCode,
        RunTest,
        SaveData,
        LoadData,
    }

    impl std::fmt::Display for DecisionDomain {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                DecisionDomain::OpenLink => write!(f, "打开链接"),
                DecisionDomain::NetworkRequest => write!(f, "网络请求"),
                DecisionDomain::DownloadFile => write!(f, "下载文件"),
                DecisionDomain::ReadFile => write!(f, "读取文件"),
                DecisionDomain::WriteFile => write!(f, "写入文件"),
                DecisionDomain::DeleteFile => write!(f, "删除文件"),
                DecisionDomain::ExecuteScript => write!(f, "执行脚本"),
                DecisionDomain::LearnKnowledge => write!(f, "学习知识"),
                DecisionDomain::AddToKnowledge => write!(f, "添加知识"),
                DecisionDomain::DeleteKnowledge => write!(f, "删除知识"),
                DecisionDomain::ParseText => write!(f, "解析文本"),
                DecisionDomain::ExtractEntity => write!(f, "提取实体"),
                DecisionDomain::CreateRelation => write!(f, "建立关系"),
                DecisionDomain::ExploreDirectory => write!(f, "探索目录"),
                DecisionDomain::DiscoverTopic => write!(f, "发现课题"),
                DecisionDomain::ExecuteCode => write!(f, "执行代码"),
                DecisionDomain::RunTest => write!(f, "运行测试"),
                DecisionDomain::SaveData => write!(f, "保存数据"),
                DecisionDomain::LoadData => write!(f, "加载数据"),
            }
        }
    }

    #[derive(Debug, Clone)]
    pub struct GeniusOpinion {
        pub genius: Genius,
        pub score: f32,
        pub reasoning: String,
        pub warnings: Vec<String>,
    }

    #[derive(Debug, Clone)]
    pub struct TrinityVerdict {
        pub domain: DecisionDomain,
        pub approved: bool,
        pub black_tower: GeniusOpinion,
        pub screwllum: GeniusOpinion,
        pub latio: GeniusOpinion,
        pub total_score: f32,
        pub reason: String,
    }

    #[derive(Debug, Clone, Default)]
    pub struct DecisionContext {
        pub target: String,
        pub action: String,
        pub category: String,
        pub source: String,
    }

    impl DecisionContext {
        pub fn new(target: &str) -> Self {
            Self { target: target.to_string(), ..Default::default() }
        }
        pub fn with_category(mut self, category: &str) -> Self {
            self.category = category.to_string(); self
        }
        pub fn with_source(mut self, source: &str) -> Self {
            self.source = source.to_string(); self
        }
    }

    pub struct TrinityDecisionEngine {
        threshold: f32,
        trusted_domains: Vec<&'static str>,
        blocked_domains: Vec<&'static str>,
    }

    impl TrinityDecisionEngine {
        pub fn new() -> Self {
            Self {
                threshold: 0.6,
                trusted_domains: vec!["developer.mozilla.org", "github.com", "npmjs.com"],
                blocked_domains: vec!["spam.com", "malware.com"],
            }
        }

        pub fn decide(&mut self, domain: DecisionDomain, ctx: &DecisionContext) -> TrinityVerdict {
            let black_tower = self.black_tower_opinion(&domain, ctx);
            let screwllum = self.screwllum_opinion(&domain, ctx);
            let latio = self.latio_opinion(&domain, ctx);

            let total_score = black_tower.score * 0.3 + screwllum.score * 0.4 + latio.score * 0.3;
            let approved = total_score >= self.threshold;

            let reason = if approved {
                format!("✅ 通过 (总分: {:.2})", total_score)
            } else {
                format!("❌ 拒绝 (总分: {:.2})", total_score)
            };

            TrinityVerdict {
                domain,
                approved,
                black_tower,
                screwllum,
                latio,
                total_score,
                reason,
            }
        }

        fn black_tower_opinion(&self, domain: &DecisionDomain, ctx: &DecisionContext) -> GeniusOpinion {
            let mut score = 0.5_f32;
            let mut reasoning = "评估创新价值".to_string();

            match domain {
                DecisionDomain::OpenLink => {
                    if ctx.target.contains("developer.mozilla.org") { score += 0.2; }
                    if ctx.category == "JavaScript" { score += 0.15; }
                }
                DecisionDomain::LearnKnowledge => {
                    if ctx.source == "MDN" { score += 0.2; }
                }
                DecisionDomain::DiscoverTopic => { score += 0.2; }
                DecisionDomain::ExecuteCode => { score += 0.1; }
                _ => {}
            }

            GeniusOpinion { genius: Genius::BlackTower, score: score.min(1.0), reasoning, warnings: vec![] }
        }

        fn screwllum_opinion(&self, domain: &DecisionDomain, ctx: &DecisionContext) -> GeniusOpinion {
            let mut score = 0.5_f32;
            let mut warnings = vec![];
            let mut reasoning = "评估安全性".to_string();

            match domain {
                DecisionDomain::OpenLink => {
                    for blocked in &self.blocked_domains {
                        if ctx.target.contains(blocked) {
                            return GeniusOpinion {
                                genius: Genius::Screwllum,
                                score: 0.0,
                                reasoning: "黑名单域名".to_string(),
                                warnings: vec!["危险域名".to_string()],
                            };
                        }
                    }
                    for trusted in &self.trusted_domains {
                        if ctx.target.contains(trusted) { score += 0.4; break; }
                    }
                    if ctx.target.starts_with("https://") { score += 0.1; }
                    else if ctx.target.starts_with("http://") {
                        warnings.push("不安全的HTTP".to_string());
                    }
                }
                DecisionDomain::WriteFile | DecisionDomain::DeleteFile => {
                    score -= 0.1;
                    if ctx.target.contains(".env") {
                        warnings.push("敏感文件".to_string());
                        score -= 0.2;
                    }
                }
                DecisionDomain::ExecuteCode => {
                    if ctx.target.contains("rm -rf") || ctx.target.contains("del /") {
                        warnings.push("危险命令".to_string());
                        score = 0.1;
                    }
                }
                _ => {}
            }

            GeniusOpinion { genius: Genius::Screwllum, score: score.max(0.0).min(1.0), reasoning, warnings }
        }

        fn latio_opinion(&self, domain: &DecisionDomain, ctx: &DecisionContext) -> GeniusOpinion {
            let mut score = 0.5_f32;
            let mut reasoning = "评估结构质量".to_string();

            match domain {
                DecisionDomain::LearnKnowledge => {
                    if !ctx.category.is_empty() { score += 0.1; }
                    if !ctx.source.is_empty() { score += 0.1; }
                }
                DecisionDomain::OpenLink => {
                    if ctx.target.contains("/docs/") { score += 0.1; }
                }
                _ => {}
            }

            GeniusOpinion { genius: Genius::Latio, score: score.min(1.0), reasoning, warnings: vec![] }
        }
    }
}

use trinity_standalone::*;

fn main() {
    println!("╔════════════════════════════════════════════════════════════╗");
    println!("║     三天才决策系统 - 渗透到系统的任何角落                  ║");
    println!("╚════════════════════════════════════════════════════════════╝\n");

    let mut engine = TrinityDecisionEngine::new();

    println!("【决策公式】");
    println!("总分 = 黑塔(创新)×0.3 + 螺丝咕姆(安全)×0.4 + 拉蒂奥(优雅)×0.3");
    println!("阈值: 0.60\n");

    // 定义所有决策场景
    let scenarios = vec![
        ("网络层", vec![
            (DecisionDomain::OpenLink, "https://developer.mozilla.org/docs/Web/JavaScript", "JavaScript", "MDN"),
            (DecisionDomain::OpenLink, "https://spam.com/malicious", "", ""),
            (DecisionDomain::NetworkRequest, "https://api.github.com/repos", "API", "GitHub"),
            (DecisionDomain::DownloadFile, "https://releases.rust-lang.org/rust-1.75.0.tar.gz", "Rust", "Official"),
        ]),
        ("文件操作层", vec![
            (DecisionDomain::ReadFile, "src/main.rs", "Rust", "Local"),
            (DecisionDomain::WriteFile, "src/cognis/parser.rs", "Rust", "Local"),
            (DecisionDomain::WriteFile, ".env", "Config", "Local"),
            (DecisionDomain::DeleteFile, "temp/cache.tmp", "Temp", "Local"),
        ]),
        ("知识学习层", vec![
            (DecisionDomain::LearnKnowledge, "闭包", "JavaScript", "MDN"),
            (DecisionDomain::LearnKnowledge, "Promise异步编程", "JavaScript", "MDN"),
            (DecisionDomain::AddToKnowledge, "React Hooks", "React", "Official"),
            (DecisionDomain::DeleteKnowledge, "过时知识", "", ""),
        ]),
        ("认知素分解层", vec![
            (DecisionDomain::ParseText, "苹果是水果", "自然语言", "User"),
            (DecisionDomain::ExtractEntity, "小明吃苹果", "自然语言", "User"),
            (DecisionDomain::CreateRelation, "猫和老鼠", "自然语言", "User"),
        ]),
        ("探索发现层", vec![
            (DecisionDomain::ExploreDirectory, "src/cognis/", "Rust", "Local"),
            (DecisionDomain::DiscoverTopic, "async/await异步编程", "JavaScript", "MDN"),
        ]),
        ("代码执行层", vec![
            (DecisionDomain::ExecuteCode, "cargo test", "Rust", "Local"),
            (DecisionDomain::ExecuteCode, "rm -rf /", "Shell", "Dangerous"),
            (DecisionDomain::RunTest, "cargo test --all", "Rust", "Local"),
        ]),
        ("数据层", vec![
            (DecisionDomain::SaveData, "knowledge/cogni_particles.json", "JSON", "Local"),
            (DecisionDomain::LoadData, "config/settings.toml", "TOML", "Local"),
        ]),
    ];

    let mut total_approved = 0;
    let mut total_rejected = 0;

    for (layer, cases) in &scenarios {
        println!("═════════════════════════════════════════════════════════════");
        println!("【{}】", layer);
        println!("─────────────────────────────────────────────────────────────");

        for (domain, target, category, source) in cases {
            let ctx = DecisionContext::new(target)
                .with_category(category)
                .with_source(source);

            let verdict = engine.decide(domain.clone(), &ctx);

            println!();
            println!("操作: {} - {}", domain, target);
            println!("┌─────────────────────────────────────────────┐");
            println!("│ {} 黑塔:   {:.2}                            │", Genius::BlackTower, verdict.black_tower.score);
            println!("│ {} 螺丝咕姆: {:.2}                            │", Genius::Screwllum, verdict.screwllum.score);
            println!("│ {} 拉蒂奥: {:.2}                            │", Genius::Latio, verdict.latio.score);
            println!("├─────────────────────────────────────────────┤");
            println!("│ 总分: {:.2}  {}", verdict.total_score, verdict.reason);
            println!("└─────────────────────────────────────────────┘");

            if !verdict.screwllum.warnings.is_empty() {
                println!("⚠️ 警告:");
                for w in &verdict.screwllum.warnings {
                    println!("   - {}", w);
                }
            }

            if verdict.approved {
                total_approved += 1;
            } else {
                total_rejected += 1;
            }
        }
        println!();
    }

    // 总结
    println!("═════════════════════════════════════════════════════════════");
    println!("【系统决策统计】");
    println!("─────────────────────────────────────────────────────────────");
    println!("总决策数: {}", total_approved + total_rejected);
    println!("✅ 通过: {}", total_approved);
    println!("❌ 拒绝: {}", total_rejected);
    println!("通过率: {:.1}%", (total_approved as f32 / (total_approved + total_rejected) as f32) * 100.0);
    println!();
    println!("【三天才决策渗透范围】");
    println!("─────────────────────────────────────────────────────────────");
    println!("✓ 网络层: 打开链接、网络请求、下载文件");
    println!("✓ 文件层: 读取、写入、删除文件");
    println!("✓ 知识层: 学习、添加、删除知识");
    println!("✓ 认知层: 解析文本、提取实体、建立关系");
    println!("✓ 探索层: 探索目录、发现课题");
    println!("✓ 执行层: 执行代码、运行测试");
    println!("✓ 数据层: 保存、加载数据");
    println!("═════════════════════════════════════════════════════════════");
}
