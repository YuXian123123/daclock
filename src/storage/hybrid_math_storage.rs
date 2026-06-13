//! 混合数学存储 - 天才团统一方案
//!
//! 融合三天才理念：
//! - 黑塔：向量嵌入核心，直接覆盖更新
//! - 螺丝咕姆：精度监控、数学验证、选择性备份
//! - 拉蒂奥：简洁接口设计
//!
//! 理论支撑：
//! - 欧拉：三角稳定性
//! - 冯诺依曼：纳什均衡权重市场
//! - 爱因斯坦：认知度规张量
//! - 哥德尔：不完备性检测
//! - 香农：信息熵压缩

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// 重导出 thinking 模块的相关类型
pub use crate::thinking::cognitive_metric::{CognitiveMetric, CognitiveState};

/// 实体引用（轻量级索引）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityRef {
    /// 实体ID
    pub id: u64,
    /// 嵌入矩阵中的列索引
    pub embedding_idx: usize,
    /// 名字哈希（快速比较）
    pub name_hash: u64,
    /// 实体类型（可选）
    pub entity_type: Option<EntityType>,
}

/// 实体类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntityType {
    /// 概念实体
    Concept,
    /// 实例实体
    Instance,
    /// 属性实体
    Attribute,
    /// 关系实体
    Relation,
}

/// 稀疏张量（关系存储）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SparseTensor {
    /// COO格式: (i, j, k, value)
    data: Vec<(usize, usize, usize, f32)>,
    /// 形状
    shape: (usize, usize, usize),
}

impl Default for SparseTensor {
    fn default() -> Self {
        Self {
            data: Vec::new(),
            shape: (100, 100, 50), // 默认形状
        }
    }
}

impl SparseTensor {
    pub fn new(shape: (usize, usize, usize)) -> Self {
        Self {
            data: Vec::new(),
            shape,
        }
    }

    /// 设置值
    pub fn set(&mut self, i: usize, j: usize, k: usize, value: f32) {
        if i < self.shape.0 && j < self.shape.1 && k < self.shape.2 {
            // 查找是否已存在
            for entry in &mut self.data {
                if entry.0 == i && entry.1 == j && entry.2 == k {
                    entry.3 = value;
                    return;
                }
            }
            self.data.push((i, j, k, value));
        }
    }

    /// 获取值
    pub fn get(&self, i: usize, j: usize, k: usize) -> Option<f32> {
        self.data
            .iter()
            .find(|entry| entry.0 == i && entry.1 == j && entry.2 == k)
            .map(|entry| entry.3)
    }

    /// 获取非零元素数量
    pub fn nnz(&self) -> usize {
        self.data.len()
    }
}

/// LSH索引（局部敏感哈希）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LSHIndex {
    /// 哈希表数量
    num_tables: usize,
    /// 每个哈希表的桶
    tables: Vec<HashMap<u64, Vec<usize>>>,
    /// 随机投影向量（用于哈希）
    projection_vectors: Vec<Vec<f32>>,
    /// 嵌入维度
    embedding_dim: usize,
}

impl LSHIndex {
    pub fn new(embedding_dim: usize, num_tables: usize) -> Self {
        let mut tables = Vec::with_capacity(num_tables);
        let mut projection_vectors = Vec::with_capacity(num_tables);

        for _ in 0..num_tables {
            tables.push(HashMap::new());
            // 生成随机投影向量（简化版，实际应使用随机数）
            let proj: Vec<f32> = (0..embedding_dim)
                .map(|i| ((i as f32 * 0.1) % 1.0 - 0.5) * 2.0)
                .collect();
            projection_vectors.push(proj);
        }

        Self {
            num_tables,
            tables,
            projection_vectors,
            embedding_dim,
        }
    }

    /// 计算哈希值
    fn hash(&self, embedding: &[f32], table_idx: usize) -> u64 {
        let proj = &self.projection_vectors[table_idx];
        let mut hash: u64 = 0;

        for (i, &val) in embedding.iter().enumerate() {
            if i < proj.len() {
                let dot = val * proj[i];
                if dot > 0.0 {
                    hash |= 1 << (i % 64);
                }
            }
        }

        hash
    }

    /// 插入嵌入向量
    pub fn insert(&mut self, embedding: &[f32], idx: usize) {
        for table_idx in 0..self.num_tables {
            let hash = self.hash(embedding, table_idx);
            self.tables[table_idx]
                .entry(hash)
                .or_insert_with(Vec::new)
                .push(idx);
        }
    }

