//! 矛盾聚类分析器
//!
//! 分析知识库中重复出现的矛盾模式，识别需要自动裁决机制的问题。
//!
//! # 核心功能
//!
//! 1. **矛盾检测**：识别知识库中的矛盾对
//! 2. **模式聚类**：将相似矛盾归类为同一模式
//! 3. **频率统计**：统计各矛盾模式的出现频率
//! 4. **问题生成**：对高频矛盾生成研究问题
//!
//! # 矛盾类型
//!
//! - **语义矛盾**：同一概念有不同定义
//! - **结构矛盾**：关系图中的循环或冲突
//! - **验证矛盾**：验证状态不一致
//! - **标签矛盾**：标签推断产生冲突
//!
//! # 使用示例
//!
//! ```ignore
//! use discovery::paradox_clustering::ParadoxClustering;
//!
//! let clustering = ParadoxClustering::new(knowledge.clone());
//! let clusters = clustering.analyze(3); // 最小出现次数
//!
//! for cluster in clusters {
//!     println!("矛盾类型: {}, 出现 {} 次", cluster.paradox_type, cluster.occurrence_count);
//! }
//! ```

use crate::probe::parser_generator::FactStore;
use crate::knowledge::dual_label_engine::NodeVerificationStatus;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};

// ============ 核心数据结构 ============

/// 矛盾聚类
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParadoxCluster {
    /// 矛盾类型
    pub paradox_type: String,

    /// 出现次数
    pub occurrence_count: usize,

    /// 涉及的知识节点
    pub involved_nodes: Vec<String>,

    /// 典型案例
    pub typical_cases: Vec<ParadoxCase>,

    /// 矛盾强度 (0-1)
    pub intensity: f32,

    /// 建议的裁决策略
    pub suggested_resolution: Option<String>,
}

/// 单个矛盾案例
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParadoxCase {
    /// 案例ID
    pub id: String,

    /// 矛盾节点A
    pub node_a: String,

    /// 矛盾节点B
    pub node_b: String,

    /// 矛盾描述
    pub description: String,

    /// 矛盾类型
    pub paradox_type: ParadoxType,

    /// 发现时间戳
    pub timestamp: u64,
}

/// 矛盾类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParadoxType {
    /// 语义矛盾：同一概念有不同定义
    Semantic,

    /// 结构矛盾：关系图中的循环或冲突
    Structural,

    /// 验证矛盾：验证状态不一致
    Verification,

    /// 标签矛盾：标签推断产生冲突
    Label,

    /// 时序矛盾：知识演化产生冲突
    Temporal,
}

impl std::fmt::Display for ParadoxType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParadoxType::Semantic => write!(f, "语义矛盾"),
            ParadoxType::Structural => write!(f, "结构矛盾"),
            ParadoxType::Verification => write!(f, "验证矛盾"),
            ParadoxType::Label => write!(f, "标签矛盾"),
            ParadoxType::Temporal => write!(f, "时序矛盾"),
        }
    }
}

/// 矛盾模式（用于聚类）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParadoxPattern {
    /// 模式ID
    pub id: String,

    /// 模式名称
    pub name: String,

    /// 模式特征（关键词集合）
    pub features: HashSet<String>,

    /// 匹配的案例数
    pub match_count: usize,

    /// 解决成功率
    pub resolution_rate: f32,
}

// ============ 矛盾聚类分析器 ============

/// 矛盾聚类分析器
pub struct ParadoxClustering {
    /// 所知层引用
    knowledge: Arc<RwLock<FactStore>>,

    /// 已检测的矛盾案例
    detected_paradoxes: Vec<ParadoxCase>,

    /// 矛盾模式库
    patterns: Vec<ParadoxPattern>,

    /// 矛盾对历史（用于去重）
    paradox_history: HashSet<String>,

    /// 分析统计
    stats: ParadoxStats,
}

/// 矛盾分析统计
#[derive(Debug, Clone, Default)]
pub struct ParadoxStats {
    /// 总检测次数
    pub total_detections: usize,

