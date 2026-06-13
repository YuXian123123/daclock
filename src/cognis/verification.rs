//! 惰性量子纠缠验证系统（Phase 2）
//!
//! 实现被动标记扩散和惰性验证触发机制。
//!
//! ## 核心概念
//!
//! - **被动标记扩散**：当源事实被反驳时，所有依赖它的派生事实自动标记为待审查
//! - **惰性验证**：标记为待审查的事实不会立即重验证，而是等待下次访问时触发
//!
//! ## 硬性约束
//!
//! - 单次标记扩散不超过 500 节点
//! - 单次验证不超过 5 秒
//! - CPU 使用不超过单核 30%

use super::{CogniFact, CogniParticle, VerificationStatus};
use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, Instant};

/// 硬性约束常量
pub mod constraints {
    /// 单次标记扩散最大节点数
    pub const MAX_CASCADE_NODES: usize = 500;

    /// 单次验证最大时间（毫秒）
    pub const MAX_VERIFICATION_TIME_MS: u64 = 5000;

    /// CPU 使用率上限（百分比）
    pub const MAX_CPU_PERCENT: u32 = 30;
}

/// 验证结果
#[derive(Debug, Clone)]
pub enum VerificationOutcome {
    /// 验证通过，事实仍然正确
    Passed,

    /// 验证失败，事实需要反驳
    Failed { reason: String },

    /// 验证超时
    Timeout,

    /// 验证跳过（事实不存在或已验证）
    Skipped,
}

/// 惰性验证触发器
///
/// 在访问事实时触发验证，而不是立即验证。
/// 验证操作受到时间和 CPU 约束的限制。
pub struct BackgroundVerifier {
    /// 最大验证时间
    max_time: Duration,

    /// 验证计数器（用于性能监控）
    verification_count: u64,

    /// 总验证时间（用于性能监控）
    total_time: Duration,
}

impl Default for BackgroundVerifier {
    fn default() -> Self {
        Self {
            max_time: Duration::from_millis(constraints::MAX_VERIFICATION_TIME_MS),
            verification_count: 0,
            total_time: Duration::ZERO,
        }
    }
}

impl BackgroundVerifier {
    /// 创建新的验证器
    pub fn new() -> Self {
        Self::default()
    }

    /// 惰性验证：在访问时触发验证（同步版本）
    ///
    /// # 参数
    /// - `fact_id`: 待验证的事实 ID
    /// - `store`: 事实存储
    /// - `verifier_fn`: 实际验证函数（返回 true 表示验证通过）
    ///
    /// # 返回
    /// - `VerificationOutcome`: 验证结果
    ///
    /// # 硬性约束
    /// - 验证时间不超过 5 秒
    ///
    /// # 已知问题
    /// - 同步版本无法中断长时间运行的验证函数
    /// - 建议使用 `verify_lazy_async` 获得真正的超时保护
    pub fn verify_lazy<F>(
        &mut self,
        fact_id: u64,
        store: &mut CogniFactStore,
        verifier_fn: F,
    ) -> VerificationOutcome
    where
        F: FnOnce(&CogniParticle) -> bool,
    {
        // 检查事实是否存在
        let fact = store.get(fact_id);
        if fact.is_none() {
            return VerificationOutcome::Skipped;
        }

        // 检查是否需要验证
        let status = fact.unwrap().verification_status;
        if status == VerificationStatus::Verified {
            return VerificationOutcome::Skipped;
        }

        // 记录开始时间
        let start = Instant::now();

        // 执行验证（同步，无法中断）
        let particle = store.get(fact_id).unwrap().particle.clone();
        let passed = verifier_fn(&particle);

        // 检查时间约束
        let elapsed = start.elapsed();
        if elapsed > self.max_time {
            // 超时：恢复待审查状态
            return VerificationOutcome::Timeout;
        }

        // 更新统计
        self.verification_count += 1;
        self.total_time += elapsed;

        // 更新事实状态
        if passed {
            if let Some(fact) = store.get_mut(fact_id) {
                fact.re_verify();
            }
            VerificationOutcome::Passed
        } else {
            if let Some(fact) = store.get_mut(fact_id) {
                fact.mark_contradicted();
            }
            VerificationOutcome::Failed {
                reason: "验证函数返回 false".to_string(),
            }
        }
    }

    /// 惰性验证：异步版本，提供真正的超时保护
    ///
    /// # 参数
    /// - `fact_id`: 待验证的事实 ID
    /// - `store`: 事实存储
    /// - `verifier_fn`: 异步验证函数
    ///
    /// # 返回
    /// - `VerificationOutcome`: 验证结果
    ///
    /// # 硬性约束
    /// - 验证时间不超过 5 秒（通过 tokio::time::timeout 强制执行）
    ///
    /// # 优势
    /// - 真正的超时保护：即使验证函数长时间运行，也会在超时后强制返回
    /// - 不会阻塞其他异步任务
    pub async fn verify_lazy_async<F, Fut>(
        &mut self,
        fact_id: u64,
        store: &mut CogniFactStore,
        verifier_fn: F,
    ) -> VerificationOutcome
    where
        F: FnOnce(CogniParticle) -> Fut,
        Fut: std::future::Future<Output = bool>,
    {
        // 检查事实是否存在
        let fact = store.get(fact_id);
        if fact.is_none() {
            return VerificationOutcome::Skipped;
        }

        // 检查是否需要验证
        let status = fact.unwrap().verification_status;
        if status == VerificationStatus::Verified {
            return VerificationOutcome::Skipped;
        }

        let particle = store.get(fact_id).unwrap().particle.clone();

        // 使用 tokio::time::timeout 提供真正的超时保护
        let start = Instant::now();
        let result = tokio::time::timeout(self.max_time, verifier_fn(particle)).await;

        let elapsed = start.elapsed();

        match result {
            Ok(passed) => {
                // 验证在时间内完成
                self.verification_count += 1;
                self.total_time += elapsed;

                if passed {
                    if let Some(fact) = store.get_mut(fact_id) {
                        fact.re_verify();
                    }
                    VerificationOutcome::Passed
                } else {
                    if let Some(fact) = store.get_mut(fact_id) {
                        fact.mark_contradicted();
                    }
                    VerificationOutcome::Failed {
                        reason: "验证函数返回 false".to_string(),
                    }
                }
            }
            Err(_) => {
                // 超时：tokio::time::timeout 强制中断
                VerificationOutcome::Timeout
            }
        }
    }

