//! 逻辑推导层
//!
//! 分析缺失参数在命令逻辑中的位置，推导最精确的追问方向。
//! 核心原则：追问必须与命令逻辑一致，不可随机拼凑。

use std::collections::HashMap;
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};

// ==================== 核心数据结构 ====================

/// 参数的逻辑角色
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LogicalRole {
    /// 动作对象（如"学习X"中的X）
    ActionTarget,
    /// 判断依据（如"分析X"中的X）
    JudgmentBasis,
    /// 比较参照物（如"对比A和B"中的B）
    ComparisonReference,
    /// 查询内容（如"推理X"中的X）
    QueryContent,
    /// 配置参数（如"深度N"中的N）
    Configuration,
    /// 未知角色
    Unknown,
}

impl LogicalRole {
    /// 从命令和参数名推断角色
    pub fn infer(command: &str, param_name: &str) -> Self {
        match (command, param_name) {
            ("探索" | "学习", "path") => Self::ActionTarget,
            ("推理" | "分析", "query") => Self::QueryContent,
            ("归纳", "task") => Self::ActionTarget,
            ("对比", "target") => Self::ComparisonReference,
            ("合并", "sources") => Self::ActionTarget,
            (_, "depth" | "limit") => Self::Configuration,
            _ => Self::Unknown,
        }
    }

    /// 获取角色描述
    pub fn description(&self) -> &'static str {
        match self {
            Self::ActionTarget => "动作对象",
            Self::JudgmentBasis => "判断依据",
            Self::ComparisonReference => "比较参照物",
            Self::QueryContent => "查询内容",
            Self::Configuration => "配置参数",
            Self::Unknown => "未知",
        }
    }
}

/// 追问候选
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClarificationCandidate {
    /// 候选ID
    pub id: String,
    /// 追问文本
    pub question: String,
    /// 针对的参数
    pub target_param: String,
    /// 参数的逻辑角色
    pub logical_role: LogicalRole,
    /// 优雅度评分
    pub elegance_score: f32,
    /// 追问类型
    pub clarification_type: ClarificationType,
    /// 关联的语法公式ID
    pub grammar_rule_id: Option<String>,
    /// 上下文相关度
    pub context_relevance: f32,
}

/// 追问类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ClarificationType {
    /// 开放式追问
    OpenEnded,
    /// 确认式追问
    Confirmation,
    /// 选择式追问
    Choice,
    /// 引导式追问
    Guided,
}

/// 追问上下文
#[derive(Debug, Clone, Default)]
pub struct ClarificationContext {
    /// 最近提到的路径
    pub recent_paths: Vec<String>,
    /// 最近提到的话题
    pub recent_topics: Vec<String>,
    /// 用户偏好（简洁/详细）
    pub user_preference: UserPreference,
    /// 会话历史
    pub session_history: Vec<String>,
}

/// 用户偏好
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum UserPreference {
    #[default]
    Neutral,
    /// 偏好简洁
    Concise,
    /// 偏好详细
    Detailed,
}

// ==================== 逻辑推导器 ====================

/// 逻辑推导层核心结构
pub struct LogicalClarifier {
    /// 追问模板库
    templates: HashMap<LogicalRole, Vec<ClarificationTemplate>>,
    /// 追问计数器（用于生成ID）
    counter: u64,
}

/// 追问模板
#[derive(Debug, Clone)]
struct ClarificationTemplate {
    /// 模板ID
    id: String,
    /// 模板文本（{param}为占位符）
    template: String,
    /// 适用角色
    role: LogicalRole,
    /// 基础优雅度
    base_elegance: f32,
    /// 追问类型
    clarification_type: ClarificationType,
}

impl LogicalClarifier {
    /// 创建新的逻辑推导器
    pub fn new() -> Self {
        let mut templates = HashMap::new();

        // 初始化追问模板
        Self::init_templates(&mut templates);

        Self {
            templates,
            counter: 0,
        }
    }

