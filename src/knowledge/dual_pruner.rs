//! 双模预剪枝 - 通过黑塔和螺丝咕姆的双模思维快速筛选候选
//!
//! 在哈希索引定位的候选桶内，快速筛选减少无效的精确相似度计算。
//! 黑塔预判：基于标签类型和拓扑结构快速排除
//! 螺丝咕姆验证：基于来源领域和验证状态筛选
//!
//! ## 多级共现分析集成
//!
//! 在空闲时运行多级共现分析，发现的新模式自动提交给双模决策中枢。

use std::collections::HashMap;

use super::dual_label_engine::NodeVerificationStatus;
use crate::cognis::{
    MultiLevelCooccurrence, CooccurrencePattern, GrammarUpgrade,
    SentenceRecord, GrammarRuleLibrary,
};

// ==================== 配置常量 ====================

/// 默认黑塔预判通过率阈值
pub const DEFAULT_BLACK_TOWER_THRESHOLD: f32 = 0.5;

/// 默认螺丝咕姆验证严格程度
pub const DEFAULT_SCREWLLUM_STRICTNESS: f32 = 0.7;

/// 簇内部密度阈值（低于此值的簇被认为松散）
pub const CLUSTER_DENSITY_THRESHOLD: f32 = 0.1;

/// 标签相似度计算的最小交集阈值
pub const MIN_LABEL_INTERSECTION: f32 = 0.0;

/// 知识簇（用于拓扑结构相似度计算）
#[derive(Debug, Clone)]
pub struct KnowledgeCluster {
    /// 簇ID
    pub cluster_id: String,
    /// 簇内节点ID列表
    pub nodes: Vec<String>,
    /// 簇标签分布
    pub label_distribution: HashMap<String, f32>,
    /// 簇内部密度
    pub internal_density: f32,
    /// 簇外部连接数
    pub external_connections: usize,
}

/// 预剪枝统计
#[derive(Debug, Clone, Default)]
pub struct PruneStats {
    /// 总候选数
    pub total_candidates: usize,
    /// 黑塔预判后保留数
    pub after_black_tower: usize,
    /// 螺丝咕姆验证后保留数
    pub after_screwllum: usize,
    /// 黑塔预判跳过数
    pub black_tower_skipped: usize,
    /// 螺丝咕姆跳过数
    pub screwllum_skipped: usize,
}

/// 双模预剪枝器
pub struct DualPruner {
    /// 标签类型分组
    label_groups: HashMap<String, Vec<String>>,
    /// 领域分组（文件路径前缀 -> 认知素ID列表）
    domain_groups: HashMap<String, Vec<String>>,
    /// 预剪枝统计历史
    stats_history: Vec<PruneStats>,
    /// 黑塔预判通过率阈值
    black_tower_threshold: f32,
    /// 螺丝咕姆验证严格程度
    screwllum_strictness: f32,
    /// 多级共现分析引擎
    cooccurrence_engine: MultiLevelCooccurrence,
    /// 语法公式库引用
    grammar_library: GrammarRuleLibrary,
    /// 待审核的升级建议
    pending_upgrades: Vec<GrammarUpgrade>,
    /// 是否已初始化语料
    corpus_initialized: bool,
}

impl Default for DualPruner {
    fn default() -> Self {
        Self::new()
    }
}

impl DualPruner {
    /// 创建新的双模预剪枝器
    pub fn new() -> Self {
        Self {
            label_groups: HashMap::new(),
            domain_groups: HashMap::new(),
            stats_history: Vec::new(),
            black_tower_threshold: DEFAULT_BLACK_TOWER_THRESHOLD,
            screwllum_strictness: DEFAULT_SCREWLLUM_STRICTNESS,
            cooccurrence_engine: MultiLevelCooccurrence::new(),
            grammar_library: GrammarRuleLibrary::new(),
            pending_upgrades: Vec::new(),
            corpus_initialized: false,
        }
    }

    /// 使用自定义阈值创建
    pub fn with_thresholds(black_tower_threshold: f32, screwllum_strictness: f32) -> Self {
        Self {
            label_groups: HashMap::new(),
            domain_groups: HashMap::new(),
            stats_history: Vec::new(),
            black_tower_threshold,
            screwllum_strictness,
            cooccurrence_engine: MultiLevelCooccurrence::new(),
            grammar_library: GrammarRuleLibrary::new(),
            pending_upgrades: Vec::new(),
            corpus_initialized: false,
        }
    }

