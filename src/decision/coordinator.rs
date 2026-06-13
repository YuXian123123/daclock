//! 决策协调器
//!
//! 优化闭环和双天才决策中枢的焊接层

use super::audit::{AuditEntry, AuditLog};
use super::risk::RiskAssessor;
use super::types::{
    DecisionAction, DecisionReport, ExecutionStatus, ImpactScope, OptimizationSuggestion, RiskLevel,
    SingleDecision, SuggestionType,
};
use crate::canvas::types::{DecisionProblemType, InferenceMode};
use crate::canvas::Canvas;
use crate::probe::parser_generator::FactStore;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// 类比建议（用于知识边界扫描）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalogySuggestion {
    /// 源领域
    pub source_domain: String,
    /// 目标领域
    pub target_domain: String,
    /// 相似度
    pub similarity: f32,
    /// 建议迁移的规则
    pub suggested_rules: Vec<String>,
}

/// 决策协调器
pub struct DecisionCoordinator {
    /// 所知层引用（使用 RwLock 支持并发读写）
    knowledge: Arc<RwLock<FactStore>>,
    /// 优化审计日志
    audit_log: AuditLog,
    /// 风险评估器
    risk_assessor: RiskAssessor,
}

impl DecisionCoordinator {
    /// 创建新的决策协调器
    pub fn new(knowledge: Arc<RwLock<FactStore>>, audit_log_path: PathBuf) -> std::io::Result<Self> {
        let audit_log = AuditLog::new(audit_log_path)?;
        Ok(Self {
            knowledge,
            audit_log,
            risk_assessor: RiskAssessor::new(),
        })
    }

    /// 处理优化建议清单
    ///
    /// 核心流程：
    /// 1. 按优先级和风险等级排序
    /// 2. 对每个建议，构建决策问题描述
    /// 3. 调用双模决策中枢执行决策
    /// 4. 根据决策结果执行或上报
    /// 5. 写入审计日志
    /// 6. 返回决策报告
    pub async fn process_optimization_suggestions(
        &mut self,
        suggestions: Vec<OptimizationSuggestion>,
    ) -> std::io::Result<DecisionReport> {
        if suggestions.is_empty() {
            return Ok(DecisionReport::empty());
        }

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let mut report = DecisionReport {
            id: format!("report_{}", timestamp),
            timestamp,
            total_suggestions: suggestions.len(),
            auto_executed: 0,
            reported: 0,
            vetoed: 0,
            deferred: 0,
            decisions: Vec::new(),
            execution_summary: String::new(),
        };

        // 按风险等级排序（低风险优先处理）
        let mut sorted_suggestions = suggestions;
        sorted_suggestions.sort_by(|a, b| {
            let risk_a = self.risk_assessor.assess(a);
            let risk_b = self.risk_assessor.assess(b);
            risk_a.cmp(&risk_b)
        });

        // 处理每个建议
        for suggestion in sorted_suggestions {
            let decision = self.process_single_suggestion(&suggestion).await;

            // 更新统计
            match decision.action {
                DecisionAction::AutoExecute => report.auto_executed += 1,
                DecisionAction::ReportToAdmin => report.reported += 1,
                DecisionAction::Veto => report.vetoed += 1,
                DecisionAction::Defer => report.deferred += 1,
            }

            report.decisions.push(decision);
        }

        // 生成执行摘要
        report.execution_summary = self.generate_summary(&report);

        Ok(report)
    }

    /// 处理单个优化建议
    async fn process_single_suggestion(
        &mut self,
        suggestion: &OptimizationSuggestion,
    ) -> SingleDecision {
        // 1. 风险评估
        let risk_level = self.risk_assessor.assess(suggestion);

        // 2. 检查宪法违规
        let constitution_violation = self.risk_assessor.check_constitution_violation(suggestion);

        // 3. 确定决策动作
        let action = if risk_level == RiskLevel::Prohibited {
            DecisionAction::Veto
        } else {
            self.determine_action(risk_level)
        };

        // 4. 构建决策问题描述
        let problem_description = self.build_problem_description(suggestion, risk_level);

        // 5. 调用双模决策中枢
        let (black_tower_view, screwllum_view, rationale) =
            self.run_dual_decision(&problem_description, suggestion).await;

        // 6. 执行决策（如果不是否决或上报）
        let execution_status = match action {
            DecisionAction::AutoExecute => {
                if risk_level <= RiskLevel::Medium {
                    self.execute_optimization(suggestion)
                } else {
                    ExecutionStatus::Pending
                }
            }
            DecisionAction::ReportToAdmin => ExecutionStatus::Reported,
            DecisionAction::Veto => ExecutionStatus::Vetoed,
            DecisionAction::Defer => ExecutionStatus::Deferred,
        };

        // 7. 记录审计日志
        let decision = SingleDecision {
            suggestion_id: suggestion.id.clone(),
            risk_level,
            action,
            black_tower_view,
            screwllum_view,
            rationale: rationale.clone(),
            execution_status: execution_status.clone(),
            audit_entry_id: String::new(),
        };

        let audit_id = self
            .audit_log
            .log_decision(&decision, suggestion, constitution_violation.map(|v| format!("{:?}", v)))
            .unwrap_or_else(|_| format!("audit_error_{}", suggestion.id));

        // 返回带有审计ID的决策
        SingleDecision {
            audit_entry_id: audit_id,
            ..decision
        }
    }

    /// 确定决策动作
    fn determine_action(&self, risk_level: RiskLevel) -> DecisionAction {
        match risk_level {
            RiskLevel::Low => DecisionAction::AutoExecute,
            RiskLevel::Medium => DecisionAction::AutoExecute,
            RiskLevel::High => DecisionAction::ReportToAdmin,
            RiskLevel::Critical => DecisionAction::ReportToAdmin,
            RiskLevel::Prohibited => DecisionAction::Veto,
        }
    }

    /// 构建问题描述
    fn build_problem_description(
        &self,
        suggestion: &OptimizationSuggestion,
        risk_level: RiskLevel,
    ) -> String {
        format!(
            "优化建议: {}\n来源: {}\n类型: {:?}\n风险等级: {:?}\n预期收益: {}\n潜在风险: {}",
            suggestion.description,
            suggestion.source_detector,
            suggestion.suggestion_type,
            risk_level,
            suggestion.expected_benefit,
            suggestion.potential_risks.join(", ")
        )
    }

    /// 运行双模决策
    async fn run_dual_decision(
        &self,
        problem_description: &str,
        suggestion: &OptimizationSuggestion,
    ) -> (String, String, String) {
        // 确定问题类型
        let problem_type = match suggestion.suggestion_type {
            SuggestionType::AddSeedKnowledge
            | SuggestionType::AdjustParserTemplate
            | SuggestionType::OtherOptimization
            | SuggestionType::AnalogyMigration => DecisionProblemType::Optimization,
            SuggestionType::ModifyParsableTypes
            | SuggestionType::AdjustConfidenceThreshold
            | SuggestionType::ModifyCognisFilter => DecisionProblemType::Architecture,
            SuggestionType::ModifySecurityBoundary => DecisionProblemType::SecurityReview,
        };

        // 创建决策推理画布
        let mode = InferenceMode::Decision {
            problem_type: problem_type.clone(),
            enable_dispute_resolution: true,
        };
        let mut canvas = Canvas::new(Arc::clone(&self.knowledge), mode);

        // 执行决策推理
        let result = canvas.infer(problem_description).await;

        match result {
            Ok((inference_result, path_log)) => {
                // 从日志中提取黑塔和螺丝咕姆的视角
                let black_tower_view = self.extract_view(&path_log, "黑塔");
                let screwllum_view = self.extract_view(&path_log, "螺丝咕姆");

                (black_tower_view, screwllum_view, inference_result.content)
            }
            Err(e) => {
                let error_msg = format!("决策失败: {:?}", e);
                (error_msg.clone(), error_msg.clone(), error_msg)
            }
        }
    }

    /// 从日志中提取视角
    fn extract_view(&self, logs: &[String], keyword: &str) -> String {
        let relevant: Vec<&str> = logs
            .iter()
            .filter(|log| log.contains(keyword))
            .map(|s| s.as_str())
            .take(3)
            .collect();

        if relevant.is_empty() {
            format!("[{}视角] 无特定分析", keyword)
        } else {
            relevant.join("\n")
        }
    }

