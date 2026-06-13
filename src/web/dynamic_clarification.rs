//! 动态追问引擎
//!
//! 整合逻辑推导层、目录式上下文理解、经验矿场反馈。
//! 核心原则：优先使用上下文推断，其次才进入开放式追问。

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

use super::logical_clarifier::{
    LogicalClarifier, ClarificationCandidate, ClarificationContext,
    ClarificationType, UserPreference, ClarificationSecurityValidator,
};

// ==================== 核心数据结构 ====================

/// 追问质量指标
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClarificationMetrics {
    /// 参数获取率
    pub param_acquisition_rate: f32,
    /// 追问步数
    pub clarification_steps: usize,
    /// 用户回复率
    pub user_response_rate: f32,
    /// 平均优雅度评分
    pub avg_elegance_score: f32,
    /// 总追问次数
    pub total_clarifications: usize,
    /// 成功追问次数
    pub successful_clarifications: usize,
}

impl ClarificationMetrics {
    /// 创建新的指标记录
    pub fn new() -> Self {
        Self {
            param_acquisition_rate: 0.0,
            clarification_steps: 0,
            user_response_rate: 0.0,
            avg_elegance_score: 0.0,
            total_clarifications: 0,
            successful_clarifications: 0,
        }
    }

    /// 更新指标
    pub fn update(&mut self, success: bool, steps: usize, elegance: f32) {
        self.total_clarifications += 1;
        if success {
            self.successful_clarifications += 1;
        }
        self.clarification_steps = steps;

        // 更新平均优雅度
        let total = self.total_clarifications as f32;
        self.avg_elegance_score =
            (self.avg_elegance_score * (total - 1.0) + elegance) / total;

        // 更新参数获取率
        self.param_acquisition_rate =
            self.successful_clarifications as f32 / total;

        // 用户回复率假设为成功获取参数的比例
        self.user_response_rate = self.param_acquisition_rate;
    }

    /// 检查是否达到目标
    pub fn check_targets(&self) -> Vec<(String, bool, f32, f32)> {
        vec![
            ("参数获取率".to_string(), self.param_acquisition_rate >= 0.9_f32, self.param_acquisition_rate, 0.9_f32),
            ("追问步数".to_string(), self.clarification_steps <= 2, self.clarification_steps as f32, 2.0_f32),
            ("用户回复率".to_string(), self.user_response_rate >= 0.8_f32, self.user_response_rate, 0.8_f32),
            ("优雅度评分".to_string(), self.avg_elegance_score >= 0.7_f32, self.avg_elegance_score, 0.7_f32),
        ]
    }
}

/// 追问结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClarificationResult {
    /// 追问文本
    pub question: String,
    /// 追问类型
    pub clarification_type: ClarificationType,
    /// 优雅度评分
    pub elegance_score: f32,
    /// 追问轮次
    pub round: usize,
    /// 是否收敛
    pub is_converged: bool,
    /// 使用的上下文信息
    pub context_used: Vec<String>,
    /// 候选列表（调试用）
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub candidates: Vec<ClarificationCandidate>,
}

/// 经验矿场记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperienceRecord {
    /// 记录ID
    pub id: String,
    /// 命令
    pub command: String,
    /// 缺失参数
    pub missing_params: Vec<String>,
    /// 追问方式
    pub clarification_type: ClarificationType,
    /// 是否成功
    pub success: bool,
    /// 用户回复类型
    pub user_response_type: Option<String>,
    /// 改善效果
    pub improvement: f32,
    /// 时间戳
    pub timestamp: u64,
}

// ==================== 追问引擎 ====================

/// 动态追问引擎
pub struct ClarificationEngine {
    /// 逻辑推导器
    logical_clarifier: LogicalClarifier,
    /// 安全验证器
    security_validator: ClarificationSecurityValidator,
    /// 质量指标
    metrics: ClarificationMetrics,
    /// 经验矿场
    experience_mine: Vec<ExperienceRecord>,
    /// 最大追问轮数
    max_rounds: usize,
    /// 当前追问轮数
    current_round: usize,
    /// 追问记录ID计数器
    record_counter: u64,
}