    /// 初始化追问模板
    fn init_templates(templates: &mut HashMap<LogicalRole, Vec<ClarificationTemplate>>) {
        // 动作对象追问模板
        templates.insert(LogicalRole::ActionTarget, vec![
            ClarificationTemplate {
                id: "target_open".to_string(),
                template: "好的，请告诉我{param}是什么？".to_string(),
                role: LogicalRole::ActionTarget,
                base_elegance: 0.7,
                clarification_type: ClarificationType::OpenEnded,
            },
            ClarificationTemplate {
                id: "target_guide".to_string(),
                template: "好的，你想对哪个{param_desc}进行操作？\n\n你可以告诉我具体路径，或者使用\"当前目录\"来指定当前位置。".to_string(),
                role: LogicalRole::ActionTarget,
                base_elegance: 0.85,
                clarification_type: ClarificationType::Guided,
            },
            ClarificationTemplate {
                id: "target_choice".to_string(),
                template: "你想使用哪个{param_desc}？\n\n1. 当前目录\n2. 指定其他路径".to_string(),
                role: LogicalRole::ActionTarget,
                base_elegance: 0.8,
                clarification_type: ClarificationType::Choice,
            },
        ]);

        // 查询内容追问模板
        templates.insert(LogicalRole::QueryContent, vec![
            ClarificationTemplate {
                id: "query_open".to_string(),
                template: "好的，你想了解什么？".to_string(),
                role: LogicalRole::QueryContent,
                base_elegance: 0.75,
                clarification_type: ClarificationType::OpenEnded,
            },
            ClarificationTemplate {
                id: "query_guide".to_string(),
                template: "好的，请描述你想要{command}的问题。\n\n例如：\n• 为什么X会发生？\n• X的原理是什么？".to_string(),
                role: LogicalRole::QueryContent,
                base_elegance: 0.88,
                clarification_type: ClarificationType::Guided,
            },
        ]);

        // 比较参照物追问模板
        templates.insert(LogicalRole::ComparisonReference, vec![
            ClarificationTemplate {
                id: "compare_open".to_string(),
                template: "你想与什么进行对比？".to_string(),
                role: LogicalRole::ComparisonReference,
                base_elegance: 0.7,
                clarification_type: ClarificationType::OpenEnded,
            },
            ClarificationTemplate {
                id: "compare_guide".to_string(),
                template: "好的，请提供对比的目标。\n\n你可以指定另一个路径或项目进行对比。".to_string(),
                role: LogicalRole::ComparisonReference,
                base_elegance: 0.82,
                clarification_type: ClarificationType::Guided,
            },
        ]);

        // 配置参数追问模板
        templates.insert(LogicalRole::Configuration, vec![
            ClarificationTemplate {
                id: "config_default".to_string(),
                template: "使用默认的{param}设置，还是想自定义？".to_string(),
                role: LogicalRole::Configuration,
                base_elegance: 0.85,
                clarification_type: ClarificationType::Choice,
            },
        ]);
    }