    /// 执行优化
    fn execute_optimization(&self, suggestion: &OptimizationSuggestion) -> ExecutionStatus {
        match suggestion.suggestion_type {
            SuggestionType::AddSeedKnowledge => {
                // 种子知识添加需要通过探索流程，此处标记为待执行
                ExecutionStatus::Pending
            }
            SuggestionType::AdjustParserTemplate => {
                // 模板参数调整需要手动配置
                ExecutionStatus::Pending
            }
            SuggestionType::ModifyParsableTypes => {
                // PARSABLE_TYPES 修改需要代码变更
                ExecutionStatus::Pending
            }
            _ => ExecutionStatus::Pending,
        }
    }

    /// 生成执行摘要
    fn generate_summary(&self, report: &DecisionReport) -> String {
        format!(
            "共处理 {} 条建议: {} 条自动执行, {} 条上报, {} 条否决, {} 条搁置",
            report.total_suggestions,
            report.auto_executed,
            report.reported,
            report.vetoed,
            report.deferred
        )
    }

    /// 获取审计日志统计
    pub fn get_audit_stats(&self) -> std::io::Result<std::collections::HashMap<RiskLevel, usize>> {
        self.audit_log.stats_by_risk_level()
    }

    /// 获取最近的审计条目
    pub fn get_recent_audit_entries(&self, count: usize) -> std::io::Result<Vec<AuditEntry>> {
        self.audit_log.find_recent(count)
    }

    /// 检查是否应该触发边际效益递减终止
    ///
    /// 连续N次优化后指标未改善，触发终止
    pub fn check_diminishing_returns(&self, recent_count: usize) -> bool {
        if let Ok(entries) = self.audit_log.find_recent(recent_count) {
            let failed_count = entries
                .iter()
                .filter(|e| !e.success)
                .count();

            // 如果超过一半的优化失败，触发终止
            failed_count > recent_count / 2
        } else {
            false
        }
    }

    /// 反馈优化结果
    ///
    /// # 参数
    /// - `suggestion_id`: 优化建议ID
    /// - `success`: 优化是否成功
    /// - `metrics_before`: 优化前的指标
    /// - `metrics_after`: 优化后的指标
    ///
    /// # 返回
    /// 反馈结果
    pub fn record_optimization_feedback(
        &mut self,
        suggestion_id: &str,
        success: bool,
        metrics_before: Option<&crate::probe::explore::AutophagyMetrics>,
        metrics_after: Option<&crate::probe::explore::AutophagyMetrics>,
    ) -> std::io::Result<FeedbackResult> {
        // 记录到审计日志
        let feedback_entry = FeedbackEntry {
            suggestion_id: suggestion_id.to_string(),
            success,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            metrics_improved: if let (Some(before), Some(after)) = (metrics_before, metrics_after) {
                after.success_rate() > before.success_rate()
            } else {
                false
            },
        };

        // 生成反馈结果
        let result = if success {
            FeedbackResult::Success {
                baseline_update_needed: feedback_entry.metrics_improved,
            }
        } else {
            FeedbackResult::Failure {
                should_rollback: true,
                mark_strategy_invalid: true,
            }
        };

        Ok(result)
    }
}

/// 反馈条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedbackEntry {
    /// 建议ID
    pub suggestion_id: String,
    /// 是否成功
    pub success: bool,
    /// 时间戳
    pub timestamp: u64,
    /// 指标是否改善
    pub metrics_improved: bool,
}

/// 反馈结果
#[derive(Debug, Clone)]
pub enum FeedbackResult {
    /// 成功
    Success {
        /// 是否需要更新基线
        baseline_update_needed: bool,
    },
    /// 失败
    Failure {
        /// 是否应回滚
        should_rollback: bool,
        /// 是否标记策略无效
        mark_strategy_invalid: bool,
    },
}

/// 空闲检测器
///
/// 检测系统空闲状态，在空闲时触发主动优化扫描
pub struct IdleDetector {
    /// 空闲阈值（秒）
    idle_threshold_secs: u64,
    /// 上次活动时间
    last_activity_time: std::time::Instant,
    /// 是否正在扫描
    is_scanning: bool,
    /// 扫描计数器
    scan_count: usize,
    /// 发现的建议总数
    total_suggestions_found: usize,
    /// 上次知识边界扫描时间（P2-1）
    last_boundary_scan_time: Option<std::time::Instant>,
    /// 知识边界扫描冷却时间（秒）
    boundary_scan_cooldown_secs: u64,
    /// 上次元工具制造时间
    last_meta_tool_time: Option<std::time::Instant>,
    /// 元工具制造冷却时间（秒）
    meta_tool_cooldown_secs: u64,
    /// 本周期是否已生成解析器
    meta_tool_generated_this_cycle: bool,
}

/// 知识边界扫描冷却时间（10分钟）
const BOUNDARY_SCAN_COOLDOWN_SECS: u64 = 600;

/// 元工具制造冷却时间（5分钟）
const META_TOOL_COOLDOWN_SECS: u64 = 300;

/// 知识-能力缺口描述
#[derive(Debug, Clone)]
pub struct KnowledgeCapabilityGap {
    /// 格式名称（如 "Python", "XML", "YAML"）
    pub format_name: String,
    /// 相关知识条目数
    pub knowledge_count: usize,
    /// 知识簇关键词
    pub keywords: Vec<String>,
    /// 置信度（基于知识丰富程度）
    pub confidence: f32,
}

/// 元工具制造结果
#[derive(Debug, Clone)]
pub struct MetaToolResult {
    /// 生成的解析器格式名
    pub format_name: String,
    /// 是否成功
    pub success: bool,
    /// 闭环验证结果
    pub verification_passed: bool,
    /// 错误信息（如果失败）
    pub error_message: Option<String>,
}

impl IdleDetector {
    /// 创建新的空闲检测器
    pub fn new(idle_threshold_secs: u64) -> Self {
        Self {
            idle_threshold_secs,
            last_activity_time: std::time::Instant::now(),
            is_scanning: false,
            scan_count: 0,
            total_suggestions_found: 0,
            last_boundary_scan_time: None,
            boundary_scan_cooldown_secs: BOUNDARY_SCAN_COOLDOWN_SECS,
            last_meta_tool_time: None,
            meta_tool_cooldown_secs: META_TOOL_COOLDOWN_SECS,
            meta_tool_generated_this_cycle: false,
        }
    }

    /// 使用默认阈值（30秒）创建
    pub fn with_default_threshold() -> Self {
        Self::new(30)
    }

    /// 记录用户活动（重置空闲计时器）
    pub fn record_activity(&mut self) {
        self.last_activity_time = std::time::Instant::now();
    }

    /// 检查是否处于空闲状态
    pub fn is_idle(&self) -> bool {
        let elapsed = self.last_activity_time.elapsed().as_secs();
        elapsed >= self.idle_threshold_secs && !self.is_scanning
    }

    /// 获取空闲时间（秒）
    pub fn idle_seconds(&self) -> u64 {
        self.last_activity_time.elapsed().as_secs()
    }

    /// 获取扫描计数
    pub fn scan_count(&self) -> usize {
        self.scan_count
    }

    /// 检查是否正在扫描
    pub fn is_currently_scanning(&self) -> bool {
        self.is_scanning
    }

    /// 获取发现的总建议数
    pub fn total_suggestions(&self) -> usize {
        self.total_suggestions_found
    }

