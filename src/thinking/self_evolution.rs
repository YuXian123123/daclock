//! 自进化监控系统
//!
//! 实现大时钟的自我监控、自我拓展、自我深化、自我升华、自我递归分析、自我优化
//! 所有操作都经过三天才裁决和验证

use std::collections::{HashMap, HashSet, VecDeque};
use serde::{Deserialize, Serialize};

use super::trinity_decision::{
    TrinityDecisionEngine, DecisionDomain, DecisionContext, TrinityVerdict, Genius,
};

// ==================== 能力定义 ====================

/// 能力类别
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CapabilityCategory {
    /// 核心能力 - 系统基础
    Core,
    /// 认知能力 - 理解和处理
    Cognitive,
    /// 学习能力 - 知识获取
    Learning,
    /// 推理能力 - 逻辑思维
    Reasoning,
    /// 创造能力 - 生成新知
    Creative,
    /// 交互能力 - 与外部系统
    Interactive,
    /// 元能力 - 对能力的能力
    Meta,
}

impl std::fmt::Display for CapabilityCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CapabilityCategory::Core => write!(f, "核心"),
            CapabilityCategory::Cognitive => write!(f, "认知"),
            CapabilityCategory::Learning => write!(f, "学习"),
            CapabilityCategory::Reasoning => write!(f, "推理"),
            CapabilityCategory::Creative => write!(f, "创造"),
            CapabilityCategory::Interactive => write!(f, "交互"),
            CapabilityCategory::Meta => write!(f, "元能力"),
        }
    }
}

/// 能力状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capability {
    /// 能力ID
    pub id: String,
    /// 能力名称
    pub name: String,
    /// 能力类别
    pub category: CapabilityCategory,
    /// 能力描述
    pub description: String,
    /// 成熟度 (0.0-1.0)
    pub maturity: f32,
    /// 使用次数
    pub usage_count: u64,
    /// 成功次数
    pub success_count: u64,
    /// 最后使用时间
    pub last_used: Option<u64>,
    /// 依赖的能力
    pub dependencies: Vec<String>,
    /// 已知缺陷
    pub defects: Vec<String>,
    /// 改进建议
    pub improvements: Vec<String>,
}

impl Capability {
    pub fn success_rate(&self) -> f32 {
        if self.usage_count == 0 {
            return 0.0;
        }
        self.success_count as f32 / self.usage_count as f32
    }
}

// ==================== 系统状态 ====================

/// 系统状态快照
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSnapshot {
    /// 快照时间戳
    pub timestamp: u64,
    /// 总能力数
    pub total_capabilities: usize,
    /// 平均成熟度
    pub avg_maturity: f32,
    /// 总使用次数
    pub total_usage: u64,
    /// 总成功次数
    pub total_success: u64,
    /// 决策通过率
    pub decision_approval_rate: f32,
    /// 活跃课题数
    pub active_topics: usize,
    /// 待解决问题数
    pub pending_problems: usize,
    /// 知识库大小
    pub knowledge_size: usize,
}

// ==================== 自我分析 ====================

/// 分析结果类型
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AnalysisType {
    /// 弱点分析
    WeaknessAnalysis,
    /// 缺陷检测
    DefectDetection,
    /// 性能瓶颈
    PerformanceBottleneck,
    /// 能力缺口
    CapabilityGap,
    /// 知识盲区
    KnowledgeBlindSpot,
    /// 递归深度分析
    RecursiveDepthAnalysis,
}

/// 分析发现
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisFinding {
    /// 发现ID
    pub id: String,
    /// 分析类型
    pub analysis_type: AnalysisType,
    /// 发现描述
    pub description: String,
    /// 严重程度 (0.0-1.0)
    pub severity: f32,
    /// 影响范围
    pub affected_capabilities: Vec<String>,
    /// 建议改进
    pub suggestions: Vec<String>,
    /// 是否已裁决
    pub verdict_processed: bool,
    /// 三天才裁决结果
    pub verdict: Option<TrinityVerdictRecord>,
}

/// 裁决记录（简化版，用于序列化）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrinityVerdictRecord {
    pub approved: bool,
    pub total_score: f32,
    pub reason: String,
}

// ==================== 课题与研究 ====================

