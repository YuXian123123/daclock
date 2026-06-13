//! 研究项目定义
//!
//! 表示一个独立的研究项目，包含问题、知识库、状态和进度。

use crate::discovery::{DiscoveredProblem, ProblemSource};
use crate::probe::parser_generator::FactStore;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use chrono::{DateTime, Utc};

/// 研究项目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchProject {
    /// 项目ID
    pub id: String,

    /// 项目名称
    pub name: String,

    /// 项目描述
    pub description: String,

    /// 来源问题
    pub source_problem: DiscoveredProblem,

    /// 项目状态
    pub state: ProjectState,

    /// 项目优先级
    pub priority: ProjectPriority,

    /// 专属知识库（项目私有的知识）
    pub private_knowledge: HashMap<String, String>,

    /// 研究进度 (0.0 - 1.0)
    pub progress: f32,

    /// 已执行的迭代次数
    pub iterations_completed: usize,

    /// 最大迭代次数
    pub max_iterations: usize,

    /// 项目统计
    pub stats: ProjectStats,

    /// 创建时间
    pub created_at: DateTime<Utc>,

    /// 最后活动时间
    pub last_activity_at: DateTime<Utc>,

    /// 完成时间
    pub completed_at: Option<DateTime<Utc>>,

    /// 分配的资源配额
    pub resource_quota: ResourceQuota,

    /// 研究历史记录
    pub research_history: Vec<ResearchStep>,
}

/// 项目状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectState {
    /// 待启动
    Pending,

    /// 运行中
    Running,

    /// 已暂停
    Paused,

    /// 已完成
    Completed,

    /// 失败
    Failed,

    /// 已取消
    Cancelled,
}

impl std::fmt::Display for ProjectState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectState::Pending => write!(f, "待启动"),
            ProjectState::Running => write!(f, "运行中"),
            ProjectState::Paused => write!(f, "已暂停"),
            ProjectState::Completed => write!(f, "已完成"),
            ProjectState::Failed => write!(f, "失败"),
            ProjectState::Cancelled => write!(f, "已取消"),
        }
    }
}

/// 项目优先级
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ProjectPriority {
    /// 低优先级
    Low = 1,

    /// 中优先级
    Medium = 2,

    /// 高优先级
    High = 3,

    /// 紧急
    Critical = 4,
}

impl ProjectPriority {
    /// 从问题优先级分数推断
    pub fn from_score(score: f32) -> Self {
        if score >= 0.8 {
            ProjectPriority::Critical
        } else if score >= 0.6 {
            ProjectPriority::High
        } else if score >= 0.4 {
            ProjectPriority::Medium
        } else {
            ProjectPriority::Low
        }
    }

    /// 获取资源分配权重
    pub fn resource_weight(&self) -> f32 {
        match self {
            ProjectPriority::Low => 0.5,
            ProjectPriority::Medium => 1.0,
            ProjectPriority::High => 1.5,
            ProjectPriority::Critical => 2.0,
        }
    }
}

/// 项目统计
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProjectStats {
    /// 搜索次数
    pub search_count: usize,

    /// 获得的知识数量
    pub knowledge_gained: usize,

    /// 处理的网页数
    pub pages_processed: usize,

    /// 总耗时（毫秒）
    pub total_time_ms: u64,

    /// 错误次数
    pub error_count: usize,

    /// 重试次数
    pub retry_count: usize,
}

/// 资源配额
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceQuota {
    /// CPU 时间配额（毫秒/周期）
    pub cpu_quota_ms: u64,

    /// 内存配额（MB）
    pub memory_quota_mb: u64,

    /// API 调用配额（次/周期）
    pub api_quota: u32,

    /// 当前周期已使用的 API 调用
    pub api_used: u32,
}

impl Default for ResourceQuota {
    fn default() -> Self {
        Self {
            cpu_quota_ms: 1000,
            memory_quota_mb: 100,
            api_quota: 5,
            api_used: 0,
        }
    }
}