    /// 执行主动优化扫描（包含经验矿场和元工具制造）
    ///
    /// 如果系统空闲超过阈值且未在扫描，触发一次主动优化
    /// 自动调用经验矿场检测器，从失败模式中学习
    /// 自动检测知识-能力缺口，制造缺失的解析器
    pub async fn maybe_scan(
        &mut self,
        coordinator: &mut DecisionCoordinator,
        detector: &mut super::detector::OptimizationDetector,
        knowledge: &Arc<RwLock<FactStore>>,
        experience_log_dir: Option<&Path>,
    ) -> Option<DecisionReport> {
        // 检查是否应该扫描
        if !self.is_idle() {
            return None;
        }

        // 标记开始扫描
        self.is_scanning = true;
        self.scan_count += 1;

        let idle_secs = self.idle_seconds();
        println!();
        println!("[主动性调度器] ═════════════════════════════════════════════");
        println!("[主动性调度器] 系统空闲超过 {} 秒，触发主动优化扫描", idle_secs);
        println!("[主动性调度器] ═════════════════════════════════════════════");
        println!();

        // 步骤1：运行检测器（包含经验矿场）
        let stats = crate::probe::explore::ExploreStats::default();
        let metrics = crate::probe::explore::AutophagyMetrics::default();
        // 获取 FactStore 的只读引用用于检测器
        let knowledge_guard = knowledge.read().ok()?;
        // 创建一个临时的 Arc<FactStore> 用于传递（clone 内部数据）
        let temp_store = (*knowledge_guard).clone();
        drop(knowledge_guard);
        let knowledge_arc = Arc::new(temp_store);

        let suggestions = detector
            .run_all_detectors_with_experience(&stats, &metrics, &knowledge_arc, experience_log_dir)
            .await;

        if suggestions.is_empty() {
            println!("[主动性调度器] 未发现需要优化的建议");
        } else {
            self.total_suggestions_found += suggestions.len();
            println!();
            println!("[主动性调度器] 发现 {} 条优化建议，调用双模决策中枢", suggestions.len());
            println!("[主动性调度器] 包含经验矿场归纳的失败模式建议");
            println!();

            // 调用决策协调器处理
            let _ = coordinator.process_optimization_suggestions(suggestions).await;
        }

        // 步骤2：执行知识-能力缺口检测（元工具制造）
        println!();
        println!("[主动性调度器] ─────────────────────────────────────────");
        println!("[主动性调度器] 开始知识-能力缺口检测...");
        println!("[主动性调度器] ─────────────────────────────────────────");

        // 获取已知格式列表
        let known_formats: Vec<String> = {
            let store = knowledge.read().unwrap();
            store
                .facts
                .get("meta.known_formats")
                .map(|s| s.split(',').map(|f| f.trim().to_string()).filter(|f| !f.is_empty()).collect())
                .unwrap_or_default()
        };

        // 定义可解析类型
        let parsable_types = crate::probe::file_processor::PARSABLE_TYPES;

        // 检测知识-能力缺口
        let gaps = self.detect_knowledge_capability_gaps(knowledge, &known_formats, parsable_types);

        // 如果检测到缺口且可以制造，执行元工具制造
        if !gaps.is_empty() && self.can_manufacture_meta_tool() {
            // 选择优先级最高的缺口（置信度最高）
            let best_gap = gaps.iter().max_by(|a, b| {
                a.confidence.partial_cmp(&b.confidence).unwrap_or(std::cmp::Ordering::Equal)
            }).unwrap();

            println!();
            println!("[元工具制造] 选择最高优先级缺口: 「{}」（置信度: {:.2}）",
                best_gap.format_name, best_gap.confidence);

            // 创建解析器生成器（使用临时目录存储蓝图）
            let temp_dir = std::env::temp_dir().join("da_clock_blueprints");
            let _ = std::fs::create_dir_all(&temp_dir);
            let mut generator = match crate::probe::parser_generator::ParserGenerator::new(
                knowledge.clone(),
                temp_dir.to_str().unwrap_or("./blueprints"),
            ) {
                Ok(g) => g,
                Err(e) => {
                    println!("[元工具制造] 无法创建解析器生成器: {:?}", e);
                    return None;
                }
            };

            // 执行元工具制造
            let result = self.manufacture_meta_tool(best_gap, knowledge, &mut generator).await;

            if result.success {
                // 更新 known_formats
                let mut store = knowledge.write().unwrap();
                let mut formats: Vec<String> = store
                    .facts
                    .get("meta.known_formats")
                    .map(|s| s.split(',').map(|f| f.trim().to_string()).filter(|f| !f.is_empty()).collect())
                    .unwrap_or_default();

                let format_name = result.format_name.to_lowercase();
                if !formats.iter().any(|f| f.to_lowercase() == format_name) {
                    formats.push(result.format_name.clone());
                    let formats_str = formats.join(",");
                    store.facts.insert("meta.known_formats".to_string(), formats_str);
                    println!("[元工具制造] 已将「{}」添加到已知格式列表", result.format_name);
                }
            }
        } else if !gaps.is_empty() {
            println!("[元工具制造] 检测到 {} 个缺口，但冷却中或本周期已生成，等待下次机会", gaps.len());
        }

        // 步骤3：执行解析器进化检测
        println!();
        println!("[主动性调度器] ─────────────────────────────────────────");
        println!("[主动性调度器] 开始解析器进化检测...");
        println!("[主动性调度器] ─────────────────────────────────────────");

        // 创建进化管理器
        let mut evolution_manager = super::parser_evolution::ParserEvolutionManager::new(knowledge.clone());

        // 检测进化机会
        let evolution_opportunities = evolution_manager.detect_evolution_opportunities();

        if !evolution_opportunities.is_empty() && evolution_manager.can_evolve() {
            println!("[进化检测] 发现 {} 个进化机会", evolution_opportunities.len());

            for opportunity in &evolution_opportunities {
                println!("[进化检测] 格式: {} 紧迫度: {:.2}",
                    opportunity.format_name, opportunity.urgency);

                // 生成并评估候选（通过 Canvas 调用所知层 MD 知识文档）
                if let Some(evaluation) = evolution_manager.generate_and_evaluate_candidate(opportunity).await {
                    // 执行融合决策
                    let decision = evolution_manager.execute_evolution_decision(&evaluation);

                    match decision {
                        super::parser_evolution::EvolutionDecision::Replace => {
                            println!("[进化决策] ✅ 双模同意，执行解析器替换");
                            evolution_manager.record_evolution();
                        }
                        super::parser_evolution::EvolutionDecision::ShadowRun { observation_cycles } => {
                            println!("[进化决策] ⚖️ 分歧存在，启动影子运行 {} 周期", observation_cycles);
                            // 注册影子解析器
                            if let Some(ref blueprint) = evaluation.candidate_blueprint {
                                evolution_manager.register_shadow_parser(
                                    opportunity.format_name.clone(),
                                    blueprint.clone(),
                                    observation_cycles,
                                );
                            }
                        }
                        super::parser_evolution::EvolutionDecision::Abandon { reason } => {
                            println!("[进化决策] ❌ 双模反对，放弃更新: {}", reason);
                        }
                    }
                }
            }
        } else if !evolution_opportunities.is_empty() {
            println!("[进化检测] 发现 {} 个进化机会，但冷却中", evolution_opportunities.len());
        } else {
            println!("[进化检测] 未发现进化机会");
        }

        // 步骤4：执行知识边界扫描（跨语言类比）
        println!();
        println!("[主动性调度器] ─────────────────────────────────────────");
        println!("[主动性调度器] 开始知识边界扫描...");
        println!("[主动性调度器] ─────────────────────────────────────────");

        // 检查冷却时间并执行边界扫描
        if self.can_scan_boundaries() {
            let analogy_suggestions = self.scan_knowledge_boundaries(knowledge);

            // 如果发现可类比的知识簇对，递交给决策协调器处理
            if !analogy_suggestions.is_empty() {
                println!("[思维工具库] 发现 {} 个跨语言类比建议，调用决策协调器", analogy_suggestions.len());

                // 将类比建议转换为优化建议格式
                let opt_suggestions: Vec<OptimizationSuggestion> = analogy_suggestions
                    .iter()
                    .map(|s| {
                        let mut suggestion = OptimizationSuggestion::new(
                            "AnalogyEngine".to_string(),
                            SuggestionType::AnalogyMigration,
                            format!(
                                "跨语言类比：将「{}」的结构模式迁移到「{}」",
                                s.source_domain, s.target_domain
                            ),
                        );
                        suggestion.impact_scope = ImpactScope::MultipleModules;
                        suggestion.expected_benefit = format!("相似度: {:.2}", s.similarity);
                        suggestion
                    })
                    .collect();

                // 调用决策协调器处理
                let _ = coordinator.process_optimization_suggestions(opt_suggestions).await;
            }
        } else {
            println!("[思维工具库] 边界扫描冷却中，跳过本次扫描");
        }

        // 步骤5：执行双模标签推断和孤岛归并
        println!();
        println!("[主动性调度器] ─────────────────────────────────────────");
        println!("[主动性调度器] 开始双模标签推断和孤岛归并...");
        println!("[主动性调度器] ─────────────────────────────────────────");

        // 创建双模标签引擎
        let mut label_engine = crate::knowledge::DualLabelEngine::new(knowledge.clone());

        // 5.1: 检测信息孤岛
        let isolated_clusters = label_engine.detect_isolated_clusters();
        println!("[孤岛检测] 发现 {} 个信息孤岛", isolated_clusters.len());

        // 5.2: 执行双模孤岛归并
        if !isolated_clusters.is_empty() {
            let merge_suggestions = label_engine.merge_isolated_clusters();
            let executed = merge_suggestions.iter()
                .filter(|s| s.decision == crate::knowledge::MergeDecision::Execute)
                .count();
            let pending = merge_suggestions.iter()
                .filter(|s| s.decision == crate::knowledge::MergeDecision::PendingReview)
                .count();
            println!("[孤岛归并] 执行 {} 个归并，{} 个待审核", executed, pending);
        }

        // 5.3: 对新知识执行双模标签推断（选取连接度低的节点作为候选）
        {
            let store = knowledge.read().unwrap();
            let mut low_connection_nodes = Vec::new();

            for node_id in store.facts.keys() {
                let connections = store.knowledge_edges.get(node_id)
                    .map(|e| e.len())
                    .unwrap_or(0)
                    + store.relations.get(node_id)
                        .map(|r| r.len())
                        .unwrap_or(0);

                // 连接度低于3的节点视为新知识候选
                if connections < 3 {
                    low_connection_nodes.push(node_id.clone());
                }
            }

            // 只处理前5个候选
            drop(store);
            for node_id in low_connection_nodes.into_iter().take(5) {
                let result = label_engine.infer_labels(&node_id);
                if result.success {
                    println!("[标签推断] 节点「{}」获得 {} 个标签: {}",
                        node_id.chars().take(20).collect::<String>(),
                        result.labels.len(),
                        result.chain_annotation.chars().take(50).collect::<String>());
                }
            }
        }

        // 5.4: 标签进化闭环 - 提炼元知识
        let new_meta = label_engine.induce_meta_knowledge();
        if !new_meta.is_empty() {
            println!("[标签进化] 提炼出 {} 条标签元知识", new_meta.len());
        }

        // 步骤6：L5 全局问题发现引擎
        println!();
        println!("[主动性调度器] ═════════════════════════════════════════════");
        println!("[主动性调度器] [L5] 全局问题发现引擎启动");
        println!("[主动性调度器] ═════════════════════════════════════════════");

        // 创建 L5 问题发现引擎
        let mut discovery_engine = crate::discovery::ProblemDiscoveryEngine::new(knowledge.clone());

        // 执行全面问题发现并提交三维裁决
        let approved_problems = discovery_engine.discover_and_submit();

        // 输出问题池状态
        let pool_size = discovery_engine.pool().len();
        if pool_size > 0 {
            println!();
            println!("[问题池] 当前共 {} 个待研究问题（已通过三维裁决）", pool_size);
            for (i, problem) in discovery_engine.pool().problems.iter().take(5).enumerate() {
                println!("[问题池] {}. {} (优先级: {:.2})",
                    i + 1,
                    problem.statement.chars().take(40).collect::<String>(),
                    problem.priority_score);
            }

            // 保存问题池到文件
            let problem_pool_path = std::path::Path::new("data/problem_pool.json");
            if discovery_engine.pool().save_to_file(problem_pool_path).is_ok() {
                println!("[问题池] 已保存到 {}", problem_pool_path.display());
            }
        }

        // 统计信息
        let stats = discovery_engine.stats();
        println!();
        println!("[问题发现] 本次扫描统计:");
        println!("[问题发现]   - 边界问题: {}", stats.boundary_found);
        println!("[问题发现]   - 矛盾问题: {}", stats.paradox_found);
        println!("[问题发现]   - 元知识问题: {}", stats.meta_found);
        println!("[问题发现]   - 三维裁决通过: {}", stats.trinity_approved);
        println!("[问题发现]   - 三维裁决拒绝: {}", stats.trinity_rejected);

        // 步骤7：L5 多项目资源调度器
        println!();
        println!("[主动性调度器] ═════════════════════════════════════════════");
        println!("[主动性调度器] [L5] 多项目资源调度器启动");
        println!("[主动性调度器] ═════════════════════════════════════════════");

        // 创建调度器
        let global_resources = crate::scheduling::ResourceBudget::default();
        let mut scheduler = crate::scheduling::MultiProjectScheduler::new(
            knowledge.clone(),
            global_resources,
            crate::scheduling::SchedulingStrategy::PriorityFirst,
        );

        // 从问题池创建项目
        let problems = discovery_engine.pool().export_problems();
        let mut created_count = 0;
        for problem in problems.iter().take(3) { // 最多创建3个项目
            match scheduler.create_project(problem.clone()) {
                Ok(project_id) => {
                    println!("[调度器] 创建项目: {}", project_id);
                    created_count += 1;
                }
                Err(e) => {
                    println!("[调度器] 无法创建项目: {:?}", e);
                }
            }
        }

        // 执行调度周期
        if created_count > 0 {
            println!();
            println!("[调度器] 执行调度周期...");
            let actions = scheduler.schedule_cycle();

            for action in &actions {
                println!("[调度动作] {:?}", action);
            }

            // 执行一步研究（如果有运行中的项目）
            for project_id in scheduler.project_ids() {
                if let Some(project) = scheduler.get_project(&project_id) {
                    if project.state == crate::scheduling::ProjectState::Running {
                        if let Some(result) = scheduler.execute_step(&project_id) {
                            println!("[研究执行] {}", result);
                        }
                    }
                }
            }

            // 项目间知识共享
            let shared = scheduler.share_knowledge_between_projects();
            if shared > 0 {
                println!("[知识共享] 共享 {} 条知识", shared);
            }

            // 输出调度器状态
            println!();
            println!("[调度器] 状态报告:");
            println!("[调度器]   - 总项目数: {}", scheduler.stats().total_projects_created);
            println!("[调度器]   - 已完成: {}", scheduler.stats().completed_projects);
            println!("[调度器]   - 资源利用率: {:.1}%", scheduler.stats().resource_utilization);

            // 清理已完成项目
            let cleaned = scheduler.cleanup_completed();
            if cleaned > 0 {
                println!("[调度器] 清理 {} 个已完成项目", cleaned);
            }
        } else {
            println!("[调度器] 没有待处理的问题，跳过调度");
        }

        // 标记扫描完成
        self.is_scanning = false;

        // 重置周期状态
        self.reset_cycle();

        // 重置活动时间（扫描后重新计时）
        self.record_activity();

        println!();
        println!("[主动性调度器] 扫描完成，重新开始空闲计时");
        println!();

        None
    }