/// 课题状态
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TopicStatus {
    /// 提议中
    Proposed,
    /// 三天才评审中
    UnderReview,
    /// 已批准
    Approved,
    /// 研究中
    InProgress,
    /// 已完成
    Completed,
    /// 已推迟
    Deferred,
    /// 已拒绝
    Rejected,
}

/// 研究课题
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchTopic {
    /// 课题ID
    pub id: String,
    /// 课题标题
    pub title: String,
    /// 课题描述
    pub description: String,
    /// 研究价值 (0.0-1.0)
    pub value: f32,
    /// 难度 (0.0-1.0)
    pub difficulty: f32,
    /// 状态
    pub status: TopicStatus,
    /// 来源（自动发现/人工提议）
    pub source: String,
    /// 相关能力
    pub related_capabilities: Vec<String>,
    /// 预期成果
    pub expected_outcomes: Vec<String>,
    /// 三天才裁决
    pub verdict: Option<TrinityVerdictRecord>,
    /// 进度 (0.0-1.0)
    pub progress: f32,
}

// ==================== 自进化引擎 ====================

/// 自进化监控系统
pub struct SelfEvolutionEngine {
    /// 三天才决策引擎
    trinity: TrinityDecisionEngine,

    /// 能力注册表
    capabilities: HashMap<String, Capability>,

    /// 系统快照历史
    snapshots: VecDeque<SystemSnapshot>,

    /// 分析发现
    findings: Vec<AnalysisFinding>,

    /// 研究课题
    research_topics: Vec<ResearchTopic>,

    /// 自进化统计
    evolution_stats: EvolutionStats,

    /// 最大快照保留数
    max_snapshots: usize,
}

/// 自进化统计
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EvolutionStats {
    /// 总裁决次数
    pub total_verdicts: u64,
    /// 通过裁决次数
    pub approved_verdicts: u64,
    /// 执行优化次数
    pub optimizations_executed: u64,
    /// 能力拓展次数
    pub capabilities_added: u64,
    /// 能力改进次数
    pub capabilities_improved: u64,
    /// 发现问题数
    pub problems_discovered: u64,
    /// 解决问题数
    pub problems_solved: u64,
}

impl SelfEvolutionEngine {
    /// 创建新的自进化引擎
    pub fn new() -> Self {
        let mut engine = Self {
            trinity: TrinityDecisionEngine::new(),
            capabilities: HashMap::new(),
            snapshots: VecDeque::new(),
            findings: Vec::new(),
            research_topics: Vec::new(),
            evolution_stats: EvolutionStats::default(),
            max_snapshots: 100,
        };

        // 初始化核心能力
        engine.initialize_core_capabilities();
        engine
    }

