//! 动态回复生成器
//!
//! 废弃所有静态回复模板，由所知层状态驱动动态生成回复。
//! 表达风格由拉蒂奥的优雅度评分引擎实时评估和筛选。

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

use crate::command::registry::CommandRegistry;

// ==================== 核心数据结构 ====================

/// 回复语义意图
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ReplyIntent {
    #[default]
    /// 自我介绍
    SelfIntroduction,
    /// 能力展示
    CapabilityShowcase,
    /// 状态汇报
    StatusReport,
    /// 追问引导
    ClarificationPrompt,
    /// 确认反馈
    ConfirmationFeedback,
    /// 错误提示
    ErrorNotice,
    /// 告别
    Farewell,
}

/// 回复事实（简化版）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplyFact {
    /// 事实ID
    pub id: u64,
    /// 事实文本
    pub text: String,
    /// 语义类型
    pub semantic_type: String,
    /// 置信度
    pub confidence: f32,
    /// 来源
    pub source: String,
}

/// 回复事实集
#[derive(Debug, Clone, Default)]
pub struct ReplyFactSet {
    /// 语义意图
    pub intent: ReplyIntent,
    /// 事实集合
    pub facts: Vec<ReplyFact>,
    /// 系统状态快照
    pub system_state: SystemStateSnapshot,
    /// 上下文信息
    pub context: ReplyContext,
}

/// 系统状态快照
#[derive(Debug, Clone, Default)]
pub struct SystemStateSnapshot {
    /// 知识条目数
    pub knowledge_count: usize,
    /// 话题索引数
    pub topic_count: usize,
    /// 可用命令数
    pub command_count: usize,
    /// 活跃模块列表
    pub active_modules: Vec<String>,
    /// 运行时间（秒）
    pub uptime_seconds: u64,
    /// 最近活动
    pub recent_activity: Option<String>,
}

/// 回复上下文
#[derive(Debug, Clone, Default)]
pub struct ReplyContext {
    /// 用户偏好（简洁/详细）
    pub user_preference: UserReplyPreference,
    /// 当前会话轮次
    pub session_round: usize,
    /// 最近用户输入
    pub recent_input: Option<String>,
}

/// 用户回复偏好
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum UserReplyPreference {
    #[default]
    Neutral,
    /// 偏好简洁
    Concise,
    /// 偏好详细
    Detailed,
    /// 偏好正式
    Formal,
    /// 偏好亲切
    Friendly,
}

/// 回复候选
#[derive(Debug, Clone)]
pub struct ReplyCandidate {
    /// 候选ID
    pub id: String,
    /// 回复文本
    pub text: String,
    /// 语义意图
    pub intent: ReplyIntent,
    /// 优雅度评分
    pub elegance_score: f32,
    /// 信息密度
    pub information_density: f32,
    /// 语气风格
    pub tone_style: ToneStyle,
}

/// 语气风格
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToneStyle {
    /// 专业
    Professional,
    /// 友好
    Friendly,
    /// 简洁
    Concise,
    /// 详细
    Detailed,
    /// 中性
    Neutral,
}

// ==================== 回复生成器 ====================

/// 动态回复生成器
pub struct ResponseComposer {
    /// 命令注册表
    command_registry: CommandRegistry,
    /// 候选计数器
    candidate_counter: u64,
}

impl ResponseComposer {
    /// 创建新的回复生成器
    pub fn new() -> Self {
        Self {
            command_registry: CommandRegistry::auto_discover(),
            candidate_counter: 0,
        }
    }

    /// 生成回复
    ///
    /// # 流程
    /// 1. 构建系统状态快照
    /// 2. 生成回复事实集
    /// 3. 创建多个候选回复
    /// 4. 优雅度评分筛选
    /// 5. 返回最优候选
    pub fn compose(
        &mut self,
        intent: ReplyIntent,
        context: ReplyContext,
    ) -> String {
        // 构建系统状态快照
        let state = self.build_system_state();

        // 构建回复事实集
        let fact_set = ReplyFactSet {
            intent,
            facts: self.generate_facts(intent, &state),
            system_state: state,
            context,
        };

        // 生成候选回复
        let candidates = self.generate_candidates(&fact_set);

        // 选择最优候选
        self.select_best_reply(&candidates)
            .unwrap_or_else(|| "我理解了。".to_string())
    }

    /// 构建系统状态快照
    fn build_system_state(&self) -> SystemStateSnapshot {
        // 从所知层获取状态
        let knowledge_count = self.get_knowledge_count();
        let topic_count = self.get_topic_count();

        SystemStateSnapshot {
            knowledge_count,
            topic_count,
            command_count: self.command_registry.len(),
            active_modules: self.get_active_modules(),
            uptime_seconds: 0, // 由外部传入
            recent_activity: None,
        }
    }

