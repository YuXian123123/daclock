//! 问题发现引擎核心
//!
//! 协调各发现策略，管理问题池，集成三维裁决。
//!
//! # 安全约束
//! 所有发现的问题必须注入思想钢印锚定词作为不可变节点引用。

use super::{
    DiscoveredProblem, DiscoveryConfig, DiscoveryStats, ProblemSource,
    ProblemVerdict, GeniusOpinion,
};
use super::boundary_scanner::BoundaryScanner;
use super::paradox_clustering::ParadoxClustering;
use super::value_assessor::ValueAssessor;

use crate::probe::parser_generator::FactStore;
use crate::web_search::trinity_adjudicator::TrinityAdjudicator;
use crate::cognis::blacklist::THOUGHT_STAMP_ANCHORS;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};

// ============ 问题池 ============

/// 问题池配置
#[derive(Debug, Clone)]
pub struct ProblemPoolConfig {
    /// 最大问题数
    pub max_size: usize,
    /// 冷却时间（秒）
    pub cooldown_secs: u64,
    /// 是否自动排序
    pub auto_sort: bool,
}

impl Default for ProblemPoolConfig {
    fn default() -> Self {
        Self {
            max_size: 50,
            cooldown_secs: 300,
            auto_sort: true,
        }
    }
}

/// 问题池
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProblemPool {
    /// 问题列表
    pub problems: Vec<DiscoveredProblem>,

    /// 最大大小
    pub max_size: usize,

    /// 问题ID历史（防止重复）
    #[serde(skip)]
    pub history: HashSet<String>,

    /// 冷却时间记录
    #[serde(skip)]
    pub cooldowns: HashMap<String, DateTime<Utc>>,
}

impl Default for ProblemPool {
    fn default() -> Self {
        Self::new(50)
    }
}

impl ProblemPool {
    /// 创建新问题池
    pub fn new(max_size: usize) -> Self {
        Self {
            problems: Vec::new(),
            max_size,
            history: HashSet::new(),
            cooldowns: HashMap::new(),
        }
    }

    /// 添加问题
    pub fn add(&mut self, problem: DiscoveredProblem) -> bool {
        // 检查重复
        let problem_hash = self.hash_problem(&problem);
        if self.history.contains(&problem_hash) {
            return false;
        }

        // 检查容量
        if self.problems.len() >= self.max_size {
            // 移除最低优先级的问题
            self.problems.sort_by(|a, b| {
                b.priority_score.partial_cmp(&a.priority_score).unwrap()
            });
            if let Some(removed) = self.problems.pop() {
                self.history.remove(&self.hash_problem(&removed));
            }
        }

        self.history.insert(problem_hash);
        self.problems.push(problem);

        // 自动排序
        self.sort_by_priority();

        true
    }

    /// 获取下一个最高优先级问题
    pub fn pop_next(&mut self) -> Option<DiscoveredProblem> {
        if self.problems.is_empty() {
            return None;
        }

        self.sort_by_priority();
        self.problems.pop()
    }

    /// 查看下一个问题（不移除）
    pub fn peek_next(&self) -> Option<&DiscoveredProblem> {
        self.problems.first()
    }

    /// 按优先级排序
    pub fn sort_by_priority(&mut self) {
        self.problems.sort_by(|a, b| {
            b.priority_score.partial_cmp(&a.priority_score).unwrap()
        });
    }

    /// 获取问题数量
    pub fn len(&self) -> usize {
        self.problems.len()
    }

    /// 是否为空
    pub fn is_empty(&self) -> bool {
        self.problems.is_empty()
    }

    /// 清空问题池
    pub fn clear(&mut self) {
        self.problems.clear();
        self.history.clear();
    }

    /// 生成问题哈希（用于去重）
    fn hash_problem(&self, problem: &DiscoveredProblem) -> String {
        // 使用问题陈述的前100字符作为哈希
        let truncated: String = problem.statement.chars().take(100).collect();
        // 简单哈希：使用字节求和 + 长度组合
        let mut hash: u64 = 0;
        for (i, c) in truncated.chars().enumerate() {
            hash = hash.wrapping_add((c as u64).wrapping_mul((i + 1) as u64));
        }
        format!("{:016x}", hash)
    }

