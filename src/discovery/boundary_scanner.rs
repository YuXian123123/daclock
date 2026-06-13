//! 知识边界扫描器
//!
//! 复用 DualLabelEngine 的孤岛检测能力，发现拓扑相似的知识孤岛对，
//! 生成潜在的研究问题。
//!
//! # 核心算法
//!
//! 1. **孤岛检测**：复用 DualLabelEngine::detect_isolated_clusters()
//! 2. **相似度计算**：基于内部密度、外部连接、标签分布计算拓扑相似度
//! 3. **问题生成**：对相似孤岛对生成研究问题
//!
//! # 使用示例
//!
//! ```ignore
//! use discovery::boundary_scanner::BoundaryScanner;
//!
//! let scanner = BoundaryScanner::new(knowledge.clone());
//! let results = scanner.scan(0.6); // 相似度阈值
//!
//! for result in results {
//!     println!("发现相似孤岛: {} <-> {}", result.cluster_a_id, result.cluster_b_id);
//! }
//! ```

use crate::probe::parser_generator::FactStore;
use crate::knowledge::dual_label_engine::{DualLabelEngine, IsolatedCluster};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};

// ============ 核心数据结构 ============

/// 边界扫描结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoundaryScanResult {
    /// 孤岛A的ID
    pub cluster_a_id: String,

    /// 孤岛B的ID
    pub cluster_b_id: String,

    /// 拓扑相似度 (0-1)
    pub similarity: f32,

    /// 相似度详情
    pub similarity_details: SimilarityDetails,

    /// 相关知识节点
    pub related_nodes: Vec<String>,

    /// 建议的研究方向
    pub suggested_directions: Vec<String>,
}

/// 相似度详情
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimilarityDetails {
    /// 密度相似度
    pub density_similarity: f32,

    /// 连接模式相似度
    pub connection_similarity: f32,

    /// 标签相似度
    pub label_similarity: f32,

    /// 规模相似度
    pub size_similarity: f32,
}

/// 知识孤岛信息（用于问题发现）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeClusterInfo {
    /// 孤岛ID
    pub cluster_id: String,

    /// 孤岛内节点数
    pub node_count: usize,

    /// 内部连接密度
    pub internal_density: f32,

    /// 外部连接数
    pub external_connections: usize,

    /// 主要标签
    pub primary_labels: Vec<String>,

    /// 代表性节点（内容最丰富的节点）
    pub representative_nodes: Vec<String>,
}

// ============ 边界扫描器 ============

/// 知识边界扫描器
pub struct BoundaryScanner {
    /// 所知层引用
    knowledge: Arc<RwLock<FactStore>>,

    /// 双模标签引擎（用于孤岛检测）
    dual_label_engine: DualLabelEngine,

    /// 扫描历史（避免重复）
    scan_history: HashMap<String, f32>, // (cluster_a, cluster_b) -> last_similarity

    /// 最小相似度阈值
    min_similarity: f32,
}

impl BoundaryScanner {
    /// 创建新的边界扫描器
    pub fn new(knowledge: Arc<RwLock<FactStore>>) -> Self {
        let dual_label_engine = DualLabelEngine::new(knowledge.clone());

        Self {
            knowledge,
            dual_label_engine,
            scan_history: HashMap::new(),
            min_similarity: 0.5,
        }
    }

    /// 设置最小相似度阈值
    pub fn with_min_similarity(mut self, threshold: f32) -> Self {
        self.min_similarity = threshold.clamp(0.0, 1.0);
        self
    }