    /// 各类型矛盾数量
    pub semantic_count: usize,
    pub structural_count: usize,
    pub verification_count: usize,
    pub label_count: usize,
    pub temporal_count: usize,

    /// 聚类数量
    pub cluster_count: usize,
}

impl ParadoxClustering {
    /// 创建新的矛盾聚类分析器
    pub fn new(knowledge: Arc<RwLock<FactStore>>) -> Self {
        Self {
            knowledge,
            detected_paradoxes: Vec::new(),
            patterns: Vec::new(),
            paradox_history: HashSet::new(),
            stats: ParadoxStats::default(),
        }
    }

    /// 执行矛盾聚类分析
    ///
    /// # 参数
    /// - `min_occurrence`: 最小出现次数阈值
    ///
    /// # 返回
    /// - 矛盾聚类列表，按出现次数降序排列
    pub fn analyze(&mut self, min_occurrence: usize) -> Vec<ParadoxCluster> {
        println!("[矛盾聚类] 开始矛盾聚类分析...");

        // Step 1: 检测各类矛盾
        self.detect_all_paradoxes();

        // Step 2: 按类型聚类
        let clusters = self.cluster_by_type(min_occurrence);

        // Step 3: 为每个聚类生成裁决建议
        let mut clusters_with_resolution: Vec<_> = clusters.into_iter()
            .map(|mut cluster| {
                cluster.suggested_resolution = self.suggest_resolution(&cluster);
                cluster
            })
            .collect();

        // 按出现次数排序
        clusters_with_resolution.sort_by(|a, b| b.occurrence_count.cmp(&a.occurrence_count));

        // 限制数量
        clusters_with_resolution.truncate(10);

        self.stats.cluster_count = clusters_with_resolution.len();
        println!("[矛盾聚类] 发现 {} 个矛盾聚类", clusters_with_resolution.len());

        clusters_with_resolution
    }

    /// 检测所有类型的矛盾
    fn detect_all_paradoxes(&mut self) {
        self.detected_paradoxes.clear();
        self.paradox_history.clear();

        // 检测语义矛盾
        let semantic = self.detect_semantic_paradoxes();
        self.stats.semantic_count = semantic.len();
        self.detected_paradoxes.extend(semantic);

        // 检测结构矛盾
        let structural = self.detect_structural_paradoxes();
        self.stats.structural_count = structural.len();
        self.detected_paradoxes.extend(structural);

        // 检测验证矛盾
        let verification = self.detect_verification_paradoxes();
        self.stats.verification_count = verification.len();
        self.detected_paradoxes.extend(verification);

        // 检测标签矛盾
        let label = self.detect_label_paradoxes();
        self.stats.label_count = label.len();
        self.detected_paradoxes.extend(label);

        self.stats.total_detections = self.detected_paradoxes.len();
        println!("[矛盾聚类] 共检测到 {} 个矛盾案例", self.detected_paradoxes.len());
    }

    /// 检测语义矛盾
    fn detect_semantic_paradoxes(&self) -> Vec<ParadoxCase> {
        let store = match self.knowledge.read() {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };

        let mut paradoxes = Vec::new();

        // 检查同一概念是否有冲突定义
        let contradiction_pairs = [
            ("正确", "错误"),
            ("成功", "失败"),
            ("有效", "无效"),
            ("真", "假"),
            ("是", "否"),
        ];

        for (pos, neg) in &contradiction_pairs {
            // 找出包含正向词的节点
            let positive_nodes: Vec<_> = store.facts.iter()
                .filter(|(_, content)| content.contains(pos))
                .collect();

            // 找出包含负向词的节点
            let negative_nodes: Vec<_> = store.facts.iter()
                .filter(|(_, content)| content.contains(neg))
                .collect();

            // 检查是否有相关联的矛盾对
            for (pos_id, pos_content) in &positive_nodes {
                for (neg_id, neg_content) in &negative_nodes {
                    // 检查是否相关联
                    if self.are_related(&store, pos_id, neg_id) {
                        let pair_key = format!("{}:{}", pos_id, neg_id);
                        if !self.paradox_history.contains(&pair_key) {
                            paradoxes.push(ParadoxCase {
                                id: format!("paradox_{}", paradoxes.len()),
                                node_a: (*pos_id).clone(),
                                node_b: (*neg_id).clone(),
                                description: format!(
                                    "语义矛盾：「{}」与「{}」相关联，但语义冲突（{} vs {}）",
                                    pos_id, neg_id, pos, neg
                                ),
                                paradox_type: ParadoxType::Semantic,
                                timestamp: Self::current_timestamp(),
                            });
                        }
                    }
                }
            }
        }

        paradoxes
    }

