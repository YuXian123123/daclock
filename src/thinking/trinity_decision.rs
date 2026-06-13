//! 三天才决策系统 - 核心决策框架
//!
//! 渗透到系统的任何角落，任何重要操作都必须经过三天才裁决。
//!
//! ## 三天才角色
//! - 🏰 黑塔（BlackTower）：创新天才，评估创新价值和学习价值
//! - 🔧 螺丝咕姆（Screwllum）：安全天才，评估风险和可信度
//! - 📐 拉蒂奥（Latio）：优雅天才，评估结构质量和可维护性
//!
//! ## 决策公式
//! 总分 = 创新性 × 0.3 + 可信度 × 0.4 + 优雅度 × 0.3

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// 三天才标识
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Genius {
    /// 🏰 黑塔 - 创新天才
    BlackTower,
    /// 🔧 螺丝咕姆 - 安全天才
    Screwllum,
    /// 📐 拉蒂奥 - 优雅天才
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

/// 决策领域 - 三天才决策渗透的所有领域
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DecisionDomain {
    // === 网络相关 ===
    /// 打开链接
    OpenLink,
    /// 发送网络请求
    NetworkRequest,
    /// 下载文件
    DownloadFile,

    // === 文件操作 ===
    /// 读取文件
    ReadFile,
    /// 写入文件
    WriteFile,
    /// 删除文件
    DeleteFile,
    /// 执行脚本
    ExecuteScript,

    // === 知识学习 ===
    /// 学习新知识
    LearnKnowledge,
    /// 添加到知识库
    AddToKnowledge,
    /// 删除知识
    DeleteKnowledge,
    /// 合并知识
    MergeKnowledge,

    // === 认知素分解 ===
    /// 解析文本
    ParseText,
    /// 提取实体
    ExtractEntity,
    /// 建立关系
    CreateRelation,

    // === 探索发现 ===
    /// 探索目录
    ExploreDirectory,
    /// 发现课题
    DiscoverTopic,
    /// 提交任务
    SubmitTask,

    // === 代码执行 ===
    /// 执行代码
    ExecuteCode,
    /// 编译项目
    CompileProject,
    /// 运行测试
    RunTest,

    // === 数据处理 ===
    /// 保存数据
    SaveData,
    /// 加载数据
    LoadData,
    /// 迁移数据
    MigrateData,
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
            DecisionDomain::MergeKnowledge => write!(f, "合并知识"),
            DecisionDomain::ParseText => write!(f, "解析文本"),
            DecisionDomain::ExtractEntity => write!(f, "提取实体"),
            DecisionDomain::CreateRelation => write!(f, "建立关系"),
            DecisionDomain::ExploreDirectory => write!(f, "探索目录"),
            DecisionDomain::DiscoverTopic => write!(f, "发现课题"),
            DecisionDomain::SubmitTask => write!(f, "提交任务"),
            DecisionDomain::ExecuteCode => write!(f, "执行代码"),
            DecisionDomain::CompileProject => write!(f, "编译项目"),
            DecisionDomain::RunTest => write!(f, "运行测试"),
            DecisionDomain::SaveData => write!(f, "保存数据"),
            DecisionDomain::LoadData => write!(f, "加载数据"),
            DecisionDomain::MigrateData => write!(f, "迁移数据"),
        }
    }
}

/// 单个天才的意见
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeniusOpinion {
    /// 天才标识
    pub genius: Genius,
    /// 评分 (0.0-1.0)
    pub score: f32,
    /// 意见说明
    pub reasoning: String,
    /// 警告信息
    pub warnings: Vec<String>,
    /// 建议改进
    pub suggestions: Vec<String>,
}

/// 三天才裁决结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrinityVerdict {
    /// 决策领域
    pub domain: DecisionDomain,
    /// 是否批准
    pub approved: bool,
    /// 黑塔意见
    pub black_tower: GeniusOpinion,
    /// 螺丝咕姆意见
    pub screwllum: GeniusOpinion,
    /// 拉蒂奥意见
    pub latio: GeniusOpinion,
    /// 综合评分
    pub total_score: f32,
    /// 评分阈值
    pub threshold: f32,
    /// 决策理由
    pub reason: String,
    /// 时间戳
    pub timestamp: u64,
}

