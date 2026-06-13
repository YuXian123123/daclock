//! 研究循环模块
//!
//! 实现由好奇心驱动、三维天才裁决的自主研究循环：
//! - 子问题生成
//! - 搜索执行
//! - 认知素提取
//! - 三维裁决评估
//! - 最终答案生成

use super::baidu_engine::SearchResult;
use super::search_engine::SearchEngine;
use super::trinity_adjudicator::{TrinityAdjudicator, TrinityVerdict, LoopDecision};
use crate::probe::parser_generator::FactStore;
use crate::cognis::parse_cognis;
use std::sync::{Arc, RwLock};

/// 研究会话
#[derive(Debug, Clone, Default)]
pub struct ResearchSession {
    /// 初始问题
    pub initial_question: String,
    /// 子问题队列
    pub sub_questions: Vec<String>,
    /// 已执行的查询
    pub executed_queries: Vec<String>,
    /// 收集的知识
    pub collected_knowledge: Vec<KnowledgeEntry>,
    /// 裁决历史
    pub verdict_history: Vec<TrinityVerdict>,
    /// 最终答案
    pub final_answer: Option<String>,
}

/// 知识条目
#[derive(Debug, Clone)]
pub struct KnowledgeEntry {
    /// 来源查询
    pub query: String,
    /// 内容
    pub content: String,
    /// 来源类型
    pub source_type: String,
    /// 是否为临时知识
    pub is_temporary: bool,
}

/// 研究报告
#[derive(Debug, Clone)]
pub struct ResearchReport {
    /// 初始问题
    pub question: String,
    /// 执行的迭代次数
    pub iterations: usize,
    /// 收集的知识数量
    pub knowledge_count: usize,
    /// 最终答案
    pub answer: String,
    /// 研究路径
    pub research_path: Vec<String>,
    /// 停止原因
    pub stop_reason: String,
}

/// 研究循环
pub struct ResearchLoop {
    /// 搜索引擎
    pub search_engine: Box<dyn SearchEngine>,
    /// 三维裁决器
    pub adjudicator: TrinityAdjudicator,
    /// 所知层
    pub knowledge: Arc<RwLock<FactStore>>,
    /// 研究会话
    pub session: ResearchSession,
}

impl ResearchLoop {
    /// 创建新的研究循环
    pub fn new(
        search_engine: Box<dyn SearchEngine>,
        knowledge: Arc<RwLock<FactStore>>,
        max_iterations: usize,
    ) -> Self {
        Self {
            search_engine,
            adjudicator: TrinityAdjudicator::new(max_iterations),
            knowledge,
            session: ResearchSession::default(),
        }
    }

    /// 执行研究循环
    ///
    /// # 参数
    /// - `initial_question`: 初始研究问题
    ///
    /// # 返回
    /// 研究报告
    pub fn run(&mut self, initial_question: &str) -> ResearchReport {
        println!("========================================");
        println!("[研究循环] 开始自主研究");
        println!("========================================");
        println!();
        println!("[研究问题] {}", initial_question);
        println!();

        // 初始化会话
        self.session = ResearchSession {
            initial_question: initial_question.to_string(),
            ..Default::default()
        };

        // 生成初始子问题
        self.session.sub_questions = self.generate_sub_questions(initial_question);
        println!("[好奇心引擎] 生成 {} 个子问题", self.session.sub_questions.len());
        for (i, q) in self.session.sub_questions.iter().enumerate() {
            println!("  {}. {}", i + 1, q);
        }
        println!();

        // 主循环
        while !self.session.sub_questions.is_empty() {
            // 取出队列头部子问题
            let current_query = self.session.sub_questions.remove(0);

            println!("[研究循环] 第 {} 轮：搜索「{}」",
                self.session.executed_queries.len() + 1,
                current_query
            );
            println!();

            // 执行搜索
            let search_results = self.execute_search(&current_query);

            if search_results.is_empty() {
                println!("[研究循环] 未找到相关结果，跳过");
                println!();
                continue;
            }

            // 提取认知素并注入
            let content = self.extract_and_inject_knowledge(&search_results, &current_query);

            // 三维裁决
            let verdict = self.adjudicator.adjudicate(
                &content,
                &current_query,
                &self.session.executed_queries,
            );

            // 记录查询
            self.session.executed_queries.push(current_query.clone());
            self.session.verdict_history.push(verdict.clone());

            // 根据裁决结果行动
            match &verdict.decision {
                LoopDecision::Continue { next_query } => {
                    println!("[研究循环] 继续研究，下一个查询：{}", next_query);
                    println!();
                    self.session.sub_questions.insert(0, next_query.clone());
                }
                LoopDecision::Stop { reason } => {
                    println!("[研究循环] 停止研究：{}", reason);
                    println!();
                    break;
                }
                LoopDecision::ChangeDirection { new_topic } => {
                    println!("[研究循环] 切换方向：{}", new_topic);
                    println!();
                    // 清空队列，重新生成子问题
                    self.session.sub_questions.clear();
                    self.session.sub_questions = self.generate_sub_questions(new_topic);
                }
            }
        }

        // 生成最终答案
        let answer = self.generate_final_answer();
        self.session.final_answer = Some(answer.clone());

        // 清理临时知识
        self.cleanup_temporary_knowledge();

        // 生成报告
        let report = ResearchReport {
            question: initial_question.to_string(),
            iterations: self.session.executed_queries.len(),
            knowledge_count: self.session.collected_knowledge.len(),
            answer,
            research_path: self.session.executed_queries.clone(),
            stop_reason: self.get_stop_reason(),
        };

        println!();
        println!("========================================");
        println!("[研究循环] 研究完成");
        println!("========================================");
        println!();
        println!("[研究总结]");
        println!("  - 执行迭代: {} 次", report.iterations);
        println!("  - 收集知识: {} 条", report.knowledge_count);
        println!("  - 停止原因: {}", report.stop_reason);
        println!();

        report
    }