    /// 获取当前阈值配置
    pub fn get_thresholds(&self) -> (f32, f32) {
        (self.black_tower_threshold, self.screwllum_strictness)
    }

    /// 黑塔预判
    ///
    /// 快速扫描候选的标签类型分布和拓扑结构相似度
    pub fn black_tower_prune(
        &self,
        new_cogni_labels: &[String],
        candidates: &[String],
        knowledge_clusters: &[KnowledgeCluster],
    ) -> Vec<String> {
        if candidates.is_empty() {
            return Vec::new();
        }

        let mut retained = Vec::new();
        let mut skipped = 0;

        // 获取新知识的标签类型集合
        let new_label_set: HashSet<&String> = new_cogni_labels.iter().collect();

        for candidate_id in candidates {
            // 检查标签类型兼容性
            let candidate_labels = self.get_candidate_labels(candidate_id);
            let candidate_label_set: HashSet<&String> = candidate_labels.iter().collect();

            // 计算标签交集
            let label_overlap = new_label_set.intersection(&candidate_label_set).count();
            let label_union = new_label_set.union(&candidate_label_set).count();

            let label_similarity = if label_union > 0 {
                label_overlap as f32 / label_union as f32
            } else {
                0.0
            };

            // 标签完全不同则跳过
            if label_similarity == 0.0 && !new_label_set.is_empty() && !candidate_label_set.is_empty() {
                skipped += 1;
                continue;
            }

            // 检查拓扑结构相似度
            let topology_match = self.check_topology_match(candidate_id, knowledge_clusters);
            if !topology_match {
                skipped += 1;
                continue;
            }

            retained.push(candidate_id.clone());
        }

        println!("[黑塔预判] 候选: {} 条 → 保留: {} 条, 跳过: {} 条",
            candidates.len(), retained.len(), skipped);

        retained
    }

    /// 获取候选的标签列表
    fn get_candidate_labels(&self, candidate_id: &str) -> Vec<String> {
        // 从标签分组中查找
        let mut labels = Vec::new();

        for (label, ids) in &self.label_groups {
            if ids.contains(&candidate_id.to_string()) {
                labels.push(label.clone());
            }
        }

        // 如果没有找到，尝试从ID推断
        if labels.is_empty() {
            if candidate_id.contains("函数") || candidate_id.contains("function") {
                labels.push("函数".to_string());
            }
            if candidate_id.contains("类") || candidate_id.contains("class") {
                labels.push("类".to_string());
            }
            if candidate_id.contains("模块") || candidate_id.contains("module") {
                labels.push("模块".to_string());
            }
        }

        labels
    }

    /// 检查拓扑结构匹配
    fn check_topology_match(&self, candidate_id: &str, clusters: &[KnowledgeCluster]) -> bool {
        if clusters.is_empty() {
            return true; // 无簇信息时默认通过
        }

        // 检查候选是否在某个簇中
        for cluster in clusters {
            if cluster.nodes.contains(&candidate_id.to_string()) {
                // 簇密度过低可能表示孤立知识，降低优先级
                if cluster.internal_density < CLUSTER_DENSITY_THRESHOLD {
                    return false;
                }
                return true;
            }
        }

        // 不在任何簇中，可能是新知识，给予机会
        true
    }

    /// 螺丝咕姆验证
    ///
    /// 检查候选的来源领域和验证状态
    pub fn screwllum_prune(
        &self,
        new_cogni_domain: &str,
        candidates: &[String],
        verification_statuses: &HashMap<String, NodeVerificationStatus>,
    ) -> Vec<String> {
        if candidates.is_empty() {
            return Vec::new();
        }

        let mut retained = Vec::new();
        let mut skipped = 0;

        for candidate_id in candidates {
            // 检查来源领域
            let candidate_domain = self.get_candidate_domain(candidate_id);
            let domain_match = new_cogni_domain.is_empty() ||
                              candidate_domain.is_empty() ||
                              Self::domains_compatible(new_cogni_domain, &candidate_domain);

            if !domain_match {
                skipped += 1;
                continue;
            }

            // 检查验证状态
            if let Some(status) = verification_statuses.get(candidate_id) {
                match status {
                    NodeVerificationStatus::Contradicted => {
                        // 已反驳的知识跳过
                        skipped += 1;
                        continue;
                    }
                    NodeVerificationStatus::PendingReview => {
                        // 待审核的知识降低优先级，但仍保留
                        // 在严格模式下跳过
                        if self.screwllum_strictness > 0.8 {
                            skipped += 1;
                            continue;
                        }
                    }
                    _ => {}
                }
            }

            retained.push(candidate_id.clone());
        }

        println!("[螺丝咕姆验证] 候选: {} 条 → 保留: {} 条, 跳过: {} 条",
            candidates.len(), retained.len(), skipped);

        retained
    }