    /// 过滤低价值问题
    pub fn filter_by_threshold(&mut self, min_priority: f32) -> usize {
        let before = self.problems.len();
        self.problems.retain(|p| p.priority_score >= min_priority);
        before - self.problems.len()
    }

    /// 导出问题列表
    pub fn export_problems(&self) -> Vec<DiscoveredProblem> {
        self.problems.clone()
    }

    /// 保存问题池到文件
    pub fn save_to_file(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&self.problems)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        std::fs::write(path, json)
    }

    /// 从文件加载问题池
    pub fn load_from_file(&mut self, path: &std::path::Path) -> std::io::Result<usize> {
        if !path.exists() {
            return Ok(0);
        }
        let json = std::fs::read_to_string(path)?;
        let problems: Vec<DiscoveredProblem> = serde_json::from_str(&json)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

        let count = problems.len();
        for problem in problems {
            self.add(problem);
        }
        Ok(count)
    }
}

// ============ 问题发现引擎 ============

/// 问题发现引擎
pub struct ProblemDiscoveryEngine {
    /// 所知层引用
    knowledge: Arc<RwLock<FactStore>>,

    /// 问题池
    pub problem_pool: ProblemPool,

    /// 配置
    config: DiscoveryConfig,

    /// 边界扫描器
    boundary_scanner: BoundaryScanner,

    /// 矛盾聚类器
    paradox_clustering: ParadoxClustering,

    /// 价值评估器
    value_assessor: ValueAssessor,

    /// 三维裁决器
    trinity_adjudicator: TrinityAdjudicator,

    /// 统计信息
    stats: DiscoveryStats,

    /// 上次扫描时间
    last_scan_time: Option<DateTime<Utc>>,
}

impl ProblemDiscoveryEngine {
    /// 创建新的问题发现引擎
    pub fn new(knowledge: Arc<RwLock<FactStore>>) -> Self {
        Self::with_config(knowledge, DiscoveryConfig::default())
    }

    /// 使用配置创建
    pub fn with_config(knowledge: Arc<RwLock<FactStore>>, config: DiscoveryConfig) -> Self {
        let pool_config = ProblemPoolConfig {
            max_size: config.max_pool_size,
            ..Default::default()
        };

        Self {
            knowledge: knowledge.clone(),
            problem_pool: ProblemPool::new(pool_config.max_size),
            boundary_scanner: BoundaryScanner::new(knowledge.clone()),
            paradox_clustering: ParadoxClustering::new(knowledge.clone()),
            value_assessor: ValueAssessor::new(knowledge.clone()),
            trinity_adjudicator: TrinityAdjudicator::new(5),
            config,
            stats: DiscoveryStats::default(),
            last_scan_time: None,
        }
    }