    /// 初始化核心能力
    fn initialize_core_capabilities(&mut self) {
        let core_capabilities = vec![
            Capability {
                id: "cap_001".to_string(),
                name: "认知素分解".to_string(),
                category: CapabilityCategory::Cognitive,
                description: "将自然语言分解为认知素（意义粒子）".to_string(),
                maturity: 0.8,
                usage_count: 1000,
                success_count: 850,
                last_used: None,
                dependencies: vec![],
                defects: vec!["复杂句式处理不够准确".to_string()],
                improvements: vec!["增加语法公式驱动".to_string()],
            },
            Capability {
                id: "cap_002".to_string(),
                name: "三天才决策".to_string(),
                category: CapabilityCategory::Meta,
                description: "黑塔、螺丝咕姆、拉蒂奥三位天才裁决系统".to_string(),
                maturity: 0.9,
                usage_count: 500,
                success_count: 480,
                last_used: None,
                dependencies: vec![],
                defects: vec![],
                improvements: vec!["扩展决策领域覆盖".to_string()],
            },
            Capability {
                id: "cap_003".to_string(),
                name: "持续学习".to_string(),
                category: CapabilityCategory::Learning,
                description: "从MDN等知识源自动发现和学习".to_string(),
                maturity: 0.7,
                usage_count: 200,
                success_count: 150,
                last_used: None,
                dependencies: vec!["cap_002".to_string()],
                defects: vec!["课题发现不够全面".to_string()],
                improvements: vec!["增加更多知识源".to_string()],
            },
            Capability {
                id: "cap_004".to_string(),
                name: "知识图谱构建".to_string(),
                category: CapabilityCategory::Core,
                description: "构建和维护知识图谱".to_string(),
                maturity: 0.6,
                usage_count: 300,
                success_count: 240,
                last_used: None,
                dependencies: vec!["cap_001".to_string()],
                defects: vec!["关系类型有限".to_string()],
                improvements: vec!["扩展关系类型".to_string()],
            },
            Capability {
                id: "cap_005".to_string(),
                name: "多模态融合".to_string(),
                category: CapabilityCategory::Cognitive,
                description: "融合文本、图片、视频等多种模态".to_string(),
                maturity: 0.5,
                usage_count: 100,
                success_count: 70,
                last_used: None,
                dependencies: vec![],
                defects: vec!["视频处理能力较弱".to_string()],
                improvements: vec!["加强关键帧提取".to_string()],
            },
            Capability {
                id: "cap_006".to_string(),
                name: "假设演绎推理".to_string(),
                category: CapabilityCategory::Reasoning,
                description: "生成假设并进行演绎验证".to_string(),
                maturity: 0.7,
                usage_count: 150,
                success_count: 120,
                last_used: None,
                dependencies: vec!["cap_004".to_string()],
                defects: vec![],
                improvements: vec![],
            },
            Capability {
                id: "cap_007".to_string(),
                name: "跨域类比".to_string(),
                category: CapabilityCategory::Creative,
                description: "跨领域发现相似结构".to_string(),
                maturity: 0.6,
                usage_count: 80,
                success_count: 60,
                last_used: None,
                dependencies: vec!["cap_004".to_string()],
                defects: vec!["类比质量不稳定".to_string()],
                improvements: vec!["增加结构相似度计算".to_string()],
            },
            Capability {
                id: "cap_008".to_string(),
                name: "自我分析".to_string(),
                category: CapabilityCategory::Meta,
                description: "递归分析系统自身缺陷".to_string(),
                maturity: 0.5,
                usage_count: 50,
                success_count: 40,
                last_used: None,
                dependencies: vec!["cap_002".to_string(), "cap_006".to_string()],
                defects: vec!["分析深度有限".to_string()],
                improvements: vec!["增加递归深度".to_string()],
            },
        ];

        for cap in core_capabilities {
            self.capabilities.insert(cap.id.clone(), cap);
        }
    }

    // ==================== 自我监控 ====================

    /// 生成系统快照
    pub fn take_snapshot(&mut self) -> SystemSnapshot {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let total_caps = self.capabilities.len();
        let avg_maturity = if total_caps > 0 {
            self.capabilities.values().map(|c| c.maturity).sum::<f32>() / total_caps as f32
        } else {
            0.0
        };

        let total_usage = self.capabilities.values().map(|c| c.usage_count).sum();
        let total_success = self.capabilities.values().map(|c| c.success_count).sum();

        let decision_rate = if self.evolution_stats.total_verdicts > 0 {
            self.evolution_stats.approved_verdicts as f32 / self.evolution_stats.total_verdicts as f32
        } else {
            0.0
        };

        let active_topics = self.research_topics.iter()
            .filter(|t| t.status == TopicStatus::InProgress || t.status == TopicStatus::Approved)
            .count();

        let pending_problems = self.findings.iter()
            .filter(|f| !f.verdict_processed)
            .count();

        let snapshot = SystemSnapshot {
            timestamp: now,
            total_capabilities: total_caps,
            avg_maturity,
            total_usage,
            total_success,
            decision_approval_rate: decision_rate,
            active_topics,
            pending_problems,
            knowledge_size: 0, // TODO: 从知识库获取
        };

        // 保存快照
        self.snapshots.push_back(snapshot.clone());
        if self.snapshots.len() > self.max_snapshots {
            self.snapshots.pop_front();
        }

        snapshot
    }

    /// 获取能力报告
    pub fn get_capability_report(&self) -> Vec<&Capability> {
        self.capabilities.values().collect()
    }

    /// 获取能力按类别分组
    pub fn get_capabilities_by_category(&self) -> HashMap<CapabilityCategory, Vec<&Capability>> {
        let mut grouped = HashMap::new();
        for cap in self.capabilities.values() {
            grouped.entry(cap.category.clone())
                .or_insert_with(Vec::new)
                .push(cap);
        }
        grouped
    }

    // ==================== 自我分析 ====================