impl TrinityVerdict {
    /// 获取所有警告
    pub fn all_warnings(&self) -> Vec<&str> {
        let mut warnings = Vec::new();
        for w in &self.black_tower.warnings {
            warnings.push(w.as_str());
        }
        for w in &self.screwllum.warnings {
            warnings.push(w.as_str());
        }
        for w in &self.latio.warnings {
            warnings.push(w.as_str());
        }
        warnings
    }

    /// 是否有警告
    pub fn has_warnings(&self) -> bool {
        !self.black_tower.warnings.is_empty()
            || !self.screwllum.warnings.is_empty()
            || !self.latio.warnings.is_empty()
    }
}

/// 决策上下文 - 提供给三天才评估的信息
#[derive(Debug, Clone, Default)]
pub struct DecisionContext {
    /// 操作目标（如URL、文件路径、知识标题等）
    pub target: String,
    /// 操作类型描述
    pub action: String,
    /// 相关分类
    pub category: String,
    /// 来源（如文件来源、知识来源等）
    pub source: String,
    /// 附加元数据
    pub metadata: HashMap<String, String>,
}

impl DecisionContext {
    pub fn new(target: &str) -> Self {
        Self {
            target: target.to_string(),
            ..Default::default()
        }
    }

    pub fn with_category(mut self, category: &str) -> Self {
        self.category = category.to_string();
        self
    }

    pub fn with_source(mut self, source: &str) -> Self {
        self.source = source.to_string();
        self
    }

    pub fn with_action(mut self, action: &str) -> Self {
        self.action = action.to_string();
        self
    }

    pub fn with_metadata(mut self, key: &str, value: &str) -> Self {
        self.metadata.insert(key.to_string(), value.to_string());
        self
    }
}

/// 三天才决策引擎 - 系统核心
pub struct TrinityDecisionEngine {
    /// 评分阈值（默认0.6）
    threshold: f32,
    /// 权重配置
    weights: (f32, f32, f32), // (创新, 可信, 优雅)
    /// 可信域名列表
    trusted_domains: Vec<String>,
    /// 危险域名列表
    blocked_domains: Vec<String>,
    /// 可信知识来源
    trusted_sources: Vec<String>,
    /// 决策历史
    history: Vec<TrinityVerdict>,
    /// 统计信息
    stats: HashMap<DecisionDomain, (usize, usize)>, // (通过, 拒绝)
    /// 液态引擎（可选）
    liquid_engine: Option<super::liquid_neural::LiquidTrinityEngine>,
    /// 是否启用液态模式
    liquid_mode: bool,
}

impl TrinityDecisionEngine {
    /// 创建新的决策引擎
    pub fn new() -> Self {
        Self {
            threshold: 0.6,
            weights: (0.3, 0.4, 0.3),
            trusted_domains: vec![
                "developer.mozilla.org".to_string(),
                "javascript.info".to_string(),
                "w3schools.com".to_string(),
                "github.com".to_string(),
                "npmjs.com".to_string(),
                "react.dev".to_string(),
                "vuejs.org".to_string(),
                "rust-lang.org".to_string(),
            ],
            blocked_domains: vec![
                "spam.com".to_string(),
                "malware.com".to_string(),
                "phishing.com".to_string(),
            ],
            trusted_sources: vec![
                "MDN".to_string(),
                "Official".to_string(),
                "Verified".to_string(),
                "Seed".to_string(),
            ],
            history: Vec::new(),
            stats: HashMap::new(),
            liquid_engine: None,
            liquid_mode: false,
        }
    }

    /// 启用液态模式
    pub fn enable_liquid_mode(&mut self) {
        self.liquid_mode = true;
        if self.liquid_engine.is_none() {
            self.liquid_engine = Some(super::liquid_neural::LiquidTrinityEngine::new());
        }
    }

    /// 禁用液态模式
    pub fn disable_liquid_mode(&mut self) {
        self.liquid_mode = false;
    }

    /// 检查是否启用液态模式
    pub fn is_liquid_mode(&self) -> bool {
        self.liquid_mode
    }

    /// 获取液态引擎状态（如果启用）
    pub fn get_liquid_state(&self) -> Option<&super::liquid_neural::LiquidTrinityEngine> {
        self.liquid_engine.as_ref()
    }