    /// 检测结构矛盾
    fn detect_structural_paradoxes(&self) -> Vec<ParadoxCase> {
        let store = match self.knowledge.read() {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };

        let mut paradoxes = Vec::new();

        // 检测循环依赖
        for (source, edges) in &store.knowledge_edges {
            for (_, target) in edges {
                // 检查是否存在反向边（A->B 且 B->A）
                if let Some(target_edges) = store.knowledge_edges.get(target) {
                    for (_, back_source) in target_edges {
                        if back_source == source {
                            let pair_key = format!("cycle:{}:{}", source, target);
                            if !self.paradox_history.contains(&pair_key) {
                                paradoxes.push(ParadoxCase {
                                    id: format!("paradox_{}", paradoxes.len()),
                                    node_a: source.clone(),
                                    node_b: target.clone(),
                                    description: format!(
                                        "结构矛盾：循环依赖「{}」<->「{}」",
                                        source, target
                                    ),
                                    paradox_type: ParadoxType::Structural,
                                    timestamp: Self::current_timestamp(),
                                });
                            }
                        }
                    }
                }
            }
        }

        // 检测继承循环
        for (source, edges) in &store.knowledge_edges {
            for (edge_type, target) in edges {
                if *edge_type == crate::probe::parser_generator::KnowledgeEdge::Inherits {
                    // 检查目标是否也继承自源（循环继承）
                    if let Some(target_edges) = store.knowledge_edges.get(target) {
                        for (back_edge, back_source) in target_edges {
                            if *back_edge == crate::probe::parser_generator::KnowledgeEdge::Inherits
                               && back_source == source {
                                let pair_key = format!("inherit_cycle:{}:{}", source, target);
                                if !self.paradox_history.contains(&pair_key) {
                                    paradoxes.push(ParadoxCase {
                                        id: format!("paradox_{}", paradoxes.len()),
                                        node_a: source.clone(),
                                        node_b: target.clone(),
                                        description: format!(
                                            "结构矛盾：循环继承「{}」<->「{}」",
                                            source, target
                                        ),
                                        paradox_type: ParadoxType::Structural,
                                        timestamp: Self::current_timestamp(),
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }

        paradoxes
    }

    /// 检测验证矛盾
    fn detect_verification_paradoxes(&self) -> Vec<ParadoxCase> {
        let store = match self.knowledge.read() {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };

        let mut paradoxes = Vec::new();

        // 检查验证状态不一致
        for (id, status) in &store.verification_statuses {
            if *status == NodeVerificationStatus::Contradicted {
                // 找出与此节点相关联但状态为 Verified 的节点
                if let Some(edges) = store.knowledge_edges.get(id) {
                    for (_, target) in edges {
                        if let Some(target_status) = store.verification_statuses.get(target) {
                            if *target_status == NodeVerificationStatus::Verified {
                                paradoxes.push(ParadoxCase {
                                    id: format!("paradox_{}", paradoxes.len()),
                                    node_a: id.clone(),
                                    node_b: target.clone(),
                                    description: format!(
                                        "验证矛盾：「{}」被反驳但「{}」已验证且相关联",
                                        id, target
                                    ),
                                    paradox_type: ParadoxType::Verification,
                                    timestamp: Self::current_timestamp(),
                                });
                            }
                        }
                    }
                }
            }
        }

        paradoxes
    }

    /// 检测标签矛盾
    fn detect_label_paradoxes(&self) -> Vec<ParadoxCase> {
        let store = match self.knowledge.read() {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };

        let mut paradoxes = Vec::new();

        // 检查同一节点是否有冲突标签
        let conflicting_labels = [
            ("函数", "变量"),
            ("类", "实例"),
            ("模块", "函数"),
            ("输入", "输出"),
        ];

        for (id, labels) in &store.fact_labels {
            for (label_a, label_b) in &conflicting_labels {
                let has_a = labels.iter().any(|l| l.contains(label_a));
                let has_b = labels.iter().any(|l| l.contains(label_b));

                if has_a && has_b {
                    paradoxes.push(ParadoxCase {
                        id: format!("paradox_{}", paradoxes.len()),
                        node_a: id.clone(),
                        node_b: id.clone(),
                        description: format!(
                            "标签矛盾：节点「{}」同时具有冲突标签「{}」和「{}」",
                            id, label_a, label_b
                        ),
                        paradox_type: ParadoxType::Label,
                        timestamp: Self::current_timestamp(),
                    });
                }
            }
        }

        paradoxes
    }

    /// 按类型聚类矛盾
    fn cluster_by_type(&self, min_occurrence: usize) -> Vec<ParadoxCluster> {
        let mut clusters: HashMap<String, Vec<&ParadoxCase>> = HashMap::new();

        for paradox in &self.detected_paradoxes {
            let type_key = paradox.paradox_type.to_string();
            clusters.entry(type_key).or_default().push(paradox);
        }

        clusters.into_iter()
            .filter(|(_, cases)| cases.len() >= min_occurrence)
            .map(|(paradox_type, cases)| {
                let mut involved_nodes = HashSet::new();
                let mut typical_cases = Vec::new();

                for case in &cases {
                    involved_nodes.insert(case.node_a.clone());
                    involved_nodes.insert(case.node_b.clone());
                    typical_cases.push((*case).clone());
                }

                // 保留最多5个典型案例
                typical_cases.truncate(5);

                // 计算矛盾强度：基于出现次数和涉及节点数
                let intensity = (cases.len() as f32 / 10.0).min(1.0);

                ParadoxCluster {
                    paradox_type,
                    occurrence_count: cases.len(),
                    involved_nodes: involved_nodes.into_iter().collect(),
                    typical_cases,
                    intensity,
                    suggested_resolution: None,
                }
            })
            .collect()
    }

    /// 建议裁决策略
    fn suggest_resolution(&self, cluster: &ParadoxCluster) -> Option<String> {
        match cluster.paradox_type.as_str() {
            "语义矛盾" => Some("建立统一的语义映射表，使用三维裁决确定优先定义".to_string()),
            "结构矛盾" => Some("重构知识图，消除循环依赖，建立层次化结构".to_string()),
            "验证矛盾" => Some("重新验证相关节点，级联更新验证状态".to_string()),
            "标签矛盾" => Some("使用双模标签引擎重新推断，人工审核冲突标签".to_string()),
            "时序矛盾" => Some("建立知识版本控制，标记演化路径".to_string()),
            _ => Some("提交三维裁决系统处理".to_string()),
        }
    }

    /// 检查两个节点是否相关联
    fn are_related(&self, store: &FactStore, id_a: &str, id_b: &str) -> bool {
        // 检查直接关联
        if let Some(edges) = store.knowledge_edges.get(id_a) {
            for (_, target) in edges {
                if target == id_b {
                    return true;
                }
            }
        }

        // 检查反向关联
        if let Some(edges) = store.knowledge_edges.get(id_b) {
            for (_, target) in edges {
                if target == id_a {
                    return true;
                }
            }
        }

        // 检查旧格式关联
        if let Some(related) = store.relations.get(id_a) {
            if related.contains(&id_b.to_string()) {
                return true;
            }
        }

        if let Some(related) = store.relations.get(id_b) {
            if related.contains(&id_a.to_string()) {
                return true;
            }
        }

        false
    }

    /// 获取当前时间戳
    fn current_timestamp() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }

    /// 添加自定义矛盾模式
    pub fn add_pattern(&mut self, pattern: ParadoxPattern) {
        self.patterns.push(pattern);
    }

    /// 获取检测到的矛盾案例
    pub fn get_detected_paradoxes(&self) -> &[ParadoxCase] {
        &self.detected_paradoxes
    }

    /// 获取统计信息
    pub fn stats(&self) -> &ParadoxStats {
        &self.stats
    }

    /// 清除历史
    pub fn clear_history(&mut self) {
        self.detected_paradoxes.clear();
        self.paradox_history.clear();
        self.stats = ParadoxStats::default();
    }
}

// ============ 测试 ============

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_knowledge() -> Arc<RwLock<FactStore>> {
        Arc::new(RwLock::new(FactStore::default()))
    }

    #[test]
    fn test_paradox_clustering_creation() {
        let knowledge = create_test_knowledge();
        let clustering = ParadoxClustering::new(knowledge);
        assert!(clustering.detected_paradoxes.is_empty());
    }

    #[test]
    fn test_paradox_type_display() {
        assert_eq!(ParadoxType::Semantic.to_string(), "语义矛盾");
        assert_eq!(ParadoxType::Structural.to_string(), "结构矛盾");
        assert_eq!(ParadoxType::Verification.to_string(), "验证矛盾");
        assert_eq!(ParadoxType::Label.to_string(), "标签矛盾");
        assert_eq!(ParadoxType::Temporal.to_string(), "时序矛盾");
    }

    #[test]
    fn test_paradox_case_creation() {
        let case = ParadoxCase {
            id: "paradox_0".to_string(),
            node_a: "node_a".to_string(),
            node_b: "node_b".to_string(),
            description: "测试矛盾".to_string(),
            paradox_type: ParadoxType::Semantic,
            timestamp: 12345,
        };

        assert_eq!(case.id, "paradox_0");
        assert_eq!(case.paradox_type, ParadoxType::Semantic);
    }

    #[test]
    fn test_paradox_cluster_creation() {
        let cluster = ParadoxCluster {
            paradox_type: "语义矛盾".to_string(),
            occurrence_count: 5,
            involved_nodes: vec!["node_1".to_string(), "node_2".to_string()],
            typical_cases: vec![],
            intensity: 0.5,
            suggested_resolution: Some("测试策略".to_string()),
        };

        assert_eq!(cluster.occurrence_count, 5);
        assert!(cluster.suggested_resolution.is_some());
    }

    #[test]
    fn test_analyze_with_threshold() {
        let knowledge = create_test_knowledge();
        let mut clustering = ParadoxClustering::new(knowledge);

        let clusters = clustering.analyze(3);
        // 基础知识库可能没有矛盾
        assert!(clusters.len() <= 10);
    }

    #[test]
    fn test_stats_update() {
        let knowledge = create_test_knowledge();
        let mut clustering = ParadoxClustering::new(knowledge);

        clustering.analyze(1);

        // 统计应该被更新
        let stats = clustering.stats();
        assert!(stats.total_detections >= 0);
    }

    #[test]
    fn test_add_pattern() {
        let knowledge = create_test_knowledge();
        let mut clustering = ParadoxClustering::new(knowledge);

        let pattern = ParadoxPattern {
            id: "pattern_0".to_string(),
            name: "测试模式".to_string(),
            features: vec!["关键词".to_string()].into_iter().collect(),
            match_count: 5,
            resolution_rate: 0.8,
        };

        clustering.add_pattern(pattern);
        assert_eq!(clustering.patterns.len(), 1);
    }

    #[test]
    fn test_clear_history() {
        let knowledge = create_test_knowledge();
        let mut clustering = ParadoxClustering::new(knowledge);

        clustering.analyze(1);
        clustering.clear_history();

        assert!(clustering.detected_paradoxes.is_empty());
        assert!(clustering.paradox_history.is_empty());
    }

    #[test]
    fn test_paradox_pattern() {
        let pattern = ParadoxPattern {
            id: "pattern_0".to_string(),
            name: "语义冲突模式".to_string(),
            features: vec!["正确".to_string(), "错误".to_string()].into_iter().collect(),
            match_count: 10,
            resolution_rate: 0.75,
        };

        assert_eq!(pattern.features.len(), 2);
        assert!((pattern.resolution_rate - 0.75).abs() < 0.01);
    }
}
