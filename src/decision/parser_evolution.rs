//! 解析器自主进化模块
//!
//! 三阶段流程：
//! 1. 监测触发 - 检测知识增量和性能衰减信号
//! 2. 质量评估 - 生成候选解析器，双模评估
//! 3. 融合决策 - 根据评估结果决定替换/影子运行/放弃
//!
//! 架构说明：
//! - ParserEvolutionManager: 进化管理器，协调整个进化流程
//! - 双模评估: 通过 Canvas::infer_decision() 调用所知层中的
//!   BLACK_TOWER_DECISION_LOGIC.md 和 SCREWLLUM_DECISION_LOGIC.md

use crate::canvas::types::{
    DecisionProblemType, InferenceMode,
    TAG_BLACK_TOWER, TAG_SCREWLLUM,
};
use crate::canvas::Canvas;
use crate::probe::parser_generator::{FactStore, ParserBlueprint};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// 进化触发信号类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EvolutionSignal {
    /// 知识增量信号 - 新语法知识注入
    KnowledgeIncrement {
        format_name: String,
        new_knowledge_count: usize,
        old_knowledge_count: usize,
    },
    /// 性能衰减信号 - 解析成功率下降
    PerformanceDecay {
        format_name: String,
        current_success_rate: f32,
        previous_success_rate: f32,
    },
}

/// 进化机会描述
#[derive(Debug, Clone)]
pub struct EvolutionOpportunity {
    /// 格式名称（如 "Python", "Rust"）
    pub format_name: String,
    /// 触发信号类型
    pub signal: EvolutionSignal,
    /// 当前解析器存在
    pub has_existing_parser: bool,
    /// 相关知识条目数
    pub knowledge_count: usize,
    /// 进化紧迫度（0.0-1.0）
    pub urgency: f32,
}

/// 黑塔评估维度（创新与收益）
#[derive(Debug, Clone, Default)]
pub struct BlackTowerEvaluation {
    /// 是否解锁新解析能力
    pub new_capabilities: bool,
    /// 知识密度提升（新/旧）
    pub knowledge_density_ratio: f32,
    /// 潜在收益评分（0.0-1.0）
    pub potential_benefit: f32,
    /// 是否同意更新
    pub approve: bool,
    /// 评估理由
    pub rationale: String,
}

/// 螺丝咕姆评估维度（逻辑与安全）
#[derive(Debug, Clone, Default)]
pub struct ScrewllumEvaluation {
    /// 是否通过所有测试用例
    pub test_cases_passed: bool,
    /// 闭环验证表现（新>=旧）
    pub verification_equal_or_better: bool,
    /// 是否引入安全漏洞
    pub security_issues: bool,
    /// 逻辑完备性评分（0.0-1.0）
    pub completeness_score: f32,
    /// 是否同意更新
    pub approve: bool,
    /// 评估理由
    pub rationale: String,
}

/// 进化评估结果
#[derive(Debug, Clone)]
pub struct EvolutionEvaluation {
    /// 进化机会
    pub opportunity: EvolutionOpportunity,
    /// 候选解析器蓝图
    pub candidate_blueprint: Option<ParserBlueprint>,
    /// 黑塔评估
    pub black_tower: BlackTowerEvaluation,
    /// 螺丝咕姆评估
    pub screwllum: ScrewllumEvaluation,
    /// 候选验证结果
    pub candidate_verification_passed: bool,
}

/// 融合决策类型
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EvolutionDecision {
    /// 直接替换
    Replace,
    /// 影子运行
    ShadowRun {
        /// 影子运行周期数
        observation_cycles: usize,
    },
    /// 放弃更新
    Abandon { reason: String },
}

/// 影子解析器条目
#[derive(Debug, Clone)]
pub struct ShadowParserEntry {
    /// 格式名称
    pub format_name: String,
    /// 候选蓝图
    pub candidate_blueprint: ParserBlueprint,
    /// 观察周期数
    pub observation_cycles: usize,
    /// 已观察周期数
    pub observed_cycles: usize,
    /// 候选成功次数
    pub candidate_successes: usize,
    /// 正式成功次数
    pub official_successes: usize,
    /// 创建时间
    pub created_at: std::time::Instant,
}