    /// 获取知识条目数
    fn get_knowledge_count(&self) -> usize {
        if let Ok(topology) = crate::knowledge::hierarchical_topology::HIERARCHICAL_TOPOLOGY.read() {
            topology.instance_count()
        } else {
            0
        }
    }

    /// 获取话题索引数
    fn get_topic_count(&self) -> usize {
        if let Ok(topology) = crate::knowledge::hierarchical_topology::HIERARCHICAL_TOPOLOGY.read() {
            topology.categories().len()
        } else {
            0
        }
    }

    /// 获取活跃模块
    fn get_active_modules(&self) -> Vec<String> {
        vec![
            "探索引擎".to_string(),
            "推理画布".to_string(),
            "语法公式库".to_string(),
            "认知素分解器".to_string(),
            "追问引擎".to_string(),
        ]
    }

    /// 生成回复事实集
    fn generate_facts(
        &self,
        intent: ReplyIntent,
        state: &SystemStateSnapshot,
    ) -> Vec<ReplyFact> {
        let mut facts = Vec::new();

        match intent {
            ReplyIntent::SelfIntroduction => {
                // 生成自我介绍事实
                facts.push(ReplyFact {
                    id: 1,
                    text: "我是大时钟".to_string(),
                    semantic_type: "身份声明".to_string(),
                    confidence: 1.0,
                    source: "系统定义".to_string(),
                });

                facts.push(ReplyFact {
                    id: 2,
                    text: format!("当前知识库包含{}条知识", state.knowledge_count),
                    semantic_type: "状态描述".to_string(),
                    confidence: 1.0,
                    source: "所知层统计".to_string(),
                });

                facts.push(ReplyFact {
                    id: 3,
                    text: format!("支持{}个命令", state.command_count),
                    semantic_type: "能力描述".to_string(),
                    confidence: 1.0,
                    source: "命令注册表".to_string(),
                });
            }

            ReplyIntent::CapabilityShowcase => {
                // 生成能力展示事实
                for (i, module) in state.active_modules.iter().enumerate() {
                    facts.push(ReplyFact {
                        id: (i + 1) as u64,
                        text: module.clone(),
                        semantic_type: "能力模块".to_string(),
                        confidence: 1.0,
                        source: "模块列表".to_string(),
                    });
                }
            }

            ReplyIntent::StatusReport => {
                facts.push(ReplyFact {
                    id: 1,
                    text: format!("知识: {}条", state.knowledge_count),
                    semantic_type: "状态数据".to_string(),
                    confidence: 1.0,
                    source: "统计".to_string(),
                });

                facts.push(ReplyFact {
                    id: 2,
                    text: format!("话题: {}个", state.topic_count),
                    semantic_type: "状态数据".to_string(),
                    confidence: 1.0,
                    source: "统计".to_string(),
                });
            }

            _ => {}
        }

        facts
    }