/// 研究步骤记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchStep {
    /// 步骤序号
    pub step: usize,

    /// 操作类型
    pub action: String,

    /// 输入
    pub input: String,

    /// 输出摘要
    pub output_summary: String,

    /// 获得的知识
    pub knowledge_extracted: usize,

    /// 耗时（毫秒）
    pub duration_ms: u64,

    /// 时间戳
    pub timestamp: DateTime<Utc>,
}

impl ResearchProject {
    /// 创建新项目
    pub fn new(problem: DiscoveredProblem) -> Self {
        let priority = ProjectPriority::from_score(problem.priority_score);

        Self {
            id: format!("proj_{}", uuid::Uuid::new_v4()),
            name: problem.statement.chars().take(50).collect(),
            description: problem.statement.clone(),
            source_problem: problem,
            state: ProjectState::Pending,
            priority,
            private_knowledge: HashMap::new(),
            progress: 0.0,
            iterations_completed: 0,
            max_iterations: 10,
            stats: ProjectStats::default(),
            created_at: Utc::now(),
            last_activity_at: Utc::now(),
            completed_at: None,
            resource_quota: ResourceQuota::default(),
            research_history: Vec::new(),
        }
    }

    /// 设置最大迭代次数
    pub fn with_max_iterations(mut self, max: usize) -> Self {
        self.max_iterations = max;
        self
    }

    /// 设置资源配额
    pub fn with_resource_quota(mut self, quota: ResourceQuota) -> Self {
        self.resource_quota = quota;
        self
    }

    /// 启动项目
    pub fn start(&mut self) {
        if self.state == ProjectState::Pending {
            self.state = ProjectState::Running;
            self.last_activity_at = Utc::now();
        }
    }

    /// 暂停项目
    pub fn pause(&mut self) {
        if self.state == ProjectState::Running {
            self.state = ProjectState::Paused;
            self.last_activity_at = Utc::now();
        }
    }

    /// 恢复项目
    pub fn resume(&mut self) {
        if self.state == ProjectState::Paused {
            self.state = ProjectState::Running;
            self.last_activity_at = Utc::now();
        }
    }

    /// 完成项目
    pub fn complete(&mut self) {
        self.state = ProjectState::Completed;
        self.progress = 1.0;
        self.completed_at = Some(Utc::now());
        self.last_activity_at = Utc::now();
    }

    /// 标记失败
    pub fn fail(&mut self, reason: &str) {
        self.state = ProjectState::Failed;
        self.last_activity_at = Utc::now();
        println!("[项目失败] {} - 原因: {}", self.name, reason);
    }

    /// 取消项目
    pub fn cancel(&mut self) {
        self.state = ProjectState::Cancelled;
        self.last_activity_at = Utc::now();
    }

    /// 记录研究步骤
    pub fn record_step(&mut self, action: &str, input: &str, output: &str, knowledge: usize, duration_ms: u64) {
        let step = ResearchStep {
            step: self.iterations_completed + 1,
            action: action.to_string(),
            input: input.to_string(),
            output_summary: output.chars().take(200).collect(),
            knowledge_extracted: knowledge,
            duration_ms,
            timestamp: Utc::now(),
        };

        self.research_history.push(step);
        self.iterations_completed += 1;
        self.stats.knowledge_gained += knowledge;
        self.last_activity_at = Utc::now();

        // 更新进度
        self.progress = (self.iterations_completed as f32 / self.max_iterations as f32).min(0.99);
    }

    /// 检查是否已完成
    pub fn is_finished(&self) -> bool {
        matches!(self.state, ProjectState::Completed | ProjectState::Failed | ProjectState::Cancelled)
    }

    /// 检查是否可以执行
    pub fn can_execute(&self) -> bool {
        matches!(self.state, ProjectState::Running)
            && self.iterations_completed < self.max_iterations
            && self.resource_quota.api_used < self.resource_quota.api_quota
    }

    /// 获取运行时长（秒）
    pub fn duration_secs(&self) -> i64 {
        let end = self.completed_at.unwrap_or_else(Utc::now);
        (end - self.created_at).num_seconds()
    }

    /// 使用一次 API 调用
    pub fn use_api(&mut self) -> bool {
        if self.resource_quota.api_used < self.resource_quota.api_quota {
            self.resource_quota.api_used += 1;
            true
        } else {
            false
        }
    }