    /// 批量惰性验证：验证所有待审查的事实
    ///
    /// # 参数
    /// - `store`: 事实存储
    /// - `verifier_fn`: 实际验证函数
    ///
    /// # 返回
    /// - `(验证通过数, 验证失败数, 超时数, 跳过数)`
    ///
    /// # 硬性约束
    /// - 总验证时间不超过 5 秒 × 待审查事实数（但实际上每个事实单独限制）
    ///
    /// # 已知问题
    /// - 同步版本无法中断长时间运行的验证函数
    /// - 建议使用 `verify_all_pending_async` 获得真正的超时保护
    pub fn verify_all_pending<F>(
        &mut self,
        store: &mut CogniFactStore,
        verifier_fn: F,
    ) -> (usize, usize, usize, usize)
    where
        F: Fn(&CogniParticle) -> bool,
    {
        let pending_ids = store.get_pending_review_ids();
        let mut passed = 0;
        let mut failed = 0;
        let mut timeout = 0;
        let mut skipped = 0;

        for id in pending_ids {
            let outcome = self.verify_lazy(id, store, |p| verifier_fn(p));
            match outcome {
                VerificationOutcome::Passed => passed += 1,
                VerificationOutcome::Failed { .. } => failed += 1,
                VerificationOutcome::Timeout => timeout += 1,
                VerificationOutcome::Skipped => skipped += 1,
            }
        }

        (passed, failed, timeout, skipped)
    }

    /// 批量验证所有待审查事实（异步版本，推荐使用）
    ///
    /// # 参数
    /// - `store`: 事实存储
    /// - `verifier_fn`: 异步验证函数（返回 true 表示验证通过）
    ///
    /// # 返回
    /// - `(验证通过数, 验证失败数, 超时数, 跳过数)`
    ///
    /// # 硬性约束
    /// - 每个事实验证时间不超过 5 秒（通过 tokio::time::timeout 强制执行）
    ///
    /// # 优势
    /// - 真正的超时保护：即使验证函数长时间运行，也会在超时后强制返回
    /// - 不会阻塞其他异步任务
    pub async fn verify_all_pending_async<F, Fut>(
        &mut self,
        store: &mut CogniFactStore,
        verifier_fn: F,
    ) -> (usize, usize, usize, usize)
    where
        F: Fn(CogniParticle) -> Fut,
        Fut: std::future::Future<Output = bool>,
    {
        let pending_ids = store.get_pending_review_ids();
        let mut passed = 0;
        let mut failed = 0;
        let mut timeout = 0;
        let mut skipped = 0;

        for id in pending_ids {
            let outcome = self.verify_lazy_async(id, store, |p| verifier_fn(p)).await;
            match outcome {
                VerificationOutcome::Passed => passed += 1,
                VerificationOutcome::Failed { .. } => failed += 1,
                VerificationOutcome::Timeout => timeout += 1,
                VerificationOutcome::Skipped => skipped += 1,
            }
        }

        (passed, failed, timeout, skipped)
    }

    /// 获取验证统计
    pub fn stats(&self) -> VerifierStats {
        VerifierStats {
            verification_count: self.verification_count,
            total_time_ms: self.total_time.as_millis() as u64,
            avg_time_ms: if self.verification_count > 0 {
                self.total_time.as_millis() as u64 / self.verification_count
            } else {
                0
            },
        }
    }
}

/// 验证器统计信息
#[derive(Debug, Clone)]
pub struct VerifierStats {
    pub verification_count: u64,
    pub total_time_ms: u64,
    pub avg_time_ms: u64,
}

// ==================== 性能约束监控 ====================

/// 约束违规级别
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViolationLevel {
    /// 警告：接近约束阈值（80%）
    Warning,

    /// 硬性违规：超过约束阈值
    HardViolation,
}

/// 约束违规事件
#[derive(Debug, Clone)]
pub struct ConstraintViolation {
    /// 违规类型
    pub violation_type: ConstraintType,

    /// 违规级别
    pub level: ViolationLevel,

    /// 当前值
    pub current_value: f64,

    /// 约束阈值
    pub threshold: f64,

    /// 时间戳
    pub timestamp: Instant,
}

/// 约束类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintType {
    /// 级联标记节点数
    CascadeNodes,

    /// 验证时间（毫秒）
    VerificationTime,

    /// CPU 使用率（百分比）
    CpuUsage,
}

/// 惰性量子纠缠监控器
///
/// 监控性能约束，确保不超过硬性限制：
/// - 级联标记节点数：不超过 500
/// - 验证时间：不超过 5 秒
/// - CPU 使用：不超过单核 30%
#[derive(Debug, Default)]
pub struct EntanglementMonitor {
    /// 级联标记统计
    cascade_stats: CascadeStats,