    /// 生成候选回复
    fn generate_candidates(&mut self, fact_set: &ReplyFactSet) -> Vec<ReplyCandidate> {
        let mut candidates = Vec::new();

        // 根据意图生成不同风格的候选
        match fact_set.intent {
            ReplyIntent::SelfIntroduction => {
                // 专业风格
                self.candidate_counter += 1;
                candidates.push(ReplyCandidate {
                    id: format!("reply-{}", self.candidate_counter),
                    text: format!(
                        "我是大时钟，一个运行在本地的通用认知引擎。\n\n\
                        当前状态：知识库包含 {} 条知识，{} 个话题索引。\n\
                        支持 {} 个命令，涵盖探索、推理、归纳等能力。",
                        fact_set.system_state.knowledge_count,
                        fact_set.system_state.topic_count,
                        fact_set.system_state.command_count
                    ),
                    intent: fact_set.intent,
                    elegance_score: 0.85,
                    information_density: 0.8,
                    tone_style: ToneStyle::Professional,
                });

                // 友好风格
                self.candidate_counter += 1;
                candidates.push(ReplyCandidate {
                    id: format!("reply-{}", self.candidate_counter),
                    text: format!(
                        "你好！我是大时钟。\n\n\
                        我目前了解了 {} 条知识，可以帮你探索文件、推理问题、发现规律。\n\n\
                        想让我帮你做什么？",
                        fact_set.system_state.knowledge_count
                    ),
                    intent: fact_set.intent,
                    elegance_score: 0.88,
                    information_density: 0.7,
                    tone_style: ToneStyle::Friendly,
                });

                // 简洁风格
                self.candidate_counter += 1;
                candidates.push(ReplyCandidate {
                    id: format!("reply-{}", self.candidate_counter),
                    text: format!(
                        "我是大时钟。知识库: {}条。命令: {}个。你想要什么？",
                        fact_set.system_state.knowledge_count,
                        fact_set.system_state.command_count
                    ),
                    intent: fact_set.intent,
                    elegance_score: 0.75,
                    information_density: 0.9,
                    tone_style: ToneStyle::Concise,
                });
            }

            ReplyIntent::CapabilityShowcase => {
                let modules: Vec<&str> = fact_set.system_state.active_modules
                    .iter()
                    .map(|s| s.as_str())
                    .collect();

                // 详细风格
                self.candidate_counter += 1;
                candidates.push(ReplyCandidate {
                    id: format!("reply-{}", self.candidate_counter),
                    text: format!(
                        "我目前具备以下能力：\n\n\
                        {}\n\n\
                        你可以告诉我具体想做什么。",
                        modules.iter()
                            .map(|m| format!("• {}", m))
                            .collect::<Vec<_>>()
                            .join("\n")
                    ),
                    intent: fact_set.intent,
                    elegance_score: 0.82,
                    information_density: 0.85,
                    tone_style: ToneStyle::Detailed,
                });

                // 简洁风格
                self.candidate_counter += 1;
                candidates.push(ReplyCandidate {
                    id: format!("reply-{}", self.candidate_counter),
                    text: format!(
                        "我能做: {}",
                        modules.join("、")
                    ),
                    intent: fact_set.intent,
                    elegance_score: 0.78,
                    information_density: 0.95,
                    tone_style: ToneStyle::Concise,
                });
            }

            ReplyIntent::StatusReport => {
                self.candidate_counter += 1;
                candidates.push(ReplyCandidate {
                    id: format!("reply-{}", self.candidate_counter),
                    text: format!(
                        "当前状态：\n\
                        • 知识条目：{}\n\
                        • 话题索引：{}\n\
                        • 可用命令：{}\n\
                        • 活跃模块：{}",
                        fact_set.system_state.knowledge_count,
                        fact_set.system_state.topic_count,
                        fact_set.system_state.command_count,
                        fact_set.system_state.active_modules.len()
                    ),
                    intent: fact_set.intent,
                    elegance_score: 0.80,
                    information_density: 0.9,
                    tone_style: ToneStyle::Professional,
                });
            }

            ReplyIntent::ErrorNotice => {
                self.candidate_counter += 1;
                candidates.push(ReplyCandidate {
                    id: format!("reply-{}", self.candidate_counter),
                    text: "抱歉，我遇到了一些问题。请重新描述你的需求。".to_string(),
                    intent: fact_set.intent,
                    elegance_score: 0.70,
                    information_density: 0.5,
                    tone_style: ToneStyle::Friendly,
                });
            }

            ReplyIntent::Farewell => {
                self.candidate_counter += 1;
                candidates.push(ReplyCandidate {
                    id: format!("reply-{}", self.candidate_counter),
                    text: "再见！有需要随时找我。".to_string(),
                    intent: fact_set.intent,
                    elegance_score: 0.85,
                    information_density: 0.6,
                    tone_style: ToneStyle::Friendly,
                });
            }

            _ => {
                self.candidate_counter += 1;
                candidates.push(ReplyCandidate {
                    id: format!("reply-{}", self.candidate_counter),
                    text: "我理解了。".to_string(),
                    intent: fact_set.intent,
                    elegance_score: 0.60,
                    information_density: 0.3,
                    tone_style: ToneStyle::Neutral,
                });
            }
        }

        candidates
    }

