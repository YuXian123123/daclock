//! 局部哈希索引 - 将闭环建立的候选搜索从 O(n) 降为 O(1)
//!
//! 使用多随机投影的局部敏感哈希（LSH）将认知素特征向量映射为桶索引，
//! 相似度高的认知素大概率落入相同或相邻的桶中。

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;

/// 局部哈希索引
pub struct LocalHashIndex {
    /// 哈希值 -> 认知素ID列表
    buckets: HashMap<u64, Vec<String>>,
    /// 桶大小上限，超过则分裂
    max_bucket_size: usize,
    /// 哈希投影向量数量（LSH 维度）
    num_projections: usize,
    /// 随机投影向量（预生成）
    projection_vectors: Vec<Vec<f64>>,
    /// 统计信息
    stats: HashIndexStats,
}

/// 哈希索引统计
#[derive(Debug, Clone, Default)]
pub struct HashIndexStats {
    /// 总认知素数量
    pub total_cognis: usize,
    /// 桶数量
    pub bucket_count: usize,
    /// 最大桶大小
    pub max_bucket_size_seen: usize,
    /// 平均桶大小
    pub avg_bucket_size: f64,
    /// 桶分裂次数
    pub split_count: usize,
    /// 桶合并次数
    pub merge_count: usize,
}

/// 认知素特征向量（用于哈希计算）
#[derive(Debug, Clone)]
pub struct CogniFeature {
    /// 实体名哈希
    pub entity_hash: u64,
    /// 属性键值分布向量
    pub attr_distribution: Vec<f64>,
    /// 关联边类型分布向量
    pub edge_distribution: Vec<f64>,
    /// 标签类型哈希
    pub label_hash: u64,
}

impl Default for LocalHashIndex {
    fn default() -> Self {
        Self::new()
    }
}

impl LocalHashIndex {
    /// 创建新的局部哈希索引
    pub fn new() -> Self {
        Self::with_config(100, 6)
    }

    /// 使用自定义配置创建
    pub fn with_config(max_bucket_size: usize, num_projections: usize) -> Self {
        // 预生成随机投影向量
        let projection_vectors = Self::generate_projections(num_projections, 16);

        Self {
            buckets: HashMap::new(),
            max_bucket_size,
            num_projections,
            projection_vectors,
            stats: HashIndexStats::default(),
        }
    }

    /// 生成随机投影向量
    fn generate_projections(num: usize, dim: usize) -> Vec<Vec<f64>> {
        use std::time::{SystemTime, UNIX_EPOCH};
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;

        let mut vectors = Vec::with_capacity(num);
        for i in 0..num {
            let mut vec = Vec::with_capacity(dim);
            for j in 0..dim {
                // 使用简单的伪随机生成
                let val = ((seed.wrapping_mul(i as u64 + 1).wrapping_add(j as u64)) % 1000) as f64 / 1000.0;
                vec.push(val * 2.0 - 1.0); // 归一化到 [-1, 1]
            }
            vectors.push(vec);
        }
        vectors
    }

    /// 计算认知素的特征哈希
    ///
    /// 使用多随机投影的局部敏感哈希（LSH）
    pub fn compute_feature_hash(&self, feature: &CogniFeature) -> u64 {
        // 构建特征向量
        let mut feature_vec = Vec::new();

        // 添加实体哈希的位模式
        for i in 0..8 {
            feature_vec.push(((feature.entity_hash >> i) & 1) as f64);
        }

        // 添加属性分布
        feature_vec.extend(feature.attr_distribution.iter().take(4).cloned());

        // 添加边分布
        feature_vec.extend(feature.edge_distribution.iter().take(4).cloned());

        // 使用随机投影计算LSH
        let mut hash_bits = 0u64;
        for (i, projection) in self.projection_vectors.iter().enumerate() {
            if i >= 64 {
                break;
            }
            let dot_product: f64 = feature_vec.iter()
                .zip(projection.iter())
                .map(|(a, b)| a * b)
                .sum();

            if dot_product > 0.0 {
                hash_bits |= 1u64 << i;
            }
        }

        hash_bits
    }