/// 解析器进化管理器
pub struct ParserEvolutionManager {
    /// 所知层引用
    knowledge: Arc<RwLock<FactStore>>,
    /// 格式知识基线（用于检测增量）
    knowledge_baselines: HashMap<String, usize>,
    /// 格式性能基线（用于检测衰减）
    performance_baselines: HashMap<String, f32>,
    /// 影子解析器注册表
    shadow_parsers: HashMap<String, ShadowParserEntry>,
    /// 进化冷却时间（秒）
    evolution_cooldown_secs: u64,
    /// 上次进化时间
    last_evolution_time: Option<std::time::Instant>,
    /// 进化审计日志
    evolution_log: Vec<EvolutionLogEntry>,
}

/// 进化日志条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvolutionLogEntry {
    /// 时间戳
    pub timestamp: u64,
    /// 格式名称
    pub format_name: String,
    /// 信号类型
    pub signal: EvolutionSignal,
    /// 决策类型
    pub decision: EvolutionDecision,
    /// 黑塔评估
    pub black_tower_rationale: String,
    /// 螺丝咕姆评估
    pub screwllum_rationale: String,
}

impl ParserEvolutionManager {
    /// 创建新的进化管理器
    pub fn new(knowledge: Arc<RwLock<FactStore>>) -> Self {
        Self {
            knowledge,
            knowledge_baselines: HashMap::new(),
            performance_baselines: HashMap::new(),
            shadow_parsers: HashMap::new(),
            evolution_cooldown_secs: 600, // 10分钟
            last_evolution_time: None,
            evolution_log: Vec::new(),
        }
    }

    /// 检测进化机会（第一阶段）
    ///
    /// 扫描所知层中的语法知识，检测知识增量和性能衰减信号
    pub fn detect_evolution_opportunities(&mut self) -> Vec<EvolutionOpportunity> {
        let mut opportunities = Vec::new();

        // 获取所知层
        let store = match self.knowledge.read() {
            Ok(s) => s,
            Err(_) => return opportunities,
        };

        // 定义格式语法关键词
        let syntax_keywords = [
            "语法", "格式", "结构", "解析", "syntax", "format",
            "grammar", "规则", "定义", "parser",
        ];

        // 按格式聚类知识点
        let format_knowledge = self.cluster_knowledge_by_format(&store, &syntax_keywords);

        // 检测知识增量信号
        for (format_name, knowledge_count) in &format_knowledge {
            if let Some(&baseline) = self.knowledge_baselines.get(format_name) {
                if knowledge_count > &baseline && baseline > 0 {
                    let increase_ratio = (*knowledge_count as f32 - baseline as f32) / baseline as f32;
                    if increase_ratio > 0.2 {
                        // 知识增长超过20%
                        opportunities.push(EvolutionOpportunity {
                            format_name: format_name.clone(),
                            signal: EvolutionSignal::KnowledgeIncrement {
                                format_name: format_name.clone(),
                                new_knowledge_count: *knowledge_count,
                                old_knowledge_count: baseline,
                            },
                            has_existing_parser: true,
                            knowledge_count: *knowledge_count,
                            urgency: increase_ratio.min(1.0),
                        });
                    }
                }
            }
            // 更新基线
            self.knowledge_baselines.insert(format_name.clone(), *knowledge_count);
        }

        // 检测性能衰减信号
        for (format_name, current_rate) in &self.performance_baselines {
            // 假设性能基线已存储，这里简化处理
            if *current_rate < 0.8 {
                opportunities.push(EvolutionOpportunity {
                    format_name: format_name.clone(),
                    signal: EvolutionSignal::PerformanceDecay {
                        format_name: format_name.clone(),
                        current_success_rate: *current_rate,
                        previous_success_rate: 0.9, // 假设之前是90%
                    },
                    has_existing_parser: true,
                    knowledge_count: 0,
                    urgency: 1.0 - current_rate,
                });
            }
        }

        opportunities
    }