    /// 执行自我分析（经过三天才裁决）
    pub fn perform_self_analysis(&mut self, analysis_type: AnalysisType) -> Vec<AnalysisFinding> {
        let mut new_findings = Vec::new();

        // 三天才裁决：是否允许执行自我分析
        let ctx = DecisionContext::new("self_analysis")
            .with_category("Meta");

        let verdict = self.trinity.decide(DecisionDomain::ExecuteCode, &ctx);
        self.evolution_stats.total_verdicts += 1;

        if !verdict.approved {
            return new_findings;
        }
        self.evolution_stats.approved_verdicts += 1;

        // 执行分析
        match analysis_type {
            AnalysisType::WeaknessAnalysis => {
                new_findings = self.analyze_weaknesses();
            }
            AnalysisType::DefectDetection => {
                new_findings = self.detect_defects();
            }
            AnalysisType::CapabilityGap => {
                new_findings = self.identify_capability_gaps();
            }
            AnalysisType::KnowledgeBlindSpot => {
                new_findings = self.identify_knowledge_blind_spots();
            }
            AnalysisType::RecursiveDepthAnalysis => {
                new_findings = self.recursive_depth_analysis();
            }
            _ => {}
        }

        // 对每个发现进行三天才裁决
        for finding in &mut new_findings {
            let ctx = DecisionContext::new(&finding.description)
                .with_category("Analysis");
            let verdict = self.trinity.decide(DecisionDomain::AddToKnowledge, &ctx);
            self.evolution_stats.total_verdicts += 1;

            finding.verdict = Some(TrinityVerdictRecord {
                approved: verdict.approved,
                total_score: verdict.total_score,
                reason: verdict.reason.clone(),
            });
            finding.verdict_processed = true;

            if verdict.approved {
                self.evolution_stats.approved_verdicts += 1;
            }
        }

        self.findings.extend(new_findings.clone());
        self.evolution_stats.problems_discovered += new_findings.len() as u64;

        new_findings
    }

    /// 分析弱点
    fn analyze_weaknesses(&self) -> Vec<AnalysisFinding> {
        let mut findings = Vec::new();
        let mut id_counter = self.findings.len();

        // 找出成功率低的能力
        for cap in self.capabilities.values() {
            let success_rate = cap.success_rate();
            if success_rate < 0.7 && cap.usage_count > 10 {
                id_counter += 1;
                findings.push(AnalysisFinding {
                    id: format!("find_{:03}", id_counter),
                    analysis_type: AnalysisType::WeaknessAnalysis,
                    description: format!("能力「{}」成功率偏低 ({:.1}%)", cap.name, success_rate * 100.0),
                    severity: 1.0 - success_rate,
                    affected_capabilities: vec![cap.id.clone()],
                    suggestions: cap.improvements.clone(),
                    verdict_processed: false,
                    verdict: None,
                });
            }
        }

        // 找出成熟度低的能力
        for cap in self.capabilities.values() {
            if cap.maturity < 0.5 {
                id_counter += 1;
                findings.push(AnalysisFinding {
                    id: format!("find_{:03}", id_counter),
                    analysis_type: AnalysisType::WeaknessAnalysis,
                    description: format!("能力「{}」成熟度不足 ({:.1}%)", cap.name, cap.maturity * 100.0),
                    severity: 1.0 - cap.maturity,
                    affected_capabilities: vec![cap.id.clone()],
                    suggestions: vec![format!("加强{}的训练和测试", cap.name)],
                    verdict_processed: false,
                    verdict: None,
                });
            }
        }

        findings
    }

    /// 检测缺陷
    fn detect_defects(&self) -> Vec<AnalysisFinding> {
        let mut findings = Vec::new();
        let mut id_counter = self.findings.len();

        for cap in self.capabilities.values() {
            for defect in &cap.defects {
                id_counter += 1;
                findings.push(AnalysisFinding {
                    id: format!("find_{:03}", id_counter),
                    analysis_type: AnalysisType::DefectDetection,
                    description: format!("能力「{}」存在缺陷：{}", cap.name, defect),
                    severity: 0.7,
                    affected_capabilities: vec![cap.id.clone()],
                    suggestions: cap.improvements.clone(),
                    verdict_processed: false,
                    verdict: None,
                });
            }
        }

        findings
    }