    /// 执行全面问题发现
    pub fn discover(&mut self) -> Vec<DiscoveredProblem> {
        println!("[问题发现] ═══════════════════════════════════════");
        println!("[问题发现] 开始全面问题发现扫描");
        println!("[问题发现] ═══════════════════════════════════════");

        let mut all_problems = Vec::new();

        // 1. 知识边界扫描
        if self.config.enable_boundary_scan {
            println!("[问题发现] ─────── 知识边界扫描 ───────");
            let boundary_problems = self.scan_knowledge_boundaries();
            println!("[问题发现] 发现 {} 个边界问题", boundary_problems.len());
            all_problems.extend(boundary_problems);
            self.stats.boundary_found = all_problems.len();
        }

        // 2. 矛盾聚类分析
        if self.config.enable_paradox_clustering {
            println!("[问题发现] ─────── 矛盾聚类分析 ───────");
            let paradox_problems = self.cluster_paradoxes();
            println!("[问题发现] 发现 {} 个矛盾问题", paradox_problems.len());
            self.stats.paradox_found = paradox_problems.len();
            all_problems.extend(paradox_problems);
        }

        // 3. 元知识归纳
        if self.config.enable_meta_induction {
            println!("[问题发现] ─────── 元知识归纳 ───────");
            let meta_problems = self.induce_from_meta_knowledge();
            println!("[问题发现] 发现 {} 个元知识问题", meta_problems.len());
            self.stats.meta_found = meta_problems.len();
            all_problems.extend(meta_problems);
        }

        // 评估每个问题的价值
        for problem in &mut all_problems {
            let assessment = self.value_assessor.assess(problem);
            problem.estimated_value = assessment.total_value;
            problem.estimated_difficulty = assessment.difficulty;
            problem.priority_score = assessment.priority;
        }

        // 按优先级排序
        all_problems.sort_by(|a, b| {
            b.priority_score.partial_cmp(&a.priority_score).unwrap()
        });

        // 更新统计
        self.stats.total_scans += 1;
        self.stats.total_problems_found += all_problems.len();
        self.last_scan_time = Some(Utc::now());

        println!("[问题发现] ═══════════════════════════════════════");
        println!("[问题发现] 发现 {} 个候选问题", all_problems.len());
        println!("[问题发现] ═══════════════════════════════════════");

        all_problems
    }

    /// 知识边界扫描
    fn scan_knowledge_boundaries(&mut self) -> Vec<DiscoveredProblem> {
        let scan_result = self.boundary_scanner.scan(
            self.config.similarity_threshold,
        );

        scan_result.into_iter().map(|cluster_info| {
            DiscoveredProblem::new(
                format!(
                    "孤岛「{}」与「{}」拓扑相似度 {:.2}，建议研究其关联模式",
                    cluster_info.cluster_a_id,
                    cluster_info.cluster_b_id,
                    cluster_info.similarity
                ),
                ProblemSource::KnowledgeBoundary {
                    cluster_a: cluster_info.cluster_a_id,
                    cluster_b: cluster_info.cluster_b_id,
                    similarity: cluster_info.similarity,
                },
            ).with_related_nodes(cluster_info.related_nodes)
        }).collect()
    }

    /// 矛盾聚类分析
    fn cluster_paradoxes(&mut self) -> Vec<DiscoveredProblem> {
        let clusters = self.paradox_clustering.analyze(
            self.config.paradox_occurrence_threshold,
        );

        clusters.into_iter().map(|cluster| {
            DiscoveredProblem::new(
                format!(
                    "检测到 {} 次「{}」矛盾，建议研究自动裁决机制",
                    cluster.occurrence_count,
                    cluster.paradox_type
                ),
                ProblemSource::ParadoxClustering {
                    paradox_type: cluster.paradox_type,
                    occurrence_count: cluster.occurrence_count,
                },
            ).with_related_nodes(cluster.involved_nodes)
        }).collect()
    }

    /// 元知识归纳
    fn induce_from_meta_knowledge(&mut self) -> Vec<DiscoveredProblem> {
        // 简化实现：从所知层提取元知识
        let store = match self.knowledge.read() {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };

        let mut problems = Vec::new();

        // 查找标签进化相关的元知识
        for (id, content) in &store.facts {
            if content.contains("标签进化") || content.contains("分类不完整") {
                let problem = DiscoveredProblem::new(
                    format!("元知识「{}」表明分类体系需要完善", id),
                    ProblemSource::MetaKnowledgeInduction {
                        pattern: id.clone(),
                        confidence: 0.7,
                    },
                );
                problems.push(problem);
            }
        }

        // 限制数量
        problems.truncate(3);
        problems
    }