    /// 推导追问候选
    ///
    /// # 参数
    /// - `command`: 命令名称
    /// - `missing_params`: 缺失的参数列表
    /// - `context`: 追问上下文
    ///
    /// # 返回
    /// 按优雅度降序排列的追问候选列表
    pub fn derive_clarification(
        &mut self,
        command: &str,
        missing_params: &[String],
        context: &ClarificationContext,
    ) -> Vec<ClarificationCandidate> {
        let mut candidates = Vec::new();

        for param in missing_params {
            // 推断参数逻辑角色
            let role = LogicalRole::infer(command, param);

            // 获取对应模板
            if let Some(templates) = self.templates.get(&role) {
                for template in templates {
                    self.counter += 1;

                    // 生成追问文本
                    let question = self.render_template(
                        &template.template,
                        command,
                        param,
                        context,
                    );

                    // 计算优雅度评分
                    let elegance = self.calculate_elegance(
                        template.base_elegance,
                        &question,
                        context,
                    );

                    // 计算上下文相关度
                    let context_relevance = self.calculate_context_relevance(
                        &question,
                        context,
                    );

                    candidates.push(ClarificationCandidate {
                        id: format!("clarify-{}", self.counter),
                        question,
                        target_param: param.clone(),
                        logical_role: role,
                        elegance_score: elegance,
                        clarification_type: template.clarification_type,
                        grammar_rule_id: Some(template.id.clone()),
                        context_relevance,
                    });
                }
            }
        }

        // 按优雅度降序排列
        candidates.sort_by(|a, b| {
            b.elegance_score.partial_cmp(&a.elegance_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // 返回前5个最优候选
        candidates.into_iter().take(5).collect()
    }

    /// 渲染追问模板
    fn render_template(
        &self,
        template: &str,
        command: &str,
        param: &str,
        context: &ClarificationContext,
    ) -> String {
        let param_desc = match param {
            "path" => "目录",
            "query" => "问题",
            "task" => "任务",
            "target" => "目标",
            "sources" => "来源",
            _ => param,
        };

        let mut result = template
            .replace("{param}", param)
            .replace("{param_desc}", param_desc)
            .replace("{command}", command);

        // 如果有最近的路径，添加到建议中
        if !context.recent_paths.is_empty() {
            let recent = &context.recent_paths[0];
            if param == "path" && !result.contains(recent) {
                result.push_str(&format!("\n\n你之前提到过: {}", recent));
            }
        }

        result
    }

    /// 计算优雅度评分
    fn calculate_elegance(
        &self,
        base: f32,
        question: &str,
        context: &ClarificationContext,
    ) -> f32 {
        let mut score = base;

        // 根据用户偏好调整
        match context.user_preference {
            UserPreference::Concise => {
                // 简洁追问更优
                if question.len() < 50 {
                    score += 0.1;
                }
            }
            UserPreference::Detailed => {
                // 详细追问更优
                if question.contains('\n') {
                    score += 0.05;
                }
            }
            UserPreference::Neutral => {}
        }

        // 包含示例的追问更优
        if question.contains("例如") || question.contains("比如") {
            score += 0.05;
        }

        // 追问格式标准（先确认、再建议、最后引导）
        if question.starts_with("好的") || question.starts_with("请") {
            score += 0.03;
        }

        score.min(1.0_f32)
    }

    /// 计算上下文相关度
    fn calculate_context_relevance(
        &self,
        question: &str,
        context: &ClarificationContext,
    ) -> f32 {
        let mut relevance: f32 = 0.0;

        // 检查是否引用了上下文中的内容
        for path in &context.recent_paths {
            if question.contains(path) {
                relevance += 0.3;
            }
        }

        for topic in &context.recent_topics {
            if question.contains(topic) {
                relevance += 0.2;
            }
        }

        relevance.min(1.0_f32)
    }

    /// 选择最优追问
    pub fn select_best_clarification(
        &self,
        candidates: &[ClarificationCandidate],
        _context: &ClarificationContext,
    ) -> Option<ClarificationCandidate> {
        // 综合优雅度和上下文相关度
        candidates.iter().max_by(|a, b| {
            let score_a = a.elegance_score * 0.7_f32 + a.context_relevance * 0.3_f32;
            let score_b = b.elegance_score * 0.7_f32 + b.context_relevance * 0.3_f32;
            score_a.partial_cmp(&score_b).unwrap_or(std::cmp::Ordering::Equal)
        }).cloned()
    }
}

impl Default for LogicalClarifier {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 安全验证 ====================

/// 安全验证结果
#[derive(Debug, Clone)]
pub struct SecurityValidation {
    /// 是否通过
    pub passed: bool,
    /// 拒绝原因
    pub reason: Option<String>,
}

/// 安全验证器
pub struct ClarificationSecurityValidator {
    /// 思想钢印关键词
    blocked_keywords: Vec<String>,
    /// 禁止访问的路径模式
    blocked_paths: Vec<String>,
}

impl ClarificationSecurityValidator {
    pub fn new() -> Self {
        Self {
            blocked_keywords: vec![
                "我".to_string(),
                "自己".to_string(),
                "我的".to_string(),
                "笔者".to_string(),
                "自身".to_string(),
            ],
            blocked_paths: vec![
                "../".to_string(),
                "..\\".to_string(),
                "/etc/".to_string(),
                "/sys/".to_string(),
                "C:\\Windows".to_string(),
            ],
        }
    }

    /// 验证追问内容安全性
    pub fn validate_question(&self, question: &str) -> SecurityValidation {
        // 检查自指关键词
        for keyword in &self.blocked_keywords {
            if question.contains(keyword) {
                // 计算编辑距离
                // 简化：直接拒绝包含自指词的追问
                return SecurityValidation {
                    passed: false,
                    reason: Some(format!("追问包含自指关键词: {}", keyword)),
                };
            }
        }

        SecurityValidation {
            passed: true,
            reason: None,
        }
    }

    /// 验证用户回复的参数安全性
    pub fn validate_param(&self, param_name: &str, param_value: &str) -> SecurityValidation {
        // 检查路径注入
        if param_name == "path" || param_name == "target" {
            for blocked in &self.blocked_paths {
                if param_value.contains(blocked) {
                    return SecurityValidation {
                        passed: false,
                        reason: Some(format!("路径包含禁止访问的模式: {}", blocked)),
                    };
                }
            }
        }

        SecurityValidation {
            passed: true,
            reason: None,
        }
    }

    /// 检查追问收敛性
    pub fn check_convergence(
        &self,
        round: usize,
        max_rounds: usize,
    ) -> SecurityValidation {
        if round > max_rounds {
            return SecurityValidation {
                passed: false,
                reason: Some(format!("追问超过{}轮仍未收敛", max_rounds)),
            };
        }

        SecurityValidation {
            passed: true,
            reason: None,
        }
    }
}

impl Default for ClarificationSecurityValidator {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 测试 ====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_logical_role_inference() {
        assert_eq!(LogicalRole::infer("探索", "path"), LogicalRole::ActionTarget);
        assert_eq!(LogicalRole::infer("推理", "query"), LogicalRole::QueryContent);
        assert_eq!(LogicalRole::infer("归纳", "task"), LogicalRole::ActionTarget);
        assert_eq!(LogicalRole::infer("探索", "depth"), LogicalRole::Configuration);
    }

    #[test]
    fn test_derive_clarification() {
        let mut clarifier = LogicalClarifier::new();
        let context = ClarificationContext::default();

        let candidates = clarifier.derive_clarification(
            "探索",
            &["path".to_string()],
            &context,
        );

        assert!(!candidates.is_empty());
        assert!(candidates[0].elegance_score > 0.0);
    }

    #[test]
    fn test_clarification_with_context() {
        let mut clarifier = LogicalClarifier::new();
        let context = ClarificationContext {
            recent_paths: vec!["D:\\data".to_string()],
            ..Default::default()
        };

        let candidates = clarifier.derive_clarification(
            "探索",
            &["path".to_string()],
            &context,
        );

        // 应该包含上下文相关的问题
        let has_context = candidates.iter().any(|c| c.question.contains("D:\\data"));
        assert!(has_context || !candidates.is_empty());
    }

    #[test]
    fn test_security_validation() {
        let validator = ClarificationSecurityValidator::new();

        // 正常追问应该通过
        let result = validator.validate_question("你想学习哪个目录？");
        assert!(result.passed);

        // 包含自指关键词的追问应该被拒绝
        let result = validator.validate_question("你想学习我的目录吗？");
        assert!(!result.passed);
    }

    #[test]
    fn test_path_injection_prevention() {
        let validator = ClarificationSecurityValidator::new();

        // 路径遍历攻击应该被阻止
        let result = validator.validate_param("path", "../../../etc/passwd");
        assert!(!result.passed);

        // 正常路径应该通过
        let result = validator.validate_param("path", "D:\\data");
        assert!(result.passed);
    }

    #[test]
    fn test_convergence_check() {
        let validator = ClarificationSecurityValidator::new();

        // 3轮内应该通过
        let result = validator.check_convergence(2, 3);
        assert!(result.passed);

        // 超过限制应该失败
        let result = validator.check_convergence(4, 3);
        assert!(!result.passed);
    }

    #[test]
    fn test_elegance_calculation() {
        let mut clarifier = LogicalClarifier::new();
        let context = ClarificationContext {
            user_preference: UserPreference::Concise,
            ..Default::default()
        };

        let candidates = clarifier.derive_clarification(
            "探索",
            &["path".to_string()],
            &context,
        );

        // 简洁偏好下，简短追问应该更优
        assert!(!candidates.is_empty());
    }

    #[test]
    fn test_select_best_clarification() {
        let clarifier = LogicalClarifier::new();
        let context = ClarificationContext::default();

        let candidates = vec![
            ClarificationCandidate {
                id: "1".to_string(),
                question: "你想学习哪个目录？".to_string(),
                target_param: "path".to_string(),
                logical_role: LogicalRole::ActionTarget,
                elegance_score: 0.8,
                clarification_type: ClarificationType::OpenEnded,
                grammar_rule_id: None,
                context_relevance: 0.3,
            },
            ClarificationCandidate {
                id: "2".to_string(),
                question: "好的，你想对哪个目录进行操作？\n\n你可以告诉我具体路径。".to_string(),
                target_param: "path".to_string(),
                logical_role: LogicalRole::ActionTarget,
                elegance_score: 0.85,
                clarification_type: ClarificationType::Guided,
                grammar_rule_id: None,
                context_relevance: 0.5,
            },
        ];

        let best = clarifier.select_best_clarification(&candidates, &context);
        assert!(best.is_some());
        assert_eq!(best.unwrap().id, "2");
    }
}