    /// 验证统计
    verification_stats: VerificationTimeStats,

    /// 违规历史
    violations: Vec<ConstraintViolation>,
}

/// 级联标记统计
#[derive(Debug, Clone, Default)]
struct CascadeStats {
    total_cascades: u64,
    total_nodes_marked: u64,
    max_nodes_in_single_cascade: usize,
}

/// 验证时间统计
#[derive(Debug, Clone, Default)]
struct VerificationTimeStats {
    total_verifications: u64,
    total_time_ms: u64,
    max_time_ms: u64,
}

impl EntanglementMonitor {
    /// 创建新监控器
    pub fn new() -> Self {
        Self::default()
    }

    /// 记录级联标记操作
    ///
    /// # 返回
    /// - `Ok(())` 如果未超过硬性约束
    /// - `Err(violation)` 如果超过硬性约束
    pub fn record_cascade(&mut self, nodes_marked: usize) -> Result<(), ConstraintViolation> {
        self.cascade_stats.total_cascades += 1;
        self.cascade_stats.total_nodes_marked += nodes_marked as u64;

        if nodes_marked > self.cascade_stats.max_nodes_in_single_cascade {
            self.cascade_stats.max_nodes_in_single_cascade = nodes_marked;
        }

        // 检查硬性约束
        if nodes_marked > constraints::MAX_CASCADE_NODES {
            let violation = ConstraintViolation {
                violation_type: ConstraintType::CascadeNodes,
                level: ViolationLevel::HardViolation,
                current_value: nodes_marked as f64,
                threshold: constraints::MAX_CASCADE_NODES as f64,
                timestamp: Instant::now(),
            };
            self.violations.push(violation.clone());
            return Err(violation);
        }

        // 检查警告阈值（80%）
        let warning_threshold = (constraints::MAX_CASCADE_NODES as f64) * 0.8;
        if nodes_marked as f64 > warning_threshold {
            let violation = ConstraintViolation {
                violation_type: ConstraintType::CascadeNodes,
                level: ViolationLevel::Warning,
                current_value: nodes_marked as f64,
                threshold: constraints::MAX_CASCADE_NODES as f64,
                timestamp: Instant::now(),
            };
            self.violations.push(violation);
        }

        Ok(())
    }

    /// 记录验证操作
    ///
    /// # 返回
    /// - `Ok(())` 如果未超过硬性约束
    /// - `Err(violation)` 如果超过硬性约束
    pub fn record_verification(&mut self, time_ms: u64) -> Result<(), ConstraintViolation> {
        self.verification_stats.total_verifications += 1;
        self.verification_stats.total_time_ms += time_ms;

        if time_ms > self.verification_stats.max_time_ms {
            self.verification_stats.max_time_ms = time_ms;
        }

        // 检查硬性约束
        if time_ms > constraints::MAX_VERIFICATION_TIME_MS {
            let violation = ConstraintViolation {
                violation_type: ConstraintType::VerificationTime,
                level: ViolationLevel::HardViolation,
                current_value: time_ms as f64,
                threshold: constraints::MAX_VERIFICATION_TIME_MS as f64,
                timestamp: Instant::now(),
            };
            self.violations.push(violation.clone());
            return Err(violation);
        }

        // 检查警告阈值（80%）
        let warning_threshold = (constraints::MAX_VERIFICATION_TIME_MS as f64) * 0.8;
        if time_ms as f64 > warning_threshold {
            let violation = ConstraintViolation {
                violation_type: ConstraintType::VerificationTime,
                level: ViolationLevel::Warning,
                current_value: time_ms as f64,
                threshold: constraints::MAX_VERIFICATION_TIME_MS as f64,
                timestamp: Instant::now(),
            };
            self.violations.push(violation);
        }

        Ok(())
    }

    /// 获取监控报告
    pub fn report(&self) -> MonitorReport {
        MonitorReport {
            total_cascades: self.cascade_stats.total_cascades,
            total_nodes_marked: self.cascade_stats.total_nodes_marked,
            max_nodes_in_cascade: self.cascade_stats.max_nodes_in_single_cascade,
            total_verifications: self.verification_stats.total_verifications,
            total_verification_time_ms: self.verification_stats.total_time_ms,
            max_verification_time_ms: self.verification_stats.max_time_ms,
            violation_count: self.violations.len(),
            hard_violations: self
                .violations
                .iter()
                .filter(|v| v.level == ViolationLevel::HardViolation)
                .count(),
            warnings: self
                .violations
                .iter()
                .filter(|v| v.level == ViolationLevel::Warning)
                .count(),
        }
    }

    /// 获取所有违规记录
    pub fn violations(&self) -> &[ConstraintViolation] {
        &self.violations
    }

    /// 清除违规历史
    pub fn clear_violations(&mut self) {
        self.violations.clear();
    }

    /// 检查是否健康（无硬性违规）
    pub fn is_healthy(&self) -> bool {
        self.violations
            .iter()
            .all(|v| v.level != ViolationLevel::HardViolation)
    }
}

/// 监控报告
#[derive(Debug, Clone)]
pub struct MonitorReport {
    /// 总级联次数
    pub total_cascades: u64,

    /// 总标记节点数
    pub total_nodes_marked: u64,

    /// 单次级联最大节点数
    pub max_nodes_in_cascade: usize,

    /// 总验证次数
    pub total_verifications: u64,

    /// 总验证时间（毫秒）
    pub total_verification_time_ms: u64,

    /// 单次验证最大时间（毫秒）
    pub max_verification_time_ms: u64,

    /// 违规总数
    pub violation_count: usize,