    /// 识别能力缺口
    fn identify_capability_gaps(&self) -> Vec<AnalysisFinding> {
        let mut findings = Vec::new();
        let mut id_counter = self.findings.len();

        // 定义期望的能力
        let expected_capabilities = [
            ("自然语言生成", CapabilityCategory::Creative),
            ("情感分析", CapabilityCategory::Cognitive),
            ("代码生成", CapabilityCategory::Creative),
            ("知识验证", CapabilityCategory::Core),
            ("冲突检测", CapabilityCategory::Reasoning),
        ];

        for (name, category) in &expected_capabilities {
            let exists = self.capabilities.values()
                .any(|c| c.name.contains(name) || c.description.contains(name));

            if !exists {
                id_counter += 1;
                findings.push(AnalysisFinding {
                    id: format!("find_{:03}", id_counter),
                    analysis_type: AnalysisType::CapabilityGap,
                    description: format!("缺少能力：{}（{:?}）", name, category),
                    severity: 0.6,
                    affected_capabilities: vec![],
                    suggestions: vec![format!("建议开发「{}」能力", name)],
                    verdict_processed: false,
                    verdict: None,
                });
            }
        }

        findings
    }

    /// 识别知识盲区
    fn identify_knowledge_blind_spots(&self) -> Vec<AnalysisFinding> {
        let mut findings = Vec::new();
        let mut id_counter = self.findings.len();

        // 检查关键知识领域
        let knowledge_domains = [
            "JavaScript高级特性",
            "TypeScript类型系统",
            "React Hooks原理",
            "Rust所有权机制",
            "WebAssembly",
        ];

        for domain in &knowledge_domains {
            let has_knowledge = self.research_topics.iter()
                .any(|t| t.title.contains(domain) && t.status == TopicStatus::Completed);

            if !has_knowledge {
                id_counter += 1;
                findings.push(AnalysisFinding {
                    id: format!("find_{:03}", id_counter),
                    analysis_type: AnalysisType::KnowledgeBlindSpot,
                    description: format!("知识盲区：{}", domain),
                    severity: 0.5,
                    affected_capabilities: vec!["cap_003".to_string()],
                    suggestions: vec![format!("建议学习「{}」", domain)],
                    verdict_processed: false,
                    verdict: None,
                });
            }
        }

        findings
    }

    /// 递归深度分析
    fn recursive_depth_analysis(&self) -> Vec<AnalysisFinding> {
        let mut findings = Vec::new();
        let mut id_counter = self.findings.len();

        // 分析能力依赖链
        for cap in self.capabilities.values() {
            if !cap.dependencies.is_empty() {
                // 检查依赖的能力是否成熟
                for dep_id in &cap.dependencies {
                    if let Some(dep_cap) = self.capabilities.get(dep_id) {
                        if dep_cap.maturity < cap.maturity {
                            id_counter += 1;
                            findings.push(AnalysisFinding {
                                id: format!("find_{:03}", id_counter),
                                analysis_type: AnalysisType::RecursiveDepthAnalysis,
                                description: format!(
                                    "能力「{}」依赖的「{}」成熟度不足",
                                    cap.name, dep_cap.name
                                ),
                                severity: (cap.maturity - dep_cap.maturity) * 0.5,
                                affected_capabilities: vec![cap.id.clone(), dep_cap.id.clone()],
                                suggestions: vec![format!("优先提升「{}」的成熟度", dep_cap.name)],
                                verdict_processed: false,
                                verdict: None,
                            });
                        }
                    }
                }
            }
        }

        // 分析自身的分析能力
        let self_analysis_cap = self.capabilities.get("cap_008");
        if let Some(cap) = self_analysis_cap {
            if cap.maturity < 0.8 {
                id_counter += 1;
                findings.push(AnalysisFinding {
                    id: format!("find_{:03}", id_counter),
                    analysis_type: AnalysisType::RecursiveDepthAnalysis,
                    description: "自我分析能力成熟度不足，无法进行深层递归分析".to_string(),
                    severity: 0.8 - cap.maturity,
                    affected_capabilities: vec!["cap_008".to_string()],
                    suggestions: vec!["增强递归分析深度".to_string(), "增加元认知能力".to_string()],
                    verdict_processed: false,
                    verdict: None,
                });
            }
        }

        findings
    }

    // ==================== 自我拓展 ====================