    /// 查询相似向量
    pub fn query(&self, embedding: &[f32], k: usize) -> Vec<usize> {
        let mut candidate_counts: HashMap<usize, usize> = HashMap::new();

        // 收集所有候选
        for table_idx in 0..self.num_tables {
            let hash = self.hash(embedding, table_idx);
            if let Some(candidates) = self.tables[table_idx].get(&hash) {
                for &idx in candidates {
                    *candidate_counts.entry(idx).or_insert(0) += 1;
                }
            }
        }

        // 按出现频率排序
        let mut results: Vec<(usize, usize)> = candidate_counts.into_iter().collect();
        results.sort_by(|a, b| b.1.cmp(&a.1));
        results.truncate(k);
        results.into_iter().map(|(idx, _)| idx).collect()
    }
}

impl Default for LSHIndex {
    fn default() -> Self {
        Self::new(100, 5)
    }
}

/// 精度监控器（螺丝咕姆贡献）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrecisionMonitor {
    /// 精度损失历史
    loss_history: Vec<PrecisionLossRecord>,
    /// 可接受阈值
    acceptable_threshold: f32,
    /// 告警计数
    alert_count: usize,
}

/// 精度损失记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrecisionLossRecord {
    /// 实体ID
    pub entity_id: u64,
    /// 损失值
    pub loss: f32,
    /// 时间戳
    pub timestamp: u64,
    /// 是否触发告警
    pub alerted: bool,
}

impl PrecisionMonitor {
    pub fn new(acceptable_threshold: f32) -> Self {
        Self {
            loss_history: Vec::new(),
            acceptable_threshold,
            alert_count: 0,
        }
    }

    /// 测量精度损失
    pub fn measure(&mut self, old_embedding: &[f32], new_embedding: &[f32]) -> f32 {
        if old_embedding.len() != new_embedding.len() {
            return f32::MAX;
        }

        let mut total_loss = 0.0;
        for (old, new) in old_embedding.iter().zip(new_embedding.iter()) {
            total_loss += (old - new).abs();
        }

        total_loss / old_embedding.len() as f32
    }

    /// 记录精度损失
    pub fn record(&mut self, entity_id: u64, loss: f32, timestamp: u64) {
        let alerted = loss > self.acceptable_threshold;
        if alerted {
            self.alert_count += 1;
            println!(
                "[精度监控] 警告：实体 {} 精度损失 {:.4} 超过阈值 {:.4}",
                entity_id, loss, self.acceptable_threshold
            );
        }

        self.loss_history.push(PrecisionLossRecord {
            entity_id,
            loss,
            timestamp,
            alerted,
        });
    }

    /// 获取告警数量
    pub fn alert_count(&self) -> usize {
        self.alert_count
    }

    /// 获取平均精度损失
    pub fn avg_loss(&self) -> f32 {
        if self.loss_history.is_empty() {
            return 0.0;
        }
        self.loss_history.iter().map(|r| r.loss).sum::<f32>() / self.loss_history.len() as f32
    }
}

impl Default for PrecisionMonitor {
    fn default() -> Self {
        Self::new(0.01) // 默认阈值 1%
    }
}

/// 数学验证器（螺丝咕姆贡献）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MathValidator {
    /// 校验和缓存
    checksums: HashMap<u64, u64>,
    /// 归一化阈值
    normalization_threshold: f32,
    /// 验证失败计数
    validation_failures: usize,
}

impl MathValidator {
    pub fn new(normalization_threshold: f32) -> Self {
        Self {
            checksums: HashMap::new(),
            normalization_threshold,
            validation_failures: 0,
        }
    }

    /// 验证嵌入向量
    pub fn validate(&mut self, embedding: &[f32]) -> Result<(), ValidationError> {
        // 检查归一化
        let norm: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        if (norm - 1.0).abs() > self.normalization_threshold {
            self.validation_failures += 1;
            return Err(ValidationError::NotNormalized {
                norm,
                threshold: self.normalization_threshold,
            });
        }

        // 检查 NaN 和 Inf
        for (i, &val) in embedding.iter().enumerate() {
            if val.is_nan() {
                self.validation_failures += 1;
                return Err(ValidationError::NaN { index: i });
            }
            if val.is_infinite() {
                self.validation_failures += 1;
                return Err(ValidationError::Infinite { index: i });
            }
        }

        Ok(())
    }