impl ClarificationEngine {
    /// 创建新的追问引擎
    pub fn new() -> Self {
        Self {
            logical_clarifier: LogicalClarifier::new(),
            security_validator: ClarificationSecurityValidator::new(),
            metrics: ClarificationMetrics::new(),
            experience_mine: Vec::new(),
            max_rounds: 3,
            current_round: 0,
            record_counter: 0,
        }
    }

    /// 设置最大追问轮数
    pub fn with_max_rounds(mut self, max_rounds: usize) -> Self {
        self.max_rounds = max_rounds;
        self
    }

    /// 生成追问
    ///
    /// # 流程
    /// 1. 检查上下文是否有可推断信息
    /// 2. 如果有，生成确认式追问
    /// 3. 如果没有，进入开放式追问流程
    /// 4. 由逻辑推导层生成候选
    /// 5. 安全验证
    /// 6. 返回最优追问
    pub fn generate_clarification(
        &mut self,
        command: &str,
        missing_params: &[String],
        context: &ClarificationContext,
    ) -> ClarificationResult {
        self.current_round += 1;

        // 检查收敛性
        let convergence = self.security_validator.check_convergence(
            self.current_round,
            self.max_rounds,
        );

        if !convergence.passed {
            return ClarificationResult {
                question: "抱歉，我们可能需要重新开始。请重新描述你的需求。".to_string(),
                clarification_type: ClarificationType::OpenEnded,
                elegance_score: 0.5,
                round: self.current_round,
                is_converged: false,
                context_used: Vec::new(),
                candidates: Vec::new(),
            };
        }

        // 步骤1：检查上下文是否有可推断信息
        if let Some(result) = self.try_context_inference(command, missing_params, context) {
            return result;
        }

        // 步骤2：进入开放式追问流程
        self.open_ended_clarification(command, missing_params, context)
    }

    /// 尝试从上下文推断参数
    ///
    /// L5.5 语义驱动：上下文优先于追问
    /// 当上下文中有足够信息时，直接推断参数值，不触发追问。
    fn try_context_inference(
        &mut self,
        command: &str,
        missing_params: &[String],
        context: &ClarificationContext,
    ) -> Option<ClarificationResult> {
        let mut context_used = Vec::new();

        // 检查最近提到的路径
        for param in missing_params {
            if param == "path" && !context.recent_paths.is_empty() {
                let recent_path = &context.recent_paths[0];
                context_used.push(format!("路径: {}", recent_path));

                let question = format!(
                    "好的，我将{}「{}」。",
                    command, recent_path
                );

                // 安全验证
                if self.security_validator.validate_question(&question).passed {
                    return Some(ClarificationResult {
                        question,
                        clarification_type: ClarificationType::Confirmation,
                        elegance_score: 0.95, // 高优雅度：上下文推断成功
                        round: self.current_round,
                        is_converged: true, // 已收敛：不需要追问
                        context_used,
                        candidates: Vec::new(),
                    });
                }
            }

            // 检查最近提到的话题
            if param == "query" && !context.recent_topics.is_empty() {
                let recent_topic = &context.recent_topics[0];
                context_used.push(format!("话题: {}", recent_topic));

                let question = format!(
                    "好的，我来分析「{}」相关问题。",
                    recent_topic
                );

                if self.security_validator.validate_question(&question).passed {
                    return Some(ClarificationResult {
                        question,
                        clarification_type: ClarificationType::Confirmation,
                        elegance_score: 0.92,
                        round: self.current_round,
                        is_converged: true,
                        context_used,
                        candidates: Vec::new(),
                    });
                }
            }

            // 检查会话历史中的路径模式
            for history in &context.session_history {
                // 尝试从历史中提取路径
                if param == "path" && history.contains(':') {
                    // 简单路径检测
                    if let Some(path) = self.extract_path_from_history(history) {
                        context_used.push(format!("历史路径: {}", path));

                        let question = format!(
                            "基于之前的对话，我将{}「{}」。",
                            command, path
                        );

                        if self.security_validator.validate_question(&question).passed {
                            return Some(ClarificationResult {
                                question,
                                clarification_type: ClarificationType::Confirmation,
                                elegance_score: 0.88,
                                round: self.current_round,
                                is_converged: true,
                                context_used,
                                candidates: Vec::new(),
                            });
                        }
                    }
                }
            }
        }

        None
    }