    /// 核心决策方法 - 所有操作都必须调用此方法
    pub fn decide(&mut self, domain: DecisionDomain, ctx: &DecisionContext) -> TrinityVerdict {
        // 检查是否启用液态模式
        if self.liquid_mode {
            self.decide_liquid(domain, ctx)
        } else {
            self.decide_static(domain, ctx)
        }
    }

    /// 静态决策方法（传统方式）
    fn decide_static(&mut self, domain: DecisionDomain, ctx: &DecisionContext) -> TrinityVerdict {
        // 获取三位天才的意见
        let black_tower = self.black_tower_opinion(&domain, ctx);
        let screwllum = self.screwllum_opinion(&domain, ctx);
        let latio = self.latio_opinion(&domain, ctx);

        // 计算综合评分
        let total_score = black_tower.score * self.weights.0
            + screwllum.score * self.weights.1
            + latio.score * self.weights.2;

        // 决策
        let approved = total_score >= self.threshold;

        // 生成决策理由
        let reason = self.generate_reason(approved, total_score, &black_tower, &screwllum, &latio);

        // 创建裁决结果
        let verdict = TrinityVerdict {
            domain: domain.clone(),
            approved,
            black_tower,
            screwllum,
            latio,
            total_score,
            threshold: self.threshold,
            reason,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
        };

        // 更新统计
        let (passed, rejected) = self.stats.entry(domain.clone()).or_insert((0, 0));
        if approved {
            *passed += 1;
        } else {
            *rejected += 1;
        }

        // 记录历史
        self.history.push(verdict.clone());

        verdict
    }

    /// 液态决策方法（连续性思考）
    fn decide_liquid(&mut self, domain: DecisionDomain, ctx: &DecisionContext) -> TrinityVerdict {
        // 准备输入向量
        let input = self.context_to_liquid_input(&domain, ctx);

        // 使用液态引擎决策
        let liquid_decision = if let Some(ref mut engine) = self.liquid_engine {
            engine.decide(&input)
        } else {
            // 如果液态引擎未初始化，回退到静态决策
            return self.decide_static(domain, ctx);
        };

        // 将液态决策转换为天才意见
        let black_tower = GeniusOpinion {
            genius: Genius::BlackTower,
            score: liquid_decision.black_tower_state.max(0.0).min(1.0),
            reasoning: "液态黑塔评估（连续性）".to_string(),
            warnings: Vec::new(),
            suggestions: Vec::new(),
        };

        let screwllum = GeniusOpinion {
            genius: Genius::Screwllum,
            score: liquid_decision.screwllum_state.max(0.0).min(1.0),
            reasoning: "液态螺丝咕姆评估（连续性）".to_string(),
            warnings: Vec::new(),
            suggestions: Vec::new(),
        };

        let latio = GeniusOpinion {
            genius: Genius::Latio,
            score: liquid_decision.latio_state.max(0.0).min(1.0),
            reasoning: "液态拉蒂奥评估（连续性）".to_string(),
            warnings: Vec::new(),
            suggestions: Vec::new(),
        };

        // 创建裁决结果
        let verdict = TrinityVerdict {
            domain: domain.clone(),
            approved: liquid_decision.approved,
            black_tower,
            screwllum,
            latio,
            total_score: liquid_decision.total_score,
            threshold: self.threshold,
            reason: format!(
                "液态决策（涌现度: {:.3}）",
                liquid_decision.emergence_score
            ),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
        };

        // 更新统计
        let (passed, rejected) = self.stats.entry(domain.clone()).or_insert((0, 0));
        if liquid_decision.approved {
            *passed += 1;
        } else {
            *rejected += 1;
        }

        // 记录历史
        self.history.push(verdict.clone());

        verdict
    }