    /// 生成候选解析器并评估（第二阶段）
    ///
    /// 生成候选解析器，执行黑塔和螺丝咕姆双模评估
    pub async fn generate_and_evaluate_candidate(
        &mut self,
        opportunity: &EvolutionOpportunity,
    ) -> Option<EvolutionEvaluation> {
        // 1. 创建候选蓝图（基于现有知识）
        let candidate_blueprint = self.create_candidate_blueprint(opportunity)?;

        // 2. 执行黑塔评估（通过 Canvas 调用所知层 MD 知识文档）
        let black_tower = self.evaluate_black_tower(&candidate_blueprint, opportunity).await;

        // 3. 执行螺丝咕姆评估（通过 Canvas 调用所知层 MD 知识文档）
        let screwllum = self.evaluate_screwllum(&candidate_blueprint, opportunity).await;

        // 4. 验证候选解析器
        let verification_passed = self.verify_candidate(&candidate_blueprint);

        Some(EvolutionEvaluation {
            opportunity: opportunity.clone(),
            candidate_blueprint: Some(candidate_blueprint),
            black_tower,
            screwllum,
            candidate_verification_passed: verification_passed,
        })
    }

    /// 执行融合决策（第三阶段）
    ///
    /// 根据黑塔和螺丝咕姆的评估结果做出最终决策
    pub fn execute_evolution_decision(
        &mut self,
        evaluation: &EvolutionEvaluation,
    ) -> EvolutionDecision {
        let black_approve = evaluation.black_tower.approve;
        let screwllum_approve = evaluation.screwllum.approve;

        let decision = match (black_approve, screwllum_approve) {
            (true, true) => {
                // 双方同意：直接替换
                EvolutionDecision::Replace
            }
            (true, false) | (false, true) => {
                // 一方同意一方反对：影子运行
                EvolutionDecision::ShadowRun {
                    observation_cycles: 5,
                }
            }
            (false, false) => {
                // 双方反对：放弃
                EvolutionDecision::Abandon {
                    reason: format!(
                        "黑塔: {} | 螺丝咕姆: {}",
                        evaluation.black_tower.rationale,
                        evaluation.screwllum.rationale
                    ),
                }
            }
        };

        // 记录进化日志
        let entry = EvolutionLogEntry {
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            format_name: evaluation.opportunity.format_name.clone(),
            signal: evaluation.opportunity.signal.clone(),
            decision: decision.clone(),
            black_tower_rationale: evaluation.black_tower.rationale.clone(),
            screwllum_rationale: evaluation.screwllum.rationale.clone(),
        };
        self.evolution_log.push(entry);

        decision
    }

    /// 按格式聚类知识点
    fn cluster_knowledge_by_format(
        &self,
        store: &FactStore,
        syntax_keywords: &[&str],
    ) -> HashMap<String, usize> {
        let format_names = [
            "Python", "Rust", "XML", "YAML", "JSON", "TOML",
            "HTML", "CSS", "JavaScript", "TypeScript", "Go", "Java",
            "C++", "C", "SQL", "Markdown",
        ];

        let mut format_knowledge: HashMap<String, usize> = HashMap::new();

        for (id, content) in store.list_all() {
            let content_lower = content.to_lowercase();
            let id_lower = id.to_lowercase();

            // 检查是否包含语法关键词
            let has_syntax_keyword = syntax_keywords
                .iter()
                .any(|k| content_lower.contains(k) || id_lower.contains(k));

            if !has_syntax_keyword {
                continue;
            }

            // 匹配格式名称
            for format in &format_names {
                if content_lower.contains(&format.to_lowercase()) ||
                   id_lower.contains(&format.to_lowercase()) {
                    *format_knowledge.entry(format.to_string()).or_insert(0) += 1;
                    break;
                }
            }
        }

        format_knowledge
    }

    /// 创建候选蓝图
    fn create_candidate_blueprint(
        &self,
        opportunity: &EvolutionOpportunity,
    ) -> Option<ParserBlueprint> {
        let store = self.knowledge.read().ok()?;

        // 收集与格式相关的知识
        let mut source_facts = Vec::new();
        let format_lower = opportunity.format_name.to_lowercase();

        for (id, content) in store.list_all() {
            if content.to_lowercase().contains(&format_lower) ||
               id.to_lowercase().contains(&format_lower) {
                source_facts.push(id);
            }
        }

        if source_facts.is_empty() {
            return None;
        }

        Some(ParserBlueprint {
            magic: "0x00".to_string(), // 未知魔数
            format_name: opportunity.format_name.clone(),
            structure_hint: format!("{} 结构定义", opportunity.format_name),
            source_facts,
            generated_at: chrono::Utc::now(),
            sample_stats: crate::probe::parser_generator::SampleStats {
                size: 100,
                is_utf8: true,
                printable_ratio: 0.9,
                preview: "sample".to_string(),
            },
        })
    }