    /// 执行知识边界扫描
    ///
    /// # 参数
    /// - `similarity_threshold`: 相似度阈值，只返回相似度超过此值的孤岛对
    ///
    /// # 返回
    /// - 相似孤岛对列表，按相似度降序排列
    pub fn scan(&mut self, similarity_threshold: f32) -> Vec<BoundaryScanResult> {
        println!("[边界扫描] 开始扫描知识边界...");

        // Step 1: 检测孤岛
        let clusters = self.dual_label_engine.detect_isolated_clusters();
        println!("[边界扫描] 检测到 {} 个知识孤岛", clusters.len());

        if clusters.len() < 2 {
            println!("[边界扫描] 孤岛数量不足，无法进行边界分析");
            return Vec::new();
        }

        // Step 2: 计算孤岛对之间的相似度
        let mut results = Vec::new();
        let threshold = similarity_threshold.max(self.min_similarity);

        for i in 0..clusters.len() {
            for j in (i + 1)..clusters.len() {
                let cluster_a = &clusters[i];
                let cluster_b = &clusters[j];

                let similarity = self.calculate_cluster_similarity(cluster_a, cluster_b);

                if similarity.overall_similarity() >= threshold {
                    let pair_key = self.make_pair_key(&cluster_a.cluster_id, &cluster_b.cluster_id);

                    // 检查是否已经扫描过
                    if let Some(&last_sim) = self.scan_history.get(&pair_key) {
                        if (last_sim - similarity.overall_similarity()).abs() < 0.01 {
                            continue; // 跳过几乎没有变化的孤岛对
                        }
                    }

                    // 记录扫描历史
                    self.scan_history.insert(pair_key, similarity.overall_similarity());

                    // 生成结果
                    let result = self.create_scan_result(cluster_a, cluster_b, similarity);
                    results.push(result);
                }
            }
        }

        // Step 3: 按相似度排序
        results.sort_by(|a, b| {
            b.similarity.partial_cmp(&a.similarity).unwrap()
        });

        // 限制结果数量
        results.truncate(20);

        println!("[边界扫描] 发现 {} 对相似孤岛", results.len());

        results
    }

    /// 计算两个孤岛之间的相似度
    fn calculate_cluster_similarity(&self, a: &IsolatedCluster, b: &IsolatedCluster) -> SimilarityDetails {
        // 密度相似度：内部密度越接近越相似
        let density_similarity = 1.0 - (a.internal_density - b.internal_density).abs();

        // 连接模式相似度：外部连接数越接近越相似
        let max_connections = a.external_connections.max(b.external_connections).max(1);
        let connection_similarity = 1.0 - (a.external_connections as f32 - b.external_connections as f32).abs() / max_connections as f32;

        // 标签相似度：Jaccard 相似度
        let label_similarity = self.calculate_label_similarity(&a.cluster_labels, &b.cluster_labels);

        // 规模相似度：节点数越接近越相似
        let max_size = a.nodes.len().max(b.nodes.len()).max(1);
        let size_similarity = 1.0 - (a.nodes.len() as f32 - b.nodes.len() as f32).abs() / max_size as f32;

        SimilarityDetails {
            density_similarity,
            connection_similarity,
            label_similarity,
            size_similarity,
        }
    }

    /// 计算标签 Jaccard 相似度
    fn calculate_label_similarity(&self, labels_a: &[String], labels_b: &[String]) -> f32 {
        let set_a: HashSet<&str> = labels_a.iter().map(|s| s.as_str()).collect();
        let set_b: HashSet<&str> = labels_b.iter().map(|s| s.as_str()).collect();

        let intersection = set_a.intersection(&set_b).count();
        let union = set_a.union(&set_b).count();

        if union == 0 {
            0.5 // 无标签时的默认相似度
        } else {
            intersection as f32 / union as f32
        }
    }

    /// 创建扫描结果
    fn create_scan_result(
        &self,
        cluster_a: &IsolatedCluster,
        cluster_b: &IsolatedCluster,
        similarity: SimilarityDetails,
    ) -> BoundaryScanResult {
        // 收集相关节点
        let mut related_nodes = Vec::new();
        related_nodes.extend(cluster_a.nodes.iter().take(3).cloned());
        related_nodes.extend(cluster_b.nodes.iter().take(3).cloned());

        // 生成研究方向建议
        let suggested_directions = self.generate_research_directions(cluster_a, cluster_b, &similarity);

        BoundaryScanResult {
            cluster_a_id: cluster_a.cluster_id.clone(),
            cluster_b_id: cluster_b.cluster_id.clone(),
            similarity: similarity.overall_similarity(),
            similarity_details: similarity,
            related_nodes,
            suggested_directions,
        }
    }