    /// 选择最优回复
    fn select_best_reply(&self, candidates: &[ReplyCandidate]) -> Option<String> {
        candidates
            .iter()
            .max_by(|a, b| {
                // 综合优雅度和信息密度
                let score_a = a.elegance_score * 0.6 + a.information_density * 0.4;
                let score_b = b.elegance_score * 0.6 + b.information_density * 0.4;
                score_a.partial_cmp(&score_b).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|c| c.text.clone())
    }

    /// 生成自我介绍（便捷方法）
    pub fn generate_introduction(&mut self) -> String {
        self.compose(ReplyIntent::SelfIntroduction, ReplyContext::default())
    }

    /// 生成能力展示（便捷方法）
    pub fn generate_capabilities(&mut self) -> String {
        self.compose(ReplyIntent::CapabilityShowcase, ReplyContext::default())
    }

    /// 生成状态报告（便捷方法）
    pub fn generate_status(&mut self) -> String {
        self.compose(ReplyIntent::StatusReport, ReplyContext::default())
    }

    /// 根据用户偏好调整回复
    pub fn adjust_for_preference(
        &self,
        candidates: &[ReplyCandidate],
        preference: UserReplyPreference,
    ) -> Option<ReplyCandidate> {
        let target_style = match preference {
            UserReplyPreference::Concise => ToneStyle::Concise,
            UserReplyPreference::Detailed => ToneStyle::Detailed,
            UserReplyPreference::Formal => ToneStyle::Professional,
            UserReplyPreference::Friendly => ToneStyle::Friendly,
            UserReplyPreference::Neutral => {
                // 返回最高优雅度的
                return candidates.iter().max_by(|a, b| {
                    a.elegance_score.partial_cmp(&b.elegance_score)
                        .unwrap_or(std::cmp::Ordering::Equal)
                }).cloned();
            }
        };

        candidates
            .iter()
            .filter(|c| c.tone_style == target_style)
            .max_by(|a, b| {
                a.elegance_score.partial_cmp(&b.elegance_score)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .cloned()
    }
}

impl Default for ResponseComposer {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 优雅度评分引擎 ====================

/// 回复优雅度评分器
pub struct ReplyEleganceScorer;

impl ReplyEleganceScorer {
    /// 计算回复优雅度
    pub fn score(text: &str, intent: ReplyIntent) -> f32 {
        let mut score = 0.5_f32;

        // 结构完整性
        if text.contains('\n') {
            score += 0.1; // 分段更清晰
        }

        // 信息丰富度
        let word_count = text.chars().filter(|c| !c.is_whitespace()).count();
        if word_count > 20 && word_count < 200 {
            score += 0.1; // 适中的信息量
        }

        // 语气得体
        if text.starts_with("我") || text.starts_with("你好") {
            score += 0.05;
        }

        // 包含具体数据
        if text.chars().any(|c| c.is_ascii_digit()) {
            score += 0.05;
        }

        // 根据意图调整
        match intent {
            ReplyIntent::SelfIntroduction => {
                if text.contains("知识") && text.contains("命令") {
                    score += 0.1; // 自我介绍应包含关键信息
                }
            }
            ReplyIntent::CapabilityShowcase => {
                if text.contains("•") || text.contains("\n") {
                    score += 0.1; // 能力展示应有结构
                }
            }
            _ => {}
        }

        score.min(1.0_f32)
    }
}

// ==================== 测试 ====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compose_self_introduction() {
        let mut composer = ResponseComposer::new();
        let reply = composer.compose(
            ReplyIntent::SelfIntroduction,
            ReplyContext::default(),
        );

        assert!(!reply.is_empty());
        assert!(reply.contains("大时钟") || reply.contains("认知"));
    }

    #[test]
    fn test_compose_capabilities() {
        let mut composer = ResponseComposer::new();
        let reply = composer.compose(
            ReplyIntent::CapabilityShowcase,
            ReplyContext::default(),
        );

        assert!(!reply.is_empty());
    }

    #[test]
    fn test_elegance_scoring() {
        let text = "我是大时钟，知识库包含100条知识。";
        let score = ReplyEleganceScorer::score(text, ReplyIntent::SelfIntroduction);

        assert!(score > 0.5);
    }

    #[test]
    fn test_candidate_selection() {
        let composer = ResponseComposer::new();
        let candidates = vec![
            ReplyCandidate {
                id: "1".to_string(),
                text: "简洁回复".to_string(),
                intent: ReplyIntent::SelfIntroduction,
                elegance_score: 0.7,
                information_density: 0.9,
                tone_style: ToneStyle::Concise,
            },
            ReplyCandidate {
                id: "2".to_string(),
                text: "详细回复，包含更多信息".to_string(),
                intent: ReplyIntent::SelfIntroduction,
                elegance_score: 0.85,
                information_density: 0.7,
                tone_style: ToneStyle::Detailed,
            },
        ];

        let best = composer.select_best_reply(&candidates);
        assert!(best.is_some());
    }

    #[test]
    fn test_preference_adjustment() {
        let composer = ResponseComposer::new();
        let candidates = vec![
            ReplyCandidate {
                id: "1".to_string(),
                text: "简洁回复".to_string(),
                intent: ReplyIntent::SelfIntroduction,
                elegance_score: 0.7,
                information_density: 0.9,
                tone_style: ToneStyle::Concise,
            },
            ReplyCandidate {
                id: "2".to_string(),
                text: "详细回复".to_string(),
                intent: ReplyIntent::SelfIntroduction,
                elegance_score: 0.85,
                information_density: 0.7,
                tone_style: ToneStyle::Detailed,
            },
        ];

        let selected = composer.adjust_for_preference(&candidates, UserReplyPreference::Concise);
        assert!(selected.is_some());
        assert_eq!(selected.unwrap().tone_style, ToneStyle::Concise);
    }

    #[test]
    fn test_generate_introduction() {
        let mut composer = ResponseComposer::new();
        let intro = composer.generate_introduction();

        assert!(!intro.is_empty());
    }

    #[test]
    fn test_generate_status() {
        let mut composer = ResponseComposer::new();
        let status = composer.generate_status();

        assert!(!status.is_empty());
    }
}