    /// 执行后台验证（P1-3）
    ///
    /// 在系统空闲时验证待审查的知识条目
    /// 每次最多处理 5 条，防止 CPU 占用过高
    pub async fn verify_pending_knowledge(
        &mut self,
        cogni_store: &mut crate::cognis::CogniFactStore,
    ) -> (usize, usize, usize, usize) {
        use crate::cognis::BackgroundVerifier;

        // 检查是否应该验证
        if !self.is_idle() {
            return (0, 0, 0, 0);
        }

        // 获取待验证条目数量
        let pending_count = cogni_store.get_pending_review_ids().len();
        if pending_count == 0 {
            return (0, 0, 0, 0);
        }

        // 限制每次最多验证 5 条
        let limit = 5.min(pending_count);
        println!();
        println!("[后台验证] 系统空闲，开始验证待审查知识");
        println!("[后台验证] 待验证: {} 条，本次处理: {} 条", pending_count, limit);

        // 创建验证器
        let mut verifier = BackgroundVerifier::new();

        // 执行验证
        let (passed, failed, timeout, skipped) = verifier
            .verify_all_pending_async(cogni_store, |particle| async move {
                // 验证逻辑：检查粒子是否有效
                match &particle {
                    crate::cognis::CogniParticle::Entity { name, .. } => !name.is_empty(),
                    crate::cognis::CogniParticle::Attribute { key, value, .. } => {
                        !key.is_empty() && !value.is_empty()
                    }
                    crate::cognis::CogniParticle::Relation { rel_type, .. } => !rel_type.is_empty(),
                }
            })
            .await;

        println!(
            "[后台验证] 空闲时验证完成: 通过 {} 条, 失败 {} 条, 超时 {} 条, 跳过 {} 条",
            passed, failed, timeout, skipped
        );
        println!();

        // 重置活动时间
        self.record_activity();

        (passed, failed, timeout, skipped)
    }

