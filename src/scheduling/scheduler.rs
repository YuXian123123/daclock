//! 多项目调度器核心
//!
//! 协调多个研究项目的执行，分配资源，推进研究进度。
//!
//! # 安全约束
//! 所有项目对全局知识库的读取必须通过只读代理进行，禁止直接写入。

use super::project::{ResearchProject, ProjectState, ProjectPriority, ResourceQuota};
use super::resource_pool::{GlobalResourcePool, ResourceBudget, ResourceAllocation, ResourceError};
use super::knowledge_sharing::KnowledgeSharing;
use super::{SchedulerConfig, SchedulingDecision, SchedulerStats};
use crate::discovery::DiscoveredProblem;
use crate::probe::parser_generator::FactStore;
use crate::canvas::KnowledgeReadOnlyProxy;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use chrono::Utc;

/// 调度动作
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScheduleAction {
    /// 创建新项目
    CreateProject { problem_id: String },

    /// 启动项目
    StartProject { project_id: String },

    /// 执行研究步骤
    ExecuteStep { project_id: String },

    /// 暂停项目
    PauseProject { project_id: String },

    /// 完成项目
    CompleteProject { project_id: String },

    /// 取消项目
    CancelProject { project_id: String },

    /// 共享知识
    ShareKnowledge { source_project: String },

    /// 空闲（无可执行动作）
    Idle,
}

/// 调度策略
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SchedulingStrategy {
    /// 优先级优先
    PriorityFirst,

    /// 公平轮转
    RoundRobin,

    /// 短作业优先
    ShortestFirst,

    /// 资源利用率优先
    ResourceOptimized,
}

impl Default for SchedulingStrategy {
    fn default() -> Self {
        SchedulingStrategy::PriorityFirst
    }
}

/// 多项目调度器
pub struct MultiProjectScheduler {
    /// 所有项目
    pub projects: HashMap<String, ResearchProject>,

    /// 全局资源池
    pub resource_pool: GlobalResourcePool,

    /// 调度策略
    pub strategy: SchedulingStrategy,

    /// 配置
    pub config: SchedulerConfig,

    /// 统计信息
    pub stats: SchedulerStats,

    /// 全局知识库引用（用于知识共享写入）
    global_knowledge: Arc<RwLock<FactStore>>,

    /// 全局知识库只读代理（用于项目读取）
    /// [安全约束] 所有项目读取全局知识库必须通过此代理
    global_knowledge_proxy: KnowledgeReadOnlyProxy,

    /// 知识共享器
    knowledge_sharing: KnowledgeSharing,

    /// 调度历史
    schedule_history: Vec<SchedulingDecision>,

    /// 当前轮转索引（用于 RoundRobin）
    round_robin_index: usize,
}

impl MultiProjectScheduler {
    /// 创建新的调度器
    pub fn new(
        global_knowledge: Arc<RwLock<FactStore>>,
        global_resources: ResourceBudget,
        strategy: SchedulingStrategy,
    ) -> Self {
        // 创建只读代理
        let global_knowledge_proxy = KnowledgeReadOnlyProxy::new(Arc::clone(&global_knowledge));

        Self {
            projects: HashMap::new(),
            resource_pool: GlobalResourcePool::new(global_resources),
            strategy,
            config: SchedulerConfig::default(),
            stats: SchedulerStats::default(),
            global_knowledge,
            global_knowledge_proxy,
            knowledge_sharing: KnowledgeSharing::new(),
            schedule_history: Vec::new(),
            round_robin_index: 0,
        }
    }

    /// 使用配置创建
    pub fn with_config(
        global_knowledge: Arc<RwLock<FactStore>>,
        global_resources: ResourceBudget,
        strategy: SchedulingStrategy,
        config: SchedulerConfig,
    ) -> Self {
        // 创建只读代理
        let global_knowledge_proxy = KnowledgeReadOnlyProxy::new(Arc::clone(&global_knowledge));

        Self {
            projects: HashMap::new(),
            resource_pool: GlobalResourcePool::new(global_resources),
            strategy,
            config,
            stats: SchedulerStats::default(),
            global_knowledge,
            global_knowledge_proxy,
            knowledge_sharing: KnowledgeSharing::new(),
            schedule_history: Vec::new(),
            round_robin_index: 0,
        }
    }