    /// 生成子问题
    fn generate_sub_questions(&self, question: &str) -> Vec<String> {
        let mut sub_questions = Vec::new();

        // 基于问题类型生成子问题
        if question.contains("是什么") || question.contains("定义") {
            sub_questions.push(format!("{} 定义", question.replace("是什么", "").replace("定义", "")));
            sub_questions.push(format!("{} 特点", question.replace("是什么", "").replace("定义", "")));
            sub_questions.push(format!("{} 应用", question.replace("是什么", "").replace("定义", "")));
        } else if question.contains("如何") || question.contains("怎么") {
            sub_questions.push(format!("{} 方法", question.replace("如何", "").replace("怎么", "")));
            sub_questions.push(format!("{} 步骤", question.replace("如何", "").replace("怎么", "")));
            sub_questions.push(format!("{} 案例", question.replace("如何", "").replace("怎么", "")));
        } else {
            // 通用子问题生成
            sub_questions.push(format!("{} 概念", question));
            sub_questions.push(format!("{} 原理", question));
            sub_questions.push(format!("{} 应用", question));
            sub_questions.push(format!("{} 最新进展", question));
        }

        // 去重
        sub_questions.sort();
        sub_questions.dedup();

        sub_questions
    }

    /// 执行搜索
    fn execute_search(&mut self, query: &str) -> Vec<SearchResult> {
        println!("[搜索引擎] 执行搜索：{}", query);
        let results = self.search_engine.search(query);

        if results.is_empty() {
            println!("[搜索引擎] 未找到结果");
        } else {
            println!("[搜索引擎] 找到 {} 条结果", results.len());
            for (i, r) in results.iter().enumerate() {
                println!("  {}. {} ({})", i + 1, r.title, r.source_type);
            }
        }

        results
    }

    /// 提取认知素并注入所知层
    fn extract_and_inject_knowledge(
        &mut self,
        results: &[SearchResult],
        query: &str,
    ) -> String {
        let mut all_content = String::new();

        for result in results {
            all_content.push_str(&result.snippet);
            all_content.push_str("\n\n");

            // 解析认知素
            if let Ok(particles) = parse_cognis(result.snippet.as_bytes()) {
                println!("[认知素提取] 从「{}」提取 {} 条认知素",
                    result.title,
                    particles.len()
                );

                // 临时注入所知层
                let mut knowledge = self.knowledge.write().unwrap();
                for particle in particles {
                    let content = format!("{:?}", particle);
                    let fact_id = format!("temp_{}_{}", query, result.content_hash);
                    knowledge.add_fact(fact_id, content, vec!["temporary".to_string()]);
                }
            }

            // 记录知识条目
            self.session.collected_knowledge.push(KnowledgeEntry {
                query: query.to_string(),
                content: result.snippet.clone(),
                source_type: result.source_type.clone(),
                is_temporary: true,
            });
        }

        all_content
    }