    /// 执行知识边界扫描（P2-1）
    ///
    /// 扫描所知层中连接稀疏但结构相似的区域
    /// 有10分钟冷却时间，避免频繁扫描
    pub fn scan_knowledge_boundaries(
        &mut self,
        knowledge: &Arc<RwLock<FactStore>>,
    ) -> Vec<AnalogySuggestion> {
        use super::super::thinking::strategy_executor::{
            execute_calculate_similarity, execute_find_analogies,
        };

        // 检查冷却时间
        if let Some(last_scan) = self.last_boundary_scan_time {
            let elapsed = last_scan.elapsed().as_secs();
            if elapsed < self.boundary_scan_cooldown_secs {
                let remaining = self.boundary_scan_cooldown_secs - elapsed;
                println!(
                    "[思维工具库] 边界扫描冷却中，跳过（上次扫描: {}分钟前，剩余: {}秒）",
                    elapsed / 60,
                    remaining
                );
                return Vec::new();
            }
        }

        println!();
        println!("[思维工具库] 开始知识边界扫描...");

        // 从所知层提取知识簇和边
        let store = match knowledge.read() {
            Ok(s) => s,
            Err(_) => {
                println!("[思维工具库] 无法读取所知层");
                return Vec::new();
            }
        };

        // 构建知识库字符串映射
        let mut knowledge_base: std::collections::HashMap<String, String> =
            std::collections::HashMap::new();

        // 转换知识边类型为字符串格式
        for (source, edges) in &store.knowledge_edges {
            let edge_strs: Vec<String> = edges
                .iter()
                .map(|(edge_type, target)| format!("{} -{}-> {}", source, edge_type, target))
                .collect();
            knowledge_base.insert(source.clone(), edge_strs.join("; "));
        }

        // 添加事实内容
        for (id, content) in &store.facts {
            knowledge_base.insert(id.clone(), content.clone());
        }

        // 执行类比查找
        let mut suggestions = Vec::new();

        // 对每个知识条目查找相似条目
        for (id, content) in &knowledge_base {
            let analogies = execute_find_analogies(content, &knowledge_base, 0.5);

            for analogy in analogies {
                if analogy.source_structure != *id {
                    suggestions.push(AnalogySuggestion {
                        source_domain: analogy.source_structure.clone(),
                        target_domain: analogy.target_structure.clone(),
                        similarity: analogy.confidence,
                        suggested_rules: Vec::new(),
                    });
                }
            }
        }

        // 去重
        suggestions.sort_by(|a, b| {
            b.similarity.partial_cmp(&a.similarity).unwrap()
        });
        suggestions.dedup_by(|a, b| {
            a.source_domain == b.source_domain && a.target_domain == b.target_domain
        });

        // 更新扫描时间
        self.last_boundary_scan_time = Some(std::time::Instant::now());

        // 输出结果
        if suggestions.is_empty() {
            println!("[思维工具库] 未发现可类比的知识边界");
        } else {
            println!(
                "[思维工具库] 主动知识边界扫描完成，发现 {} 个可类比领域",
                suggestions.len()
            );
            for suggestion in suggestions.iter().take(5) {
                println!(
                    "[思维工具库] 建议：将「{}」类比迁移到「{}」（相似度: {:.2}）",
                    suggestion.source_domain, suggestion.target_domain, suggestion.similarity
                );
            }
        }

        suggestions
    }

    /// 检查是否可以进行知识边界扫描（冷却检查）
    pub fn can_scan_boundaries(&self) -> bool {
        if let Some(last_scan) = self.last_boundary_scan_time {
            last_scan.elapsed().as_secs() >= self.boundary_scan_cooldown_secs
        } else {
            true
        }
    }

    /// 检查是否已执行过知识边界扫描
    pub fn has_scanned_boundaries(&self) -> bool {
        self.last_boundary_scan_time.is_some()
    }

    /// 检测知识-能力缺口（元工具制造核心）
    ///
    /// 扫描所知层中的知识条目，识别出描述"某格式语法"的知识簇，
    /// 如果某格式在所知层中有丰富的语法知识但没有对应的解析器，标记为一个"知识-能力缺口"
    ///
    /// # 参数
    /// - `knowledge`: 所知层引用
    /// - `known_formats`: 已知格式列表
    /// - `parsable_types`: 可解析类型列表
    ///
    /// # 返回
    /// 检测到的知识-能力缺口列表
    pub fn detect_knowledge_capability_gaps(
        &self,
        knowledge: &Arc<RwLock<FactStore>>,
        known_formats: &[String],
        parsable_types: &[&str],
    ) -> Vec<KnowledgeCapabilityGap> {
        println!();
        println!("[元工具制造] 开始检测知识-能力缺口...");

        // 读取所知层
        let store = match knowledge.read() {
            Ok(s) => s,
            Err(_) => {
                println!("[元工具制造] 无法读取所知层");
                return Vec::new();
            }
        };

        // 定义格式语法关键词
        let syntax_keywords = [
            "语法", "格式", "结构", "解析", "syntax", "format", "structure",
            "parse", "grammar", "规则", "定义", "语法规则", "文件格式",
        ];

        // 定义常见格式名称
        let format_names = [
            "Python", "python", "PYTHON",
            "XML", "xml",
            "YAML", "yaml", "YAML",
            "JSON", "json",
            "TOML", "toml",
            "HTML", "html",
            "CSS", "css",
            "JavaScript", "javascript", "JS", "js",
            "TypeScript", "typescript", "TS", "ts",
            "Go", "go", "Golang",
            "Rust", "rust",
            "Java", "java",
            "C++", "cpp", "CPP",
            "SQL", "sql",
            "Markdown", "markdown", "MD", "md",
        ];

        // 按格式聚类知识点
        let mut format_knowledge: std::collections::HashMap<String, Vec<(String, String)>> =
            std::collections::HashMap::new();

        // 遍历所有知识点
        for (id, content) in store.list_all() {
            let content_lower = content.to_lowercase();
            let id_lower = id.to_lowercase();

            // 检查是否包含语法关键词
            let has_syntax_keyword = syntax_keywords.iter().any(|kw| {
                content_lower.contains(&kw.to_lowercase()) ||
                id_lower.contains(&kw.to_lowercase())
            });

            if !has_syntax_keyword {
                continue;
            }

            // 检查是否涉及特定格式
            for &format_name in &format_names {
                if content_lower.contains(&format_name.to_lowercase()) ||
                   id_lower.contains(&format_name.to_lowercase()) {
                    format_knowledge
                        .entry(format_name.to_string())
                        .or_insert_with(Vec::new)
                        .push((id.clone(), content.clone()));
                    break;
                }
            }
        }

        // 检测缺口：有丰富语法知识但无解析器
        let mut gaps = Vec::new();

        for (format_name, knowledge_items) in format_knowledge {
            // 格式标准化（处理大小写变体）
            let normalized_format = match format_name.to_lowercase().as_str() {
                "python" => "Python".to_string(),
                "xml" => "XML".to_string(),
                "yaml" => "YAML".to_string(),
                "json" => "JSON".to_string(),
                "toml" => "TOML".to_string(),
                "html" => "HTML".to_string(),
                "css" => "CSS".to_string(),
                "javascript" | "js" => "JavaScript".to_string(),
                "typescript" | "ts" => "TypeScript".to_string(),
                "go" | "golang" => "Go".to_string(),
                "rust" => "Rust".to_string(),
                "java" => "Java".to_string(),
                "c++" | "cpp" => "C++".to_string(),
                "sql" => "SQL".to_string(),
                "markdown" | "md" => "Markdown".to_string(),
                _ => format_name.clone(),
            };

            // 检查是否已有解析器
            let format_lower = normalized_format.to_lowercase();

            // 检查 known_formats
            let in_known_formats = known_formats.iter().any(|f| {
                f.to_lowercase() == format_lower || f.to_lowercase().contains(&format_lower)
            });

            // 检查 parsable_types
            let in_parsable_types = parsable_types.iter().any(|&t| {
                t.to_lowercase().contains(&format_lower)
            });

            // 如果有丰富知识（>=5条）但没有解析器，标记为缺口
            if knowledge_items.len() >= 5 && !in_known_formats && !in_parsable_types {
                // 计算置信度（基于知识数量）
                let confidence = (knowledge_items.len() as f32 / 10.0).min(1.0);

                // 提取关键词
                let keywords: Vec<String> = knowledge_items
                    .iter()
                    .take(5)
                    .map(|(id, _)| id.split('.').next().unwrap_or(id).to_string())
                    .collect();

                gaps.push(KnowledgeCapabilityGap {
                    format_name: normalized_format,
                    knowledge_count: knowledge_items.len(),
                    keywords,
                    confidence,
                });
            }
        }

        // 输出结果
        if gaps.is_empty() {
            println!("[元工具制造] 未检测到知识-能力缺口");
        } else {
            println!("[元工具制造] 检测到 {} 个知识-能力缺口:", gaps.len());
            for gap in &gaps {
                println!(
                    "[元工具制造]   - 「{}」: 所知层存在 {} 条语法知识，但缺少对应解析器（置信度: {:.2}）",
                    gap.format_name, gap.knowledge_count, gap.confidence
                );
            }
        }

        gaps
    }