    /// 计算校验和
    pub fn calculate_checksum(embedding: &[f32]) -> u64 {
        let mut checksum: u64 = 0;
        for (i, &val) in embedding.iter().enumerate() {
            // 简化的校验和计算
            let bits = val.to_bits() as u64; // u32 -> u64
            let multiplier = (i + 1) as u64;
            checksum = checksum.wrapping_add(bits.wrapping_mul(multiplier));
        }
        checksum
    }

    /// 更新校验和
    pub fn update_checksum(&mut self, entity_id: u64, embedding: &[f32]) {
        let checksum = Self::calculate_checksum(embedding);
        self.checksums.insert(entity_id, checksum);
    }

    /// 验证校验和
    pub fn verify_checksum(&self, entity_id: u64, embedding: &[f32]) -> bool {
        if let Some(&stored) = self.checksums.get(&entity_id) {
            let computed = Self::calculate_checksum(embedding);
            stored == computed
        } else {
            true // 没有存储的校验和，跳过验证
        }
    }

    /// 获取验证失败次数
    pub fn failure_count(&self) -> usize {
        self.validation_failures
    }
}

impl Default for MathValidator {
    fn default() -> Self {
        Self::new(0.1) // 默认归一化阈值
    }
}

/// 验证错误
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ValidationError {
    /// 未归一化
    NotNormalized { norm: f32, threshold: f32 },
    /// 包含 NaN
    NaN { index: usize },
    /// 包含无穷大
    Infinite { index: usize },
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValidationError::NotNormalized { norm, threshold } => {
                write!(f, "嵌入向量未归一化: norm={:.4}, threshold={:.4}", norm, threshold)
            }
            ValidationError::NaN { index } => {
                write!(f, "嵌入向量在索引 {} 处包含 NaN", index)
            }
            ValidationError::Infinite { index } => {
                write!(f, "嵌入向量在索引 {} 处包含无穷大", index)
            }
        }
    }
}

impl std::error::Error for ValidationError {}

/// 备份快照
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupSnapshot {
    /// 原始嵌入
    pub embedding: Vec<f32>,
    /// 时间戳
    pub timestamp: u64,
    /// 备份原因
    pub reason: String,
}

/// 备份策略（可插拔 - 拉蒂奥贡献）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BackupStrategy {
    /// 不备份
    None,
    /// 仅关键数据
    CriticalOnly,
    /// 全量备份
    Full,
}

/// 存储错误
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StorageError {
    /// 实体不存在
    EntityNotFound { id: u64 },
    /// 验证失败
    ValidationFailed { reason: String },
    /// 嵌入维度不匹配
    DimensionMismatch { expected: usize, actual: usize },
    /// 存储已满
    StorageFull,
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StorageError::EntityNotFound { id } => write!(f, "实体 {} 不存在", id),
            StorageError::ValidationFailed { reason } => write!(f, "验证失败: {}", reason),
            StorageError::DimensionMismatch { expected, actual } => {
                write!(f, "维度不匹配: 期望 {}, 实际 {}", expected, actual)
            }
            StorageError::StorageFull => write!(f, "存储已满"),
        }
    }
}

impl std::error::Error for StorageError {}

/// 混合数学存储（统一方案）
///
/// 融合三天才理念：
/// - 黑塔：向量嵌入核心，直接覆盖更新
/// - 螺丝咕姆：精度监控、数学验证、选择性备份
/// - 拉蒂奥：简洁接口设计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HybridMathStorage {
    // === 第一层：快速索引 ===
    /// 实体名哈希 → 实体引用
    entity_index: HashMap<u64, EntityRef>,
    /// ID → 实体引用的反向索引
    id_index: HashMap<u64, usize>,
    /// 关系类型索引
    relation_index: HashMap<String, usize>,

    // === 第二层：嵌入矩阵 ===
    /// 实体嵌入矩阵（行=维度, 列=实体）
    entity_embeddings: Vec<Vec<f32>>,
    /// 关系张量（稀疏存储）
    relation_tensors: SparseTensor,

    // === 第三层：查询加速 ===
    /// LSH索引
    lsh_index: LSHIndex,

    // === 安全保障机制（螺丝咕姆）===
    /// 精度监控器
    precision_monitor: PrecisionMonitor,
    /// 数学验证器
    math_validator: MathValidator,
    /// 选择性备份
    critical_backup: HashMap<u64, BackupSnapshot>,
    /// 备份策略
    backup_strategy: BackupStrategy,

    // === 配置 ===
    /// 嵌入维度
    embedding_dim: usize,
    /// 下一个实体ID
    next_entity_id: u64,
    /// 关键实体集合
    critical_entities: Vec<String>,
}