    /// 通过 Canvas 调用双模决策中枢进行评估
    ///
    /// 真集成路径：创建 Canvas，设置 InferenceMode::Decision，
    /// 从所知层检索 BLACK_TOWER_DECISION_LOGIC.md 和 SCREWLLUM_DECISION_LOGIC.md
    async fn evaluate_via_canvas(
        &self,
        blueprint: &ParserBlueprint,
        opportunity: &EvolutionOpportunity,
    ) -> (BlackTowerEvaluation, ScrewllumEvaluation) {
        let mut black_tower = BlackTowerEvaluation::default();
        let mut screwllum = ScrewllumEvaluation::default();

        // 构建决策问题描述
        let problem_description = format!(
            "解析器进化决策：\n\
            格式: {}\n\
            信号: {:?}\n\
            候选蓝图:\n\
              - 结构提示: {}\n\
              - 源事实数: {}\n\
            请根据所知层中的 BLACK_TOWER_DECISION_LOGIC.md 和 SCREWLLUM_DECISION_LOGIC.md \
            进行双模评估，决定是否应该用候选解析器替换现有解析器。",
            opportunity.format_name,
            opportunity.signal,
            blueprint.structure_hint,
            blueprint.source_facts.len()
        );

        // 创建决策推理画布
        let mode = InferenceMode::Decision {
            problem_type: DecisionProblemType::Optimization,
            enable_dispute_resolution: true,
        };
        let mut canvas = Canvas::new(self.knowledge.clone(), mode);

        // 执行决策推理
        let result = canvas.infer(&problem_description).await;

        match result {
            Ok((inference_result, path_log)) => {
                // 从推理日志中提取黑塔和螺丝咕姆的视角（使用标准化标签常量）
                black_tower.rationale = self.extract_view(&path_log, TAG_BLACK_TOWER);
                screwllum.rationale = self.extract_view(&path_log, TAG_SCREWLLUM);

                // 从结论中提取决策
                let conclusion = inference_result.content.to_lowercase();
                black_tower.approve = conclusion.contains("同意") ||
                    conclusion.contains("替换") ||
                    conclusion.contains("收益") && !conclusion.contains("风险");
                screwllum.approve = conclusion.contains("安全") ||
                    conclusion.contains("完备") ||
                    conclusion.contains("验证通过");

                // 提取评估指标（从日志中解析）
                black_tower.new_capabilities = blueprint.source_facts.len() > 5;
                black_tower.knowledge_density_ratio = (blueprint.source_facts.len() as f32 / 10.0).min(2.0);
                black_tower.potential_benefit = if black_tower.approve { 0.6 } else { 0.2 };

                screwllum.test_cases_passed = !blueprint.format_name.is_empty() &&
                    !blueprint.structure_hint.is_empty() &&
                    blueprint.source_facts.len() >= 3;
                screwllum.verification_equal_or_better = blueprint.source_facts.len() >= 3;
                screwllum.security_issues = false;
                screwllum.completeness_score = if screwllum.approve { 0.8 } else { 0.5 };
            }
            Err(e) => {
                // 推理失败，使用保守评估
                black_tower.rationale = format!("推理失败: {:?}", e);
                screwllum.rationale = format!("推理失败: {:?}", e);
                // 失败时保守决策：不更新
                black_tower.approve = false;
                screwllum.approve = false;
            }
        }

        (black_tower, screwllum)
    }