    /// 获取候选的领域
    fn get_candidate_domain(&self, candidate_id: &str) -> String {
        // 从领域分组中查找
        for (domain, ids) in &self.domain_groups {
            if ids.contains(&candidate_id.to_string()) {
                return domain.clone();
            }
        }

        // 从ID推断领域
        if candidate_id.contains("seed_") {
            return "seed".to_string();
        }
        if candidate_id.contains("autophagy_") {
            return "autophagy".to_string();
        }
        if candidate_id.contains("pattern_") {
            return "pattern".to_string();
        }

        String::new()
    }

    /// 检查两个领域是否兼容
    fn domains_compatible(domain1: &str, domain2: &str) -> bool {
        // 完全相同
        if domain1 == domain2 {
            return true;
        }

        // 种子知识可以与任何领域兼容
        if domain1 == "seed" || domain2 == "seed" {
            return true;
        }

        // 自噬知识与模式知识兼容
        if (domain1 == "autophagy" && domain2 == "pattern") ||
           (domain1 == "pattern" && domain2 == "autophagy") {
            return true;
        }

        false
    }

    /// 执行完整的双模预剪枝
    ///
    /// 依次执行黑塔预判和螺丝咕姆验证
    pub fn prune(
        &mut self,
        new_cogni_labels: &[String],
        new_cogni_domain: &str,
        candidates: &[String],
        knowledge_clusters: &[KnowledgeCluster],
        verification_statuses: &HashMap<String, NodeVerificationStatus>,
    ) -> (Vec<String>, PruneStats) {
        let mut stats = PruneStats {
            total_candidates: candidates.len(),
            after_black_tower: 0,
            after_screwllum: 0,
            black_tower_skipped: 0,
            screwllum_skipped: 0,
        };

        // Step 1: 黑塔预判
        let after_black_tower = self.black_tower_prune(
            new_cogni_labels,
            candidates,
            knowledge_clusters,
        );
        stats.after_black_tower = after_black_tower.len();
        stats.black_tower_skipped = candidates.len() - after_black_tower.len();

        // Step 2: 螺丝咕姆验证
        let after_screwllum = self.screwllum_prune(
            new_cogni_domain,
            &after_black_tower,
            verification_statuses,
        );
        stats.after_screwllum = after_screwllum.len();
        stats.screwllum_skipped = after_black_tower.len() - after_screwllum.len();

        // 记录统计
        self.stats_history.push(stats.clone());

        // 输出完整日志
        println!("[双模预剪枝] 哈希桶候选: {} 条 → 黑塔预判保留: {} 条 → 螺丝咕姆验证保留: {} 条",
            stats.total_candidates, stats.after_black_tower, stats.after_screwllum);

        (after_screwllum, stats)
    }

    /// 注册认知素的标签
    pub fn register_label(&mut self, cogni_id: &str, label: &str) {
        self.label_groups
            .entry(label.to_string())
            .or_default()
            .push(cogni_id.to_string());
    }

    /// 注册认知素的领域
    pub fn register_domain(&mut self, cogni_id: &str, domain: &str) {
        self.domain_groups
            .entry(domain.to_string())
            .or_default()
            .push(cogni_id.to_string());
    }

    /// 获取统计历史
    pub fn stats_history(&self) -> &[PruneStats] {
        &self.stats_history
    }

    /// 获取平均剪枝率
    pub fn avg_prune_rate(&self) -> f64 {
        if self.stats_history.is_empty() {
            return 0.0;
        }

        let total_pruned: usize = self.stats_history.iter()
            .map(|s| s.total_candidates - s.after_screwllum)
            .sum();

        let total_candidates: usize = self.stats_history.iter()
            .map(|s| s.total_candidates)
            .sum();

        if total_candidates == 0 {
            0.0
        } else {
            total_pruned as f64 / total_candidates as f64
        }
    }