    /// 从认知素内容快速计算特征
    pub fn extract_feature(content: &str, label_hint: Option<&str>) -> CogniFeature {
        let mut hasher = DefaultHasher::new();
        content.hash(&mut hasher);
        let entity_hash = hasher.finish();

        // 属性分布：基于内容特征
        let attr_distribution = vec![
            (content.len() as f64 / 1000.0).min(1.0),
            (content.matches('\n').count() as f64 / 100.0).min(1.0),
            (content.matches(':').count() as f64 / 20.0).min(1.0),
            (content.matches(',').count() as f64 / 50.0).min(1.0),
        ];

        // 边分布：基于关联关键词
        let edge_distribution = vec![
            if content.contains("函数") || content.contains("function") { 1.0 } else { 0.0 },
            if content.contains("类") || content.contains("class") { 1.0 } else { 0.0 },
            if content.contains("模块") || content.contains("module") { 1.0 } else { 0.0 },
            if content.contains("变量") || content.contains("variable") { 1.0 } else { 0.0 },
        ];

        // 标签哈希
        let label_hash = if let Some(label) = label_hint {
            let mut h = DefaultHasher::new();
            label.hash(&mut h);
            h.finish()
        } else {
            0
        };

        CogniFeature {
            entity_hash,
            attr_distribution,
            edge_distribution,
            label_hash,
        }
    }

    /// 查找候选认知素
    ///
    /// 返回同哈希桶内的所有认知素ID作为候选
    pub fn find_candidates(&self, feature: &CogniFeature) -> Vec<String> {
        let hash = self.compute_feature_hash(feature);

        // 主桶
        let mut candidates = self.buckets.get(&hash)
            .cloned()
            .unwrap_or_default();

        // 也检查相邻桶（哈希值 ±1）
        if let Some(adjacent) = self.buckets.get(&(hash.wrapping_add(1))) {
            candidates.extend(adjacent.clone());
        }
        if let Some(adjacent) = self.buckets.get(&(hash.wrapping_sub(1))) {
            candidates.extend(adjacent.clone());
        }

        candidates
    }

    /// 查找候选（仅返回ID引用）
    pub fn find_candidates_ref(&self, feature: &CogniFeature) -> Vec<&String> {
        let hash = self.compute_feature_hash(feature);

        let mut candidates = Vec::new();

        if let Some(bucket) = self.buckets.get(&hash) {
            candidates.extend(bucket.iter());
        }

        candidates
    }

    /// 插入认知素到索引
    pub fn insert(&mut self, cogni_id: &str, feature: &CogniFeature) {
        let hash = self.compute_feature_hash(feature);

        let bucket = self.buckets.entry(hash).or_default();
        bucket.push(cogni_id.to_string());

        // 检查是否需要分裂
        if bucket.len() > self.max_bucket_size {
            self.split_bucket(hash);
        }

        self.update_stats();
    }

    /// 分裂过大的桶
    fn split_bucket(&mut self, hash: u64) {
        let bucket = match self.buckets.get(&hash) {
            Some(b) => b.clone(),
            None => return,
        };

        // 如果桶大小在限制内，不需要分裂
        if bucket.len() <= self.max_bucket_size {
            return;
        }

        // 计算新桶的哈希值，确保不与现有桶冲突
        // 使用递增偏移量避免无限循环
        let mut offset = 1u64;
        let new_hash = loop {
            let candidate = hash.wrapping_add(offset * 0x80000000); // 使用较小的偏移
            if !self.buckets.contains_key(&candidate) {
                break candidate;
            }
            offset += 1;
            if offset > 1000 {
                // 防止无限循环，放弃分裂
                return;
            }
        };

        // 将桶分裂为两个子桶
        let mid = bucket.len() / 2;
        let bucket_len = bucket.len(); // 保存长度用于日志
        let (left, right): (Vec<_>, Vec<_>) = bucket.into_iter().enumerate()
            .partition(|(i, _)| *i < mid);

        self.buckets.insert(hash, left.into_iter().map(|(_, id)| id).collect());
        self.buckets.insert(new_hash, right.into_iter().map(|(_, id)| id).collect());

        self.stats.split_count += 1;

        // 仅在调试模式下输出日志
        #[cfg(debug_assertions)]
        println!("[哈希索引] 桶分裂: {} → {} + {} (大小: {})", hash, hash, new_hash, bucket_len);
    }