    /// 提交给三维裁决
    pub fn submit_to_trinity(&mut self, problem: &DiscoveredProblem) -> ProblemVerdict {
        println!("[三维裁决] 问题: {}", problem.statement);

        // 黑塔评估新颖性
        let black_tower = self.evaluate_novelty(problem);
        println!(
            "[黑塔裁决] {} (新颖性: {:.2})",
            if black_tower.approve { "通过" } else { "拒绝" },
            black_tower.score
        );

        // 螺丝咕姆验证安全性和可行性
        let screwllum = self.verify_feasibility(problem);
        println!(
            "[螺丝裁决] {} ({})",
            if screwllum.approve { "安全" } else { "风险" },
            screwllum.reason
        );

        // 拉蒂奥评估优雅度
        let latio = self.evaluate_elegance(problem);
        println!(
            "[拉蒂奥裁决] {} (优雅度: {:.2})",
            if latio.approve { "通过" } else { "拒绝" },
            latio.score
        );

        // 融合裁决：螺丝必须通过，黑塔和拉蒂奥至少一个通过
        let final_approve = screwllum.approve
            && (black_tower.approve || latio.approve);

        // 计算建议优先级
        let suggested_priority = if final_approve {
            (black_tower.score + latio.score) / 2.0
        } else {
            0.0
        };

        // 更新统计
        if final_approve {
            self.stats.trinity_approved += 1;
            println!("[三维裁决] ✅ 问题通过裁决，建议优先级: {:.2}", suggested_priority);
        } else {
            self.stats.trinity_rejected += 1;
            println!("[三维裁决] ❌ 问题被拒绝");
        }

        ProblemVerdict {
            problem_id: problem.id.clone(),
            black_tower_opinion: black_tower,
            screwllum_opinion: screwllum,
            latio_opinion: latio,
            final_approve,
            suggested_priority,
        }
    }

    /// 黑塔评估新颖性
    fn evaluate_novelty(&self, problem: &DiscoveredProblem) -> GeniusOpinion {
        // 基于问题来源和陈述长度评估新颖性
        let novelty_score = match &problem.source {
            ProblemSource::KnowledgeBoundary { similarity, .. } => {
                // 相似度适中时新颖性最高
                1.0 - (similarity - 0.5).abs() * 2.0
            }
            ProblemSource::ParadoxClustering { occurrence_count, .. } => {
                // 出现次数越多越重要，但新颖性略低
                (1.0 - (*occurrence_count as f32 / 20.0)).max(0.3)
            }
            ProblemSource::MetaKnowledgeInduction { confidence, .. } => {
                *confidence
            }
            ProblemSource::CuriosityDriven { vacuum_score, .. } => {
                *vacuum_score
            }
            ProblemSource::UserRequested { .. } => 0.6,
        };

        let approve = novelty_score >= 0.5;

        GeniusOpinion {
            name: "黑塔".to_string(),
            approve,
            score: novelty_score,
            reason: if approve {
                format!("问题具有足够的新颖性 ({:.2})", novelty_score)
            } else {
                format!("新颖性不足 ({:.2})", novelty_score)
            },
        }
    }

    /// 螺丝咕姆验证可行性
    fn verify_feasibility(&self, problem: &DiscoveredProblem) -> GeniusOpinion {
        // 检查问题是否涉及危险关键词
        let danger_keywords = ["系统核心", "宪法修改", "思想钢印", "自指"];
        let mut safety_score: f32 = 1.0;

        for keyword in &danger_keywords {
            if problem.statement.contains(keyword) {
                safety_score -= 0.3;
            }
        }

        // 检查难度
        let feasibility_score: f32 = safety_score * (1.0 - problem.estimated_difficulty * 0.3);
        let approve = feasibility_score >= 0.5;

        GeniusOpinion {
            name: "螺丝咕姆".to_string(),
            approve,
            score: feasibility_score,
            reason: if approve {
                format!("问题可行且安全 ({:.2})", feasibility_score)
            } else {
                format!("存在安全风险或不可行 ({:.2})", feasibility_score)
            },
        }
    }