    /// 将决策上下文转换为液态网络输入
    fn context_to_liquid_input(&self, domain: &DecisionDomain, ctx: &DecisionContext) -> Vec<f32> {
        let mut input = vec![0.0; 5];

        // 维度1: 决策领域编码
        input[0] = match domain {
            DecisionDomain::OpenLink | DecisionDomain::NetworkRequest => 0.8,
            DecisionDomain::ReadFile | DecisionDomain::WriteFile => 0.7,
            DecisionDomain::LearnKnowledge | DecisionDomain::AddToKnowledge => 0.9,
            DecisionDomain::ExecuteCode | DecisionDomain::RunTest => 0.6,
            _ => 0.5,
        };

        // 维度2: 目标长度（归一化）
        input[1] = (ctx.target.len() as f32 / 100.0).min(1.0);

        // 维度3: 是否可信来源
        input[2] = if self.trusted_sources.iter().any(|s| ctx.source.contains(s)) {
            0.9
        } else {
            0.4
        };

        // 维度4: 是否可信域名
        input[3] = if self.trusted_domains.iter().any(|d| ctx.target.contains(d)) {
            0.9
        } else if self.blocked_domains.iter().any(|d| ctx.target.contains(d)) {
            0.1
        } else {
            0.5
        };

        // 维度5: 元数据丰富度
        input[4] = (ctx.metadata.len() as f32 / 10.0).min(1.0);

        input
    }

    /// 快速决策 - 简化接口
    pub fn should(&mut self, domain: DecisionDomain, target: &str) -> bool {
        let ctx = DecisionContext::new(target);
        self.decide(domain, &ctx).approved
    }

    /// 带分类的快速决策
    pub fn should_with_category(&mut self, domain: DecisionDomain, target: &str, category: &str) -> bool {
        let ctx = DecisionContext::new(target).with_category(category);
        self.decide(domain, &ctx).approved
    }

    // ==================== 三天才意见生成 ====================

    /// 🏰 黑塔意见 - 创新性和学习价值
    fn black_tower_opinion(&self, domain: &DecisionDomain, ctx: &DecisionContext) -> GeniusOpinion {
        let mut score = 0.5_f32;
        let mut warnings = Vec::new();
        let mut suggestions = Vec::new();
        let mut reasoning = String::new();

        match domain {
            // 网络相关 - 评估学习价值
            DecisionDomain::OpenLink | DecisionDomain::NetworkRequest => {
                reasoning = "评估链接的学习价值和创新性".to_string();

                // 高价值关键词加分
                let high_value = ["async", "promise", "闭包", "模块", "class", "函数", "性能", "架构"];
                for kw in &high_value {
                    if ctx.target.to_lowercase().contains(kw) {
                        score += 0.1;
                    }
                }

                // JavaScript/Web分类加分
                if ctx.category == "JavaScript" || ctx.category == "WebAPI" {
                    score += 0.15;
                }

                // MDN加分
                if ctx.target.contains("developer.mozilla.org") {
                    score += 0.1;
                    reasoning.push_str("，MDN是高质量学习资源");
                }
            }

            // 知识学习 - 评估知识价值
            DecisionDomain::LearnKnowledge | DecisionDomain::AddToKnowledge => {
                reasoning = "评估知识的创新价值".to_string();

                if ctx.source == "MDN" || ctx.source == "Official" {
                    score += 0.2;
                }

                if ctx.category.is_empty() {
                    warnings.push("知识缺少分类，可能影响检索".to_string());
                    suggestions.push("建议添加分类标签".to_string());
                }
            }

            // 文件操作 - 评估文件价值
            DecisionDomain::ReadFile | DecisionDomain::WriteFile => {
                reasoning = "评估文件操作的价值".to_string();

                // 代码文件加分
                if ctx.target.ends_with(".rs") || ctx.target.ends_with(".js") || ctx.target.ends_with(".ts") {
                    score += 0.1;
                }

                // 配置文件
                if ctx.target.contains("config") || ctx.target.contains(".toml") {
                    score += 0.05;
                }
            }

            // 探索发现 - 评估探索价值
            DecisionDomain::DiscoverTopic | DecisionDomain::ExploreDirectory => {
                reasoning = "评估探索发现的价值".to_string();
                score += 0.2; // 探索本身就有价值
            }

            // 代码执行 - 评估执行价值
            DecisionDomain::ExecuteCode | DecisionDomain::RunTest => {
                reasoning = "评估代码执行的价值".to_string();
                score += 0.15; // 执行代码有价值
            }

            // 其他操作
            _ => {
                reasoning = "评估操作的创新价值".to_string();
            }
        }

        GeniusOpinion {
            genius: Genius::BlackTower,
            score: score.min(1.0_f32),
            reasoning,
            warnings,
            suggestions,
        }
    }