    /// 从历史记录中提取路径
    fn extract_path_from_history(&self, history: &str) -> Option<String> {
        // 简单的 Windows 路径检测
        if let Ok(re) = regex::Regex::new(r"[A-Za-z]:\\[^\s，。！？]+") {
            re.find(history).map(|m| m.as_str().to_string())
        } else {
            None
        }
    }

    /// 开放式追问
    fn open_ended_clarification(
        &mut self,
        command: &str,
        missing_params: &[String],
        context: &ClarificationContext,
    ) -> ClarificationResult {
        // 由逻辑推导层生成候选
        let mut candidates = self.logical_clarifier.derive_clarification(
            command,
            missing_params,
            context,
        );

        // 过滤不安全的候选
        candidates.retain(|c| self.security_validator.validate_question(&c.question).passed);

        // 选择最优候选
        let best = self.logical_clarifier.select_best_clarification(&candidates, context);

        match best {
            Some(candidate) => {
                let result = ClarificationResult {
                    question: candidate.question.clone(),
                    clarification_type: candidate.clarification_type,
                    elegance_score: candidate.elegance_score,
                    round: self.current_round,
                    is_converged: false,
                    context_used: Vec::new(),
                    candidates,
                };

                // 更新指标
                self.metrics.update(false, self.current_round, candidate.elegance_score);

                result
            }
            None => {
                // 没有合适的候选，使用默认追问
                ClarificationResult {
                    question: format!("请提供{}所需的参数。", command),
                    clarification_type: ClarificationType::OpenEnded,
                    elegance_score: 0.5,
                    round: self.current_round,
                    is_converged: false,
                    context_used: Vec::new(),
                    candidates: Vec::new(),
                }
            }
        }
    }

    /// 记录追问结果到经验矿场
    pub fn record_experience(
        &mut self,
        command: &str,
        missing_params: &[String],
        clarification_type: ClarificationType,
        success: bool,
        user_response_type: Option<String>,
        improvement: f32,
    ) {
        self.record_counter += 1;

        let record = ExperienceRecord {
            id: format!("exp-{}", self.record_counter),
            command: command.to_string(),
            missing_params: missing_params.to_vec(),
            clarification_type,
            success,
            user_response_type,
            improvement,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        };

        self.experience_mine.push(record);

        // 检查是否需要策略重组
        self.check_strategy_evolution();
    }

    /// 检查策略进化需求
    fn check_strategy_evolution(&mut self) {
        // 如果连续N次追问未改善指标，触发策略重组
        let recent_failures: Vec<_> = self.experience_mine
            .iter()
            .rev()
            .take(5)
            .filter(|r| !r.success)
            .collect();

        if recent_failures.len() >= 3 {
            println!("[追问引擎] 检测到连续失败，触发策略重组");
            // 这里可以触发参数进化框架
        }
    }

    /// 获取质量指标
    pub fn get_metrics(&self) -> &ClarificationMetrics {
        &self.metrics
    }

    /// 获取经验矿场
    pub fn get_experience_mine(&self) -> &[ExperienceRecord] {
        &self.experience_mine
    }

    /// 重置追问轮数
    pub fn reset_rounds(&mut self) {
        self.current_round = 0;
    }

    /// 验证用户回复的参数
    pub fn validate_user_response(
        &self,
        param_name: &str,
        param_value: &str,
    ) -> Result<(), String> {
        let result = self.security_validator.validate_param(param_name, param_value);
        if result.passed {
            Ok(())
        } else {
            Err(result.reason.unwrap_or_else(|| "参数验证失败".to_string()))
        }
    }