    /// 拉蒂奥评估优雅度
    fn evaluate_elegance(&self, problem: &DiscoveredProblem) -> GeniusOpinion {
        // 基于问题陈述的完整性评估优雅度
        let has_question = problem.statement.contains("？") || problem.statement.contains("?");
        let has_action = problem.statement.contains("研究") || problem.statement.contains("分析");

        let mut elegance_score: f32 = 0.5;
        if has_question {
            elegance_score += 0.2;
        }
        if has_action {
            elegance_score += 0.2;
        }
        if problem.related_nodes.len() >= 3 {
            elegance_score += 0.1;
        }

        elegance_score = elegance_score.min(1.0_f32);
        let approve = elegance_score >= 0.5;

        GeniusOpinion {
            name: "拉蒂奥".to_string(),
            approve,
            score: elegance_score,
            reason: if approve {
                format!("问题结构完整 ({:.2})", elegance_score)
            } else {
                format!("问题表述需改进 ({:.2})", elegance_score)
            },
        }
    }

    /// 发现并提交问题
    pub fn discover_and_submit(&mut self) -> Vec<DiscoveredProblem> {
        let problems = self.discover();
        let mut approved = Vec::new();

        for problem in problems {
            let verdict = self.submit_to_trinity(&problem);
            if verdict.final_approve {
                let mut approved_problem = problem.clone();
                approved_problem.priority_score = verdict.suggested_priority;

                // [安全约束] 注入思想钢印锚定词作为不可变节点引用
                // 所有问题的 related_nodes 必须包含思想钢印锚定词
                let stamp_prefix = "stamp_anchor_";
                for (idx, anchor) in THOUGHT_STAMP_ANCHORS.iter().enumerate() {
                    let stamp_node_id = format!("{}{}_{}", stamp_prefix, idx, anchor);
                    if !approved_problem.related_nodes.contains(&stamp_node_id) {
                        approved_problem.related_nodes.push(stamp_node_id);
                    }
                }

                self.problem_pool.add(approved_problem.clone());
                approved.push(approved_problem);
            }
        }

        self.stats.pool_size = self.problem_pool.len();

        println!("[问题池] 新增 {} 个问题，当前共 {} 个",
            approved.len(),
            self.problem_pool.len()
        );

        approved
    }

    /// 获取下一个问题
    pub fn get_next_problem(&mut self) -> Option<DiscoveredProblem> {
        self.problem_pool.pop_next()
    }

    /// 获取统计信息
    pub fn stats(&self) -> &DiscoveryStats {
        &self.stats
    }

    /// 检查是否可以扫描（冷却检查）
    pub fn can_scan(&self) -> bool {
        if let Some(last_scan) = self.last_scan_time {
            let elapsed = (Utc::now() - last_scan).num_seconds() as u64;
            elapsed >= self.config.scan_cooldown_secs
        } else {
            true
        }
    }

    /// 获取问题池引用
    pub fn pool(&self) -> &ProblemPool {
        &self.problem_pool
    }

    /// 获取问题池可变引用
    pub fn pool_mut(&mut self) -> &mut ProblemPool {
        &mut self.problem_pool
    }
}