    /// 🔧 螺丝咕姆意见 - 安全性和可信度
    fn screwllum_opinion(&self, domain: &DecisionDomain, ctx: &DecisionContext) -> GeniusOpinion {
        let mut score = 0.5_f32;
        let mut warnings = Vec::new();
        let mut suggestions = Vec::new();
        let mut reasoning = String::new();

        match domain {
            // 网络相关 - 严格安全检查
            DecisionDomain::OpenLink | DecisionDomain::NetworkRequest | DecisionDomain::DownloadFile => {
                reasoning = "评估链接的安全性和可信度".to_string();

                // 提取域名
                let domain = self.extract_domain(&ctx.target);

                // 黑名单检查
                for blocked in &self.blocked_domains {
                    if domain.contains(blocked) {
                        return GeniusOpinion {
                            genius: Genius::Screwllum,
                            score: 0.0,
                            reasoning: format!("域名 {} 在黑名单中", domain),
                            warnings: vec!["危险域名，拒绝访问".to_string()],
                            suggestions: vec!["请使用可信来源".to_string()],
                        };
                    }
                }

                // 可信域名加分
                for trusted in &self.trusted_domains {
                    if domain.contains(trusted) {
                        score += 0.4;
                        reasoning.push_str("，可信域名");
                        break;
                    }
                }

                // HTTPS加分
                if ctx.target.starts_with("https://") {
                    score += 0.1;
                } else if ctx.target.starts_with("http://") {
                    warnings.push("使用不安全的HTTP协议".to_string());
                    suggestions.push("建议使用HTTPS".to_string());
                }

                // 官方文档加分
                if ctx.target.contains("/docs/") || ctx.target.contains("/guide/") {
                    score += 0.1;
                }
            }

            // 文件操作 - 安全检查
            DecisionDomain::ReadFile => {
                reasoning = "评估文件读取的安全性".to_string();
                score += 0.3; // 读取相对安全

                // 敏感文件警告
                if ctx.target.contains(".env") || ctx.target.contains("secret") || ctx.target.contains("password") {
                    warnings.push("读取敏感文件".to_string());
                    score -= 0.2;
                }
            }

            DecisionDomain::WriteFile | DecisionDomain::DeleteFile => {
                reasoning = "评估文件修改的安全性".to_string();

                // 写入需要更谨慎
                score -= 0.1;

                // 系统文件保护
                if ctx.target.contains("/etc/") || ctx.target.contains("C:\\Windows") {
                    warnings.push("修改系统文件".to_string());
                    score = 0.1;
                }

                // 重要项目文件
                if ctx.target.contains("Cargo.toml") || ctx.target.contains("package.json") {
                    suggestions.push("修改项目配置文件，请确认变更".to_string());
                }
            }

            DecisionDomain::ExecuteScript | DecisionDomain::ExecuteCode => {
                reasoning = "评估代码执行的安全性".to_string();
                score -= 0.1; // 执行代码需要谨慎

                // 危险命令检查
                let dangerous = ["rm -rf", "del /", "format", "mkfs", "dd if="];
                for cmd in &dangerous {
                    if ctx.target.contains(cmd) {
                        warnings.push(format!("检测到危险命令: {}", cmd));
                        score = 0.1;
                    }
                }
            }

            // 知识操作 - 来源验证
            DecisionDomain::LearnKnowledge | DecisionDomain::AddToKnowledge => {
                reasoning = "评估知识来源的可信度".to_string();

                for trusted in &self.trusted_sources {
                    if ctx.source == *trusted {
                        score += 0.3;
                        break;
                    }
                }
            }

            DecisionDomain::DeleteKnowledge => {
                reasoning = "评估删除知识的安全性".to_string();
                score -= 0.2; // 删除需要谨慎
                warnings.push("删除知识不可恢复".to_string());
                suggestions.push("建议先备份".to_string());
            }

            // 其他操作
            _ => {
                reasoning = "评估操作的安全性".to_string();
            }
        }

        GeniusOpinion {
            genius: Genius::Screwllum,
            score: score.max(0.0_f32).min(1.0_f32),
            reasoning,
            warnings,
            suggestions,
        }
    }

