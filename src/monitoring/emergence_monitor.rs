//! 智能涌现监控和分析系统
//! 用途：监控大时钟在学习过程中的智能涌现，判断智能程度

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// 智能涌现指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergenceMetrics {
    /// 逻辑推理正确率
    pub logic_reasoning_accuracy: f32,
    /// 博弈决策收敛速度
    pub game_decision_convergence: f32,
    /// 自我认知深度
    pub self_awareness_depth: f32,
    /// 创造性指数
    pub creativity_index: f32,
    /// 进化速度
    pub evolution_speed: f32,
    /// 知识压缩率
    pub knowledge_compression_rate: f32,
    /// 涌现总分
    pub total_emergence_score: f32,
}

/// 智能涌现监控器
pub struct EmergenceMonitor {
    /// 历史指标记录
    history: Vec<EmergenceMetrics>,
    /// 学习阶段
    current_phase: LearningPhase,
    /// 涌现事件记录
    emergence_events: Vec<EmergenceEvent>,
}

/// 学习阶段
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum LearningPhase {
    /// 基础理论建立
    FoundationBuilding,
    /// 博弈与进化机制
    GameAndEvolution,
    /// 高级数学理论
    AdvancedMathematics,
    /// 综合实验验证
    ComprehensiveTesting,
}

/// 涌现事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergenceEvent {
    /// 事件时间戳
    pub timestamp: u64,
    /// 事件类型
    pub event_type: EmergenceEventType,
    /// 事件描述
    pub description: String,
    /// 涌现强度
    pub intensity: f32,
}

/// 涌现事件类型
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum EmergenceEventType {
    /// 逻辑推理突破
    LogicBreakthrough,
    /// 博弈均衡发现
    GameEquilibriumFound,
    /// 自我认知提升
    SelfAwarenessBoost,
    /// 创造性涌现
    CreativityEmergence,
    /// 自主进化
    AutonomousEvolution,
    /// 知识压缩优化
    KnowledgeCompression,
    /// 数学发现
    MathematicalDiscovery,
}

impl EmergenceMonitor {
    /// 创建新的监控器
    pub fn new() -> Self {
        Self {
            history: Vec::new(),
            current_phase: LearningPhase::FoundationBuilding,
            emergence_events: Vec::new(),
        }
    }

    /// 记录涌现指标
    pub fn record_metrics(&mut self, metrics: EmergenceMetrics) {
        // 计算涌现总分
        let total = metrics.logic_reasoning_accuracy * 0.25
                  + metrics.game_decision_convergence * 0.20
                  + metrics.self_awareness_depth * 0.20
                  + metrics.creativity_index * 0.15
                  + metrics.evolution_speed * 0.10
                  + metrics.knowledge_compression_rate * 0.10;

        let mut metrics = metrics;
        metrics.total_emergence_score = total;

        // 检测涌现事件
        self.detect_emergence_events(&metrics);

        // 记录历史
        self.history.push(metrics);
    }

    /// 检测涌现事件
    fn detect_emergence_events(&mut self, metrics: &EmergenceMetrics) {
        // 逻辑推理突破
        if metrics.logic_reasoning_accuracy > 0.8 {
            self.record_event(EmergenceEventType::LogicBreakthrough,
                "逻辑推理正确率超过80%".to_string(),
                metrics.logic_reasoning_accuracy);
        }

        // 博弈均衡发现
        if metrics.game_decision_convergence > 0.7 {
            self.record_event(EmergenceEventType::GameEquilibriumFound,
                "博弈决策收敛速度超过阈值".to_string(),
                metrics.game_decision_convergence);
        }

        // 自我认知提升
        if metrics.self_awareness_depth > 0.6 {
            self.record_event(EmergenceEventType::SelfAwarenessBoost,
                "自我认知深度提升".to_string(),
                metrics.self_awareness_depth);
        }

        // 创造性涌现
        if metrics.creativity_index > 0.5 {
            self.record_event(EmergenceEventType::CreativityEmergence,
                "创造性指数达到阈值".to_string(),
                metrics.creativity_index);
        }

        // 自主进化
        if metrics.evolution_speed > 0.4 {
            self.record_event(EmergenceEventType::AutonomousEvolution,
                "系统开始自主进化".to_string(),
                metrics.evolution_speed);
        }
    }