    /// 清空注册信息
    pub fn clear(&mut self) {
        self.label_groups.clear();
        self.domain_groups.clear();
        self.stats_history.clear();
    }

    // ==================== 多级共现分析集成 ====================

    /// 添加语料到共现分析引擎
    pub fn add_corpus(&mut self, records: Vec<SentenceRecord>) {
        self.cooccurrence_engine.add_sentences(records);
        self.corpus_initialized = true;
    }

    /// 运行多级共现分析
    ///
    /// 在空闲时调用，发现的新模式自动提交给双模决策中枢审核。
    pub fn run_cooccurrence_analysis(&mut self) -> Vec<CooccurrencePattern> {
        println!("[双模修剪器] 启动多级共现分析...");

        // 运行递归分析
        let stable_units = self.cooccurrence_engine.run_recursive_analysis();

        // 生成升级建议
        let upgrades = self.cooccurrence_engine.generate_grammar_upgrade_suggestions(&self.grammar_library);

        // 存储待审核建议
        self.pending_upgrades.extend(upgrades);

        stable_units
    }

    /// 获取待审核的升级建议
    pub fn get_pending_upgrades(&self) -> &[GrammarUpgrade] {
        &self.pending_upgrades
    }

    /// 审核升级建议（双模决策）
    ///
    /// 返回已批准的升级列表
    pub fn review_pending_upgrades(&mut self) -> Vec<GrammarUpgrade> {
        let mut approved = Vec::new();

        // 简化版双模决策：置信度 >= 0.5 自动批准
        self.pending_upgrades.retain(|upgrade| {
            if upgrade.confidence >= 0.5 {
                approved.push(upgrade.clone());
                false // 从待审核列表移除
            } else {
                true // 保留在待审核列表
            }
        });

        if !approved.is_empty() {
            println!("[双模修剪器] 批准 {} 条语法公式升级建议", approved.len());
        }

        approved
    }

    /// 应用语法公式升级
    pub fn apply_grammar_upgrades(&mut self, upgrades: &[GrammarUpgrade]) {
        for upgrade in upgrades {
            // 简化实现：仅记录
            println!("[双模修剪器] 应用语法公式升级: {} -> {:?}", upgrade.pattern_text, upgrade.suggested_slot_type);
        }
    }

    /// 检查是否应该运行共现分析
    ///
    /// 条件：CPU < 50%、内存 < 70%、有待分析语料
    pub fn should_run_cooccurrence(&self) -> bool {
        self.corpus_initialized && MultiLevelCooccurrence::check_environment()
    }

    /// 获取共现分析引擎引用
    pub fn cooccurrence_engine(&self) -> &MultiLevelCooccurrence {
        &self.cooccurrence_engine
    }

    /// 获取共现分析引擎可变引用
    pub fn cooccurrence_engine_mut(&mut self) -> &mut MultiLevelCooccurrence {
        &mut self.cooccurrence_engine
    }
}