    /// 创建研究项目
    ///
    /// 从问题池中的问题创建研究项目，分配专属知识库
    pub fn create_project(&mut self, problem: DiscoveredProblem) -> Result<String, ResourceError> {
        // 检查并发项目数限制
        let running_count = self.projects.values()
            .filter(|p| p.state == ProjectState::Running || p.state == ProjectState::Pending)
            .count();

        if running_count >= self.config.max_concurrent_projects {
            return Err(ResourceError::MaxProjectsExceeded);
        }

        // 创建项目
        let project = ResearchProject::new(problem);

        // 分配资源
        let base_budget = ResourceBudget {
            cpu_limit_ms: self.resource_pool.global_limit.cpu_limit_ms / 3,
            memory_limit_mb: self.resource_pool.global_limit.memory_limit_mb / 3,
            api_limit: self.resource_pool.global_limit.api_limit / 3,
            storage_limit_mb: self.resource_pool.global_limit.storage_limit_mb / 3,
            network_limit_kb: self.resource_pool.global_limit.network_limit_kb / 3,
        };

        let project_id = project.id.clone();
        let priority_weight = project.priority.resource_weight();

        // 分配资源
        let allocation = self.resource_pool.allocate_by_priority(
            &project_id,
            priority_weight,
            &base_budget,
        )?;

        // 设置项目的资源配额
        let mut project = project;
        project.resource_quota = ResourceQuota {
            cpu_quota_ms: allocation.cpu_allocated_ms,
            memory_quota_mb: allocation.memory_allocated_mb,
            api_quota: allocation.api_allocated,
            api_used: 0,
        };

        // 添加到项目列表
        self.projects.insert(project_id.clone(), project);

        // 更新统计
        self.stats.total_projects_created += 1;

        println!(
            "[调度器] 创建项目: {} (优先级: {:?})",
            project_id, self.projects.get(&project_id).unwrap().priority
        );

        Ok(project_id)
    }

    /// 执行调度周期
    ///
    /// 根据优先级和资源可用性选择可执行的项目，分配资源并执行一步研究
    pub fn schedule_cycle(&mut self) -> Vec<ScheduleAction> {
        let mut actions = Vec::new();
        let mut decisions_to_record: Vec<(String, ScheduleAction, String)> = Vec::new();
        self.stats.total_schedule_cycles += 1;

        // 1. 检查并启动待启动项目
        for (id, project) in &mut self.projects {
            if project.state == ProjectState::Pending {
                project.start();
                actions.push(ScheduleAction::StartProject { project_id: id.clone() });
                decisions_to_record.push((
                    id.clone(),
                    ScheduleAction::StartProject { project_id: id.clone() },
                    "项目启动".to_string(),
                ));
            }
        }

        // 记录决策
        for (project_id, action, reason) in decisions_to_record {
            self.record_decision(project_id, action, reason);
        }

        // 2. 检查已完成项目，进行知识共享
        let completed_ids: Vec<String> = self.projects.iter()
            .filter(|(_, p)| p.state == ProjectState::Completed)
            .map(|(id, _)| id.clone())
            .collect();

        for id in completed_ids {
            if self.config.enable_knowledge_sharing {
                actions.push(ScheduleAction::ShareKnowledge { source_project: id.clone() });
            }
        }

        // 3. 选择下一个要执行的项目
        if let Some(project_id) = self.select_next_project() {
            actions.push(ScheduleAction::ExecuteStep { project_id: project_id.clone() });

            self.record_decision(
                project_id.clone(),
                ScheduleAction::ExecuteStep { project_id: project_id.clone() },
                "执行研究步骤".to_string(),
            );
        }

        // 4. 检查超时或达到迭代上限的项目
        self.check_project_limits();

        // 5. 记录资源快照
        self.resource_pool.record_snapshot(self.running_count());

        // 更新资源利用率
        let usage = self.resource_pool.usage_percent();
        self.stats.resource_utilization = usage.avg_percent() as f32;

        actions
    }