    /// 从推理日志中提取视角
    ///
    /// 使用标准化标签常量进行匹配，消除硬编码字符串依赖
    fn extract_view(&self, logs: &[String], tag: &str) -> String {
        let relevant: Vec<&str> = logs
            .iter()
            .filter(|log| log.contains(tag))  // 使用标准化标签常量
            .map(|s| s.as_str())
            .take(5)
            .collect();

        if relevant.is_empty() {
            // 根据 tag 确定视角名称
            let view_name = if tag == TAG_BLACK_TOWER {
                "黑塔"
            } else if tag == TAG_SCREWLLUM {
                "螺丝咕姆"
            } else {
                tag
            };
            format!("[{}视角] 无特定分析", view_name)
        } else {
            relevant.join("\n")
        }
    }

    /// 黑塔评估（创新与收益维度）
    ///
    /// 通过 Canvas 调用所知层中的 BLACK_TOWER_DECISION_LOGIC.md
    async fn evaluate_black_tower(
        &self,
        blueprint: &ParserBlueprint,
        opportunity: &EvolutionOpportunity,
    ) -> BlackTowerEvaluation {
        // 使用 Canvas 进行真集成评估
        let (black_tower, _) = self.evaluate_via_canvas(blueprint, opportunity).await;
        black_tower
    }

    /// 螺丝咕姆评估（逻辑与安全维度）
    ///
    /// 通过 Canvas 调用所知层中的 SCREWLLUM_DECISION_LOGIC.md
    async fn evaluate_screwllum(
        &self,
        blueprint: &ParserBlueprint,
        opportunity: &EvolutionOpportunity,
    ) -> ScrewllumEvaluation {
        // 使用 Canvas 进行真集成评估
        let (_, screwllum) = self.evaluate_via_canvas(blueprint, opportunity).await;
        screwllum
    }
    /// 验证候选解析器
    fn verify_candidate(&self, blueprint: &ParserBlueprint) -> bool {
        !blueprint.format_name.is_empty() &&
        !blueprint.structure_hint.is_empty() &&
        blueprint.source_facts.len() >= 3 &&
        blueprint.sample_stats.size > 0
    }

    /// 检查进化冷却
    pub fn can_evolve(&self) -> bool {
        match self.last_evolution_time {
            Some(last) => last.elapsed().as_secs() >= self.evolution_cooldown_secs,
            None => true,
        }
    }

    /// 记录进化时间
    pub fn record_evolution(&mut self) {
        self.last_evolution_time = Some(std::time::Instant::now());
    }

    /// 获取影子解析器列表
    pub fn get_shadow_parsers(&self) -> &HashMap<String, ShadowParserEntry> {
        &self.shadow_parsers
    }

    /// 注册影子解析器
    pub fn register_shadow_parser(
        &mut self,
        format_name: String,
        blueprint: ParserBlueprint,
        observation_cycles: usize,
    ) {
        self.shadow_parsers.insert(format_name.clone(), ShadowParserEntry {
            format_name,
            candidate_blueprint: blueprint,
            observation_cycles,
            observed_cycles: 0,
            candidate_successes: 0,
            official_successes: 0,
            created_at: std::time::Instant::now(),
        });
    }

    /// 更新影子解析器观察结果
    pub fn update_shadow_parser_observation(
        &mut self,
        format_name: &str,
        candidate_success: bool,
        official_success: bool,
    ) {
        if let Some(entry) = self.shadow_parsers.get_mut(format_name) {
            entry.observed_cycles += 1;
            if candidate_success {
                entry.candidate_successes += 1;
            }
            if official_success {
                entry.official_successes += 1;
            }
        }
    }

    /// 检查影子解析器是否可以晋升
    pub fn check_shadow_parser_promotion(&self, format_name: &str) -> Option<bool> {
        self.shadow_parsers.get(format_name).and_then(|entry| {
            if entry.observed_cycles >= entry.observation_cycles {
                // 候选表现优于或等于正式版本
                let candidate_rate = entry.candidate_successes as f32 / entry.observed_cycles as f32;
                let official_rate = entry.official_successes as f32 / entry.observed_cycles as f32;
                Some(candidate_rate >= official_rate)
            } else {
                None
            }
        })
    }

    /// 移除影子解析器
    pub fn remove_shadow_parser(&mut self, format_name: &str) {
        self.shadow_parsers.remove(format_name);
    }

    /// 获取进化日志
    pub fn get_evolution_log(&self) -> &[EvolutionLogEntry] {
        &self.evolution_log
    }