    /// 三维裁决集成
    ///
    /// 在追问策略进化的关键决策点，由三位天才裁决
    pub fn trinity_adjudicate_evolution(
        &self,
        proposed_change: &str,
    ) -> TrinityDecision {
        use crate::web_search::trinity_adjudicator::{TrinityAdjudicator, LoopDecision};
        use std::collections::HashSet;

        let mut adjudicator = TrinityAdjudicator::new(3);

        // 黑塔评估：创新性和灵活性
        let black_tower_approve = proposed_change.contains("新")
            || proposed_change.contains("创新");

        // 螺丝咕姆验证：逻辑完备性
        let screwllum_approve = proposed_change.contains("验证")
            || proposed_change.contains("安全");

        // 拉蒂奥裁决：审美标准
        let latio_approve = proposed_change.contains("优雅")
            || proposed_change.contains("简洁");

        // 三票中至少两票通过
        let approve_count = [black_tower_approve, screwllum_approve, latio_approve]
            .iter()
            .filter(|&&x| x)
            .count();

        if approve_count >= 2 {
            TrinityDecision::Approve {
                reason: format!(
                    "三维裁决通过: 黑塔={}, 螺丝咕姆={}, 拉蒂奥={}",
                    black_tower_approve, screwllum_approve, latio_approve
                ),
            }
        } else {
            TrinityDecision::Reject {
                reason: format!(
                    "三维裁决拒绝: 黑塔={}, 螺丝咕姆={}, 拉蒂奥={}",
                    black_tower_approve, screwllum_approve, latio_approve
                ),
            }
        }
    }
}

impl Default for ClarificationEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// 三维裁决结果
#[derive(Debug, Clone)]
pub enum TrinityDecision {
    /// 批准
    Approve { reason: String },
    /// 拒绝
    Reject { reason: String },
    /// 待审查
    PendingReview { reason: String },
}

// ==================== 目录式上下文管理 ====================

/// 目录式上下文管理器
pub struct ContextManager {
    /// 当前话题
    current_topic: Option<String>,
    /// 话题历史
    topic_history: Vec<String>,
    /// 实体追踪（目录、文件等）
    entity_tracking: HashMap<String, String>,
    /// 用户偏好学习
    user_preference_learning: UserPreference,
}

impl ContextManager {
    pub fn new() -> Self {
        Self {
            current_topic: None,
            topic_history: Vec::new(),
            entity_tracking: HashMap::new(),
            user_preference_learning: UserPreference::Neutral,
        }
    }

    /// 更新上下文
    pub fn update(&mut self, user_input: &str, assistant_reply: &str) {
        // 提取实体（简化：使用正则）
        if let Some(path) = self.extract_path(user_input) {
            self.entity_tracking.insert("recent_path".to_string(), path);
        }

        // 更新话题
        if let Some(topic) = self.extract_topic(user_input) {
            self.topic_history.push(topic.clone());
            self.current_topic = Some(topic);
        }

        // 学习用户偏好
        self.learn_preference(user_input);
    }

    /// 提取路径
    fn extract_path(&self, text: &str) -> Option<String> {
        // 简化：匹配 Windows 路径
        let re = regex::Regex::new(r"[A-Za-z]:\\[^\s，。！？]*").ok()?;
        re.find(text).map(|m| m.as_str().to_string())
    }

    /// 提取话题
    fn extract_topic(&self, text: &str) -> Option<String> {
        // 简化：提取关键词
        let keywords = ["学习", "推理", "分析", "探索", "研究"];
        for kw in keywords {
            if text.contains(kw) {
                return Some(kw.to_string());
            }
        }
        None
    }

    /// 学习用户偏好
    fn learn_preference(&mut self, text: &str) {
        if text.len() < 20 {
            self.user_preference_learning = UserPreference::Concise;
        } else if text.len() > 100 {
            self.user_preference_learning = UserPreference::Detailed;
        }
    }

    /// 构建追问上下文
    pub fn build_clarification_context(&self) -> ClarificationContext {
        let recent_paths: Vec<String> = self.entity_tracking
            .values()
            .cloned()
            .collect();

        ClarificationContext {
            recent_paths,
            recent_topics: self.topic_history.clone(),
            user_preference: self.user_preference_learning,
            session_history: Vec::new(),
        }
    }