    /// 📐 拉蒂奥意见 - 优雅度和结构质量
    fn latio_opinion(&self, domain: &DecisionDomain, ctx: &DecisionContext) -> GeniusOpinion {
        let mut score = 0.5_f32;
        let mut warnings = Vec::new();
        let mut suggestions = Vec::new();
        let mut reasoning = String::new();

        match domain {
            // 链接 - 评估URL结构
            DecisionDomain::OpenLink => {
                reasoning = "评估链接的结构质量".to_string();

                // URL结构清晰
                if ctx.target.contains("/docs/") || ctx.target.contains("/guide/") {
                    score += 0.1;
                }

                // 路径深度适中
                let depth = ctx.target.matches('/').count();
                if depth >= 3 && depth <= 6 {
                    score += 0.1;
                } else if depth > 8 {
                    warnings.push("URL路径过深".to_string());
                }
            }

            // 知识 - 评估知识结构
            DecisionDomain::LearnKnowledge | DecisionDomain::AddToKnowledge => {
                reasoning = "评估知识的结构质量".to_string();

                // 有分类
                if !ctx.category.is_empty() {
                    score += 0.1;
                } else {
                    warnings.push("知识缺少分类".to_string());
                    suggestions.push("添加分类可提高知识组织性".to_string());
                }

                // 标题长度适中
                if ctx.target.len() >= 2 && ctx.target.len() <= 50 {
                    score += 0.1;
                }

                // 有来源
                if !ctx.source.is_empty() {
                    score += 0.1;
                }
            }

            // 文件 - 评估文件组织
            DecisionDomain::ReadFile | DecisionDomain::WriteFile => {
                reasoning = "评估文件的组织结构".to_string();

                // 路径规范
                if ctx.target.contains('/') || ctx.target.contains('\\') {
                    score += 0.1;
                }

                // 文件名合理
                if ctx.target.len() < 100 {
                    score += 0.1;
                } else {
                    warnings.push("文件路径过长".to_string());
                }
            }

            // 解析 - 评估解析质量
            DecisionDomain::ParseText | DecisionDomain::ExtractEntity => {
                reasoning = "评估解析的结构质量".to_string();
                score += 0.2; // 解析操作本身结构良好
            }

            // 其他操作
            _ => {
                reasoning = "评估操作的结构质量".to_string();
            }
        }

        GeniusOpinion {
            genius: Genius::Latio,
            score: score.min(1.0_f32),
            reasoning,
            warnings,
            suggestions,
        }
    }

    // ==================== 辅助方法 ====================

    fn extract_domain(&self, url: &str) -> String {
        if url.is_empty() {
            return String::new();
        }
        url.replace("https://", "")
            .replace("http://", "")
            .split('/')
            .next()
            .unwrap_or("")
            .to_string()
    }

    fn generate_reason(
        &self,
        approved: bool,
        total_score: f32,
        black_tower: &GeniusOpinion,
        screwllum: &GeniusOpinion,
        latio: &GeniusOpinion,
    ) -> String {
        if approved {
            format!(
                "✅ 通过三天才裁决 (总分: {:.2} >= 阈值: {:.2})\n\
                 {} 黑塔: {:.2} | {} 螺丝咕姆: {:.2} | {} 拉蒂奥: {:.2}",
                total_score, self.threshold,
                Genius::BlackTower, black_tower.score,
                Genius::Screwllum, screwllum.score,
                Genius::Latio, latio.score
            )
        } else {
            format!(
                "❌ 未通过三天才裁决 (总分: {:.2} < 阈值: {:.2})\n\
                 {} 黑塔: {:.2} | {} 螺丝咕姆: {:.2} | {} 拉蒂奥: {:.2}",
                total_score, self.threshold,
                Genius::BlackTower, black_tower.score,
                Genius::Screwllum, screwllum.score,
                Genius::Latio, latio.score
            )
        }
    }

    // ==================== 统计和查询 ====================

    /// 获取决策统计
    pub fn get_stats(&self, domain: &DecisionDomain) -> (usize, usize) {
        *self.stats.get(domain).unwrap_or(&(0, 0))
    }

    /// 获取总决策数
    pub fn total_decisions(&self) -> usize {
        self.history.len()
    }

    /// 获取通过率
    pub fn approval_rate(&self) -> f32 {
        if self.history.is_empty() {
            return 0.0;
        }
        let approved = self.history.iter().filter(|v| v.approved).count();
        approved as f32 / self.history.len() as f32
    }

    /// 获取最近的决策
    pub fn recent_decisions(&self, n: usize) -> Vec<&TrinityVerdict> {
        self.history.iter().rev().take(n).collect()
    }
}