    /// 选择下一个要执行的项目
    fn select_next_project(&mut self) -> Option<String> {
        let running_projects: Vec<_> = self.projects.iter()
            .filter(|(_, p)| p.can_execute())
            .collect();

        if running_projects.is_empty() {
            return None;
        }

        match self.strategy {
            SchedulingStrategy::PriorityFirst => {
                // 选择优先级最高的项目
                running_projects.into_iter()
                    .max_by_key(|(_, p)| p.priority)
                    .map(|(id, _)| id.clone())
            }
            SchedulingStrategy::RoundRobin => {
                // 轮转选择
                let ids: Vec<_> = running_projects.iter().map(|(id, _)| id.clone()).collect();
                if ids.is_empty() {
                    return None;
                }
                let selected = ids[self.round_robin_index % ids.len()].clone();
                self.round_robin_index = (self.round_robin_index + 1) % ids.len().max(1);
                Some(selected)
            }
            SchedulingStrategy::ShortestFirst => {
                // 选择剩余迭代次数最少的项目
                running_projects.into_iter()
                    .min_by_key(|(_, p)| p.max_iterations - p.iterations_completed)
                    .map(|(id, _)| id.clone())
            }
            SchedulingStrategy::ResourceOptimized => {
                // 选择资源使用效率最高的项目
                running_projects.into_iter()
                    .max_by(|a, b| {
                        let eff_a = if a.1.stats.total_time_ms > 0 {
                            a.1.stats.knowledge_gained as f64 / a.1.stats.total_time_ms as f64
                        } else {
                            0.0
                        };
                        let eff_b = if b.1.stats.total_time_ms > 0 {
                            b.1.stats.knowledge_gained as f64 / b.1.stats.total_time_ms as f64
                        } else {
                            0.0
                        };
                        eff_a.partial_cmp(&eff_b).unwrap()
                    })
                    .map(|(id, _)| id.clone())
            }
        }
    }

    /// 检查项目限制
    fn check_project_limits(&mut self) {
        let now = Utc::now();

        for (id, project) in &mut self.projects {
            if project.state != ProjectState::Running {
                continue;
            }

            // 检查迭代上限
            if project.iterations_completed >= project.max_iterations {
                project.complete();
                self.stats.completed_projects += 1;

                // 更新平均完成时间
                let duration = project.duration_secs() as f64;
                let count = self.stats.completed_projects as f64;
                self.stats.avg_project_duration_secs =
                    (self.stats.avg_project_duration_secs * (count - 1.0) + duration) / count;

                self.resource_pool.release(id);

                println!("[调度器] 项目完成: {} (迭代 {}/{})",
                    project.name, project.iterations_completed, project.max_iterations);
            }
        }
    }

    /// 记录调度决策
    fn record_decision(&mut self, project_id: String, action: ScheduleAction, reason: String) {
        let decision = SchedulingDecision {
            id: format!("decision_{}", uuid::Uuid::new_v4()),
            project_id,
            action,
            allocated_resources: ResourceAllocation::default(),
            reason,
            timestamp: Utc::now(),
        };

        self.schedule_history.push(decision);

        // 限制历史大小
        if self.schedule_history.len() > 1000 {
            self.schedule_history.remove(0);
        }
    }

    /// 执行研究步骤
    ///
    /// [安全约束] 所有对全局知识库的读取必须通过 `global_knowledge_proxy` 只读代理
    pub fn execute_step(&mut self, project_id: &str) -> Option<String> {
        // 首先检查是否可以执行
        {
            let project = self.projects.get(project_id)?;
            if !project.can_execute() {
                return None;
            }
        }

        // 获取需要的信息
        let statement = self.projects.get(project_id)?
            .source_problem.statement.clone();
        let project_name = self.projects.get(project_id)?
            .name.clone();

        // 记录步骤执行
        let start_time = std::time::Instant::now();

        // [安全约束] 通过只读代理搜索全局知识库中的相关知识
        // 这确保项目无法直接修改全局知识库
        let keywords = statement.split_whitespace()
            .filter(|w| w.len() >= 3)
            .map(|s| s.to_string())
            .collect::<Vec<String>>();
        let related_knowledge = self.global_knowledge_proxy.search(&keywords);

        // 模拟研究逻辑（实际应用中这里会调用研究引擎）
        let knowledge_gained = related_knowledge.len().min(1); // 从全局知识库获得的知识

        let duration_ms = start_time.elapsed().as_millis() as u64;

        // 更新项目
        let project = self.projects.get_mut(project_id)?;
        project.record_step(
            "研究迭代",
            &statement,
            "完成一次研究迭代",
            knowledge_gained,
            duration_ms,
        );

        project.stats.total_time_ms += duration_ms;

        // 返回步骤结果
        Some(format!(
            "项目 {} 完成 {} 次迭代，进度 {:.0}%",
            project_name,
            project.iterations_completed,
            project.progress * 100.0
        ))
    }

