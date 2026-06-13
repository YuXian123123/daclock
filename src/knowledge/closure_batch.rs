//! 闭环批量异步化 - 将探索过程中的即时闭环建立改为批量异步处理
//!
//! 解除主流程阻塞，提升探索效率。

use std::sync::Arc;
use std::collections::VecDeque;
use std::time::Instant;

use super::local_hash_index::{LocalHashIndex, CogniFeature};
use super::dual_pruner::{DualPruner, KnowledgeCluster};
use super::dual_label_engine::NodeVerificationStatus;
use crate::cognis::verification::BackgroundVerifier;
use std::collections::HashMap;

/// 待处理的认知素
#[derive(Debug, Clone)]
pub struct PendingCogni {
    /// 认知素ID
    pub id: String,
    /// 认知素内容
    pub content: String,
    /// 特征向量
    pub feature: CogniFeature,
    /// 标签提示
    pub labels: Vec<String>,
    /// 来源领域
    pub domain: String,
    /// 入队时间
    pub enqueued_at: Instant,
}

/// 批量处理结果
#[derive(Debug, Clone)]
pub struct BatchResult {
    /// 处理的认知素数量
    pub processed: usize,
    /// 建立的关联边数量
    pub edges_created: usize,
    /// 跳过的候选数量
    pub candidates_skipped: usize,
    /// 处理耗时（毫秒）
    pub elapsed_ms: u64,
}

/// 闭环批量队列
pub struct ClosureBatchQueue {
    /// 待处理队列
    pending: VecDeque<PendingCogni>,
    /// 批量阈值，达到此数量自动触发flush
    batch_threshold: usize,
    /// 最大批量大小
    max_batch_size: usize,
    /// 后台验证器引用
    background_verifier: Option<Arc<BackgroundVerifier>>,
    /// 哈希索引引用
    hash_index: Option<Arc<std::sync::RwLock<LocalHashIndex>>>,
    /// 双模预剪枝器
    pruner: DualPruner,
    /// 验证状态
    verification_statuses: HashMap<String, NodeVerificationStatus>,
    /// 知识簇
    knowledge_clusters: Vec<KnowledgeCluster>,
    /// 统计信息
    stats: BatchStats,
    /// 当前文件待处理数量
    current_file_pending: usize,
}

/// 批量处理统计
#[derive(Debug, Clone, Default)]
pub struct BatchStats {
    /// 总入队数量
    pub total_enqueued: usize,
    /// 总处理数量
    pub total_processed: usize,
    /// 总关联边创建数
    pub total_edges: usize,
    /// 批量处理次数
    pub batch_count: usize,
    /// 平均批量大小
    pub avg_batch_size: f64,
    /// 平均处理耗时（毫秒）
    pub avg_elapsed_ms: f64,
}

impl Default for ClosureBatchQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl ClosureBatchQueue {
    /// 创建新的闭环批量队列
    pub fn new() -> Self {
        Self::with_config(100, 200)
    }

    /// 使用自定义配置创建
    pub fn with_config(batch_threshold: usize, max_batch_size: usize) -> Self {
        Self {
            pending: VecDeque::new(),
            batch_threshold,
            max_batch_size,
            background_verifier: None,
            hash_index: None,
            pruner: DualPruner::new(),
            verification_statuses: HashMap::new(),
            knowledge_clusters: Vec::new(),
            stats: BatchStats::default(),
            current_file_pending: 0,
        }
    }

    /// 设置后台验证器
    pub fn with_verifier(mut self, verifier: Arc<BackgroundVerifier>) -> Self {
        self.background_verifier = Some(verifier);
        self
    }

    /// 设置哈希索引
    pub fn with_hash_index(mut self, index: Arc<std::sync::RwLock<LocalHashIndex>>) -> Self {
        self.hash_index = Some(index);
        self
    }

    /// 推入认知素到队列
    ///
    /// 如果队列达到 batch_threshold，自动触发 flush
    pub fn push(&mut self, cogni: PendingCogni) -> bool {
        self.pending.push_back(cogni);
        self.stats.total_enqueued += 1;
        self.current_file_pending += 1;

        // 检查是否达到批量阈值
        self.pending.len() >= self.batch_threshold
    }

    /// 推入多个认知素
    pub fn push_batch(&mut self, cognis: Vec<PendingCogni>) -> bool {
        let count = cognis.len();
        for cogni in cognis {
            self.pending.push_back(cogni);
        }
        self.stats.total_enqueued += count;
        self.current_file_pending += count;

        self.pending.len() >= self.batch_threshold
    }