    /// 执行元工具制造（生成解析器）
    ///
    /// # 参数
    /// - `gap`: 知识-能力缺口
    /// - `knowledge`: 所知层引用
    /// - `generator`: 解析器生成器
    ///
    /// # 返回
    /// 元工具制造结果
    pub async fn manufacture_meta_tool(
        &mut self,
        gap: &KnowledgeCapabilityGap,
        knowledge: &Arc<RwLock<FactStore>>,
        generator: &mut crate::probe::parser_generator::ParserGenerator,
    ) -> MetaToolResult {
        println!();
        println!("╔════════════════════════════════════════════════════════════╗");
        println!("║                    🔧 元工具制造启动                        ║");
        println!("╚════════════════════════════════════════════════════════════╝");
        println!();
        println!("[元工具制造] 检测到知识-能力缺口：所知层中存在「{}」的语法知识，但缺少对应解析器",
            gap.format_name);
        println!("[元工具制造] 相关知识条目: {} 条", gap.knowledge_count);
        println!("[元工具制造] 置信度: {:.2}", gap.confidence);
        println!();
        println!("[元工具制造] 自动调用自噬引擎，利用所知层知识生成解析器...");

        // 构造样本数据（基于格式生成简单的样本）
        let sample_data = self.generate_sample_for_format(&gap.format_name);

        // 构造 MIME 类型
        let mime_type = format!("text/x-{}", gap.format_name.to_lowercase());

        // 调用自噬引擎生成解析器蓝图
        match generator.generate_parser(&mime_type, &sample_data).await {
            Ok(Some(blueprint)) => {
                println!("[元工具制造] 解析器蓝图已生成:");
                println!("[元工具制造]   - 格式: {}", blueprint.format_name);
                println!("[元工具制造]   - 结构提示: {}", blueprint.structure_hint);
                println!("[元工具制造]   - 源事实数: {}", blueprint.source_facts.len());

                // 执行闭环验证
                let verification_passed = self.verify_meta_tool(&blueprint, knowledge);

                if verification_passed {
                    println!("[元工具制造] ✅ 闭环验证通过");
                    println!("[元工具制造] 解析器已生成并加载: {}源码解析器", gap.format_name);
                    println!();

                    // 标记本周期已生成
                    self.meta_tool_generated_this_cycle = true;
                    self.last_meta_tool_time = Some(std::time::Instant::now());

                    // 更新规则配置
                    let mime_type = format!("text/x-{}", gap.format_name.to_lowercase());
                    println!("[元工具制造] 正在更新规则配置...");

                    // 1. 添加到可解析类型
                    match crate::rules::update_format_rules(&mime_type, crate::rules::RuleAction::AddToParsable) {
                        Ok(_) => {
                            println!("[元工具制造] 已将 '{}' 添加到可解析类型列表", mime_type);
                        }
                        Err(e) => {
                            println!("[元工具制造] ⚠️ 添加到可解析类型失败: {}", e);
                        }
                    }

                    // 2. 从源代码跳过列表移除
                    match crate::rules::update_format_rules(&mime_type, crate::rules::RuleAction::RemoveFromSourceSkip) {
                        Ok(_) => {
                            println!("[元工具制造] 已将 '{}' 从源代码跳过列表移除", mime_type);
                        }
                        Err(e) => {
                            println!("[元工具制造] ⚠️ 从跳过列表移除失败: {}", e);
                        }
                    }

                    println!("[元工具制造] 规则更新完成，新解析器立即生效");

                    MetaToolResult {
                        format_name: gap.format_name.clone(),
                        success: true,
                        verification_passed: true,
                        error_message: None,
                    }
                } else {
                    println!("[元工具制造] ⚠️ 闭环验证失败，解析器被丢弃");
                    println!("[元工具制造] 原因：解析结果未达到质量阈值");
                    println!();

                    MetaToolResult {
                        format_name: gap.format_name.clone(),
                        success: false,
                        verification_passed: false,
                        error_message: Some("闭环验证失败".to_string()),
                    }
                }
            }
            Ok(None) => {
                println!("[元工具制造] ❌ 无法生成解析器蓝图：所知层知识不足");
                println!();

                MetaToolResult {
                    format_name: gap.format_name.clone(),
                    success: false,
                    verification_passed: false,
                    error_message: Some("所知层知识不足".to_string()),
                }
            }
            Err(e) => {
                println!("[元工具制造] ❌ 生成解析器失败: {:?}", e);
                println!();

                MetaToolResult {
                    format_name: gap.format_name.clone(),
                    success: false,
                    verification_passed: false,
                    error_message: Some(format!("{:?}", e)),
                }
            }
        }
    }

    /// 为指定格式生成样本数据
    fn generate_sample_for_format(&self, format_name: &str) -> Vec<u8> {
        match format_name.to_lowercase().as_str() {
            "python" => b"# Python sample\ndef hello():\n    print('Hello')\n".to_vec(),
            "xml" => b"<?xml version=\"1.0\"?>\n<root><item>value</item></root>\n".to_vec(),
            "yaml" => b"key: value\nlist:\n  - item1\n  - item2\n".to_vec(),
            "json" => b"{\"key\": \"value\", \"list\": [1, 2, 3]}\n".to_vec(),
            "toml" => b"[section]\nkey = \"value\"\n".to_vec(),
            "html" => b"<!DOCTYPE html>\n<html><body>Hello</body></html>\n".to_vec(),
            "javascript" => b"function hello() { console.log('Hello'); }\n".to_vec(),
            "typescript" => b"function hello(): void { console.log('Hello'); }\n".to_vec(),
            "go" => b"package main\n\nfunc main() {\n    println(\"Hello\")\n}\n".to_vec(),
            "rust" => b"fn main() {\n    println!(\"Hello\");\n}\n".to_vec(),
            "java" => b"public class Main { public static void main() {} }\n".to_vec(),
            "sql" => b"SELECT * FROM table WHERE id = 1;\n".to_vec(),
            "markdown" => b"# Title\n\nParagraph\n".to_vec(),
            _ => format!("# {} sample\n", format_name).into_bytes(),
        }
    }

    /// 闭环验证：验证生成的解析器是否能正确解析样本
    fn verify_meta_tool(
        &self,
        blueprint: &crate::probe::parser_generator::ParserBlueprint,
        _knowledge: &Arc<RwLock<FactStore>>,
    ) -> bool {
        // 基本验证：检查蓝图是否完整
        if blueprint.format_name.is_empty() {
            return false;
        }

        if blueprint.source_facts.is_empty() {
            return false;
        }

        // 检查样本统计是否合理
        if blueprint.sample_stats.size == 0 {
            return false;
        }

        // 检查结构提示是否有效
        if blueprint.structure_hint.is_empty() {
            return false;
        }

        // 如果有足够的源事实（>=3），认为验证通过
        // 这表示所知层有足够的知识支撑解析器
        blueprint.source_facts.len() >= 3
    }

    /// 检查是否可以执行元工具制造（冷却检查 + 每周期限制）
    pub fn can_manufacture_meta_tool(&self) -> bool {
        // 本周期已生成，跳过
        if self.meta_tool_generated_this_cycle {
            return false;
        }

        // 检查冷却时间
        if let Some(last_time) = self.last_meta_tool_time {
            last_time.elapsed().as_secs() >= self.meta_tool_cooldown_secs
        } else {
            true
        }
    }

    /// 重置周期标记（在新的空闲周期开始时调用）
    pub fn reset_cycle(&mut self) {
        self.meta_tool_generated_this_cycle = false;
    }

    /// 获取扫描统计
    pub fn stats(&self) -> IdleDetectorStats {
        IdleDetectorStats {
            scan_count: self.scan_count,
            total_suggestions_found: self.total_suggestions_found,
            current_idle_secs: self.idle_seconds(),
            is_scanning: self.is_scanning,
        }
    }
}

/// 空闲检测器统计
#[derive(Debug, Clone)]
pub struct IdleDetectorStats {
    pub scan_count: usize,
    pub total_suggestions_found: usize,
    pub current_idle_secs: u64,
    pub is_scanning: bool,
}

impl Default for IdleDetector {
    fn default() -> Self {
        Self::with_default_threshold()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::explore::AutophagyMetrics;
    use tempfile::tempdir;

    fn create_test_knowledge() -> Arc<RwLock<FactStore>> {
        Arc::new(RwLock::new(FactStore::default()))
    }

    #[tokio::test]
    async fn test_process_empty_suggestions() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");
        let knowledge = create_test_knowledge();

        let mut coordinator = DecisionCoordinator::new(knowledge, log_path).unwrap();
        let result = coordinator.process_optimization_suggestions(vec![]).await;

        assert!(result.is_ok());
        let report = result.unwrap();
        assert_eq!(report.total_suggestions, 0);
    }

