//! 标签进化闭环
//!
//! 记录每次标签推断和孤岛归并的结果。
//! 当某种标签模式在多次归并中持续有效时，经验矿场将其提炼为"标签元知识"。
//! 新的标签元知识在后续标签推断中被优先使用——标签系统自我进化。

use crate::knowledge::{LabelInferenceResult, LabelMetaKnowledge, MergeSuggestion, MergeDecision};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// 标签进化记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabelEvolutionRecord {
    /// 记录ID
    pub id: String,
    /// 时间戳
    pub timestamp: u64,
    /// 记录类型
    pub record_type: LabelRecordType,
    /// 相关节点
    pub nodes: Vec<String>,
    /// 结果标签
    pub labels: Vec<String>,
    /// 是否成功
    pub success: bool,
    /// 置信度
    pub confidence: f32,
}

/// 标签记录类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LabelRecordType {
    /// 标签推断
    Inference,
    /// 孤岛归并
    Merge,
    /// 元知识提炼
    MetaInduction,
}

/// 标签进化统计
#[derive(Debug, Clone, Default)]
pub struct LabelEvolutionStats {
    /// 推断总数
    pub total_inferences: usize,
    /// 成功推断数
    pub successful_inferences: usize,
    /// 归并总数
    pub total_merges: usize,
    /// 执行归并数
    pub executed_merges: usize,
    /// 待审核归并数
    pub pending_merges: usize,
    /// 元知识数量
    pub meta_knowledge_count: usize,
}

/// 标签进化闭环管理器
pub struct LabelEvolutionLoop {
    /// 进化记录
    records: Vec<LabelEvolutionRecord>,
    /// 标签模式统计
    pattern_stats: HashMap<String, (usize, usize)>, // (success, total)
    /// 进化统计
    stats: LabelEvolutionStats,
    /// 持久化路径
    persistence_path: Option<PathBuf>,
}

impl LabelEvolutionLoop {
    /// 创建新的标签进化闭环
    pub fn new() -> Self {
        Self {
            records: Vec::new(),
            pattern_stats: HashMap::new(),
            stats: LabelEvolutionStats::default(),
            persistence_path: None,
        }
    }

    /// 设置持久化路径
    pub fn with_persistence(mut self, path: &Path) -> Self {
        self.persistence_path = Some(path.to_path_buf());
        self
    }

    /// 记录标签推断结果
    pub fn record_inference(&mut self, result: &LabelInferenceResult) {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let record = LabelEvolutionRecord {
            id: format!("inference_{}", timestamp),
            timestamp,
            record_type: LabelRecordType::Inference,
            nodes: vec![result.node_id.clone()],
            labels: result.labels.iter().map(|l| l.name.clone()).collect(),
            success: result.success,
            confidence: result.labels.iter()
                .map(|l| l.confidence)
                .sum::<f32>() / result.labels.len().max(1) as f32,
        };

        // 更新统计
        self.stats.total_inferences += 1;
        if result.success {
            self.stats.successful_inferences += 1;
        }

        // 更新模式统计
        for label in &result.labels {
            let entry = self.pattern_stats
                .entry(label.name.clone())
                .or_insert((0, 0));
            entry.1 += 1;
            if label.confidence > 0.5 {
                entry.0 += 1;
            }
        }

        self.records.push(record);
    }

    /// 记录孤岛归并结果
    pub fn record_merge(&mut self, suggestion: &MergeSuggestion) {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let record = LabelEvolutionRecord {
            id: format!("merge_{}", timestamp),
            timestamp,
            record_type: LabelRecordType::Merge,
            nodes: suggestion.source_cluster.nodes.iter()
                .chain(suggestion.target_cluster.nodes.iter())
                .cloned()
                .collect(),
            labels: suggestion.source_cluster.cluster_labels.iter()
                .chain(suggestion.target_cluster.cluster_labels.iter())
                .cloned()
                .collect(),
            success: suggestion.decision == MergeDecision::Execute,
            confidence: suggestion.topology_similarity,
        };

        // 更新统计
        self.stats.total_merges += 1;
        match suggestion.decision {
            MergeDecision::Execute => self.stats.executed_merges += 1,
            MergeDecision::PendingReview => self.stats.pending_merges += 1,
            MergeDecision::Reject => {}
        }

        self.records.push(record);
    }

    /// 记录元知识提炼
    pub fn record_meta_induction(&mut self, meta: &LabelMetaKnowledge) {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let record = LabelEvolutionRecord {
            id: format!("meta_{}", timestamp),
            timestamp,
            record_type: LabelRecordType::MetaInduction,
            nodes: vec![],
            labels: vec![meta.pattern_description.clone()],
            success: meta.success_rate > 0.7,
            confidence: meta.success_rate,
        };

        self.stats.meta_knowledge_count += 1;
        self.records.push(record);
    }