    /// 提议新课题（经过三天才裁决）
    pub fn propose_research_topic(&mut self, title: &str, description: &str, value: f32) -> Option<&ResearchTopic> {
        // 三天才裁决：是否值得研究
        let ctx = DecisionContext::new(title)
            .with_category("Research")
            .with_source("SelfEvolution");

        let verdict = self.trinity.decide(DecisionDomain::DiscoverTopic, &ctx);
        self.evolution_stats.total_verdicts += 1;

        let topic_id = format!("topic_{:03}", self.research_topics.len() + 1);

        let mut topic = ResearchTopic {
            id: topic_id,
            title: title.to_string(),
            description: description.to_string(),
            value,
            difficulty: 0.5,
            status: TopicStatus::Proposed,
            source: "auto".to_string(),
            related_capabilities: vec![],
            expected_outcomes: vec![],
            verdict: None,
            progress: 0.0,
        };

        if verdict.approved {
            self.evolution_stats.approved_verdicts += 1;
            topic.status = TopicStatus::Approved;
            topic.verdict = Some(TrinityVerdictRecord {
                approved: true,
                total_score: verdict.total_score,
                reason: verdict.reason.clone(),
            });
        } else {
            topic.status = TopicStatus::Rejected;
            topic.verdict = Some(TrinityVerdictRecord {
                approved: false,
                total_score: verdict.total_score,
                reason: verdict.reason.clone(),
            });
        }

        self.research_topics.push(topic);
        self.research_topics.last()
    }

    /// 自动发现课题
    pub fn auto_discover_topics(&mut self) -> Vec<&ResearchTopic> {
        let potential_topics = vec![
            ("自然语言生成能力", "开发将认知素组合生成自然语言的能力", 0.85),
            ("情感分析能力", "识别文本中的情感倾向和情绪状态", 0.75),
            ("代码审查能力", "自动审查代码质量和安全性", 0.90),
            ("知识冲突检测", "检测知识库中的矛盾和冲突", 0.80),
            ("元学习优化", "优化学习策略和进度调度", 0.85),
            ("跨模态推理", "在文本、图像、视频之间进行推理", 0.70),
            ("增量学习", "支持知识的增量更新而不遗忘", 0.80),
            ("自我修复能力", "自动检测和修复知识库错误", 0.75),
        ];

        for (title, desc, value) in potential_topics {
            self.propose_research_topic(title, desc, value);
        }

        self.research_topics.iter().collect()
    }

    // ==================== 自我深化 ====================

    /// 深化能力（经过三天才裁决）
    pub fn deepen_capability(&mut self, capability_id: &str) -> bool {
        // 三天才裁决：是否允许深化
        let cap_name = self.capabilities.get(capability_id)
            .map(|c| c.name.as_str())
            .unwrap_or("unknown");

        let ctx = DecisionContext::new(capability_id)
            .with_category("Capability")
            .with_source("SelfEvolution");

        let verdict = self.trinity.decide(DecisionDomain::ExecuteCode, &ctx);
        self.evolution_stats.total_verdicts += 1;

        if !verdict.approved {
            return false;
        }
        self.evolution_stats.approved_verdicts += 1;

        // 执行深化
        if let Some(cap) = self.capabilities.get_mut(capability_id) {
            cap.maturity = (cap.maturity + 0.1).min(1.0);
            cap.usage_count += 1;
            cap.success_count += 1;
            self.evolution_stats.capabilities_improved += 1;
            return true;
        }

        false
    }

    // ==================== 自我升华 ====================

    /// 能力升华（重大提升）
    pub fn elevate_capability(&mut self, capability_id: &str) -> bool {
        let ctx = DecisionContext::new(&format!("elevate_{}", capability_id))
            .with_category("Meta");

        let verdict = self.trinity.decide(DecisionDomain::ExecuteCode, &ctx);
        self.evolution_stats.total_verdicts += 1;

        if !verdict.approved {
            return false;
        }
        self.evolution_stats.approved_verdicts += 1;

        // 执行升华：显著提升能力
        if let Some(cap) = self.capabilities.get_mut(capability_id) {
            cap.maturity = (cap.maturity + 0.2).min(1.0);

            // 移除部分缺陷
            if !cap.defects.is_empty() {
                cap.defects.remove(0);
            }

            self.evolution_stats.capabilities_improved += 1;
            self.evolution_stats.optimizations_executed += 1;
            return true;
        }

        false
    }