impl HybridMathStorage {
    /// 创建新的混合数学存储
    pub fn new(embedding_dim: usize) -> Self {
        Self {
            entity_index: HashMap::new(),
            id_index: HashMap::new(),
            relation_index: HashMap::new(),
            entity_embeddings: Vec::new(),
            relation_tensors: SparseTensor::default(),
            lsh_index: LSHIndex::new(embedding_dim, 5),
            precision_monitor: PrecisionMonitor::default(),
            math_validator: MathValidator::default(),
            critical_backup: HashMap::new(),
            backup_strategy: BackupStrategy::CriticalOnly,
            embedding_dim,
            next_entity_id: 1,
            critical_entities: Vec::new(),
        }
    }

    /// 设置备份策略
    pub fn set_backup_strategy(&mut self, strategy: BackupStrategy) {
        self.backup_strategy = strategy;
    }

    /// 设置关键实体列表
    pub fn set_critical_entities(&mut self, entities: Vec<String>) {
        self.critical_entities = entities;
    }

    /// 检查是否为关键实体
    fn is_critical(&self, name: &str) -> bool {
        self.critical_entities.iter().any(|e| e == name)
    }

    /// 计算名字哈希
    fn hash_name(&self, name: &str) -> u64 {
        let mut hash: u64 = 5381;
        for byte in name.bytes() {
            hash = hash.wrapping_mul(33).wrapping_add(byte as u64);
        }
        hash
    }

    /// 生成名称嵌入（简化版：n-gram哈希）
    fn embed_name(&self, name: &str) -> Vec<f32> {
        let mut embedding = vec![0.0; self.embedding_dim];

        // 使用字符级别的 n-gram（支持 Unicode）
        let chars: Vec<char> = name.chars().collect();
        for i in 0..chars.len().saturating_sub(1) {
            let ngram: String = chars[i..i + 2].iter().collect();
            let hash = self.hash_name(&ngram);
            let idx = (hash % self.embedding_dim as u64) as usize;
            embedding[idx] += 1.0;
        }

        // 字符频率
        for ch in name.chars() {
            let idx = (ch as usize) % self.embedding_dim;
            embedding[idx] += 0.5;
        }

        // 归一化
        let norm: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm > 0.0 {
            for val in &mut embedding {
                *val /= norm;
            }
        }

        embedding
    }

    /// 添加实体
    ///
    /// 时间复杂度: O(d)
    pub fn add_entity(&mut self, name: &str) -> Result<u64, StorageError> {
        let id = self.next_entity_id;
        self.next_entity_id += 1;

        // 1. 生成嵌入向量（黑塔：核心功能）
        let embedding = self.embed_name(name);

        // 2. 数学验证（螺丝咕姆：安全检查）
        if let Err(e) = self.math_validator.validate(&embedding) {
            return Err(StorageError::ValidationFailed {
                reason: e.to_string(),
            });
        }

        // 3. 添加到嵌入矩阵
        let emb_idx = self.entity_embeddings.len();
        self.entity_embeddings.push(embedding.clone());

        // 4. 更新索引（拉蒂奥：简洁接口）
        let name_hash = self.hash_name(name);
        self.entity_index.insert(
            name_hash,
            EntityRef {
                id,
                embedding_idx: emb_idx,
                name_hash,
                entity_type: None,
            },
        );
        self.id_index.insert(id, emb_idx);

        // 5. 更新LSH索引
        self.lsh_index.insert(&embedding, emb_idx);

        // 6. 更新校验和
        self.math_validator.update_checksum(id, &embedding);

        // 7. 选择性备份（螺丝咕姆：关键数据保护）
        if self.backup_strategy == BackupStrategy::CriticalOnly && self.is_critical(name) {
            self.create_backup(id, &embedding, "关键实体初始化");
        } else if self.backup_strategy == BackupStrategy::Full {
            self.create_backup(id, &embedding, "全量备份");
        }

        println!("[HybridMathStorage] 添加实体: {} (ID: {}, 维度: {})", name, id, self.embedding_dim);
        Ok(id)
    }

    /// 获取实体
    ///
    /// 时间复杂度: O(1)
    pub fn get_entity(&self, name: &str) -> Option<&EntityRef> {
        let hash = self.hash_name(name);
        self.entity_index.get(&hash)
    }