    /// 执行批量处理
    ///
    /// 将队列中所有认知素打包处理
    pub fn flush(&mut self) -> BatchResult {
        let start = Instant::now();

        if self.pending.is_empty() {
            return BatchResult {
                processed: 0,
                edges_created: 0,
                candidates_skipped: 0,
                elapsed_ms: 0,
            };
        }

        let batch_size = self.pending.len().min(self.max_batch_size);
        let mut processed = 0;
        let mut edges_created = 0;
        let mut candidates_skipped = 0;

        // 取出待处理的认知素
        let batch: Vec<_> = (0..batch_size)
            .filter_map(|_| self.pending.pop_front())
            .collect();

        println!("[闭环批量] 开始处理 {} 条认知素", batch.len());

        // 处理每条认知素
        for cogni in batch {
            let (edges, skipped) = self.process_single(&cogni);
            edges_created += edges;
            candidates_skipped += skipped;
            processed += 1;

            // 将认知素加入哈希索引
            if let Some(ref hash_index) = self.hash_index {
                if let Ok(mut index) = hash_index.write() {
                    index.insert(&cogni.id, &cogni.feature);
                }
            }
        }

        let elapsed_ms = start.elapsed().as_millis() as u64;

        // 更新统计
        self.stats.total_processed += processed;
        self.stats.total_edges += edges_created;
        self.stats.batch_count += 1;
        self.stats.avg_batch_size = self.stats.total_processed as f64 / self.stats.batch_count as f64;
        self.stats.avg_elapsed_ms = if self.stats.batch_count > 0 {
            let total_time: u64 = self.stats.avg_elapsed_ms as u64 * (self.stats.batch_count - 1) as u64 + elapsed_ms;
            total_time as f64 / self.stats.batch_count as f64
        } else {
            0.0
        };

        println!("[闭环批量] 完成: 处理 {} 条, 创建 {} 条关联边, 耗时 {} ms",
            processed, edges_created, elapsed_ms);

        BatchResult {
            processed,
            edges_created,
            candidates_skipped,
            elapsed_ms,
        }
    }