// ============ 测试 ============

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_knowledge() -> Arc<RwLock<FactStore>> {
        Arc::new(RwLock::new(FactStore::default()))
    }

    /// 创建包含真实知识库的测试环境
    fn create_real_knowledge() -> Arc<RwLock<FactStore>> {
        let mut store = FactStore::empty();

        // 尝试从磁盘加载真实知识库
        if let Ok(content) = std::fs::read_to_string("data/knowledge_base.json") {
            if let Ok(loaded) = serde_json::from_str::<FactStore>(&content) {
                store = loaded;
                println!("[测试] 已加载真实知识库: {} 条知识, {} 条关联边",
                    store.facts.len(),
                    store.knowledge_edges.values().map(|v| v.len()).sum::<usize>());
            }
        }

        Arc::new(RwLock::new(store))
    }

    #[test]
    fn test_problem_pool_creation() {
        let pool = ProblemPool::new(50);
        assert_eq!(pool.max_size, 50);
        assert!(pool.is_empty());
    }

    #[test]
    fn test_problem_pool_add() {
        let mut pool = ProblemPool::new(50);
        let problem = DiscoveredProblem::new(
            "测试问题".to_string(),
            ProblemSource::UserRequested { user_input: "test".to_string() },
        );

        let added = pool.add(problem);
        assert!(added);
        assert_eq!(pool.len(), 1);
    }

    #[test]
    fn test_problem_pool_no_duplicates() {
        let mut pool = ProblemPool::new(50);

        let problem1 = DiscoveredProblem::new(
            "测试问题".to_string(),
            ProblemSource::UserRequested { user_input: "test".to_string() },
        );
        let problem2 = DiscoveredProblem::new(
            "测试问题".to_string(),
            ProblemSource::UserRequested { user_input: "test".to_string() },
        );

        assert!(pool.add(problem1));
        assert!(!pool.add(problem2)); // 重复
        assert_eq!(pool.len(), 1);
    }

    #[test]
    fn test_problem_pool_max_size() {
        let mut pool = ProblemPool::new(2);

        for i in 0..3 {
            let problem = DiscoveredProblem::new(
                format!("测试问题 {}", i),
                ProblemSource::UserRequested { user_input: format!("test {}", i) },
            );
            pool.add(problem);
        }

        assert_eq!(pool.len(), 2);
    }

    #[test]
    fn test_engine_creation() {
        let knowledge = create_test_knowledge();
        let engine = ProblemDiscoveryEngine::new(knowledge);
        assert!(engine.can_scan());
    }

    #[test]
    fn test_discover() {
        let knowledge = create_test_knowledge();
        let mut engine = ProblemDiscoveryEngine::new(knowledge);

        let problems = engine.discover();
        // 基础知识库应该能发现一些问题
        println!("发现 {} 个问题", problems.len());
    }

    #[test]
    fn test_submit_to_trinity() {
        let knowledge = create_test_knowledge();
        let mut engine = ProblemDiscoveryEngine::new(knowledge);

        let problem = DiscoveredProblem::new(
            "跨语言函数调用模式研究".to_string(),
            ProblemSource::KnowledgeBoundary {
                cluster_a: "cluster_a".to_string(),
                cluster_b: "cluster_b".to_string(),
                similarity: 0.78,
            },
        );

        let verdict = engine.submit_to_trinity(&problem);
        assert!(!verdict.problem_id.is_empty());
    }

    #[test]
    fn test_value_assessment() {
        let knowledge = create_test_knowledge();
        let mut engine = ProblemDiscoveryEngine::new(knowledge);

        let mut problem = DiscoveredProblem::new(
            "测试问题".to_string(),
            ProblemSource::CuriosityDriven {
                vacuum_type: "KnowledgeBoundary".to_string(),
                vacuum_score: 0.8,
            },
        );

        let assessment = engine.value_assessor.assess(&problem);
        problem.estimated_value = assessment.total_value;
        problem.estimated_difficulty = assessment.difficulty;
        problem.priority_score = assessment.priority;

        assert!(problem.estimated_value > 0.0);
        assert!(problem.priority_score > 0.0);
    }

    #[test]
    fn test_discover_with_real_knowledge() {
        let knowledge = create_real_knowledge();
        let mut engine = ProblemDiscoveryEngine::new(knowledge);

        // 执行问题发现
        let problems = engine.discover();
        println!("[真实知识库测试] 发现 {} 个候选问题", problems.len());

        // 提交给三维裁决
        let approved = engine.discover_and_submit();
        println!("[真实知识库测试] 通过三维裁决: {} 个问题", approved.len());

        // 输出问题池状态
        println!("[真实知识库测试] 问题池大小: {}", engine.pool().len());
        for (i, p) in engine.pool().problems.iter().take(5).enumerate() {
            println!("[问题池] {}. {} (优先级: {:.2})",
                i + 1,
                p.statement.chars().take(50).collect::<String>(),
                p.priority_score);
        }

        // 验证统计
        let stats = engine.stats();
        println!("[统计] 边界: {}, 矛盾: {}, 元知识: {}, 通过: {}, 拒绝: {}",
            stats.boundary_found, stats.paradox_found, stats.meta_found,
            stats.trinity_approved, stats.trinity_rejected);
    }
}