    /// 硬性违规数
    pub hard_violations: usize,

    /// 警告数
    pub warnings: usize,
}

impl std::fmt::Display for MonitorReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "=== 惰性量子纠缠监控报告 ===")?;
        writeln!(f, "级联标记:")?;
        writeln!(f, "  - 总次数: {}", self.total_cascades)?;
        writeln!(f, "  - 总节点数: {}", self.total_nodes_marked)?;
        writeln!(
            f,
            "  - 单次最大: {}/{} ({:.1}%)",
            self.max_nodes_in_cascade,
            constraints::MAX_CASCADE_NODES,
            self.max_nodes_in_cascade as f64 / constraints::MAX_CASCADE_NODES as f64 * 100.0
        )?;
        writeln!(f, "验证:")?;
        writeln!(f, "  - 总次数: {}", self.total_verifications)?;
        writeln!(f, "  - 总时间: {}ms", self.total_verification_time_ms)?;
        writeln!(
            f,
            "  - 单次最大: {}/{}ms ({:.1}%)",
            self.max_verification_time_ms,
            constraints::MAX_VERIFICATION_TIME_MS,
            self.max_verification_time_ms as f64 / constraints::MAX_VERIFICATION_TIME_MS as f64
                * 100.0
        )?;
        writeln!(f, "违规:")?;
        writeln!(f, "  - 总数: {}", self.violation_count)?;
        writeln!(f, "  - 警告: {}", self.warnings)?;
        writeln!(f, "  - 硬性违规: {}", self.hard_violations)?;
        write!(f, "状态: {}", if self.hard_violations == 0 { "健康 ✓" } else { "异常 ✗" })
    }
}

/// 认知事实存储（带验证状态）
#[derive(Debug, Clone)]
pub struct CogniFactStore {
    /// 事实存储：ID -> CogniFact
    facts: HashMap<u64, CogniFact>,

    /// 反向依赖索引：被依赖的事实ID -> 依赖它的事实ID列表
    /// 用于快速查找所有依赖某个事实的其他事实
    dependency_index: HashMap<u64, HashSet<u64>>,

    /// 下一个事实ID
    next_id: u64,
}

impl Default for CogniFactStore {
    fn default() -> Self {
        Self {
            facts: HashMap::new(),
            dependency_index: HashMap::new(),
            next_id: 1,
        }
    }
}

impl CogniFactStore {
    /// 创建空的事实存储
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加认知事实
    ///
    /// # 返回
    /// 分配的事实 ID
    pub fn add(&mut self, particle: CogniParticle) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        let fact = CogniFact::new(id, particle);
        self.facts.insert(id, fact);

        id
    }

    /// 添加认知事实（指定来源）
    pub fn add_with_source(
        &mut self,
        particle: CogniParticle,
        source: crate::cognis::KnowledgeSource,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        let fact = CogniFact::with_source(id, particle, source);
        self.facts.insert(id, fact);

        id
    }

    /// 添加人工审核的种子知识
    pub fn add_human_verified(&mut self, particle: CogniParticle) -> u64 {
        self.add_with_source(particle, crate::cognis::KnowledgeSource::HumanVerified)
    }

    /// 添加自动归纳的自噬产出
    pub fn add_auto_inducted(&mut self, particle: CogniParticle) -> u64 {
        self.add_with_source(particle, crate::cognis::KnowledgeSource::AutoInducted)
    }

    /// 添加事实并建立依赖关系
    ///
    /// # 参数
    /// - `particle`: 认知素
    /// - `depends_on`: 依赖的事实 ID 列表
    ///
    /// # 返回
    /// 分配的事实 ID
    pub fn add_with_dependencies(
        &mut self,
        particle: CogniParticle,
        depends_on: &[u64],
    ) -> u64 {
        let id = self.add(particle);

        // 建立反向依赖索引
        for &dep_id in depends_on {
            self.dependency_index
                .entry(dep_id)
                .or_default()
                .insert(id);
        }

        id
    }

    /// 获取事实
    pub fn get(&self, id: u64) -> Option<&CogniFact> {
        self.facts.get(&id)
    }

    /// 获取可变事实
    pub fn get_mut(&mut self, id: u64) -> Option<&mut CogniFact> {
        self.facts.get_mut(&id)
    }

    /// 获取事实数量
    pub fn len(&self) -> usize {
        self.facts.len()
    }

    /// 是否为空
    pub fn is_empty(&self) -> bool {
        self.facts.is_empty()
    }

    /// 标记事实为已反驳，并触发被动标记扩散
    ///
    /// # 参数
    /// - `fact_id`: 被反驳的事实 ID
    ///
    /// # 返回
    /// - `Ok(count)`: 成功标记，返回受影响的节点数（包括源节点）
    /// - `Err(message)`: 超过硬性约束
    ///
    /// # 硬性约束
    /// - 受影响节点数不超过 `MAX_CASCADE_NODES` (500)
    pub fn mark_contradicted_with_cascade(&mut self, fact_id: u64) -> Result<usize, String> {
        // 1. 标记源事实为已反驳
        if let Some(fact) = self.facts.get_mut(&fact_id) {
            fact.mark_contradicted();
        } else {
            return Err(format!("事实 {} 不存在", fact_id));
        }

        // 2. BFS 遍历依赖图，标记所有派生事实为待审查
        let cascade_result = cascade_mark_pending_review(
            fact_id,
            &self.dependency_index,
            &mut self.facts,
        )?;

        // 总受影响节点数 = 1（源节点）+ 级联节点数
        Ok(1 + cascade_result)
    }

    /// 获取所有待审查的事实 ID
    pub fn get_pending_review_ids(&self) -> Vec<u64> {
        self.facts
            .iter()
            .filter(|(_, fact)| fact.verification_status == VerificationStatus::PendingReview)
            .map(|(id, _)| *id)
            .collect()
    }

    /// 获取所有已反驳的事实 ID
    pub fn get_contradicted_ids(&self) -> Vec<u64> {
        self.facts
            .iter()
            .filter(|(_, fact)| fact.verification_status == VerificationStatus::Contradicted)
            .map(|(id, _)| *id)
            .collect()
    }

    /// 获取验证状态统计
    pub fn verification_stats(&self) -> VerificationStats {
        let mut stats = VerificationStats::default();
        for (_, fact) in &self.facts {
            match fact.verification_status {
                VerificationStatus::Verified => stats.verified += 1,
                VerificationStatus::PendingReview => stats.pending_review += 1,
                VerificationStatus::Contradicted => stats.contradicted += 1,
            }
        }
        stats.total = self.facts.len();
        stats
    }
}