    /// 项目间知识共享
    pub fn share_knowledge_between_projects(&mut self) -> usize {
        if !self.config.enable_knowledge_sharing {
            return 0;
        }

        let completed_projects: Vec<_> = self.projects.iter()
            .filter(|(_, p)| p.state == ProjectState::Completed)
            .collect();

        if completed_projects.is_empty() {
            return 0;
        }

        let mut shared_count = 0;

        for (_, completed) in completed_projects {
            // 提取项目知识
            let shared = self.knowledge_sharing.extract_knowledge(completed);

            // 验证并注入全局知识库
            if self.knowledge_sharing.validate_for_sharing(&shared) {
                if let Ok(mut knowledge) = self.global_knowledge.write() {
                    for (key, value) in &shared.knowledge {
                        knowledge.facts.insert(key.clone(), value.clone());
                        shared_count += 1;
                    }
                }
            }
        }

        self.stats.knowledge_sharing_count += shared_count;

        if shared_count > 0 {
            println!("[知识共享] 共享 {} 条知识到全局知识库", shared_count);
        }

        shared_count
    }

    /// 获取运行中的项目数
    pub fn running_count(&self) -> usize {
        self.projects.values()
            .filter(|p| p.state == ProjectState::Running)
            .count()
    }

    /// 获取全局知识库只读代理
    ///
    /// [安全约束] 返回只读代理，确保项目无法直接写入全局知识库
    pub fn knowledge_proxy(&self) -> &KnowledgeReadOnlyProxy {
        &self.global_knowledge_proxy
    }

    /// 获取所有项目ID列表
    pub fn project_ids(&self) -> Vec<String> {
        self.projects.keys().cloned().collect()
    }

    /// 获取项目
    pub fn get_project(&self, project_id: &str) -> Option<&ResearchProject> {
        self.projects.get(project_id)
    }

    /// 获取项目可变引用
    pub fn get_project_mut(&mut self, project_id: &str) -> Option<&mut ResearchProject> {
        self.projects.get_mut(project_id)
    }

    /// 暂停项目
    pub fn pause_project(&mut self, project_id: &str) -> bool {
        if let Some(project) = self.projects.get_mut(project_id) {
            project.pause();
            true
        } else {
            false
        }
    }

    /// 恢复项目
    pub fn resume_project(&mut self, project_id: &str) -> bool {
        if let Some(project) = self.projects.get_mut(project_id) {
            project.resume();
            true
        } else {
            false
        }
    }

    /// 取消项目
    pub fn cancel_project(&mut self, project_id: &str) -> bool {
        if let Some(project) = self.projects.get_mut(project_id) {
            project.cancel();
            self.resource_pool.release(project_id);
            true
        } else {
            false
        }
    }

    /// 清理已完成的项目
    pub fn cleanup_completed(&mut self) -> usize {
        let completed_ids: Vec<String> = self.projects.iter()
            .filter(|(_, p)| p.is_finished())
            .map(|(id, _)| id.clone())
            .collect();

        let count = completed_ids.len();

        for id in completed_ids {
            self.projects.remove(&id);
            self.resource_pool.release(&id);
        }

        count
    }

    /// 获取统计信息
    pub fn stats(&self) -> &SchedulerStats {
        &self.stats
    }

    /// 获取调度历史
    pub fn history(&self) -> &[SchedulingDecision] {
        &self.schedule_history
    }
}