    // ==================== 自我优化 ====================

    /// 执行优化（根据分析结果）
    pub fn execute_optimizations(&mut self) -> Vec<String> {
        let mut results = Vec::new();

        // 三天才裁决：是否允许执行优化
        let ctx = DecisionContext::new("batch_optimization")
            .with_category("Meta");

        let verdict = self.trinity.decide(DecisionDomain::ExecuteCode, &ctx);
        self.evolution_stats.total_verdicts += 1;

        if !verdict.approved {
            results.push("❌ 批量优化未通过三天才裁决".to_string());
            return results;
        }
        self.evolution_stats.approved_verdicts += 1;

        // 处理已批准的发现
        let approved_findings: Vec<_> = self.findings.iter()
            .filter(|f| f.verdict.as_ref().map_or(false, |v| v.approved))
            .cloned()
            .collect();

        for finding in approved_findings {
            // 执行改进
            for cap_id in &finding.affected_capabilities {
                if self.deepen_capability(cap_id) {
                    results.push(format!("✅ 深化能力 {}", cap_id));
                }
            }
            self.evolution_stats.problems_solved += 1;
        }

        results
    }

    // ==================== 监控面板 ====================

    /// 获取监控面板数据
    pub fn get_dashboard(&self) -> EvolutionDashboard {
        let mut category_stats = HashMap::new();
        for cap in self.capabilities.values() {
            let entry = category_stats.entry(cap.category.clone()).or_insert((0usize, 0.0f32, 0u64));
            entry.0 += 1;
            entry.1 += cap.maturity;
            entry.2 += cap.usage_count;
        }

        EvolutionDashboard {
            total_capabilities: self.capabilities.len(),
            avg_maturity: self.capabilities.values().map(|c| c.maturity).sum::<f32>() / self.capabilities.len().max(1) as f32,
            category_stats,
            total_findings: self.findings.len(),
            pending_findings: self.findings.iter().filter(|f| !f.verdict_processed).count(),
            total_topics: self.research_topics.len(),
            active_topics: self.research_topics.iter()
                .filter(|t| t.status == TopicStatus::InProgress)
                .count(),
            stats: self.evolution_stats.clone(),
        }
    }
}

impl Default for SelfEvolutionEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// 监控面板数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvolutionDashboard {
    pub total_capabilities: usize,
    pub avg_maturity: f32,
    pub category_stats: HashMap<CapabilityCategory, (usize, f32, u64)>,
    pub total_findings: usize,
    pub pending_findings: usize,
    pub total_topics: usize,
    pub active_topics: usize,
    pub stats: EvolutionStats,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_creation() {
        let engine = SelfEvolutionEngine::new();
        assert!(engine.capabilities.len() >= 8);
    }

    #[test]
    fn test_take_snapshot() {
        let mut engine = SelfEvolutionEngine::new();
        let snapshot = engine.take_snapshot();
        assert!(snapshot.total_capabilities >= 8);
    }

    #[test]
    fn test_self_analysis() {
        let mut engine = SelfEvolutionEngine::new();
        let findings = engine.perform_self_analysis(AnalysisType::WeaknessAnalysis);
        // 分析结果可能为空（如果裁决不通过）
        assert!(engine.evolution_stats.total_verdicts >= 1);
    }

    #[test]
    fn test_propose_topic() {
        let mut engine = SelfEvolutionEngine::new();
        let topic = engine.propose_research_topic(
            "测试课题",
            "测试描述",
            0.8
        );
        assert!(topic.is_some());
    }

    #[test]
    fn test_dashboard() {
        let engine = SelfEvolutionEngine::new();
        let dashboard = engine.get_dashboard();
        assert!(dashboard.total_capabilities >= 8);
    }

    #[test]
    fn test_capability_success_rate() {
        let mut cap = Capability {
            id: "test".to_string(),
            name: "测试".to_string(),
            category: CapabilityCategory::Core,
            description: "".to_string(),
            maturity: 0.5,
            usage_count: 100,
            success_count: 80,
            last_used: None,
            dependencies: vec![],
            defects: vec![],
            improvements: vec![],
        };
        assert!((cap.success_rate() - 0.8).abs() < 0.01);
    }
}