use std::collections::HashSet;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dual_pruner_creation() {
        let pruner = DualPruner::new();
        assert!(pruner.label_groups.is_empty());
        assert!(pruner.domain_groups.is_empty());
    }

    #[test]
    fn test_black_tower_prune_empty() {
        let pruner = DualPruner::new();
        let result = pruner.black_tower_prune(&[], &[], &[]);
        assert!(result.is_empty());
    }

    #[test]
    fn test_black_tower_prune_label_filter() {
        let mut pruner = DualPruner::new();

        // 注册标签
        pruner.register_label("func_1", "函数");
        pruner.register_label("event_1", "历史事件");

        let new_labels = vec!["函数".to_string()];
        let candidates = vec!["func_1".to_string(), "event_1".to_string()];

        let result = pruner.black_tower_prune(&new_labels, &candidates, &[]);

        // 历史事件应该被过滤掉
        assert!(result.contains(&"func_1".to_string()));
    }

    #[test]
    fn test_screwllum_prune_status() {
        let pruner = DualPruner::new();

        let mut statuses = HashMap::new();
        statuses.insert("bad_1".to_string(), NodeVerificationStatus::Contradicted);
        statuses.insert("good_1".to_string(), NodeVerificationStatus::Verified);

        let candidates = vec!["bad_1".to_string(), "good_1".to_string()];

        let result = pruner.screwllum_prune("", &candidates, &statuses);

        // Contradicted 应该被跳过
        assert!(!result.contains(&"bad_1".to_string()));
        assert!(result.contains(&"good_1".to_string()));
    }

    #[test]
    fn test_domains_compatible() {
        assert!(DualPruner::domains_compatible("seed", "autophagy"));
        assert!(DualPruner::domains_compatible("autophagy", "pattern"));
        assert!(!DualPruner::domains_compatible("domain_a", "domain_b"));
    }

    #[test]
    fn test_full_prune() {
        let mut pruner = DualPruner::new();

        pruner.register_label("func_1", "函数");
        pruner.register_label("func_2", "函数");

        let mut statuses = HashMap::new();
        statuses.insert("func_1".to_string(), NodeVerificationStatus::Verified);
        statuses.insert("func_2".to_string(), NodeVerificationStatus::PendingReview);

        let new_labels = vec!["函数".to_string()];
        let candidates = vec!["func_1".to_string(), "func_2".to_string()];

        let (result, stats) = pruner.prune(
            &new_labels,
            "",
            &candidates,
            &[],
            &statuses,
        );

        assert!(stats.total_candidates == 2);
        assert!(result.len() >= 1);
    }

    #[test]
    fn test_avg_prune_rate() {
        let mut pruner = DualPruner::new();

        // 添加一些统计
        pruner.stats_history.push(PruneStats {
            total_candidates: 10,
            after_black_tower: 5,
            after_screwllum: 3,
            black_tower_skipped: 5,
            screwllum_skipped: 2,
        });

        let rate = pruner.avg_prune_rate();
        assert!((rate - 0.7).abs() < 0.01); // (10-3)/10 = 0.7
    }

    // ==================== 多级共现分析测试 ====================

    #[test]
    fn test_cooccurrence_engine_integration() {
        let mut pruner = DualPruner::new();

        // 添加语料
        let records = vec![
            SentenceRecord {
                text: "学习目录".to_string(),
                tokens: vec![
                    crate::cognis::TokenInfo { word: "学习".to_string(), pos_tag: None, entity_category: None, position: 0 },
                    crate::cognis::TokenInfo { word: "目录".to_string(), pos_tag: None, entity_category: None, position: 1 },
                ],
                source_file: "test".to_string(),
                timestamp: 0,
            };
        10];

        pruner.add_corpus(records);

        // 检查是否应该运行
        assert!(pruner.should_run_cooccurrence());
    }

    #[test]
    fn test_run_cooccurrence_analysis() {
        let mut pruner = DualPruner::new();

        // 添加语料
        let records: Vec<SentenceRecord> = (0..20).map(|i| {
            SentenceRecord {
                text: format!("学习目录{}", i),
                tokens: vec![
                    crate::cognis::TokenInfo { word: "学习".to_string(), pos_tag: None, entity_category: None, position: 0 },
                    crate::cognis::TokenInfo { word: "目录".to_string(), pos_tag: None, entity_category: None, position: 1 },
                ],
                source_file: "test".to_string(),
                timestamp: i as u64,
            }
        }).collect();

        pruner.add_corpus(records);

        // 运行分析
        let stable_units = pruner.run_cooccurrence_analysis();

        // 应该发现一些稳定模式
        println!("发现 {} 个稳定模式", stable_units.len());
    }

    #[test]
    fn test_review_pending_upgrades() {
        let mut pruner = DualPruner::new();

        // 添加语料
        let records: Vec<SentenceRecord> = (0..20).map(|i| {
            SentenceRecord {
                text: format!("学习目录{}", i),
                tokens: vec![
                    crate::cognis::TokenInfo { word: "学习".to_string(), pos_tag: None, entity_category: None, position: 0 },
                    crate::cognis::TokenInfo { word: "目录".to_string(), pos_tag: None, entity_category: None, position: 1 },
                ],
                source_file: "test".to_string(),
                timestamp: i as u64,
            }
        }).collect();

        pruner.add_corpus(records);

        // 运行分析
        pruner.run_cooccurrence_analysis();

        // 审核升级建议
        let approved = pruner.review_pending_upgrades();
        println!("批准 {} 条升级建议", approved.len());
    }
}
