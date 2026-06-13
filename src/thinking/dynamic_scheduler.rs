//! 动态调度器 - 根据问题复杂度选择策略组合
//!
//! 螺旋推进模式：
//! - 发散阶段：探索多种可能性
//! - 收敛阶段：聚焦最有希望的路径
//! - 交替进行，逐步深入

use super::strategy_loader::{ComplexityLevel, StrategyDocument, StrategyLoader};
use super::curiosity_engine::{CuriosityEngine, ExplorationTask, VacuumType};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::{Arc, RwLock};

/// 推进阶段
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProgressionPhase {
    /// 发散阶段 - 探索
    Divergent,
    /// 收敛阶段 - 聚焦
    Convergent,
}

/// 调度决策
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchedulingDecision {
    /// 选中的策略ID列表
    pub selected_strategies: Vec<String>,
    /// 当前推进阶段
    pub phase: ProgressionPhase,
    /// 阶段序号
    pub phase_index: usize,
    /// 预计执行时间（毫秒）
    pub estimated_time_ms: u64,
    /// 复杂度级别
    pub complexity: ComplexityLevel,
}

/// 动态调度器
pub struct DynamicScheduler {
    /// 策略加载器
    strategy_loader: Arc<RwLock<StrategyLoader>>,
    /// 好奇心引擎
    curiosity_engine: Arc<RwLock<CuriosityEngine>>,
    /// 当前推进阶段
    current_phase: ProgressionPhase,
    /// 阶段历史
    phase_history: VecDeque<ProgressionPhase>,
    /// 最大阶段数
    max_phases: usize,
    /// 当前阶段序号
    phase_index: usize,
}

impl DynamicScheduler {
    /// 创建动态调度器
    pub fn new(
        strategy_loader: Arc<RwLock<StrategyLoader>>,
        curiosity_engine: Arc<RwLock<CuriosityEngine>>,
    ) -> Self {
        Self {
            strategy_loader,
            curiosity_engine,
            current_phase: ProgressionPhase::Divergent,
            phase_history: VecDeque::new(),
            max_phases: 10,
            phase_index: 0,
        }
    }

    /// 根据问题复杂度选择策略组合
    pub fn select_strategies(&mut self, problem_complexity: ComplexityLevel) -> SchedulingDecision {
        // 获取适合复杂度的策略
        let strategies: Vec<StrategyDocument> = {
            let loader = self.strategy_loader.read().unwrap();
            loader.find_by_complexity(problem_complexity)
                .into_iter()
                .cloned()
                .collect()
        };

        // 根据推进阶段筛选
        let selected: Vec<String> = match self.current_phase {
            ProgressionPhase::Divergent => {
                // 发散阶段：选择所有可用策略
                strategies.into_iter()
                    .map(|s| s.meta.id)
                    .collect()
            }
            ProgressionPhase::Convergent => {
                // 收敛阶段：选择最高价值的策略
                let mut sorted: Vec<_> = strategies.into_iter().collect();
                sorted.sort_by(|a, b| {
                    b.meta.complexity_level.weight().cmp(&a.meta.complexity_level.weight())
                });
                sorted.into_iter()
                    .take(2) // 收敛时只取前两个
                    .map(|s| s.meta.id)
                    .collect()
            }
        };

        // 计算预计执行时间
        let estimated_time = self.estimate_execution_time(&selected, problem_complexity);

        SchedulingDecision {
            selected_strategies: selected,
            phase: self.current_phase,
            phase_index: self.phase_index,
            estimated_time_ms: estimated_time,
            complexity: problem_complexity,
        }
    }

    /// 推进到下一阶段
    pub fn advance_phase(&mut self) {
        self.phase_history.push_back(self.current_phase);

        if self.phase_history.len() > self.max_phases {
            self.phase_history.pop_front();
        }

        // 螺旋推进：发散 -> 收敛 -> 发散 -> 收敛
        self.current_phase = match self.current_phase {
            ProgressionPhase::Divergent => ProgressionPhase::Convergent,
            ProgressionPhase::Convergent => ProgressionPhase::Divergent,
        };

        self.phase_index += 1;

        println!("[动态调度器] 推进到 {:?} 阶段 (序号: {})",
            self.current_phase, self.phase_index);
    }

    /// 估计执行时间
    fn estimate_execution_time(&self, strategies: &[String], complexity: ComplexityLevel) -> u64 {
        let base_time = 100; // 基础时间 100ms
        let strategy_count = strategies.len() as u64;
        let complexity_factor = complexity.weight() as u64;

        base_time * strategy_count * complexity_factor
    }