    /// 生成研究方向建议
    fn generate_research_directions(
        &self,
        cluster_a: &IsolatedCluster,
        cluster_b: &IsolatedCluster,
        similarity: &SimilarityDetails,
    ) -> Vec<String> {
        let mut directions = Vec::new();

        // 基于标签相似度
        if similarity.label_similarity > 0.5 {
            directions.push("研究标签语义映射".to_string());
        }

        // 基于密度相似度
        if similarity.density_similarity > 0.8 {
            directions.push("分析结构同构性".to_string());
        }

        // 基于连接模式
        if similarity.connection_similarity > 0.7 {
            directions.push("探索外部关联模式".to_string());
        }

        // 基于规模
        if similarity.size_similarity > 0.8 {
            directions.push("比较知识演化路径".to_string());
        }

        // 如果标签有重叠
        let set_a: HashSet<&str> = cluster_a.cluster_labels.iter().map(|s| s.as_str()).collect();
        let set_b: HashSet<&str> = cluster_b.cluster_labels.iter().map(|s| s.as_str()).collect();
        let overlap: Vec<&str> = set_a.intersection(&set_b).cloned().collect();

        if !overlap.is_empty() {
            directions.push(format!("聚焦共同主题: {}", overlap.join(", ")));
        }

        directions.truncate(3); // 最多3个方向
        directions
    }

    /// 生成孤岛对键
    fn make_pair_key(&self, id_a: &str, id_b: &str) -> String {
        // 确保顺序一致
        if id_a < id_b {
            format!("{}:{}", id_a, id_b)
        } else {
            format!("{}:{}", id_b, id_a)
        }
    }

    /// 获取孤岛详细信息
    pub fn get_cluster_info(&self, cluster_id: &str) -> Option<KnowledgeClusterInfo> {
        let store = match self.knowledge.read() {
            Ok(s) => s,
            Err(_) => return None,
        };

        // 在所有孤岛中查找
        let clusters = self.dual_label_engine.detect_isolated_clusters();
        let cluster = clusters.iter().find(|c| c.cluster_id == cluster_id)?;

        // 找出代表性节点（内容最长的节点）
        let mut nodes_with_content: Vec<_> = cluster.nodes.iter()
            .filter_map(|id| {
                store.facts.get(id).map(|content| (id.clone(), content.len()))
            })
            .collect();

        nodes_with_content.sort_by(|a, b| b.1.cmp(&a.1));
        let representative_nodes: Vec<String> = nodes_with_content.iter()
            .take(3)
            .map(|(id, _)| id.clone())
            .collect();

        Some(KnowledgeClusterInfo {
            cluster_id: cluster.cluster_id.clone(),
            node_count: cluster.nodes.len(),
            internal_density: cluster.internal_density,
            external_connections: cluster.external_connections,
            primary_labels: cluster.cluster_labels.clone(),
            representative_nodes,
        })
    }

    /// 清除扫描历史
    pub fn clear_history(&mut self) {
        self.scan_history.clear();
    }

    /// 获取扫描统计
    pub fn stats(&self) -> BoundaryScannerStats {
        BoundaryScannerStats {
            total_pairs_scanned: self.scan_history.len(),
        }
    }
}

impl SimilarityDetails {
    /// 计算综合相似度
    pub fn overall_similarity(&self) -> f32 {
        // 加权平均：标签权重最高，因为语义相似最重要
        self.density_similarity * 0.2
            + self.connection_similarity * 0.2
            + self.label_similarity * 0.4
            + self.size_similarity * 0.2
    }
}