    /// 提炼标签元知识
    ///
    /// 当某种标签模式在多次归并中持续有效时，提炼为元知识
    pub fn induce_label_meta_knowledge(&mut self) -> Vec<LabelMetaKnowledge> {
        let mut new_meta = Vec::new();

        for (pattern, (success, total)) in &self.pattern_stats {
            if *total >= 5 {
                let rate = *success as f32 / *total as f32;
                if rate > 0.7 {
                    let meta = LabelMetaKnowledge {
                        id: format!("meta_{}", pattern),
                        pattern_description: format!("标签模式: {}", pattern),
                        conditions: vec!["自动推断".to_string(), "多次验证".to_string()],
                        success_count: *success,
                        total_usage: *total,
                        success_rate: rate,
                        tagged_fact_ids: Vec::new(), // 将在应用时填充
                    };
                    new_meta.push(meta);
                }
            }
        }

        println!("[标签进化闭环] 提炼出 {} 条标签元知识", new_meta.len());
        new_meta
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> &LabelEvolutionStats {
        &self.stats
    }

    /// 获取进化记录
    pub fn get_records(&self) -> &[LabelEvolutionRecord] {
        &self.records
    }

    /// 持久化记录
    pub fn persist(&self) -> Result<(), std::io::Error> {
        if let Some(ref path) = self.persistence_path {
            let json = serde_json::to_string_pretty(&self.records)?;
            std::fs::write(path, json)?;
            println!("[标签进化闭环] 已持久化 {} 条记录到 {}", self.records.len(), path.display());
        }
        Ok(())
    }

    /// 加载记录
    pub fn load(&mut self) -> Result<(), std::io::Error> {
        if let Some(ref path) = self.persistence_path {
            if path.exists() {
                let content = std::fs::read_to_string(path)?;
                let records: Vec<LabelEvolutionRecord> = serde_json::from_str(&content)?;
                self.records = records;
                println!("[标签进化闭环] 已加载 {} 条记录", self.records.len());
            }
        }
        Ok(())
    }

    /// 清除记录
    pub fn clear(&mut self) {
        self.records.clear();
        self.pattern_stats.clear();
        self.stats = LabelEvolutionStats::default();
    }
}

impl Default for LabelEvolutionLoop {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::knowledge::{InferredLabel, LabelSource, IsolatedCluster};

    fn create_test_inference_result() -> LabelInferenceResult {
        LabelInferenceResult {
            node_id: "test_node".to_string(),
            labels: vec![InferredLabel {
                name: "函数".to_string(),
                confidence: 0.8,
                source: LabelSource::DualConsensus,
                inference_path: vec![],
                black_tower_score: 0.9,
                screwllum_score: 0.7,
                uses_precise_edge: true,
            }],
            chain_annotation: "测试标注".to_string(),
            success: true,
        }
    }

    fn create_test_merge_suggestion() -> MergeSuggestion {
        MergeSuggestion {
            source_cluster: IsolatedCluster {
                cluster_id: "cluster_0".to_string(),
                nodes: vec!["a".to_string()],
                internal_density: 0.5,
                external_connections: 1,
                cluster_labels: vec!["函数".to_string()],
            },
            target_cluster: IsolatedCluster {
                cluster_id: "cluster_1".to_string(),
                nodes: vec!["b".to_string()],
                internal_density: 0.5,
                external_connections: 1,
                cluster_labels: vec!["模块".to_string()],
            },
            topology_similarity: 0.7,
            black_tower_approve: true,
            screwllum_approve: true,
            decision: MergeDecision::Execute,
            new_edges: Vec::new(),
        }
    }

    #[test]
    fn test_label_evolution_loop_creation() {
        let loop_manager = LabelEvolutionLoop::new();
        assert!(loop_manager.records.is_empty());
    }

    #[test]
    fn test_record_inference() {
        let mut loop_manager = LabelEvolutionLoop::new();
        let result = create_test_inference_result();

        loop_manager.record_inference(&result);

        assert_eq!(loop_manager.stats.total_inferences, 1);
        assert_eq!(loop_manager.stats.successful_inferences, 1);
        assert!(!loop_manager.records.is_empty());
    }

    #[test]
    fn test_record_merge() {
        let mut loop_manager = LabelEvolutionLoop::new();
        let suggestion = create_test_merge_suggestion();

        loop_manager.record_merge(&suggestion);

        assert_eq!(loop_manager.stats.total_merges, 1);
        assert_eq!(loop_manager.stats.executed_merges, 1);
    }

    #[test]
    fn test_induce_label_meta_knowledge() {
        let mut loop_manager = LabelEvolutionLoop::new();

        // 添加足够的推断记录
        for _ in 0..6 {
            let result = create_test_inference_result();
            loop_manager.record_inference(&result);
        }

        let meta = loop_manager.induce_label_meta_knowledge();
        assert!(!meta.is_empty() || loop_manager.pattern_stats.is_empty());
    }

    #[test]
    fn test_label_evolution_stats() {
        let stats = LabelEvolutionStats {
            total_inferences: 10,
            successful_inferences: 8,
            total_merges: 5,
            executed_merges: 3,
            pending_merges: 1,
            meta_knowledge_count: 2,
        };

        assert_eq!(stats.total_inferences, 10);
        assert_eq!(stats.successful_inferences, 8);
    }
}