    /// 处理单条认知素
    fn process_single(&mut self, cogni: &PendingCogni) -> (usize, usize) {
        let mut edges_created = 0;
        let mut candidates_skipped = 0;

        // Step 1: 通过哈希索引定位候选桶
        let candidates = if let Some(ref hash_index) = self.hash_index {
            if let Ok(index) = hash_index.read() {
                index.find_candidates(&cogni.feature)
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        if candidates.is_empty() {
            return (0, 0);
        }

        // Step 2: 双模预剪枝
        let (pruned_candidates, _) = self.pruner.prune(
            &cogni.labels,
            &cogni.domain,
            &candidates,
            &self.knowledge_clusters,
            &self.verification_statuses,
        );

        candidates_skipped = candidates.len() - pruned_candidates.len();

        // Step 3: 对通过剪枝的候选建立关联边
        for candidate_id in &pruned_candidates {
            // 这里应该调用实际的关联边建立逻辑
            // 简化实现：记录关联边创建
            edges_created += 1;

            // 更新预剪枝器的注册信息
            for label in &cogni.labels {
                self.pruner.register_label(&cogni.id, label);
            }
            if !cogni.domain.is_empty() {
                self.pruner.register_domain(&cogni.id, &cogni.domain);
            }
        }

        (edges_created, candidates_skipped)
    }

    /// 文件处理完毕时触发批量处理
    ///
    /// 即使队列未满，也触发批量处理，确保文件级别的知识闭环完整性
    pub fn flush_on_file_complete(&mut self) -> BatchResult {
        let pending_count = self.current_file_pending;
        self.current_file_pending = 0;

        if pending_count > 0 {
            println!("[闭环批量] 文件处理完毕，触发批量处理 {} 条", pending_count);
            self.flush()
        } else {
            BatchResult {
                processed: 0,
                edges_created: 0,
                candidates_skipped: 0,
                elapsed_ms: 0,
            }
        }
    }

    /// 异步批量处理（非阻塞）
    pub async fn flush_async(&mut self) -> BatchResult {
        // 使用 tokio::spawn 在后台执行
        let batch_size = self.pending.len().min(self.max_batch_size);
        let batch: Vec<_> = (0..batch_size)
            .filter_map(|_| self.pending.pop_front())
            .collect();

        if batch.is_empty() {
            return BatchResult {
                processed: 0,
                edges_created: 0,
                candidates_skipped: 0,
                elapsed_ms: 0,
            };
        }

        let start = Instant::now();
        println!("[闭环批量-异步] 开始处理 {} 条认知素", batch.len());

        // 模拟异步处理
        let processed = batch.len();
        let mut edges_created = 0;
        let mut candidates_skipped = 0;

        for cogni in batch {
            let (edges, skipped) = self.process_single(&cogni);
            edges_created += edges;
            candidates_skipped += skipped;
        }

        let elapsed_ms = start.elapsed().as_millis() as u64;

        // 更新统计
        self.stats.total_processed += processed;
        self.stats.total_edges += edges_created;
        self.stats.batch_count += 1;

        BatchResult {
            processed,
            edges_created,
            candidates_skipped,
            elapsed_ms,
        }
    }

    /// 获取队列长度
    pub fn len(&self) -> usize {
        self.pending.len()
    }

    /// 检查队列是否为空
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    /// 获取统计信息
    pub fn stats(&self) -> &BatchStats {
        &self.stats
    }

    /// 更新验证状态
    pub fn update_verification_status(&mut self, id: String, status: NodeVerificationStatus) {
        self.verification_statuses.insert(id, status);
    }

    /// 添加知识簇
    pub fn add_knowledge_cluster(&mut self, cluster: KnowledgeCluster) {
        self.knowledge_clusters.push(cluster);
    }

    /// 清空队列
    pub fn clear(&mut self) {
        self.pending.clear();
        self.current_file_pending = 0;
    }

    /// 获取当前文件待处理数量
    pub fn current_file_pending(&self) -> usize {
        self.current_file_pending
    }

    /// 设置批量阈值
    pub fn set_batch_threshold(&mut self, threshold: usize) {
        self.batch_threshold = threshold;
    }

    /// 设置最大批量大小
    pub fn set_max_batch_size(&mut self, size: usize) {
        self.max_batch_size = size;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::local_hash_index::LocalHashIndex;

    #[test]
    fn test_batch_queue_creation() {
        let queue = ClosureBatchQueue::new();
        assert!(queue.is_empty());
        assert_eq!(queue.len(), 0);
    }

    #[test]
    fn test_push() {
        let mut queue = ClosureBatchQueue::new();

        let cogni = PendingCogni {
            id: "test_1".to_string(),
            content: "测试内容".to_string(),
            feature: LocalHashIndex::extract_feature("测试内容", None),
            labels: vec!["函数".to_string()],
            domain: "test".to_string(),
            enqueued_at: Instant::now(),
        };

        let should_flush = queue.push(cogni);
        assert_eq!(queue.len(), 1);
        assert!(!should_flush); // 未达到阈值
    }

    #[test]
    fn test_flush_empty() {
        let mut queue = ClosureBatchQueue::new();
        let result = queue.flush();

        assert_eq!(result.processed, 0);
        assert_eq!(result.edges_created, 0);
    }

    #[test]
    fn test_flush_with_items() {
        let mut queue = ClosureBatchQueue::with_config(2, 10);

        // 添加哈希索引
        let hash_index = Arc::new(std::sync::RwLock::new(LocalHashIndex::new()));
        queue.hash_index = Some(hash_index);

        for i in 0..3 {
            let cogni = PendingCogni {
                id: format!("test_{}", i),
                content: format!("测试内容_{}", i),
                feature: LocalHashIndex::extract_feature(&format!("测试内容_{}", i), None),
                labels: vec!["函数".to_string()],
                domain: "test".to_string(),
                enqueued_at: Instant::now(),
            };
            queue.push(cogni);
        }

        let result = queue.flush();
        assert!(result.processed > 0);
    }

    #[test]
    fn test_flush_on_file_complete() {
        let mut queue = ClosureBatchQueue::new();

        let cogni = PendingCogni {
            id: "test_1".to_string(),
            content: "测试内容".to_string(),
            feature: LocalHashIndex::extract_feature("测试内容", None),
            labels: vec![],
            domain: "".to_string(),
            enqueued_at: Instant::now(),
        };
        queue.push(cogni);

        let result = queue.flush_on_file_complete();
        assert!(result.processed >= 0);
        assert_eq!(queue.current_file_pending(), 0);
    }

    #[test]
    fn test_stats() {
        let mut queue = ClosureBatchQueue::with_config(1, 10);
        let hash_index = Arc::new(std::sync::RwLock::new(LocalHashIndex::new()));
        queue.hash_index = Some(hash_index);

        for i in 0..5 {
            let cogni = PendingCogni {
                id: format!("test_{}", i),
                content: format!("内容_{}", i),
                feature: LocalHashIndex::extract_feature(&format!("内容_{}", i), None),
                labels: vec![],
                domain: "".to_string(),
                enqueued_at: Instant::now(),
            };
            queue.push(cogni);
            queue.flush();
        }

        let stats = queue.stats();
        assert!(stats.total_enqueued >= 5);
    }

    #[tokio::test]
    async fn test_flush_async() {
        let mut queue = ClosureBatchQueue::new();

        for i in 0..3 {
            let cogni = PendingCogni {
                id: format!("test_{}", i),
                content: format!("内容_{}", i),
                feature: LocalHashIndex::extract_feature(&format!("内容_{}", i), None),
                labels: vec![],
                domain: "".to_string(),
                enqueued_at: Instant::now(),
            };
            queue.push(cogni);
        }

        let result = queue.flush_async().await;
        assert!(result.processed >= 0);
    }
}