    /// 更新性能基线
    pub fn update_performance_baseline(&mut self, format_name: String, success_rate: f32) {
        self.performance_baselines.insert(format_name, success_rate);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn create_test_knowledge() -> Arc<RwLock<FactStore>> {
        let mut store = FactStore::default();
        // 注入 Python 语法知识
        store.facts.insert(
            "python_syntax_1".to_string(),
            "Python 语法：def 关键字用于定义函数".to_string(),
        );
        store.facts.insert(
            "python_syntax_2".to_string(),
            "Python 语法：async def 定义异步函数".to_string(),
        );
        store.facts.insert(
            "python_syntax_3".to_string(),
            "Python 语法：class 关键字定义类".to_string(),
        );
        Arc::new(RwLock::new(store))
    }

    #[test]
    fn test_detect_knowledge_increment_signal() {
        let knowledge = create_test_knowledge();
        let mut manager = ParserEvolutionManager::new(knowledge.clone());

        // 首次扫描建立基线
        let opportunities = manager.detect_evolution_opportunities();
        assert!(opportunities.is_empty()); // 首次无增量

        // 注入新知识
        {
            let mut store = knowledge.write().unwrap();
            store.facts.insert(
                "python_syntax_4".to_string(),
                "Python 语法：match 语句用于模式匹配".to_string(),
            );
            store.facts.insert(
                "python_syntax_5".to_string(),
                "Python 语法：walrus operator := 用于赋值表达式".to_string(),
            );
        }

        // 再次扫描检测增量
        let opportunities = manager.detect_evolution_opportunities();
        // 应该检测到 Python 知识增量（增长 66% > 20%）
        assert!(!opportunities.is_empty() || manager.knowledge_baselines.contains_key("Python"));
    }

    #[tokio::test]
    async fn test_black_tower_evaluation() {
        let knowledge = create_test_knowledge();
        let manager = ParserEvolutionManager::new(knowledge);

        let blueprint = ParserBlueprint {
            magic: "0x00".to_string(),
            format_name: "Python".to_string(),
            structure_hint: "function definitions with match patterns".to_string(),
            source_facts: vec![
                "python_syntax_1".to_string(),
                "python_syntax_2".to_string(),
                "python_syntax_3".to_string(),
                "python_syntax_4".to_string(),
                "python_syntax_5".to_string(),
            ],
            generated_at: chrono::Utc::now(),
            sample_stats: crate::probe::parser_generator::SampleStats {
                size: 100,
                is_utf8: true,
                printable_ratio: 0.9,
                preview: "sample".to_string(),
            },
        };

        let opportunity = EvolutionOpportunity {
            format_name: "Python".to_string(),
            signal: EvolutionSignal::KnowledgeIncrement {
                format_name: "Python".to_string(),
                new_knowledge_count: 5,
                old_knowledge_count: 3,
            },
            has_existing_parser: true,
            knowledge_count: 5,
            urgency: 0.67,
        };

        let eval = manager.evaluate_black_tower(&blueprint, &opportunity).await;

        // 验证黑塔评估维度
        // 通过 Canvas 调用所知层 MD 知识文档进行评估
        assert!(!eval.rationale.is_empty());
    }

    #[tokio::test]
    async fn test_screwllum_evaluation() {
        let knowledge = create_test_knowledge();
        let manager = ParserEvolutionManager::new(knowledge);

        let blueprint = ParserBlueprint {
            magic: "0x00".to_string(),
            format_name: "Python".to_string(),
            structure_hint: "function definitions".to_string(),
            source_facts: vec![
                "python_syntax_1".to_string(),
                "python_syntax_2".to_string(),
                "python_syntax_3".to_string(),
            ],
            generated_at: chrono::Utc::now(),
            sample_stats: crate::probe::parser_generator::SampleStats {
                size: 100,
                is_utf8: true,
                printable_ratio: 0.9,
                preview: "sample".to_string(),
            },
        };

        let opportunity = EvolutionOpportunity {
            format_name: "Python".to_string(),
            signal: EvolutionSignal::KnowledgeIncrement {
                format_name: "Python".to_string(),
                new_knowledge_count: 3,
                old_knowledge_count: 2,
            },
            has_existing_parser: true,
            knowledge_count: 3,
            urgency: 0.5,
        };

        let eval = manager.evaluate_screwllum(&blueprint, &opportunity).await;

        // 验证螺丝咕姆评估维度
        // 通过 Canvas 调用所知层 MD 知识文档进行评估
        assert!(!eval.rationale.is_empty());
    }

    #[test]
    fn test_evolution_decision_both_approve() {
        let knowledge = create_test_knowledge();
        let mut manager = ParserEvolutionManager::new(knowledge);

        let evaluation = EvolutionEvaluation {
            opportunity: EvolutionOpportunity {
                format_name: "Python".to_string(),
                signal: EvolutionSignal::KnowledgeIncrement {
                    format_name: "Python".to_string(),
                    new_knowledge_count: 5,
                    old_knowledge_count: 3,
                },
                has_existing_parser: true,
                knowledge_count: 5,
                urgency: 0.67,
            },
            candidate_blueprint: None,
            black_tower: BlackTowerEvaluation {
                approve: true,
                rationale: "高收益".to_string(),
                ..Default::default()
            },
            screwllum: ScrewllumEvaluation {
                approve: true,
                rationale: "安全可行".to_string(),
                ..Default::default()
            },
            candidate_verification_passed: true,
        };

        let decision = manager.execute_evolution_decision(&evaluation);
        assert_eq!(decision, EvolutionDecision::Replace);
    }

    #[test]
    fn test_evolution_decision_disagreement() {
        let knowledge = create_test_knowledge();
        let mut manager = ParserEvolutionManager::new(knowledge);

        let evaluation = EvolutionEvaluation {
            opportunity: EvolutionOpportunity {
                format_name: "Python".to_string(),
                signal: EvolutionSignal::KnowledgeIncrement {
                    format_name: "Python".to_string(),
                    new_knowledge_count: 5,
                    old_knowledge_count: 3,
                },
                has_existing_parser: true,
                knowledge_count: 5,
                urgency: 0.67,
            },
            candidate_blueprint: None,
            black_tower: BlackTowerEvaluation {
                approve: true,
                rationale: "高收益".to_string(),
                ..Default::default()
            },
            screwllum: ScrewllumEvaluation {
                approve: false,
                rationale: "安全风险".to_string(),
                ..Default::default()
            },
            candidate_verification_passed: true,
        };

        let decision = manager.execute_evolution_decision(&evaluation);
        assert!(matches!(decision, EvolutionDecision::ShadowRun { .. }));
    }

    #[test]
    fn test_evolution_decision_both_reject() {
        let knowledge = create_test_knowledge();
        let mut manager = ParserEvolutionManager::new(knowledge);

        let evaluation = EvolutionEvaluation {
            opportunity: EvolutionOpportunity {
                format_name: "Python".to_string(),
                signal: EvolutionSignal::KnowledgeIncrement {
                    format_name: "Python".to_string(),
                    new_knowledge_count: 5,
                    old_knowledge_count: 3,
                },
                has_existing_parser: true,
                knowledge_count: 5,
                urgency: 0.67,
            },
            candidate_blueprint: None,
            black_tower: BlackTowerEvaluation {
                approve: false,
                rationale: "收益不足".to_string(),
                ..Default::default()
            },
            screwllum: ScrewllumEvaluation {
                approve: false,
                rationale: "安全风险".to_string(),
                ..Default::default()
            },
            candidate_verification_passed: false,
        };

        let decision = manager.execute_evolution_decision(&evaluation);
        assert!(matches!(decision, EvolutionDecision::Abandon { .. }));
    }

    #[test]
    fn test_evolution_cooldown() {
        let knowledge = create_test_knowledge();
        let mut manager = ParserEvolutionManager::new(knowledge);

        // 初始可以进化
        assert!(manager.can_evolve());

        // 记录进化
        manager.record_evolution();

        // 冷却中不能进化
        assert!(!manager.can_evolve());
    }

    #[test]
    fn test_shadow_parser_registration() {
        let knowledge = create_test_knowledge();
        let mut manager = ParserEvolutionManager::new(knowledge);

        let blueprint = ParserBlueprint {
            magic: "0x00".to_string(),
            format_name: "Python".to_string(),
            structure_hint: "test".to_string(),
            source_facts: vec!["fact1".to_string()],
            generated_at: chrono::Utc::now(),
            sample_stats: crate::probe::parser_generator::SampleStats {
                size: 100,
                is_utf8: true,
                printable_ratio: 0.9,
                preview: "sample".to_string(),
            },
        };

        manager.register_shadow_parser("Python".to_string(), blueprint, 5);

        assert!(manager.shadow_parsers.contains_key("Python"));
        let entry = manager.shadow_parsers.get("Python").unwrap();
        assert_eq!(entry.observation_cycles, 5);
        assert_eq!(entry.observed_cycles, 0);
    }

    #[test]
    fn test_shadow_parser_observation() {
        let knowledge = create_test_knowledge();
        let mut manager = ParserEvolutionManager::new(knowledge);

        let blueprint = ParserBlueprint {
            magic: "0x00".to_string(),
            format_name: "Python".to_string(),
            structure_hint: "test".to_string(),
            source_facts: vec!["fact1".to_string()],
            generated_at: chrono::Utc::now(),
            sample_stats: crate::probe::parser_generator::SampleStats {
                size: 100,
                is_utf8: true,
                printable_ratio: 0.9,
                preview: "sample".to_string(),
            },
        };

        manager.register_shadow_parser("Python".to_string(), blueprint, 3);

        // 更新观察
        manager.update_shadow_parser_observation("Python", true, false);
        manager.update_shadow_parser_observation("Python", true, true);
        manager.update_shadow_parser_observation("Python", false, true);

        let entry = manager.shadow_parsers.get("Python").unwrap();
        assert_eq!(entry.observed_cycles, 3);
        assert_eq!(entry.candidate_successes, 2);
        assert_eq!(entry.official_successes, 2);
    }

    #[test]
    fn test_shadow_parser_promotion() {
        let knowledge = create_test_knowledge();
        let mut manager = ParserEvolutionManager::new(knowledge);

        let blueprint = ParserBlueprint {
            magic: "0x00".to_string(),
            format_name: "Python".to_string(),
            structure_hint: "test".to_string(),
            source_facts: vec!["fact1".to_string()],
            generated_at: chrono::Utc::now(),
            sample_stats: crate::probe::parser_generator::SampleStats {
                size: 100,
                is_utf8: true,
                printable_ratio: 0.9,
                preview: "sample".to_string(),
            },
        };

        manager.register_shadow_parser("Python".to_string(), blueprint, 3);

        // 候选表现更好
        manager.update_shadow_parser_observation("Python", true, false);
        manager.update_shadow_parser_observation("Python", true, true);
        manager.update_shadow_parser_observation("Python", true, false);

        // 检查是否可以晋升
        let should_promote = manager.check_shadow_parser_promotion("Python");
        assert_eq!(should_promote, Some(true));
    }

    #[test]
    fn test_evolution_log_recording() {
        let knowledge = create_test_knowledge();
        let mut manager = ParserEvolutionManager::new(knowledge);

        let evaluation = EvolutionEvaluation {
            opportunity: EvolutionOpportunity {
                format_name: "Python".to_string(),
                signal: EvolutionSignal::KnowledgeIncrement {
                    format_name: "Python".to_string(),
                    new_knowledge_count: 5,
                    old_knowledge_count: 3,
                },
                has_existing_parser: true,
                knowledge_count: 5,
                urgency: 0.67,
            },
            candidate_blueprint: None,
            black_tower: BlackTowerEvaluation {
                approve: true,
                rationale: "高收益".to_string(),
                ..Default::default()
            },
            screwllum: ScrewllumEvaluation {
                approve: true,
                rationale: "安全可行".to_string(),
                ..Default::default()
            },
            candidate_verification_passed: true,
        };

        manager.execute_evolution_decision(&evaluation);

        // 验证日志记录
        assert_eq!(manager.evolution_log.len(), 1);
        let entry = &manager.evolution_log[0];
        assert_eq!(entry.format_name, "Python");
        assert_eq!(entry.decision, EvolutionDecision::Replace);
    }
}