    /// 维护索引（在空闲扫描中调用）
    ///
    /// 检查所有桶的状态，执行分裂或合并维护
    pub fn maintain(&mut self) {
        let mut to_split = Vec::new();
        let mut to_merge = Vec::new();

        for (&hash, bucket) in &self.buckets {
            if bucket.len() > self.max_bucket_size {
                to_split.push(hash);
            } else if bucket.is_empty() {
                to_merge.push(hash);
            }
        }

        // 分裂过大的桶
        for hash in to_split {
            self.split_bucket(hash);
        }

        // 移除空桶
        for hash in to_merge {
            self.buckets.remove(&hash);
            self.stats.merge_count += 1;
        }

        self.update_stats();
    }

    /// 更新统计信息
    fn update_stats(&mut self) {
        self.stats.bucket_count = self.buckets.len();
        self.stats.total_cognis = self.buckets.values()
            .map(|b| b.len())
            .sum();

        if !self.buckets.is_empty() {
            self.stats.max_bucket_size_seen = self.buckets.values()
                .map(|b| b.len())
                .max()
                .unwrap_or(0);
            self.stats.avg_bucket_size = self.stats.total_cognis as f64 / self.buckets.len() as f64;
        }
    }

    /// 获取统计信息
    pub fn stats(&self) -> &HashIndexStats {
        &self.stats
    }

    /// 获取桶数量
    pub fn bucket_count(&self) -> usize {
        self.buckets.len()
    }

    /// 获取总认知素数量
    pub fn total_count(&self) -> usize {
        self.stats.total_cognis
    }

    /// 清空索引
    pub fn clear(&mut self) {
        self.buckets.clear();
        self.stats = HashIndexStats::default();
    }

    /// 移除认知素
    pub fn remove(&mut self, cogni_id: &str, feature: &CogniFeature) {
        let hash = self.compute_feature_hash(feature);

        if let Some(bucket) = self.buckets.get_mut(&hash) {
            bucket.retain(|id| id != cogni_id);
        }

        self.update_stats();
    }

    /// 获取桶大小分布
    pub fn bucket_distribution(&self) -> Vec<(usize, usize)> {
        let mut dist: HashMap<usize, usize> = HashMap::new();

        for bucket in self.buckets.values() {
            *dist.entry(bucket.len()).or_insert(0) += 1;
        }

        let mut result: Vec<_> = dist.into_iter().collect();
        result.sort_by_key(|&(size, _)| size);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_index_creation() {
        let index = LocalHashIndex::new();
        assert_eq!(index.bucket_count(), 0);
        assert_eq!(index.total_count(), 0);
    }

    #[test]
    fn test_feature_extraction() {
        let content = "这是一个测试函数，包含多行\n第二行\n第三行";
        let feature = LocalHashIndex::extract_feature(content, Some("函数"));

        assert!(feature.attr_distribution[0] > 0.0);
        assert_eq!(feature.edge_distribution[0], 1.0); // 包含"函数"
    }

    #[test]
    fn test_insert_and_find() {
        let mut index = LocalHashIndex::new();

        let content = "测试认知素：Python函数定义";
        let feature = LocalHashIndex::extract_feature(content, Some("函数"));

        index.insert("test_1", &feature);

        assert_eq!(index.total_count(), 1);

        // 查找应该能找到
        let candidates = index.find_candidates(&feature);
        assert!(candidates.contains(&"test_1".to_string()));
    }

    #[test]
    fn test_bucket_split() {
        let mut index = LocalHashIndex::with_config(5, 6); // 小桶用于测试分裂

        // 创建相似特征插入同一桶
        let content = "测试内容";
        let feature = LocalHashIndex::extract_feature(content, None);

        for i in 0..10 {
            index.insert(&format!("test_{}", i), &feature);
        }

        // 应该触发分裂
        assert!(index.stats.split_count > 0 || index.bucket_count() > 1);
    }

    #[test]
    fn test_maintain() {
        let mut index = LocalHashIndex::new();

        // 插入一些认知素
        for i in 0..20 {
            let content = format!("认知素_{}", i);
            let feature = LocalHashIndex::extract_feature(&content, None);
            index.insert(&format!("id_{}", i), &feature);
        }

        // 维护应该正常执行
        index.maintain();

        assert!(index.total_count() >= 20);
    }

    #[test]
    fn test_stats() {
        let mut index = LocalHashIndex::new();

        for i in 0..50 {
            let content = format!("内容_{}", i % 10); // 产生重复特征
            let feature = LocalHashIndex::extract_feature(&content, None);
            index.insert(&format!("id_{}", i), &feature);
        }

        let stats = index.stats();
        assert_eq!(stats.total_cognis, 50);
        assert!(stats.bucket_count > 0);
    }
}