    /// 获取实体嵌入
    pub fn get_embedding(&self, id: u64) -> Option<Vec<f32>> {
        let &idx = self.id_index.get(&id)?;
        self.entity_embeddings.get(idx).cloned()
    }

    /// 更新实体嵌入（带安全保障）
    pub fn update_embedding(
        &mut self,
        id: u64,
        new_embedding: Vec<f32>,
    ) -> Result<(), StorageError> {
        // 1. 检查维度
        if new_embedding.len() != self.embedding_dim {
            return Err(StorageError::DimensionMismatch {
                expected: self.embedding_dim,
                actual: new_embedding.len(),
            });
        }

        // 2. 获取当前嵌入
        let idx = *self.id_index.get(&id).ok_or(StorageError::EntityNotFound { id })?;
        let old_embedding = self.entity_embeddings[idx].clone();

        // 3. 数学验证
        if let Err(e) = self.math_validator.validate(&new_embedding) {
            return Err(StorageError::ValidationFailed {
                reason: e.to_string(),
            });
        }

        // 4. 精度监控
        let precision_loss = self.precision_monitor.measure(&old_embedding, &new_embedding);
        self.precision_monitor
            .record(id, precision_loss, std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs());

        // 5. 选择性备份（更新前）
        if self.backup_strategy != BackupStrategy::None {
            self.create_backup(id, &old_embedding, "更新前快照");
        }

        // 6. 执行更新（黑塔：核心操作）
        self.entity_embeddings[idx] = new_embedding.clone();

        // 7. 更新校验和
        self.math_validator.update_checksum(id, &new_embedding);

        Ok(())
    }

    /// 相似实体查询（LSH加速）
    ///
    /// 时间复杂度: O(d) + O(k)
    pub fn find_similar(&self, name: &str, k: usize) -> Vec<(u64, f32)> {
        let query = self.embed_name(name);

        // LSH 查询候选
        let candidates = self.lsh_index.query(&query, k * 10);

        // 精确计算相似度
        let mut results: Vec<(u64, f32)> = candidates
            .into_iter()
            .filter_map(|idx| {
                if idx < self.entity_embeddings.len() {
                    let embedding = &self.entity_embeddings[idx];
                    let similarity: f32 = query
                        .iter()
                        .zip(embedding.iter())
                        .map(|(a, b)| a * b)
                        .sum();

                    // 查找对应的实体ID
                    for (id, &emb_idx) in &self.id_index {
                        if emb_idx == idx {
                            return Some((*id, similarity));
                        }
                    }
                }
                None
            })
            .collect();

        // 排序返回 top-k
        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        results.truncate(k);
        results
    }

    /// 创建备份快照
    fn create_backup(&mut self, id: u64, embedding: &[f32], reason: &str) {
        self.critical_backup.insert(
            id,
            BackupSnapshot {
                embedding: embedding.to_vec(),
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
                reason: reason.to_string(),
            },
        );
    }

    /// 恢复备份
    pub fn restore_backup(&mut self, id: u64) -> Result<(), StorageError> {
        let snapshot = self
            .critical_backup
            .get(&id)
            .cloned()
            .ok_or(StorageError::EntityNotFound { id })?;

        let idx = *self.id_index.get(&id).ok_or(StorageError::EntityNotFound { id })?;
        self.entity_embeddings[idx] = snapshot.embedding.clone();
        self.math_validator.update_checksum(id, &snapshot.embedding);

        println!(
            "[HybridMathStorage] 恢复备份: ID {} (原因: {})",
            id, snapshot.reason
        );
        Ok(())
    }

    /// 添加关系
    pub fn add_relation(&mut self, source_id: u64, rel_type: &str, target_id: u64) {
        let rel_idx = self.get_or_create_relation_idx(rel_type);
        let source_idx = self.id_index.get(&source_id).copied().unwrap_or(0);
        let target_idx = self.id_index.get(&target_id).copied().unwrap_or(0);

        self.relation_tensors.set(source_idx, rel_idx, target_idx, 1.0);
    }

    /// 获取或创建关系索引
    fn get_or_create_relation_idx(&mut self, rel_type: &str) -> usize {
        if let Some(&idx) = self.relation_index.get(rel_type) {
            idx
        } else {
            let idx = self.relation_index.len();
            self.relation_index.insert(rel_type.to_string(), idx);
            idx
        }
    }