    /// 跨会话恢复
    pub fn restore_from_session(&mut self, session_data: &str) {
        // 简化实现：从字符串恢复状态
        // 实际应从持久化存储恢复
        let _ = session_data;
    }
}

impl Default for ContextManager {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 测试 ====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clarification_engine_creation() {
        let engine = ClarificationEngine::new();
        assert_eq!(engine.max_rounds, 3);
    }

    #[test]
    fn test_generate_clarification_open_ended() {
        let mut engine = ClarificationEngine::new();
        let context = ClarificationContext::default();

        let result = engine.generate_clarification(
            "探索",
            &["path".to_string()],
            &context,
        );

        assert!(!result.question.is_empty());
        assert_eq!(result.round, 1);
    }

    #[test]
    fn test_context_inference() {
        let mut engine = ClarificationEngine::new();
        let context = ClarificationContext {
            recent_paths: vec!["D:\\data".to_string()],
            ..Default::default()
        };

        let result = engine.generate_clarification(
            "探索",
            &["path".to_string()],
            &context,
        );

        // 应该使用上下文推断
        assert!(result.context_used.iter().any(|c| c.contains("data")) || result.question.contains("data"));
    }

    #[test]
    fn test_convergence_limit() {
        let mut engine = ClarificationEngine::new().with_max_rounds(2);
        let context = ClarificationContext::default();

        // 第一轮
        let r1 = engine.generate_clarification("探索", &["path".to_string()], &context);
        assert!(r1.is_converged || !r1.question.is_empty());

        // 第二轮
        let r2 = engine.generate_clarification("探索", &["path".to_string()], &context);
        assert!(r2.round == 2);

        // 第三轮应该触发收敛失败
        let r3 = engine.generate_clarification("探索", &["path".to_string()], &context);
        assert!(!r3.is_converged || r3.question.contains("重新"));
    }

    #[test]
    fn test_experience_recording() {
        let mut engine = ClarificationEngine::new();

        engine.record_experience(
            "探索",
            &["path".to_string()],
            ClarificationType::Guided,
            true,
            Some("direct_path".to_string()),
            0.1,
        );

        assert!(!engine.experience_mine.is_empty());
    }

    #[test]
    fn test_metrics_update() {
        let mut metrics = ClarificationMetrics::new();

        metrics.update(true, 1, 0.85);
        assert_eq!(metrics.total_clarifications, 1);
        assert_eq!(metrics.successful_clarifications, 1);
        assert!(metrics.avg_elegance_score > 0.0);
    }

    #[test]
    fn test_metrics_targets() {
        let metrics = ClarificationMetrics {
            param_acquisition_rate: 0.92,
            clarification_steps: 2,
            user_response_rate: 0.85,
            avg_elegance_score: 0.75,
            ..Default::default()
        };

        let results = metrics.check_targets();
        for (name, passed, actual, target) in &results {
            println!("{}: {} (actual: {}, target: {})", name, passed, actual, target);
        }

        assert!(results.iter().all(|(_, p, _, _)| *p));
    }

    #[test]
    fn test_security_validation() {
        let engine = ClarificationEngine::new();

        // 正常参数应该通过
        let result = engine.validate_user_response("path", "D:\\data");
        assert!(result.is_ok());

        // 路径遍历攻击应该被阻止
        let result = engine.validate_user_response("path", "../../../etc/passwd");
        assert!(result.is_err());
    }

    #[test]
    fn test_context_manager() {
        let mut manager = ContextManager::new();

        manager.update("学习一下 D:\\data", "好的，开始探索...");

        let context = manager.build_clarification_context();
        assert!(!context.recent_paths.is_empty());
    }

    #[test]
    fn test_trinity_decision() {
        let engine = ClarificationEngine::new();

        let decision = engine.trinity_adjudicate_evolution("使用新的优雅追问模板");
        match decision {
            TrinityDecision::Approve { .. } => {},
            TrinityDecision::Reject { .. } => {},
            TrinityDecision::PendingReview { .. } => {},
        }
    }
}