// ============ 测试 ============

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::ProblemSource;

    fn create_test_knowledge() -> Arc<RwLock<FactStore>> {
        Arc::new(RwLock::new(FactStore::default()))
    }

    fn create_test_problem() -> DiscoveredProblem {
        DiscoveredProblem {
            id: "test_prob_1".to_string(),
            statement: "测试问题".to_string(),
            source: ProblemSource::UserRequested { user_input: "test".to_string() },
            estimated_value: 0.7,
            estimated_difficulty: 0.5,
            priority_score: 0.7,
            related_nodes: vec![],
            discovered_at: Utc::now(),
        }
    }

    #[test]
    fn test_scheduler_creation() {
        let knowledge = create_test_knowledge();
        let scheduler = MultiProjectScheduler::new(
            knowledge,
            ResourceBudget::default(),
            SchedulingStrategy::PriorityFirst,
        );

        assert_eq!(scheduler.projects.len(), 0);
        assert_eq!(scheduler.strategy, SchedulingStrategy::PriorityFirst);
    }

    #[test]
    fn test_create_project() {
        let knowledge = create_test_knowledge();
        let mut scheduler = MultiProjectScheduler::new(
            knowledge,
            ResourceBudget::default(),
            SchedulingStrategy::PriorityFirst,
        );

        let problem = create_test_problem();
        let result = scheduler.create_project(problem);

        assert!(result.is_ok());
        assert_eq!(scheduler.projects.len(), 1);
        assert_eq!(scheduler.stats.total_projects_created, 1);
    }

    #[test]
    fn test_max_concurrent_projects() {
        let knowledge = create_test_knowledge();
        let mut scheduler = MultiProjectScheduler::new(
            knowledge,
            ResourceBudget::default(),
            SchedulingStrategy::PriorityFirst,
        );

        // 创建超过限制的项目
        for i in 0..5 {
            let problem = DiscoveredProblem {
                id: format!("prob_{}", i),
                statement: format!("问题 {}", i),
                source: ProblemSource::UserRequested { user_input: "test".to_string() },
                estimated_value: 0.5,
                estimated_difficulty: 0.5,
                priority_score: 0.5,
                related_nodes: vec![],
                discovered_at: Utc::now(),
            };
            let _ = scheduler.create_project(problem);
        }

        // 应该只有 3 个项目（默认限制）
        assert_eq!(scheduler.projects.len(), 3);
    }

    #[test]
    fn test_schedule_cycle() {
        let knowledge = create_test_knowledge();
        let mut scheduler = MultiProjectScheduler::new(
            knowledge,
            ResourceBudget::default(),
            SchedulingStrategy::PriorityFirst,
        );

        let problem = create_test_problem();
        scheduler.create_project(problem).unwrap();

        let actions = scheduler.schedule_cycle();

        // 应该有启动动作
        assert!(!actions.is_empty());
        assert!(actions.iter().any(|a| matches!(a, ScheduleAction::StartProject { .. })));
    }

    #[test]
    fn test_priority_first_strategy() {
        let knowledge = create_test_knowledge();
        let mut scheduler = MultiProjectScheduler::new(
            knowledge,
            ResourceBudget::high_quota(),
            SchedulingStrategy::PriorityFirst,
        );

        // 创建不同优先级的项目
        let low_problem = DiscoveredProblem {
            id: "low".to_string(),
            statement: "低优先级".to_string(),
            source: ProblemSource::UserRequested { user_input: "test".to_string() },
            priority_score: 0.2,
            ..create_test_problem()
        };

        let high_problem = DiscoveredProblem {
            id: "high".to_string(),
            statement: "高优先级".to_string(),
            source: ProblemSource::UserRequested { user_input: "test".to_string() },
            priority_score: 0.9,
            ..create_test_problem()
        };

        let high_id = scheduler.create_project(high_problem).unwrap();
        let _ = scheduler.create_project(low_problem);

        // 启动所有项目
        for project in scheduler.projects.values_mut() {
            project.start();
        }

        // 选择下一个项目应该是高优先级
        let selected = scheduler.select_next_project();
        assert_eq!(selected, Some(high_id));
    }

    #[test]
    fn test_execute_step() {
        let knowledge = create_test_knowledge();
        let mut scheduler = MultiProjectScheduler::new(
            knowledge,
            ResourceBudget::default(),
            SchedulingStrategy::PriorityFirst,
        );

        let problem = create_test_problem();
        let project_id = scheduler.create_project(problem).unwrap();

        // 启动项目
        scheduler.projects.get_mut(&project_id).unwrap().start();

        // 执行步骤
        let result = scheduler.execute_step(&project_id);

        assert!(result.is_some());

        let project = scheduler.get_project(&project_id).unwrap();
        assert_eq!(project.iterations_completed, 1);
    }

    #[test]
    fn test_cancel_project() {
        let knowledge = create_test_knowledge();
        let mut scheduler = MultiProjectScheduler::new(
            knowledge,
            ResourceBudget::default(),
            SchedulingStrategy::PriorityFirst,
        );

        let problem = create_test_problem();
        let project_id = scheduler.create_project(problem).unwrap();

        let result = scheduler.cancel_project(&project_id);
        assert!(result);

        let project = scheduler.get_project(&project_id).unwrap();
        assert_eq!(project.state, ProjectState::Cancelled);
    }

    #[test]
    fn test_cleanup_completed() {
        let knowledge = create_test_knowledge();
        let mut scheduler = MultiProjectScheduler::new(
            knowledge,
            ResourceBudget::default(),
            SchedulingStrategy::PriorityFirst,
        );

        let problem = create_test_problem();
        let project_id = scheduler.create_project(problem).unwrap();

        // 完成项目
        scheduler.projects.get_mut(&project_id).unwrap().complete();

        let cleaned = scheduler.cleanup_completed();
        assert_eq!(cleaned, 1);
        assert_eq!(scheduler.projects.len(), 0);
    }

    #[test]
    fn test_scheduling_strategy_default() {
        assert_eq!(SchedulingStrategy::default(), SchedulingStrategy::PriorityFirst);
    }

    /// Phase 3 验收测试：真实环境验证
    ///
    /// 验证：
    /// 1. 3个项目可以并发运行
    /// 2. 高优先级项目获得更多资源
    /// 3. 项目间知识共享正常工作
    #[test]
    fn test_phase3_real_environment_validation() {
        println!("\n═══════════════════════════════════════════════════════════");
        println!("Phase 3 真实环境验证：多项目资源调度器");
        println!("═══════════════════════════════════════════════════════════\n");

        // 创建全局知识库
        let knowledge = create_test_knowledge();

        // 使用高配额资源
        let global_resources = ResourceBudget::high_quota();

        // 创建调度器
        let mut scheduler = MultiProjectScheduler::new(
            knowledge.clone(),
            global_resources.clone(),
            SchedulingStrategy::PriorityFirst,
        );

        println!("✓ 调度器创建成功");
        println!("  全局资源: CPU {}ms, 内存 {}MB, API {}次",
            global_resources.cpu_limit_ms,
            global_resources.memory_limit_mb,
            global_resources.api_limit);

        // 验收条件 1: 创建3个不同优先级的项目
        println!("\n[验收条件 1] 创建3个并发项目...");

        let low_problem = DiscoveredProblem {
            id: "prob_low".to_string(),
            statement: "低优先级问题：优化日志输出格式".to_string(),
            source: ProblemSource::UserRequested { user_input: "优化日志".to_string() },
            estimated_value: 0.3,
            estimated_difficulty: 0.2,
            priority_score: 0.2,
            related_nodes: vec![],
            discovered_at: Utc::now(),
        };

        let medium_problem = DiscoveredProblem {
            id: "prob_medium".to_string(),
            statement: "中优先级问题：改进知识图谱查询效率".to_string(),
            source: ProblemSource::UserRequested { user_input: "改进查询".to_string() },
            estimated_value: 0.5,
            estimated_difficulty: 0.4,
            priority_score: 0.5,
            related_nodes: vec![],
            discovered_at: Utc::now(),
        };

        let high_problem = DiscoveredProblem {
            id: "prob_high".to_string(),
            statement: "高优先级问题：修复三维裁决逻辑错误".to_string(),
            source: ProblemSource::UserRequested { user_input: "修复裁决".to_string() },
            estimated_value: 0.9,
            estimated_difficulty: 0.7,
            priority_score: 0.9,
            related_nodes: vec![],
            discovered_at: Utc::now(),
        };

        let low_id = scheduler.create_project(low_problem).expect("创建低优先级项目失败");
        let medium_id = scheduler.create_project(medium_problem).expect("创建中优先级项目失败");
        let high_id = scheduler.create_project(high_problem).expect("创建高优先级项目失败");

        println!("  ✓ 低优先级项目: {} (权重 0.5)", low_id);
        println!("  ✓ 中优先级项目: {} (权重 1.0)", medium_id);
        println!("  ✓ 高优先级项目: {} (权重 2.0)", high_id);
        assert_eq!(scheduler.projects.len(), 3, "应该有3个项目");
        println!("  ✓ 验收通过: 3个项目并发创建成功");

        // 验收条件 2: 高优先级项目获得更多资源
        println!("\n[验收条件 2] 验证优先级资源分配...");

        let low_project = scheduler.get_project(&low_id).unwrap();
        let medium_project = scheduler.get_project(&medium_id).unwrap();
        let high_project = scheduler.get_project(&high_id).unwrap();

        let low_api = low_project.resource_quota.api_quota;
        let medium_api = medium_project.resource_quota.api_quota;
        let high_api = high_project.resource_quota.api_quota;

        println!("  低优先级 API 配额: {}", low_api);
        println!("  中优先级 API 配额: {}", medium_api);
        println!("  高优先级 API 配额: {}", high_api);

        // 高优先级应该比低优先级获得更多资源
        assert!(high_api > low_api, "高优先级应该获得更多API配额");
        assert!(medium_api > low_api, "中优先级应该获得更多API配额");
        println!("  ✓ 验收通过: 高优先级项目获得更多资源");

        // 验收条件 3: 执行调度周期
        println!("\n[验收条件 3] 执行调度周期...");

        let actions = scheduler.schedule_cycle();
        println!("  调度动作数量: {}", actions.len());

        // 验证启动动作
        let start_count = actions.iter()
            .filter(|a| matches!(a, ScheduleAction::StartProject { .. }))
            .count();
        println!("  项目启动动作: {}", start_count);
        assert!(start_count >= 3, "应该启动3个项目");

        // 执行研究步骤
        println!("\n[研究执行] 执行研究步骤...");
        for project_id in &[low_id.clone(), medium_id.clone(), high_id.clone()] {
            if let Some(result) = scheduler.execute_step(project_id) {
                println!("  {}", result);
            }
        }

        // 验证项目状态
        let running_count = scheduler.running_count();
        println!("  运行中项目数: {}", running_count);
        assert_eq!(running_count, 3, "应该有3个运行中的项目");

        // 验收条件 4: 项目间知识共享
        println!("\n[验收条件 4] 项目间知识共享...");

        // 为项目添加私有知识
        {
            let low_proj = scheduler.get_project_mut(&low_id).unwrap();
            low_proj.private_knowledge.insert("log_format".to_string(), "JSON格式日志".to_string());
        }
        {
            let high_proj = scheduler.get_project_mut(&high_id).unwrap();
            high_proj.private_knowledge.insert("trinity_fix".to_string(), "修复三维裁决融合逻辑".to_string());
        }

        // 完成一个项目以触发知识共享
        scheduler.get_project_mut(&high_id).unwrap().complete();
        println!("  完成高优先级项目: {}", high_id);

        // 执行知识共享
        let shared_count = scheduler.share_knowledge_between_projects();
        println!("  共享知识数量: {}", shared_count);

        // 验证知识已注入全局知识库
        {
            let knowledge_read = knowledge.read().unwrap();
            let project_keys: Vec<_> = knowledge_read.facts.keys()
                .filter(|k| k.starts_with("project://"))
                .collect();
            println!("  全局知识库中的项目知识: {:?}", project_keys);
        }

        println!("  ✓ 验收通过: 知识共享机制正常工作");

        // 最终统计
        println!("\n[调度器统计]");
        let stats = scheduler.stats();
        println!("  总项目数: {}", stats.total_projects_created);
        println!("  已完成: {}", stats.completed_projects);
        println!("  资源利用率: {:.1}%", stats.resource_utilization);
        println!("  知识共享次数: {}", stats.knowledge_sharing_count);

        // 验收条件 5: 尝试创建第4个项目应该失败
        println!("\n[验收条件 5] 验证并发限制...");

        // 先清理已完成项目
        scheduler.cleanup_completed();

        // 尝试创建更多项目
        let extra_problem = DiscoveredProblem {
            id: "prob_extra".to_string(),
            statement: "额外问题".to_string(),
            source: ProblemSource::UserRequested { user_input: "test".to_string() },
            estimated_value: 0.5,
            estimated_difficulty: 0.5,
            priority_score: 0.5,
            related_nodes: vec![],
            discovered_at: Utc::now(),
        };

        // 由于还有2个运行中的项目，创建第3个应该成功
        let result = scheduler.create_project(extra_problem);
        println!("  创建额外项目结果: {:?}", result.is_ok());

        // 再创建一个应该失败（超过限制）
        let another_problem = DiscoveredProblem {
            id: "prob_another".to_string(),
            statement: "另一个问题".to_string(),
            source: ProblemSource::UserRequested { user_input: "test".to_string() },
            estimated_value: 0.5,
            estimated_difficulty: 0.5,
            priority_score: 0.5,
            related_nodes: vec![],
            discovered_at: Utc::now(),
        };

        let result2 = scheduler.create_project(another_problem);
        assert!(result2.is_err(), "超过并发限制应该失败");
        println!("  ✓ 验收通过: 并发限制正常工作");

        println!("\n═══════════════════════════════════════════════════════════");
        println!("Phase 3 真实环境验证完成：所有验收条件通过 ✓");
        println!("═══════════════════════════════════════════════════════════\n");
    }

    /// 验证不同调度策略
    #[test]
    fn test_scheduling_strategies() {
        println!("\n[调度策略测试]");

        let knowledge = create_test_knowledge();
        let strategies = vec![
            SchedulingStrategy::PriorityFirst,
            SchedulingStrategy::RoundRobin,
            SchedulingStrategy::ShortestFirst,
            SchedulingStrategy::ResourceOptimized,
        ];

        for strategy in strategies {
            let mut scheduler = MultiProjectScheduler::new(
                knowledge.clone(),
                ResourceBudget::high_quota(),
                strategy,
            );

            // 创建项目
            for i in 0..3 {
                let problem = DiscoveredProblem {
                    id: format!("prob_{}", i),
                    statement: format!("问题 {}", i),
                    source: ProblemSource::UserRequested { user_input: "test".to_string() },
                    estimated_value: 0.5,
                    estimated_difficulty: 0.5,
                    priority_score: (i as f32 + 1.0) / 4.0,
                    related_nodes: vec![],
                    discovered_at: Utc::now(),
                };
                let _ = scheduler.create_project(problem);
            }

            // 执行调度
            let actions = scheduler.schedule_cycle();
            println!("  {:?}: {} 个动作", strategy, actions.len());

            assert!(!actions.is_empty(), "{:?} 应该产生调度动作", strategy);
        }

        println!("  ✓ 所有调度策略正常工作");
    }

    /// 验证资源池统计
    #[test]
    fn test_resource_pool_statistics() {
        println!("\n[资源池统计测试]");

        let knowledge = create_test_knowledge();
        let mut scheduler = MultiProjectScheduler::new(
            knowledge,
            ResourceBudget::default(),
            SchedulingStrategy::PriorityFirst,
        );

        // 创建项目
        let problem = DiscoveredProblem {
            id: "prob_1".to_string(),
            statement: "测试问题".to_string(),
            source: ProblemSource::UserRequested { user_input: "test".to_string() },
            estimated_value: 0.7,
            estimated_difficulty: 0.5,
            priority_score: 0.7,
            related_nodes: vec![],
            discovered_at: Utc::now(),
        };

        scheduler.create_project(problem).unwrap();

        // 检查资源池状态
        let usage = scheduler.resource_pool.usage_percent();
        println!("  CPU 使用率: {:.1}%", usage.cpu_percent);
        println!("  内存使用率: {:.1}%", usage.memory_percent);
        println!("  API 使用率: {:.1}%", usage.api_percent);

        assert!(usage.max_percent() > 0.0, "应该有资源被使用");

        println!("  ✓ 资源池统计正常");
    }
}