    /// 生成最终答案
    fn generate_final_answer(&self) -> String {
        if self.session.collected_knowledge.is_empty() {
            return format!("关于「{}」的研究未能收集到有效信息。", self.session.initial_question);
        }

        let mut answer = format!("关于「{}」的研究结果：\n\n", self.session.initial_question);

        // 按来源分组
        let mut by_source: std::collections::HashMap<String, Vec<&KnowledgeEntry>> =
            std::collections::HashMap::new();

        for entry in &self.session.collected_knowledge {
            by_source
                .entry(entry.source_type.clone())
                .or_default()
                .push(entry);
        }

        // 整合答案
        if let Some(baike_entries) = by_source.get("baike") {
            answer.push_str("【百科知识】\n");
            for entry in baike_entries {
                answer.push_str(&format!("• {}\n", entry.content.chars().take(200).collect::<String>()));
            }
            answer.push_str("\n");
        }

        if let Some(web_entries) = by_source.get("web") {
            answer.push_str("【相关资料】\n");
            for entry in web_entries.iter().take(3) {
                answer.push_str(&format!("• {}\n", entry.content.chars().take(150).collect::<String>()));
            }
            answer.push_str("\n");
        }

        // 添加研究路径
        answer.push_str(&format!("\n研究路径：{}", self.session.executed_queries.join(" → ")));

        answer
    }

    /// 清理临时知识
    fn cleanup_temporary_knowledge(&mut self) {
        // 标记临时知识（实际清理在会话结束时由系统处理）
        // 由于 FactStore 没有 remove_fact 方法，我们只是记录需要清理的知识
        // 临时知识会被标记为 "temporary"，可以在后续会话中被识别

        let temp_count = self.session.collected_knowledge.len();
        println!("[研究循环] 已标记 {} 条临时知识待清理", temp_count);
    }

    /// 获取停止原因
    fn get_stop_reason(&self) -> String {
        if let Some(last_verdict) = self.session.verdict_history.last() {
            match &last_verdict.decision {
                LoopDecision::Stop { reason } => reason.clone(),
                LoopDecision::Continue { .. } => "队列已空".to_string(),
                LoopDecision::ChangeDirection { .. } => "方向切换后队列已空".to_string(),
            }
        } else {
            "未执行任何搜索".to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_research_session_default() {
        let session = ResearchSession::default();
        assert!(session.initial_question.is_empty());
        assert!(session.sub_questions.is_empty());
        assert!(session.executed_queries.is_empty());
    }

    #[test]
    fn test_knowledge_entry_creation() {
        let entry = KnowledgeEntry {
            query: "测试查询".to_string(),
            content: "测试内容".to_string(),
            source_type: "web".to_string(),
            is_temporary: true,
        };

        assert_eq!(entry.query, "测试查询");
        assert!(entry.is_temporary);
    }

    #[test]
    fn test_generate_sub_questions() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let adj = TrinityAdjudicator::new(5);
        let session = ResearchSession::default();

        // 创建一个简单的模拟引擎
        struct MockEngine;
        impl SearchEngine for MockEngine {
            fn search(&mut self, _query: &str) -> Vec<SearchResult> {
                Vec::new()
            }
            fn name(&self) -> &str {
                "mock"
            }
        }

        let mut loop_instance = ResearchLoop {
            search_engine: Box::new(MockEngine),
            adjudicator: adj,
            knowledge,
            session,
        };

        let questions = loop_instance.generate_sub_questions("量子纠缠是什么");

        assert!(!questions.is_empty());
        assert!(questions.iter().any(|q| q.contains("概念") || q.contains("定义")));
    }

    #[test]
    fn test_research_report_creation() {
        let report = ResearchReport {
            question: "测试问题".to_string(),
            iterations: 3,
            knowledge_count: 10,
            answer: "测试答案".to_string(),
            research_path: vec!["查询1".to_string(), "查询2".to_string()],
            stop_reason: "完成".to_string(),
        };

        assert_eq!(report.iterations, 3);
        assert_eq!(report.knowledge_count, 10);
    }

    #[test]
    fn test_loop_decision_continue() {
        let decision = LoopDecision::Continue {
            next_query: "下一个问题".to_string(),
        };

        match decision {
            LoopDecision::Continue { next_query } => {
                assert_eq!(next_query, "下一个问题");
            }
            _ => panic!("应该是 Continue"),
        }
    }

    #[test]
    fn test_loop_decision_stop() {
        let decision = LoopDecision::Stop {
            reason: "达到最大迭代次数".to_string(),
        };

        match decision {
            LoopDecision::Stop { reason } => {
                assert_eq!(reason, "达到最大迭代次数");
            }
            _ => panic!("应该是 Stop"),
        }
    }

    #[test]
    fn test_loop_decision_change_direction() {
        let decision = LoopDecision::ChangeDirection {
            new_topic: "新话题".to_string(),
        };

        match decision {
            LoopDecision::ChangeDirection { new_topic } => {
                assert_eq!(new_topic, "新话题");
            }
            _ => panic!("应该是 ChangeDirection"),
        }
    }
}