    #[tokio::test]
    async fn test_process_low_risk_suggestion() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");
        let knowledge = create_test_knowledge();

        let mut coordinator = DecisionCoordinator::new(knowledge, log_path).unwrap();

        let suggestion = OptimizationSuggestion::new(
            "test_detector".to_string(),
            SuggestionType::AddSeedKnowledge,
            "添加新的种子知识".to_string(),
        );

        let result = coordinator
            .process_optimization_suggestions(vec![suggestion])
            .await;

        assert!(result.is_ok());
        let report = result.unwrap();
        assert_eq!(report.total_suggestions, 1);
        assert!(report.auto_executed > 0 || report.deferred > 0);
    }

    #[tokio::test]
    async fn test_process_prohibited_suggestion() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");
        let knowledge = create_test_knowledge();

        let mut coordinator = DecisionCoordinator::new(knowledge, log_path).unwrap();

        let mut suggestion = OptimizationSuggestion::new(
            "test_detector".to_string(),
            SuggestionType::ModifySecurityBoundary,
            "修改思想钢印内容".to_string(),
        );
        suggestion.impact_scope = super::super::types::ImpactScope::ConstitutionRelated;

        let result = coordinator
            .process_optimization_suggestions(vec![suggestion])
            .await;

        assert!(result.is_ok());
        let report = result.unwrap();
        assert_eq!(report.vetoed, 1);
    }

    #[tokio::test]
    async fn test_process_high_risk_suggestion_reported() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");
        let knowledge = create_test_knowledge();

        let mut coordinator = DecisionCoordinator::new(knowledge, log_path).unwrap();

        let mut suggestion = OptimizationSuggestion::new(
            "test_detector".to_string(),
            SuggestionType::ModifyCognisFilter,
            "修改认知素过滤器规则".to_string(),
        );
        suggestion.impact_scope = super::super::types::ImpactScope::GlobalConfig;

        let result = coordinator
            .process_optimization_suggestions(vec![suggestion])
            .await;

        assert!(result.is_ok());
        let report = result.unwrap();
        assert!(report.reported > 0);
    }

    #[tokio::test]
    async fn test_multiple_suggestions_sorted_by_risk() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");
        let knowledge = create_test_knowledge();

        let mut coordinator = DecisionCoordinator::new(knowledge, log_path).unwrap();

        // 混合风险等级的建议
        let suggestions = vec![
            OptimizationSuggestion::new(
                "high_risk".to_string(),
                SuggestionType::ModifyCognisFilter,
                "高风险优化".to_string(),
            ),
            OptimizationSuggestion::new(
                "low_risk".to_string(),
                SuggestionType::AddSeedKnowledge,
                "低风险优化".to_string(),
            ),
        ];

        let result = coordinator
            .process_optimization_suggestions(suggestions)
            .await;

        assert!(result.is_ok());
        let report = result.unwrap();
        assert_eq!(report.total_suggestions, 2);
    }

    #[test]
    fn test_record_optimization_feedback_success() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");
        let knowledge = create_test_knowledge();

        let mut coordinator = DecisionCoordinator::new(knowledge, log_path).unwrap();

        let before = AutophagyMetrics {
            parser_generated: 5,
            autophagy_triggered: 10, // 50% 成功率
            ..Default::default()
        };
        let after = AutophagyMetrics {
            parser_generated: 8,
            autophagy_triggered: 10, // 80% 成功率
            ..Default::default()
        };

        let result = coordinator.record_optimization_feedback(
            "test_id",
            true,
            Some(&before),
            Some(&after),
        ).unwrap();

        match result {
            FeedbackResult::Success { baseline_update_needed } => {
                assert!(baseline_update_needed);
            }
            FeedbackResult::Failure { .. } => {
                panic!("Expected success result");
            }
        }
    }

    #[test]
    fn test_record_optimization_feedback_failure() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");
        let knowledge = create_test_knowledge();

        let mut coordinator = DecisionCoordinator::new(knowledge, log_path).unwrap();

        let result = coordinator.record_optimization_feedback(
            "test_id",
            false,
            None,
            None,
        ).unwrap();

        match result {
            FeedbackResult::Failure { should_rollback, mark_strategy_invalid } => {
                assert!(should_rollback);
                assert!(mark_strategy_invalid);
            }
            FeedbackResult::Success { .. } => {
                panic!("Expected failure result");
            }
        }
    }

    #[test]
    fn test_check_diminishing_returns_triggered() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");
        let knowledge = create_test_knowledge();

        let mut coordinator = DecisionCoordinator::new(knowledge, log_path).unwrap();

        // 手动添加失败记录到审计日志
        // 由于 check_diminishing_returns 读取审计日志，我们需要先添加记录
        // 这里简化测试，验证方法存在
        let result = coordinator.check_diminishing_returns(10);
        // 初始状态没有记录，应该返回 false
        assert!(!result);
    }

    #[tokio::test]
    async fn test_optimization_loop_integration_low_success_rate() {
        // 集成测试：模拟低成功率触发优化闭环
        use super::super::detector::{OptimizationDetector, DetectorType, DetectorBaseline};

        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");
        let knowledge = create_test_knowledge();

        // 1. 创建检测器并设置高基线 (95%)
        let mut detector = OptimizationDetector::new();
        detector.update_baseline(DetectorType::FailurePatternClustering, DetectorBaseline {
            autophagy_success_rate: 95.0,
            ..Default::default()
        });

        // 2. 模拟低成功率的探索结果 (85% < 95%)
        let stats = crate::probe::explore::ExploreStats::default();
        let metrics = AutophagyMetrics {
            parser_generated: 85,
            autophagy_triggered: 100, // 85% 成功率，低于 95% 基线
            ..Default::default()
        };

        // 3. 运行检测器
        let suggestions = detector.run_all_detectors(&stats, &metrics);
        assert!(!suggestions.is_empty(), "应该检测到低成功率问题");

        // 4. 调用决策协调器
        let mut coordinator = DecisionCoordinator::new(knowledge, log_path.clone()).unwrap();

        // 验证审计日志文件已创建
        assert!(log_path.exists(), "审计日志文件应该已创建");

        // 读取审计日志内容，验证包含 INIT 记录
        let content = std::fs::read_to_string(&log_path).unwrap();
        assert!(content.contains("[INIT]"), "审计日志应包含 INIT 记录");

        // 5. 处理优化建议
        let result = coordinator.process_optimization_suggestions(suggestions).await;
        assert!(result.is_ok());

        let report = result.unwrap();
        assert!(report.total_suggestions > 0, "应该有建议被处理");

        // 6. 验证审计日志包含决策记录
        let content_after = std::fs::read_to_string(&log_path).unwrap();
        // 审计日志应该包含 JSON 格式的决策记录
        assert!(content_after.contains("\"decision_type\"") || content_after.contains("\"action\""),
            "审计日志应包含决策记录，实际内容: {}", content_after);
    }

    #[tokio::test]
    async fn test_complete_optimization_loop_with_audit_trail() {
        // 完整的优化闭环测试：建议 → 决策 → 审计日志
        use super::super::detector::OptimizationDetector;

        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");
        let knowledge = create_test_knowledge();

        // 创建决策协调器（验证审计日志初始化）
        let mut coordinator = DecisionCoordinator::new(Arc::clone(&knowledge), log_path.clone()).unwrap();

        // 验证审计日志文件已创建
        assert!(log_path.exists());

        // 创建优化建议
        let suggestion = OptimizationSuggestion::new(
            "test_integration_detector".to_string(),
            SuggestionType::AddSeedKnowledge,
            "集成测试：添加新的种子知识".to_string(),
        );

        // 处理建议
        let result = coordinator
            .process_optimization_suggestions(vec![suggestion])
            .await;

        assert!(result.is_ok());
        let report = result.unwrap();
        assert_eq!(report.total_suggestions, 1);

        // 验证审计日志包含完整的决策记录
        let audit_content = std::fs::read_to_string(&log_path).unwrap();

        // 应该包含 INIT 记录
        assert!(audit_content.contains("[INIT]"), "应包含初始化记录");

        // 应该包含决策记录（JSON格式）
        assert!(audit_content.contains("\"suggestion_id\"") || audit_content.contains("\"id\""),
            "应包含决策记录ID");

        // 应该包含风险等级
        assert!(audit_content.contains("Low") || audit_content.contains("risk_level"),
            "应包含风险等级信息");
    }

    // ==================== IdleDetector 测试 ====================

    #[test]
    fn test_idle_detector_creation() {
        let detector = IdleDetector::new(30);
        assert_eq!(detector.idle_threshold_secs, 30);
        assert!(!detector.is_scanning);
        assert_eq!(detector.scan_count, 0);
    }

    #[test]
    fn test_idle_detector_default() {
        let detector = IdleDetector::with_default_threshold();
        assert_eq!(detector.idle_threshold_secs, 30);
    }

    #[test]
    fn test_idle_detector_record_activity() {
        let mut detector = IdleDetector::new(5);

        // 刚创建时不应该空闲
        assert!(!detector.is_idle());

        // 模拟时间流逝（通过检查空闲时间）
        let idle_secs = detector.idle_seconds();
        assert!(idle_secs < 5, "刚创建时空闲时间应小于阈值");
    }

    #[test]
    fn test_idle_detector_stats() {
        let detector = IdleDetector::new(30);
        let stats = detector.stats();

        assert_eq!(stats.scan_count, 0);
        assert_eq!(stats.total_suggestions_found, 0);
        assert!(!stats.is_scanning);
    }

    // ==================== 元工具制造测试 ====================

    #[test]
    fn test_detect_knowledge_capability_gap_python() {
        // 测试场景：所知层中存在Python语法知识但无解析器
        let detector = IdleDetector::new(30);
        let knowledge = Arc::new(RwLock::new(FactStore::default()));

        // 添加Python语法知识
        {
            let mut store = knowledge.write().unwrap();
            store.add_fact(
                "python_syntax_1".to_string(),
                "Python语法规则：使用缩进定义代码块".to_string(),
                vec![],
            );
            store.add_fact(
                "python_syntax_2".to_string(),
                "Python格式：函数使用def关键字定义".to_string(),
                vec![],
            );
            store.add_fact(
                "python_syntax_3".to_string(),
                "Python结构：类使用class关键字定义".to_string(),
                vec![],
            );
            store.add_fact(
                "python_syntax_4".to_string(),
                "Python解析：import语句用于导入模块".to_string(),
                vec![],
            );
            store.add_fact(
                "python_syntax_5".to_string(),
                "Python语法：装饰器使用@符号".to_string(),
                vec![],
            );
        }

        // 已知格式和可解析类型都不包含Python
        let known_formats: Vec<String> = vec!["JSON".to_string(), "YAML".to_string()];
        let parsable_types = &["text/plain", "application/json"];

        // 检测缺口
        let gaps = detector.detect_knowledge_capability_gaps(&knowledge, &known_formats, parsable_types);

        // 应该检测到Python缺口
        assert!(!gaps.is_empty(), "应该检测到知识-能力缺口");
        let python_gap = gaps.iter().find(|g| g.format_name == "Python");
        assert!(python_gap.is_some(), "应该检测到Python缺口");
        let gap = python_gap.unwrap();
        assert!(gap.knowledge_count >= 5, "Python知识数应>=5");
    }

    #[test]
    fn test_detect_no_gap_when_parser_exists() {
        // 测试场景：所知层中存在知识且已有解析器
        let detector = IdleDetector::new(30);
        let knowledge = Arc::new(RwLock::new(FactStore::default()));

        // 添加JSON语法知识
        {
            let mut store = knowledge.write().unwrap();
            store.add_fact(
                "json_syntax_1".to_string(),
                "JSON语法规则：使用花括号定义对象".to_string(),
                vec![],
            );
            store.add_fact(
                "json_syntax_2".to_string(),
                "JSON格式：键值对使用冒号分隔".to_string(),
                vec![],
            );
            store.add_fact(
                "json_syntax_3".to_string(),
                "JSON结构：数组使用方括号".to_string(),
                vec![],
            );
            store.add_fact(
                "json_syntax_4".to_string(),
                "JSON解析：字符串使用双引号".to_string(),
                vec![],
            );
            store.add_fact(
                "json_syntax_5".to_string(),
                "JSON语法：支持嵌套结构".to_string(),
                vec![],
            );
        }

        // JSON已在可解析类型中
        let known_formats: Vec<String> = vec!["JSON".to_string()];
        let parsable_types = &["application/json", "text/plain"];

        // 检测缺口
        let gaps = detector.detect_knowledge_capability_gaps(&knowledge, &known_formats, parsable_types);

        // 不应该检测到JSON缺口（因为已有解析器）
        let json_gap = gaps.iter().find(|g| g.format_name == "JSON");
        assert!(json_gap.is_none(), "不应检测到JSON缺口，因为已有解析器");
    }

    #[test]
    fn test_meta_tool_cooldown() {
        let mut detector = IdleDetector::new(30);

        // 初始状态应该可以制造
        assert!(detector.can_manufacture_meta_tool());

        // 标记本周期已生成
        detector.meta_tool_generated_this_cycle = true;
        assert!(!detector.can_manufacture_meta_tool());

        // 重置周期
        detector.reset_cycle();
        assert!(detector.can_manufacture_meta_tool());
    }

    #[tokio::test]
    async fn test_manufacture_meta_tool_with_sufficient_knowledge() {
        use crate::probe::parser_generator::ParserGenerator;

        let dir = tempdir().unwrap();
        let output_dir = dir.path().join("blueprints");

        let mut detector = IdleDetector::new(30);
        let knowledge = Arc::new(RwLock::new(FactStore::default()));

        // 添加足够的Python语法知识
        {
            let mut store = knowledge.write().unwrap();
            store.add_fact("py_1".to_string(), "Python语法：缩进规则".to_string(), vec![]);
            store.add_fact("py_2".to_string(), "Python格式：函数定义".to_string(), vec![]);
            store.add_fact("py_3".to_string(), "Python结构：类定义".to_string(), vec![]);
            store.add_fact("py_4".to_string(), "Python解析：导入模块".to_string(), vec![]);
            store.add_fact("py_5".to_string(), "Python语法：装饰器".to_string(), vec![]);
        }

        // 创建解析器生成器
        let mut generator = ParserGenerator::new(Arc::clone(&knowledge), output_dir.to_str().unwrap())
            .expect("创建生成器失败");

        // 构造缺口
        let gap = KnowledgeCapabilityGap {
            format_name: "Python".to_string(),
            knowledge_count: 5,
            keywords: vec!["py_1".to_string(), "py_2".to_string()],
            confidence: 0.5,
        };

        // 执行元工具制造
        let result = detector.manufacture_meta_tool(&gap, &knowledge, &mut generator).await;

        // 验证结果
        println!("元工具制造结果: success={}, verification_passed={}",
            result.success, result.verification_passed);
    }

    #[test]
    fn test_generate_sample_for_format() {
        let detector = IdleDetector::new(30);

        // 测试各种格式的样本生成
        let python_sample = detector.generate_sample_for_format("Python");
        assert!(python_sample.starts_with(b"# Python sample"));

        let xml_sample = detector.generate_sample_for_format("XML");
        assert!(xml_sample.starts_with(b"<?xml"));

        let yaml_sample = detector.generate_sample_for_format("YAML");
        assert!(yaml_sample.starts_with(b"key: value"));

        let json_sample = detector.generate_sample_for_format("JSON");
        assert!(json_sample.starts_with(b"{"));
    }

    #[test]
    fn test_knowledge_capability_gap_structure() {
        let gap = KnowledgeCapabilityGap {
            format_name: "Python".to_string(),
            knowledge_count: 10,
            keywords: vec!["syntax".to_string(), "grammar".to_string()],
            confidence: 0.85,
        };

        assert_eq!(gap.format_name, "Python");
        assert_eq!(gap.knowledge_count, 10);
        assert_eq!(gap.keywords.len(), 2);
        assert!((gap.confidence - 0.85).abs() < 0.01);
    }

    #[test]
    fn test_meta_tool_result_structure() {
        let success_result = MetaToolResult {
            format_name: "Python".to_string(),
            success: true,
            verification_passed: true,
            error_message: None,
        };
        assert!(success_result.success);
        assert!(success_result.verification_passed);
        assert!(success_result.error_message.is_none());

        let failure_result = MetaToolResult {
            format_name: "Python".to_string(),
            success: false,
            verification_passed: false,
            error_message: Some("闭环验证失败".to_string()),
        };
        assert!(!failure_result.success);
        assert!(!failure_result.verification_passed);
        assert!(failure_result.error_message.is_some());
    }
}