    /// 处理探索任务
    pub fn process_exploration_task(&mut self, task: ExplorationTask) -> SchedulingDecision {
        // 根据任务类型确定复杂度
        let complexity = match task.vacuum_type {
            VacuumType::KnowledgeBoundary => ComplexityLevel::Standard,
            VacuumType::ParadoxTriggered => ComplexityLevel::Deep,
            VacuumType::NoveltyDetected => ComplexityLevel::Exhaustive,
        };

        self.select_strategies(complexity)
    }

    /// 获取当前阶段
    pub fn current_phase(&self) -> ProgressionPhase {
        self.current_phase
    }

    /// 获取阶段历史
    pub fn phase_history(&self) -> &VecDeque<ProgressionPhase> {
        &self.phase_history
    }

    /// 重置调度器
    pub fn reset(&mut self) {
        self.current_phase = ProgressionPhase::Divergent;
        self.phase_history.clear();
        self.phase_index = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::parser_generator::FactStore;

    fn create_test_scheduler() -> DynamicScheduler {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let mut loader = StrategyLoader::new("strategies");
        loader.load_all().ok();
        let loader = Arc::new(RwLock::new(loader));
        let curiosity = Arc::new(RwLock::new(CuriosityEngine::new(knowledge)));
        DynamicScheduler::new(loader, curiosity)
    }

    #[test]
    fn test_select_strategies_minimal() {
        let mut scheduler = create_test_scheduler();
        let decision = scheduler.select_strategies(ComplexityLevel::Minimal);

        assert_eq!(decision.phase, ProgressionPhase::Divergent);
        assert_eq!(decision.complexity, ComplexityLevel::Minimal);
    }

    #[test]
    fn test_advance_phase() {
        let mut scheduler = create_test_scheduler();

        assert_eq!(scheduler.current_phase(), ProgressionPhase::Divergent);

        scheduler.advance_phase();
        assert_eq!(scheduler.current_phase(), ProgressionPhase::Convergent);

        scheduler.advance_phase();
        assert_eq!(scheduler.current_phase(), ProgressionPhase::Divergent);
    }

    #[test]
    fn test_spiral_progression() {
        let mut scheduler = create_test_scheduler();

        for _ in 0..6 {
            scheduler.advance_phase();
        }

        assert_eq!(scheduler.phase_history().len(), 6);
        assert_eq!(scheduler.phase_index, 6);
    }

    #[test]
    fn test_time_estimation() {
        let scheduler = create_test_scheduler();

        let minimal_time = scheduler.estimate_execution_time(
            &["s1".to_string()],
            ComplexityLevel::Minimal
        );
        let exhaustive_time = scheduler.estimate_execution_time(
            &["s1".to_string(), "s2".to_string()],
            ComplexityLevel::Exhaustive
        );

        // Exhaustive 应该耗时更长
        assert!(exhaustive_time > minimal_time);
    }

    #[test]
    fn test_reset() {
        let mut scheduler = create_test_scheduler();

        scheduler.advance_phase();
        scheduler.advance_phase();
        scheduler.reset();

        assert_eq!(scheduler.current_phase(), ProgressionPhase::Divergent);
        assert_eq!(scheduler.phase_index, 0);
        assert!(scheduler.phase_history().is_empty());
    }

    #[test]
    fn test_process_exploration_task() {
        let mut scheduler = create_test_scheduler();

        let task = ExplorationTask {
            id: "test".to_string(),
            vacuum_type: VacuumType::ParadoxTriggered,
            target: "test target".to_string(),
            context: Default::default(),
            value_score: 0.8,
            priority: 1,
            created_at: std::time::Instant::now(),
            related_nodes_count: 5,
            facts_in_conflict_count: 3,
            user_goal_keywords: Vec::new(),
            involved_node_contents: Vec::new(),
        };

        let decision = scheduler.process_exploration_task(task);
        assert_eq!(decision.complexity, ComplexityLevel::Deep);
    }

    #[test]
    fn test_convergent_selection() {
        let mut scheduler = create_test_scheduler();
        scheduler.advance_phase(); // 现在是 Convergent

        let decision = scheduler.select_strategies(ComplexityLevel::Standard);

        // 收敛阶段最多选择2个策略
        assert!(decision.selected_strategies.len() <= 2);
        assert_eq!(decision.phase, ProgressionPhase::Convergent);
    }

    #[test]
    fn test_phase_history_limit() {
        let mut scheduler = create_test_scheduler();

        // 超过最大阶段数
        for _ in 0..15 {
            scheduler.advance_phase();
        }

        assert!(scheduler.phase_history().len() <= 10);
    }
}