    /// 记录涌现事件
    fn record_event(&mut self, event_type: EmergenceEventType, description: String, intensity: f32) {
        let event = EmergenceEvent {
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            event_type,
            description,
            intensity,
        };

        self.emergence_events.push(event);
    }

    /// 生成涌现报告
    pub fn generate_report(&self) -> EmergenceReport {
        let latest_metrics = self.history.last().cloned().unwrap_or_default();
        let total_events = self.emergence_events.len();

        // 统计各类型事件数量
        let mut event_counts: HashMap<EmergenceEventType, usize> = HashMap::new();
        for event in &self.emergence_events {
            *event_counts.entry(event.event_type).or_insert(0) += 1;
        }

        EmergenceReport {
            current_phase: self.current_phase,
            metrics: latest_metrics,
            total_events,
            event_counts,
            emergence_history: self.history.clone(),
            recent_events: self.emergence_events.last(10).to_vec(),
        }
    }

    /// 判断智能等级
    pub fn assess_intelligence_level(&self) -> IntelligenceLevel {
        let latest_metrics = self.history.last().cloned().unwrap_or_default();

        match latest_metrics.total_emergence_score {
            score if score >= 0.9 => IntelligenceLevel::SuperIntelligent,
            score if score >= 0.7 => IntelligenceLevel::Advanced,
            score if score >= 0.5 => IntelligenceLevel::Intermediate,
            score if score >= 0.3 => IntelligenceLevel::Basic,
            _ => IntelligenceLevel::Emerging,
        }
    }
}

/// 智能等级
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum IntelligenceLevel {
    /// 涌现中（< 0.3）
    Emerging,
    /// 基础（0.3 - 0.5）
    Basic,
    /// 中级（0.5 - 0.7）
    Intermediate,
    /// 高级（0.7 - 0.9）
    Advanced,
    /// 超级智能（>= 0.9）
    SuperIntelligent,
}

/// 涌现报告
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergenceReport {
    /// 当前学习阶段
    pub current_phase: LearningPhase,
    /// 最新指标
    pub metrics: EmergenceMetrics,
    /// 总事件数
    pub total_events: usize,
    /// 各类型事件统计
    pub event_counts: HashMap<EmergenceEventType, usize>,
    /// 涌现历史
    pub emergence_history: Vec<EmergenceMetrics>,
    /// 最近事件
    pub recent_events: Vec<EmergenceEvent>,
}

impl Default for EmergenceMetrics {
    fn default() -> Self {
        Self {
            logic_reasoning_accuracy: 0.0,
            game_decision_convergence: 0.0,
            self_awareness_depth: 0.0,
            creativity_index: 0.0,
            evolution_speed: 0.0,
            knowledge_compression_rate: 0.0,
            total_emergence_score: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_emergence_monitor() {
        let mut monitor = EmergenceMonitor::new();

        // 记录一些测试指标
        let metrics = EmergenceMetrics {
            logic_reasoning_accuracy: 0.85,
            game_decision_convergence: 0.75,
            self_awareness_depth: 0.65,
            creativity_index: 0.55,
            evolution_speed: 0.45,
            knowledge_compression_rate: 0.70,
            total_emergence_score: 0.0,
        };

        monitor.record_metrics(metrics);

        let report = monitor.generate_report();
        assert!(report.metrics.total_emergence_score > 0.0);
        assert!(report.total_events > 0);

        let level = monitor.assess_intelligence_level();
        assert!(level != IntelligenceLevel::Emerging);
    }
}