    /// 重置周期资源使用
    pub fn reset_period_usage(&mut self) {
        self.resource_quota.api_used = 0;
    }
}

// ============ 测试 ============

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::ProblemSource;

    fn create_test_problem() -> DiscoveredProblem {
        DiscoveredProblem {
            id: "test_prob_1".to_string(),
            statement: "测试研究问题：如何优化知识图谱的查询效率".to_string(),
            source: ProblemSource::UserRequested { user_input: "测试".to_string() },
            estimated_value: 0.8,
            estimated_difficulty: 0.5,
            priority_score: 0.7,
            related_nodes: vec![],
            discovered_at: Utc::now(),
        }
    }

    #[test]
    fn test_project_creation() {
        let problem = create_test_problem();
        let project = ResearchProject::new(problem);

        assert!(!project.id.is_empty());
        assert_eq!(project.state, ProjectState::Pending);
        assert_eq!(project.priority, ProjectPriority::High);
        assert_eq!(project.progress, 0.0);
    }

    #[test]
    fn test_project_state_transitions() {
        let problem = create_test_problem();
        let mut project = ResearchProject::new(problem);

        // Pending -> Running
        project.start();
        assert_eq!(project.state, ProjectState::Running);

        // Running -> Paused
        project.pause();
        assert_eq!(project.state, ProjectState::Paused);

        // Paused -> Running
        project.resume();
        assert_eq!(project.state, ProjectState::Running);

        // Running -> Completed
        project.complete();
        assert_eq!(project.state, ProjectState::Completed);
        assert!(project.progress >= 1.0);
    }

    #[test]
    fn test_priority_from_score() {
        assert_eq!(ProjectPriority::from_score(0.9), ProjectPriority::Critical);
        assert_eq!(ProjectPriority::from_score(0.7), ProjectPriority::High);
        assert_eq!(ProjectPriority::from_score(0.5), ProjectPriority::Medium);
        assert_eq!(ProjectPriority::from_score(0.2), ProjectPriority::Low);
    }

    #[test]
    fn test_resource_weight() {
        assert_eq!(ProjectPriority::Low.resource_weight(), 0.5);
        assert_eq!(ProjectPriority::Medium.resource_weight(), 1.0);
        assert_eq!(ProjectPriority::High.resource_weight(), 1.5);
        assert_eq!(ProjectPriority::Critical.resource_weight(), 2.0);
    }

    #[test]
    fn test_record_step() {
        let problem = create_test_problem();
        let mut project = ResearchProject::new(problem);
        project.start();

        project.record_step("搜索", "优化知识图谱", "找到5篇相关文章", 3, 1500);

        assert_eq!(project.iterations_completed, 1);
        assert_eq!(project.stats.knowledge_gained, 3);
        assert!(project.progress > 0.0);
    }

    #[test]
    fn test_api_usage() {
        let problem = create_test_problem();
        let mut project = ResearchProject::new(problem);
        project.resource_quota.api_quota = 3;

        assert!(project.use_api());
        assert!(project.use_api());
        assert!(project.use_api());
        assert!(!project.use_api()); // 配额用完

        project.reset_period_usage();
        assert!(project.use_api()); // 重置后可以继续
    }

    #[test]
    fn test_can_execute() {
        let problem = create_test_problem();
        let mut project = ResearchProject::new(problem);

        // Pending 状态不能执行
        assert!(!project.can_execute());

        project.start();
        // Running 状态可以执行
        assert!(project.can_execute());

        // 达到最大迭代次数
        project.iterations_completed = project.max_iterations;
        assert!(!project.can_execute());
    }

    #[test]
    fn test_is_finished() {
        let problem = create_test_problem();
        let mut project = ResearchProject::new(problem);

        assert!(!project.is_finished());

        project.complete();
        assert!(project.is_finished());

        let problem2 = create_test_problem();
        let mut project2 = ResearchProject::new(problem2);
        project2.fail("测试失败");
        assert!(project2.is_finished());
    }

    #[test]
    fn test_with_max_iterations() {
        let problem = create_test_problem();
        let project = ResearchProject::new(problem).with_max_iterations(5);

        assert_eq!(project.max_iterations, 5);
    }
}