/// 验证状态统计
#[derive(Debug, Clone, Default)]
pub struct VerificationStats {
    pub total: usize,
    pub verified: usize,
    pub pending_review: usize,
    pub contradicted: usize,
}

/// 被动标记扩散（BFS 遍历依赖图）
///
/// 当源事实被反驳时，所有依赖它的派生事实自动标记为待审查状态。
///
/// # 参数
/// - `source_id`: 被反驳的事实 ID
/// - `dependency_index`: 反向依赖索引
/// - `facts`: 事实存储（可变，用于更新状态）
///
/// # 返回
/// - `Ok(count)`: 成功标记的节点数
/// - `Err(message)`: 超过硬性约束
///
/// # 硬性约束
/// - 标记节点数不超过 `MAX_CASCADE_NODES` (500)
///
/// # 算法
/// 使用 BFS 遍历依赖图，确保：
/// 1. 每个节点只访问一次
/// 2. 受影响节点数不超过硬性约束
/// 3. 只标记为待审查，不触发验证（惰性）
pub fn cascade_mark_pending_review(
    source_id: u64,
    dependency_index: &HashMap<u64, HashSet<u64>>,
    facts: &mut HashMap<u64, CogniFact>,
) -> Result<usize, String> {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    let mut marked_count = 0;

    // 初始化队列：从源事实的所有直接依赖者开始
    if let Some(dependents) = dependency_index.get(&source_id) {
        for &dep_id in dependents {
            queue.push_back(dep_id);
        }
    }

    // BFS 遍历
    while let Some(current_id) = queue.pop_front() {
        // 检查硬性约束
        if marked_count >= constraints::MAX_CASCADE_NODES {
            return Err(format!(
                "级联标记超过硬性约束：已标记 {} 节点，上限 {}",
                marked_count, constraints::MAX_CASCADE_NODES
            ));
        }

        // 跳过已访问节点
        if visited.contains(&current_id) {
            continue;
        }
        visited.insert(current_id);

        // 标记为待审查
        if let Some(fact) = facts.get_mut(&current_id) {
            fact.mark_pending_review();
            marked_count += 1;

            // 将其依赖者加入队列
            if let Some(dependents) = dependency_index.get(&current_id) {
                for &dep_id in dependents {
                    if !visited.contains(&dep_id) {
                        queue.push_back(dep_id);
                    }
                }
            }
        }
    }

    Ok(marked_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cogni_fact_store_add() {
        let mut store = CogniFactStore::new();

        let particle = CogniParticle::Entity {
            id: 1,
            name: "苹果".to_string(),
        };
        let id = store.add(particle.clone());

        assert_eq!(id, 1);
        assert_eq!(store.len(), 1);

        let fact = store.get(id).unwrap();
        assert_eq!(fact.particle, particle);
        // 默认来源是 UserInput，默认状态是 PendingReview
        assert_eq!(fact.verification_status, VerificationStatus::PendingReview);
    }

    #[test]
    fn test_cogni_fact_store_add_human_verified() {
        let mut store = CogniFactStore::new();

        let particle = CogniParticle::Entity {
            id: 1,
            name: "种子知识".to_string(),
        };
        let id = store.add_human_verified(particle);

        let fact = store.get(id).unwrap();
        assert_eq!(fact.verification_status, VerificationStatus::Verified);
    }

    #[test]
    fn test_cogni_fact_store_add_with_dependencies() {
        let mut store = CogniFactStore::new();

        // 添加基础事实
        let base_id = store.add(CogniParticle::Entity {
            id: 1,
            name: "水果".to_string(),
        });

        // 添加依赖事实
        let derived_id = store.add_with_dependencies(
            CogniParticle::Entity {
                id: 2,
                name: "苹果".to_string(),
            },
            &[base_id],
        );

        // 检查反向依赖索引
        let dependents = store.dependency_index.get(&base_id).unwrap();
        assert!(dependents.contains(&derived_id));
    }

    #[test]
    fn test_cascade_mark_pending_review_simple() {
        let mut store = CogniFactStore::new();

        // 创建依赖链：A <- B <- C
        let a_id = store.add(CogniParticle::Entity {
            id: 1,
            name: "A".to_string(),
        });
        let b_id = store.add_with_dependencies(
            CogniParticle::Entity {
                id: 2,
                name: "B".to_string(),
            },
            &[a_id],
        );
        let _c_id = store.add_with_dependencies(
            CogniParticle::Entity {
                id: 3,
                name: "C".to_string(),
            },
            &[b_id],
        );

        // 标记 A 为已反驳
        let result = store.mark_contradicted_with_cascade(a_id);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 3); // A + B + C = 3

        // 检查状态
        assert_eq!(
            store.get(a_id).unwrap().verification_status,
            VerificationStatus::Contradicted
        );
        assert_eq!(
            store.get(b_id).unwrap().verification_status,
            VerificationStatus::PendingReview
        );
    }

    #[test]
    fn test_cascade_mark_pending_review_max_constraint() {
        let mut store = CogniFactStore::new();

        // 创建超过 500 个节点
        let base_id = store.add(CogniParticle::Entity {
            id: 1,
            name: "base".to_string(),
        });

        for i in 1..=600 {
            store.add_with_dependencies(
                CogniParticle::Entity {
                    id: i as u64 + 1,
                    name: format!("node_{}", i),
                },
                &[base_id],
            );
        }

        // 标记 base 为已反驳，应该触发硬性约束
        let result = store.mark_contradicted_with_cascade(base_id);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("硬性约束"));
    }

    #[test]
    fn test_verification_stats() {
        let mut store = CogniFactStore::new();

        // 添加事实
        let a_id = store.add(CogniParticle::Entity {
            id: 1,
            name: "A".to_string(),
        });
        let b_id = store.add_with_dependencies(
            CogniParticle::Entity {
                id: 2,
                name: "B".to_string(),
            },
            &[a_id],
        );
        // C 使用人工审核，初始状态为 Verified
        store.add_human_verified(CogniParticle::Entity {
            id: 3,
            name: "C".to_string(),
        });

        // 标记 A 为已反驳
        store.mark_contradicted_with_cascade(a_id).unwrap();

        // 检查统计
        let stats = store.verification_stats();
        assert_eq!(stats.total, 3);
        assert_eq!(stats.verified, 1); // C (人工审核)
        assert_eq!(stats.pending_review, 1); // B
        assert_eq!(stats.contradicted, 1); // A
    }

    #[test]
    fn test_constraints_values() {
        // 验证硬性约束值
        assert_eq!(constraints::MAX_CASCADE_NODES, 500);
        assert_eq!(constraints::MAX_VERIFICATION_TIME_MS, 5000);
        assert_eq!(constraints::MAX_CPU_PERCENT, 30);
    }

    // ==================== BackgroundVerifier 测试 ====================

    #[test]
    fn test_background_verifier_new() {
        let verifier = BackgroundVerifier::new();
        let stats = verifier.stats();
        assert_eq!(stats.verification_count, 0);
        assert_eq!(stats.total_time_ms, 0);
    }

    #[test]
    fn test_verify_lazy_passed() {
        let mut store = CogniFactStore::new();
        let fact_id = store.add(CogniParticle::Entity {
            id: 1,
            name: "苹果".to_string(),
        });

        // 标记为待审查
        store.get_mut(fact_id).unwrap().mark_pending_review();

        let mut verifier = BackgroundVerifier::new();
        let outcome = verifier.verify_lazy(fact_id, &mut store, |_| true);

        assert!(matches!(outcome, VerificationOutcome::Passed));
        assert_eq!(
            store.get(fact_id).unwrap().verification_status,
            VerificationStatus::Verified
        );
    }

    #[test]
    fn test_verify_lazy_failed() {
        let mut store = CogniFactStore::new();
        let fact_id = store.add(CogniParticle::Entity {
            id: 1,
            name: "苹果".to_string(),
        });

        // 标记为待审查
        store.get_mut(fact_id).unwrap().mark_pending_review();

        let mut verifier = BackgroundVerifier::new();
        let outcome = verifier.verify_lazy(fact_id, &mut store, |_| false);

        assert!(matches!(outcome, VerificationOutcome::Failed { .. }));
        assert_eq!(
            store.get(fact_id).unwrap().verification_status,
            VerificationStatus::Contradicted
        );
    }

    #[test]
    fn test_verify_lazy_skipped_already_verified() {
        let mut store = CogniFactStore::new();
        // 使用人工审核的知识，初始状态为 Verified
        let fact_id = store.add_human_verified(CogniParticle::Entity {
            id: 1,
            name: "苹果".to_string(),
        });

        // 不标记为待审查，保持已验证状态
        let mut verifier = BackgroundVerifier::new();
        let outcome = verifier.verify_lazy(fact_id, &mut store, |_| {
            panic!("不应该调用验证函数");
        });

        assert!(matches!(outcome, VerificationOutcome::Skipped));
    }

    #[test]
    fn test_verify_lazy_skipped_nonexistent() {
        let mut store = CogniFactStore::new();
        let mut verifier = BackgroundVerifier::new();
        let outcome = verifier.verify_lazy(999, &mut store, |_| true);

        assert!(matches!(outcome, VerificationOutcome::Skipped));
    }

    #[test]
    fn test_verify_all_pending() {
        let mut store = CogniFactStore::new();

        // 添加事实并创建依赖关系
        let base_id = store.add(CogniParticle::Entity {
            id: 1,
            name: "水果".to_string(),
        });
        let a_id = store.add_with_dependencies(
            CogniParticle::Entity {
                id: 2,
                name: "苹果".to_string(),
            },
            &[base_id],
        );
        let b_id = store.add_with_dependencies(
            CogniParticle::Entity {
                id: 3,
                name: "香蕉".to_string(),
            },
            &[base_id],
        );

        // 标记 base 为已反驳
        store.mark_contradicted_with_cascade(base_id).unwrap();

        // 验证所有待审查（苹果和香蕉应该都是待审查）
        let mut verifier = BackgroundVerifier::new();
        let (passed, failed, timeout, skipped) = verifier.verify_all_pending(&mut store, |_| true);

        assert_eq!(passed, 2); // 苹果和香蕉都通过
        assert_eq!(failed, 0);
        assert_eq!(timeout, 0);
        assert_eq!(skipped, 0);
    }

    #[tokio::test]
    async fn test_verify_all_pending_async() {
        let mut store = CogniFactStore::new();

        // 添加事实并创建依赖关系
        let base_id = store.add(CogniParticle::Entity {
            id: 1,
            name: "水果".to_string(),
        });
        let a_id = store.add_with_dependencies(
            CogniParticle::Entity {
                id: 2,
                name: "苹果".to_string(),
            },
            &[base_id],
        );
        let b_id = store.add_with_dependencies(
            CogniParticle::Entity {
                id: 3,
                name: "香蕉".to_string(),
            },
            &[base_id],
        );

        // 标记 base 为已反驳
        store.mark_contradicted_with_cascade(base_id).unwrap();

        // 异步验证所有待审查
        let mut verifier = BackgroundVerifier::new();
        let (passed, failed, timeout, skipped) =
            verifier.verify_all_pending_async(&mut store, |_| async { true }).await;

        assert_eq!(passed, 2); // 苹果和香蕉都通过
        assert_eq!(failed, 0);
        assert_eq!(timeout, 0);
        assert_eq!(skipped, 0);
    }

    #[test]
    fn test_verifier_stats() {
        let mut store = CogniFactStore::new();
        let fact_id = store.add(CogniParticle::Entity {
            id: 1,
            name: "苹果".to_string(),
        });
        store.get_mut(fact_id).unwrap().mark_pending_review();

        let mut verifier = BackgroundVerifier::new();
        verifier.verify_lazy(fact_id, &mut store, |_| true);

        let stats = verifier.stats();
        assert_eq!(stats.verification_count, 1);
        assert!(stats.total_time_ms < 100); // 应该很快
    }

    // ==================== EntanglementMonitor 测试 ====================

    #[test]
    fn test_entanglement_monitor_new() {
        let monitor = EntanglementMonitor::new();
        let report = monitor.report();

        assert_eq!(report.total_cascades, 0);
        assert_eq!(report.total_verifications, 0);
        assert_eq!(report.violation_count, 0);
        assert!(monitor.is_healthy());
    }

    #[test]
    fn test_monitor_record_cascade_within_limit() {
        let mut monitor = EntanglementMonitor::new();

        // 记录 100 个节点的级联（在限制内）
        let result = monitor.record_cascade(100);
        assert!(result.is_ok());

        let report = monitor.report();
        assert_eq!(report.total_cascades, 1);
        assert_eq!(report.total_nodes_marked, 100);
        assert_eq!(report.max_nodes_in_cascade, 100);
    }

    #[test]
    fn test_monitor_record_cascade_warning_threshold() {
        let mut monitor = EntanglementMonitor::new();

        // 记录 450 个节点（90%，超过 80% 警告阈值）
        let result = monitor.record_cascade(450);
        assert!(result.is_ok()); // 仍在限制内

        let report = monitor.report();
        assert_eq!(report.warnings, 1); // 应该有警告
        assert_eq!(report.hard_violations, 0);
    }

    #[test]
    fn test_monitor_record_cascade_hard_violation() {
        let mut monitor = EntanglementMonitor::new();

        // 记录 600 个节点（超过 500 限制）
        let result = monitor.record_cascade(600);
        assert!(result.is_err()); // 硬性违规

        let violation = result.unwrap_err();
        assert_eq!(violation.violation_type, ConstraintType::CascadeNodes);
        assert_eq!(violation.level, ViolationLevel::HardViolation);
        assert_eq!(violation.current_value, 600.0);
        assert_eq!(violation.threshold, 500.0);

        let report = monitor.report();
        assert_eq!(report.hard_violations, 1);
        assert!(!monitor.is_healthy());
    }

    #[test]
    fn test_monitor_record_verification_within_limit() {
        let mut monitor = EntanglementMonitor::new();

        // 记录 100ms 的验证（在限制内）
        let result = monitor.record_verification(100);
        assert!(result.is_ok());

        let report = monitor.report();
        assert_eq!(report.total_verifications, 1);
        assert_eq!(report.total_verification_time_ms, 100);
    }

    #[test]
    fn test_monitor_record_verification_hard_violation() {
        let mut monitor = EntanglementMonitor::new();

        // 记录 6000ms 的验证（超过 5000ms 限制）
        let result = monitor.record_verification(6000);
        assert!(result.is_err()); // 硬性违规

        let violation = result.unwrap_err();
        assert_eq!(violation.violation_type, ConstraintType::VerificationTime);
        assert_eq!(violation.level, ViolationLevel::HardViolation);
    }

    #[test]
    fn test_monitor_clear_violations() {
        let mut monitor = EntanglementMonitor::new();

        // 产生违规
        monitor.record_cascade(600).ok();
        assert!(!monitor.is_healthy());

        // 清除违规
        monitor.clear_violations();
        assert!(monitor.is_healthy());
        assert_eq!(monitor.violations().len(), 0);
    }

    #[test]
    fn test_monitor_report_display() {
        let mut monitor = EntanglementMonitor::new();
        monitor.record_cascade(100).ok();
        monitor.record_verification(50).ok();

        let report = monitor.report();
        let display = format!("{}", report);

        assert!(display.contains("惰性量子纠缠监控报告"));
        assert!(display.contains("级联标记"));
        assert!(display.contains("验证"));
        assert!(display.contains("健康"));
    }

    // ==================== 集成测试：完整惰性量子纠缠流程 ====================

    #[test]
    fn test_integration_full_lazy_entanglement_flow() {
        // 场景：构建知识图谱，反驳一个基础事实，验证级联标记和惰性验证

        // 1. 创建事实存储
        let mut store = CogniFactStore::new();

        // 2. 构建知识图谱：
        //    水果 <- 苹果 <- 红苹果
        //    水果 <- 香蕉
        let fruit_id = store.add(CogniParticle::Entity {
            id: 1,
            name: "水果".to_string(),
        });
        let apple_id = store.add_with_dependencies(
            CogniParticle::Entity {
                id: 2,
                name: "苹果".to_string(),
            },
            &[fruit_id],
        );
        let red_apple_id = store.add_with_dependencies(
            CogniParticle::Entity {
                id: 3,
                name: "红苹果".to_string(),
            },
            &[apple_id],
        );
        let banana_id = store.add_with_dependencies(
            CogniParticle::Entity {
                id: 4,
                name: "香蕉".to_string(),
            },
            &[fruit_id],
        );

        // 3. 创建监控器
        let mut monitor = EntanglementMonitor::new();

        // 4. 反驳"水果"事实（模拟发现错误知识）
        let cascade_result = store.mark_contradicted_with_cascade(fruit_id);
        assert!(cascade_result.is_ok());
        let nodes_affected = cascade_result.unwrap();
        assert_eq!(nodes_affected, 4); // 水果 + 苹果 + 红苹果 + 香蕉

        // 5. 记录级联到监控器
        monitor.record_cascade(nodes_affected - 1).ok(); // 不包括源节点

        // 6. 验证状态
        assert_eq!(
            store.get(fruit_id).unwrap().verification_status,
            VerificationStatus::Contradicted
        );
        assert_eq!(
            store.get(apple_id).unwrap().verification_status,
            VerificationStatus::PendingReview
        );
        assert_eq!(
            store.get(red_apple_id).unwrap().verification_status,
            VerificationStatus::PendingReview
        );
        assert_eq!(
            store.get(banana_id).unwrap().verification_status,
            VerificationStatus::PendingReview
        );

        // 7. 惰性验证：重新验证苹果（通过）
        let mut verifier = BackgroundVerifier::new();
        let outcome = verifier.verify_lazy(apple_id, &mut store, |_| true);
        assert!(matches!(outcome, VerificationOutcome::Passed));
        assert_eq!(
            store.get(apple_id).unwrap().verification_status,
            VerificationStatus::Verified
        );

        // 8. 验证香蕉（失败）
        let outcome = verifier.verify_lazy(banana_id, &mut store, |_| false);
        assert!(matches!(outcome, VerificationOutcome::Failed { .. }));
        assert_eq!(
            store.get(banana_id).unwrap().verification_status,
            VerificationStatus::Contradicted
        );

        // 9. 检查监控报告
        let report = monitor.report();
        assert_eq!(report.total_cascades, 1);
        assert!(monitor.is_healthy());
    }

    #[test]
    fn test_integration_performance_constraints_enforcement() {
        // 场景：验证硬性约束被强制执行

        let mut store = CogniFactStore::new();
        let mut monitor = EntanglementMonitor::new();

        // 创建超过 500 个依赖节点
        let base_id = store.add(CogniParticle::Entity {
            id: 1,
            name: "base".to_string(),
        });

        for i in 1..=600 {
            store.add_with_dependencies(
                CogniParticle::Entity {
                    id: i as u64 + 1,
                    name: format!("node_{}", i),
                },
                &[base_id],
            );
        }

        // 尝试反驳基础事实，应该触发硬性约束
        let result = store.mark_contradicted_with_cascade(base_id);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("硬性约束"));

        // 记录到监控器
        let monitor_result = monitor.record_cascade(600);
        assert!(monitor_result.is_err());
        assert!(!monitor.is_healthy());
    }

    #[test]
    fn test_integration_verification_time_constraint() {
        // 场景：验证时间约束

        let mut monitor = EntanglementMonitor::new();

        // 模拟超时验证
        let result = monitor.record_verification(6000); // 6秒，超过5秒限制
        assert!(result.is_err());

        let report = monitor.report();
        assert_eq!(report.hard_violations, 1);
    }

    #[test]
    fn test_integration_multiple_cascades_and_verifications() {
        // 场景：多次级联和验证的复杂场景

        let mut store = CogniFactStore::new();
        let mut monitor = EntanglementMonitor::new();
        let mut verifier = BackgroundVerifier::new();

        // 构建复杂依赖图
        let roots: Vec<u64> = (0..5)
            .map(|i| {
                store.add(CogniParticle::Entity {
                    id: i as u64 + 1,
                    name: format!("root_{}", i),
                })
            })
            .collect();

        // 每个根节点有 10 个子节点
        for &root_id in &roots {
            for j in 0..10 {
                store.add_with_dependencies(
                    CogniParticle::Entity {
                        id: store.len() as u64 + 1,
                        name: format!("child_{}_{}", root_id, j),
                    },
                    &[root_id],
                );
            }
        }

        // 反驳多个根节点
        for &root_id in &roots {
            let result = store.mark_contradicted_with_cascade(root_id);
            if let Ok(count) = result {
                monitor.record_cascade(count - 1).ok();
            }
        }

        // 批量验证所有待审查
        let (passed, failed, _, _) = verifier.verify_all_pending(&mut store, |_| true);
        assert_eq!(failed, 0); // 所有验证都通过

        // 检查监控报告
        let report = monitor.report();
        assert_eq!(report.total_cascades, 5);
        assert!(monitor.is_healthy());
    }
}