/// 边界扫描统计
#[derive(Debug, Clone, Default)]
pub struct BoundaryScannerStats {
    /// 扫描过的孤岛对总数
    pub total_pairs_scanned: usize,
}

// ============ 测试 ============

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_knowledge() -> Arc<RwLock<FactStore>> {
        Arc::new(RwLock::new(FactStore::default()))
    }

    #[test]
    fn test_boundary_scanner_creation() {
        let knowledge = create_test_knowledge();
        let scanner = BoundaryScanner::new(knowledge);
        assert!(scanner.scan_history.is_empty());
    }

    #[test]
    fn test_similarity_details() {
        let details = SimilarityDetails {
            density_similarity: 0.8,
            connection_similarity: 0.6,
            label_similarity: 0.9,
            size_similarity: 0.7,
        };

        let overall = details.overall_similarity();
        assert!(overall > 0.0 && overall <= 1.0);
        // 权重: 0.2*0.8 + 0.2*0.6 + 0.4*0.9 + 0.2*0.7 = 0.16 + 0.12 + 0.36 + 0.14 = 0.78
        assert!((overall - 0.78).abs() < 0.01);
    }

    #[test]
    fn test_label_similarity() {
        let knowledge = create_test_knowledge();
        let scanner = BoundaryScanner::new(knowledge);

        let labels_a = vec!["函数".to_string(), "Python".to_string()];
        let labels_b = vec!["函数".to_string(), "Rust".to_string()];

        let sim = scanner.calculate_label_similarity(&labels_a, &labels_b);
        // Jaccard: 交集={函数}, 并集={函数, Python, Rust} = 1/3 ≈ 0.33
        assert!((sim - 0.333).abs() < 0.01);
    }

    #[test]
    fn test_scan_with_threshold() {
        let knowledge = create_test_knowledge();
        let mut scanner = BoundaryScanner::new(knowledge);

        // 基础知识库可能没有孤岛
        let results = scanner.scan(0.5);
        // 结果可能是空的，但不应该崩溃
        assert!(results.len() <= 20);
    }

    #[test]
    fn test_make_pair_key() {
        let knowledge = create_test_knowledge();
        let scanner = BoundaryScanner::new(knowledge);

        let key1 = scanner.make_pair_key("cluster_0", "cluster_1");
        let key2 = scanner.make_pair_key("cluster_1", "cluster_0");

        // 无论顺序如何，生成的键应该相同
        assert_eq!(key1, key2);
    }

    #[test]
    fn test_scan_history_update() {
        let knowledge = create_test_knowledge();
        let mut scanner = BoundaryScanner::new(knowledge);

        // 第一次扫描
        scanner.scan(0.5);
        let history_size = scanner.scan_history.len();

        // 第二次扫描（相同阈值）
        scanner.scan(0.5);

        // 历史应该被更新或保持不变
        assert!(scanner.scan_history.len() >= history_size || scanner.scan_history.is_empty());
    }

    #[test]
    fn test_with_min_similarity() {
        let knowledge = create_test_knowledge();
        let scanner = BoundaryScanner::new(knowledge)
            .with_min_similarity(0.8);

        assert_eq!(scanner.min_similarity, 0.8);
    }

    #[test]
    fn test_boundary_scan_result_creation() {
        let result = BoundaryScanResult {
            cluster_a_id: "cluster_0".to_string(),
            cluster_b_id: "cluster_1".to_string(),
            similarity: 0.78,
            similarity_details: SimilarityDetails {
                density_similarity: 0.8,
                connection_similarity: 0.7,
                label_similarity: 0.9,
                size_similarity: 0.6,
            },
            related_nodes: vec!["node_1".to_string()],
            suggested_directions: vec!["研究标签语义映射".to_string()],
        };

        assert_eq!(result.cluster_a_id, "cluster_0");
        assert_eq!(result.similarity, 0.78);
    }
}