    /// 获取统计信息
    pub fn statistics(&self) -> StorageStatistics {
        StorageStatistics {
            entity_count: self.entity_embeddings.len(),
            relation_count: self.relation_tensors.nnz(),
            backup_count: self.critical_backup.len(),
            precision_alerts: self.precision_monitor.alert_count(),
            validation_failures: self.math_validator.failure_count(),
            avg_precision_loss: self.precision_monitor.avg_loss(),
        }
    }
}

impl Default for HybridMathStorage {
    fn default() -> Self {
        Self::new(100)
    }
}

/// 存储统计信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageStatistics {
    pub entity_count: usize,
    pub relation_count: usize,
    pub backup_count: usize,
    pub precision_alerts: usize,
    pub validation_failures: usize,
    pub avg_precision_loss: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_storage_creation() {
        let storage = HybridMathStorage::new(100);
        assert_eq!(storage.embedding_dim, 100);
        assert!(storage.entity_embeddings.is_empty());
    }

    #[test]
    fn test_add_entity() {
        let mut storage = HybridMathStorage::new(100);
        let id = storage.add_entity("苹果").unwrap();
        assert_eq!(id, 1);
        assert_eq!(storage.entity_embeddings.len(), 1);
    }

    #[test]
    fn test_get_entity() {
        let mut storage = HybridMathStorage::new(100);
        let id = storage.add_entity("苹果").unwrap();
        let entity = storage.get_entity("苹果").unwrap();
        assert_eq!(entity.id, id);
    }

    #[test]
    fn test_find_similar() {
        let mut storage = HybridMathStorage::new(100);
        storage.add_entity("苹果").unwrap();
        storage.add_entity("苹果汁").unwrap();
        storage.add_entity("香蕉").unwrap();

        let similar = storage.find_similar("苹果", 3);
        assert!(!similar.is_empty());
        // 苹果和苹果汁应该相似
        assert!(similar[0].1 > 0.0);
    }

    #[test]
    fn test_precision_monitor() {
        let mut monitor = PrecisionMonitor::new(0.01);

        let old = vec![1.0, 0.0, 0.0];
        let new = vec![0.99, 0.01, 0.0];

        let loss = monitor.measure(&old, &new);
        assert!(loss < 0.02);
    }

    #[test]
    fn test_math_validator() {
        let mut validator = MathValidator::new(0.1);

        // 归一化的嵌入应该通过验证
        let normalized = vec![1.0, 0.0, 0.0];
        assert!(validator.validate(&normalized).is_ok());

        // 未归一化的嵌入应该失败
        let unnormalized = vec![2.0, 0.0, 0.0];
        assert!(validator.validate(&unnormalized).is_err());
    }

    #[test]
    fn test_backup_restore() {
        let mut storage = HybridMathStorage::new(100);
        storage.set_backup_strategy(BackupStrategy::Full);

        let id = storage.add_entity("关键实体").unwrap();

        // 更新嵌入
        let new_embedding = vec![0.5; 100];
        // 先归一化
        let norm: f32 = new_embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        let normalized: Vec<f32> = new_embedding.iter().map(|x| x / norm).collect();
        storage.update_embedding(id, normalized).unwrap();

        // 恢复备份
        storage.restore_backup(id).unwrap();
    }

    #[test]
    fn test_lsh_index() {
        let mut lsh = LSHIndex::new(10, 5);

        let emb1 = vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let emb2 = vec![0.9, 0.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let emb3 = vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];

        lsh.insert(&emb1, 0);
        lsh.insert(&emb2, 1);
        lsh.insert(&emb3, 2);

        let results = lsh.query(&emb1, 2);
        assert!(!results.is_empty());
    }

    #[test]
    fn test_sparse_tensor() {
        let mut tensor = SparseTensor::new((10, 10, 10));
        tensor.set(0, 0, 0, 1.0);
        tensor.set(1, 2, 3, 0.5);

        assert_eq!(tensor.get(0, 0, 0), Some(1.0));
        assert_eq!(tensor.get(1, 2, 3), Some(0.5));
        assert_eq!(tensor.get(5, 5, 5), None);
        assert_eq!(tensor.nnz(), 2);
    }

    #[test]
    fn test_statistics() {
        let mut storage = HybridMathStorage::new(100);
        storage.add_entity("实体1").unwrap();
        storage.add_entity("实体2").unwrap();
        storage.add_relation(1, "关联", 2);

        let stats = storage.statistics();
        assert_eq!(stats.entity_count, 2);
        assert_eq!(stats.relation_count, 1);
    }
}