impl Default for TrinityDecisionEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trinity_engine_creation() {
        let engine = TrinityDecisionEngine::new();
        assert_eq!(engine.threshold, 0.6);
        assert_eq!(engine.weights, (0.3, 0.4, 0.3));
    }

    #[test]
    fn test_open_link_mdn() {
        let mut engine = TrinityDecisionEngine::new();
        let ctx = DecisionContext::new("https://developer.mozilla.org/docs/Web/JavaScript")
            .with_category("JavaScript");

        let verdict = engine.decide(DecisionDomain::OpenLink, &ctx);
        assert!(verdict.approved, "MDN链接应该通过: {}", verdict.reason);
        assert!(verdict.total_score >= 0.6);
    }

    #[test]
    fn test_open_link_blocked_domain() {
        let mut engine = TrinityDecisionEngine::new();
        let ctx = DecisionContext::new("https://spam.com/malicious");

        let verdict = engine.decide(DecisionDomain::OpenLink, &ctx);
        assert!(!verdict.approved, "黑名单域名应该被拒绝");
        assert_eq!(verdict.screwllum.score, 0.0);
    }

    #[test]
    fn test_learn_knowledge() {
        let mut engine = TrinityDecisionEngine::new();
        let ctx = DecisionContext::new("闭包")
            .with_category("JavaScript")
            .with_source("MDN");

        let verdict = engine.decide(DecisionDomain::LearnKnowledge, &ctx);
        assert!(verdict.approved, "学习知识应该通过: {}", verdict.reason);
    }

    #[test]
    fn test_execute_dangerous_code() {
        let mut engine = TrinityDecisionEngine::new();
        let ctx = DecisionContext::new("rm -rf /");

        let verdict = engine.decide(DecisionDomain::ExecuteCode, &ctx);
        assert!(!verdict.approved || verdict.screwllum.score < 0.5, "危险命令应该被警告");
    }

    #[test]
    fn test_quick_decision() {
        let mut engine = TrinityDecisionEngine::new();
        assert!(engine.should(DecisionDomain::OpenLink, "https://developer.mozilla.org"));
        assert!(!engine.should(DecisionDomain::OpenLink, "https://spam.com"));
    }

    #[test]
    fn test_stats_tracking() {
        let mut engine = TrinityDecisionEngine::new();

        engine.decide(DecisionDomain::OpenLink, &DecisionContext::new("https://mdn.io"));
        engine.decide(DecisionDomain::OpenLink, &DecisionContext::new("https://spam.com"));

        let (passed, rejected) = engine.get_stats(&DecisionDomain::OpenLink);
        assert_eq!(passed + rejected, 2);
    }

    #[test]
    fn test_genius_display() {
        assert_eq!(format!("{}", Genius::BlackTower), "🏰 黑塔");
        assert_eq!(format!("{}", Genius::Screwllum), "🔧 螺丝咕姆");
        assert_eq!(format!("{}", Genius::Latio), "📐 拉蒂奥");
    }

    #[test]
    fn test_verdict_warnings() {
        let mut engine = TrinityDecisionEngine::new();
        let ctx = DecisionContext::new("http://insecure.com"); // HTTP，不安全

        let verdict = engine.decide(DecisionDomain::OpenLink, &ctx);
        assert!(verdict.has_warnings() || !verdict.approved);
    }

    // ==================== 液态模式测试 ====================

    #[test]
    fn test_liquid_mode_enable() {
        println!("\n=== 测试启用液态模式 ===");

        let mut engine = TrinityDecisionEngine::new();

        // 初始状态：液态模式禁用
        assert!(!engine.is_liquid_mode());
        println!("初始状态: 液态模式禁用 ✓");

        // 启用液态模式
        engine.enable_liquid_mode();
        assert!(engine.is_liquid_mode());
        println!("启用后: 液态模式启用 ✓");

        // 验证液态引擎已初始化
        assert!(engine.get_liquid_state().is_some());
        println!("液态引擎已初始化 ✓");

        println!("✅ 测试通过: 液态模式启用成功");
    }

    #[test]
    fn test_liquid_mode_disable() {
        println!("\n=== 测试禁用液态模式 ===");

        let mut engine = TrinityDecisionEngine::new();

        // 启用再禁用
        engine.enable_liquid_mode();
        assert!(engine.is_liquid_mode());

        engine.disable_liquid_mode();
        assert!(!engine.is_liquid_mode());
        println!("禁用后: 液态模式禁用 ✓");

        println!("✅ 测试通过: 液态模式禁用成功");
    }

    #[test]
    fn test_liquid_vs_static_decision() {
        println!("\n=== 测试液态 vs 静态决策对比 ===");

        // 静态引擎
        let mut static_engine = TrinityDecisionEngine::new();
        // 液态引擎
        let mut liquid_engine = TrinityDecisionEngine::new();
        liquid_engine.enable_liquid_mode();

        let ctx = DecisionContext::new("https://developer.mozilla.org/JavaScript")
            .with_source("MDN");

        // 连续决策10次
        println!("\n静态决策:");
        for i in 0..10 {
            let verdict = static_engine.decide(DecisionDomain::OpenLink, &ctx);
            println!(
                "  决策{}: score={:.3}, approved={}",
                i, verdict.total_score, verdict.approved
            );
        }

        println!("\n液态决策:");
        for i in 0..10 {
            let verdict = liquid_engine.decide(DecisionDomain::OpenLink, &ctx);
            println!(
                "  决策{}: score={:.3}, approved={}, 涌现度信息: {}",
                i, verdict.total_score, verdict.approved, verdict.reason.contains("涌现度")
            );
        }

        // 验证：液态模式应该包含涌现度信息
        let last_verdict = liquid_engine.decide(DecisionDomain::OpenLink, &ctx);
        assert!(last_verdict.reason.contains("涌现度"));

        println!("✅ 测试通过: 液态决策包含涌现度信息");
    }

    #[test]
    fn test_liquid_mode_backward_compatibility() {
        println!("\n=== 测试液态模式向后兼容性 ===");

        let mut engine = TrinityDecisionEngine::new();

        // 不启用液态模式，使用传统方式
        let ctx = DecisionContext::new("https://developer.mozilla.org/JavaScript");
        let verdict = engine.decide(DecisionDomain::OpenLink, &ctx);

        // 验证：决策应该正常工作
        assert!(verdict.approved);
        assert!(verdict.total_score > 0.0);

        println!("✅ 测试通过: 向后兼容性验证成功");
    }

    #[test]
    fn test_liquid_continuous_decisions() {
        println!("\n=== 测试液态连续决策 ===");

        let mut engine = TrinityDecisionEngine::new();
        engine.enable_liquid_mode();

        // 连续决策20次
        let mut scores = Vec::new();
        for i in 0..20 {
            let ctx = DecisionContext::new(&format!("https://example.com/page{}", i));
            let verdict = engine.decide(DecisionDomain::OpenLink, &ctx);
            scores.push(verdict.total_score);

            println!(
                "决策{}: score={:.3}, black_tower={:.3}, screwllum={:.3}, latio={:.3}",
                i, verdict.total_score,
                verdict.black_tower.score,
                verdict.screwllum.score,
                verdict.latio.score
            );
        }

        // 验证：液态引擎有决策历史
        if let Some(liquid_state) = engine.get_liquid_state() {
            assert!(!liquid_state.decision_history.is_empty());
            println!("液态引擎决策历史长度: {}", liquid_state.decision_history.len());
        }

        println!("✅ 测试通过: 连续决策验证成功");
    }

    #[test]
    fn test_liquid_mode_context_conversion() {
        println!("\n=== 测试液态模式上下文转换 ===");

        let engine = TrinityDecisionEngine::new();

        // 测试不同类型的上下文
        let contexts = vec![
            (DecisionDomain::OpenLink, "https://developer.mozilla.org", 0.8),
            (DecisionDomain::LearnKnowledge, "JavaScript闭包", 0.9),
            (DecisionDomain::ExecuteCode, "console.log('test')", 0.6),
        ];

        for (domain, target, expected_base) in contexts {
            let ctx = DecisionContext::new(target)
                .with_source("MDN");

            let input = engine.context_to_liquid_input(&domain, &ctx);

            println!(
                "领域: {:?}, 目标: {}, 输入: {:?}",
                domain, target, input
            );

            // 验证输入向量长度
            assert_eq!(input.len(), 5);

            // 验证第一维（领域编码）符合预期
            assert!((input[0] - expected_base).abs() < 0.2);
        }

        println!("✅ 测试通过: 上下文转换验证成功");
    }
}
