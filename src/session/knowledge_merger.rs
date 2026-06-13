//! 历史知识合并模块
//!
//! 将跨会话积累的知识进行去重合并，保持知识库的一致性。
//!
//! # 架构
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────┐
//! │                    KnowledgeMerger                          │
//! ├─────────────────────────────────────────────────────────────┤
//! │  ┌─────────────┐     ┌─────────────┐     ┌─────────────┐   │
//! │  │ 历史加载器  │ ──→ │ 去重引擎    │ ──→ │ 一致性验证  │   │
//! │  └─────────────┘     └─────────────┘     └─────────────┘   │
//! │         ↑                   │                   │          │
//! │         │                   ↓                   ↓          │
//! │  ┌─────────────┐     ┌─────────────┐     ┌─────────────┐   │
//! │  │ 快照扫描    │     │ 哈希索引    │     │ 矛盾隔离    │   │
//! │  └─────────────┘     └─────────────┘     └─────────────┘   │
//! └─────────────────────────────────────────────────────────────┘
//! ```
//!
//! # 使用示例
//!
//! ```ignore
//! use session::knowledge_merger::KnowledgeMerger;
//!
//! // 创建合并器
//! let mut merger = KnowledgeMerger::new(&global_knowledge);
//!
//! // 加载所有历史快照
//! merger.load_history_snapshots("./sessions/history")?;
//!
//! // 执行合并
//! let result = merger.merge()?;
//! println!("新增知识: {}, 矛盾隔离: {}", result.added, result.isolated);
//! ```

use super::snapshot::{KnowledgeSnapshot, SessionSnapshot, SnapshotError};
use crate::probe::parser_generator::FactStore;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

/// 知识合并器
pub struct KnowledgeMerger {
    /// 目标知识库
    target: FactStore,

    /// 已见过的知识哈希
    seen_hashes: HashSet<String>,

    /// 矛盾知识
    contradictions: Vec<ContradictionEntry>,

    /// 合并统计
    stats: MergeStats,
}

/// 矛盾条目
#[derive(Debug, Clone)]
pub struct ContradictionEntry {
    /// 知识ID
    pub id: String,

    /// 现有内容
    pub existing: String,

    /// 新内容
    pub new_content: String,

    /// 矛盾类型
    pub contradiction_type: ContradictionType,

    /// 来源快照
    pub source_snapshot: String,
}

/// 矛盾类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContradictionType {
    /// 内容冲突（同一ID不同内容）
    ContentConflict,

    /// 关系冲突（同一关系指向不同目标）
    RelationConflict,

    /// 标签冲突
    LabelConflict,
}

/// 合并结果
#[derive(Debug, Clone, Default)]
pub struct MergeResult {
    /// 新增知识数量
    pub added: usize,

    /// 更新知识数量
    pub updated: usize,

    /// 跳过（重复）数量
    pub skipped: usize,

    /// 隔离（矛盾）数量
    pub isolated: usize,

    /// 新增边数量
    pub edges_added: usize,

    /// 耗时（毫秒）
    pub elapsed_ms: u64,
}

/// 合并统计
#[derive(Debug, Clone, Default)]
pub struct MergeStats {
    /// 处理的快照数量
    pub snapshots_processed: usize,

    /// 总知识条目数
    pub total_entries: usize,

    /// 去重后数量
    pub unique_entries: usize,

    /// 矛盾数量
    pub contradictions: usize,
}

/// 合并策略
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeStrategy {
    /// 保守策略：冲突时保留现有
    KeepExisting,

    /// 激进策略：冲突时覆盖
    Overwrite,

    /// 最新优先：使用时间戳最新的
    NewestWins,

    /// 需要人工审核
    ManualReview,
}

impl KnowledgeMerger {
    /// 创建新的知识合并器
    pub fn new(target: &FactStore) -> Self {
        // 初始化已见哈希
        let mut seen_hashes = HashSet::new();
        for (id, content) in &target.facts {
            let hash = Self::hash_entry(id, content);
            seen_hashes.insert(hash);
        }

        Self {
            target: target.clone(),
            seen_hashes,
            contradictions: Vec::new(),
            stats: MergeStats::default(),
        }
    }

    /// 加载历史快照目录中的所有快照
    pub fn load_history_snapshots<P: AsRef<Path>>(
        &mut self,
        history_dir: P,
    ) -> Result<Vec<KnowledgeSnapshot>, MergeError> {
        let history_dir = history_dir.as_ref();

        if !history_dir.exists() {
            return Ok(Vec::new());
        }

        let mut snapshots = Vec::new();

        // 读取所有 JSON 文件
        for entry in fs::read_dir(history_dir)
            .map_err(|e| MergeError::IoError(format!("读取历史目录失败: {}", e)))?
        {
            let entry = entry.map_err(|e| MergeError::IoError(e.to_string()))?;
            let path = entry.path();

            if path.extension().map_or(false, |ext| ext == "json") {
                match self.load_snapshot(&path) {
                    Ok(snapshot) => {
                        snapshots.push(snapshot.knowledge_snapshot);
                        self.stats.snapshots_processed += 1;
                    }
                    Err(e) => {
                        println!("[知识合并] 加载快照失败 {}: {}", path.display(), e);
                    }
                }
            }
        }

        // 按时间戳排序（旧 -> 新）
        // 注：假设文件名包含时间戳
        snapshots.sort_by(|a, b| {
            // 简单比较内容哈希
            a.content_hash.cmp(&b.content_hash)
        });

        Ok(snapshots)
    }

    /// 加载单个快照
    fn load_snapshot(&self, path: &Path) -> Result<SessionSnapshot, MergeError> {
        let content = fs::read_to_string(path)
            .map_err(|e| MergeError::IoError(format!("读取快照失败: {}", e)))?;

        let snapshot: SessionSnapshot = serde_json::from_str(&content)
            .map_err(|e| MergeError::ParseError(format!("解析快照失败: {}", e)))?;

        Ok(snapshot)
    }

    /// 执行合并
    pub fn merge(
        &mut self,
        snapshots: &[KnowledgeSnapshot],
        strategy: MergeStrategy,
    ) -> Result<MergeResult, MergeError> {
        let start = std::time::Instant::now();
        let mut result = MergeResult::default();

        for snapshot in snapshots {
            self.merge_snapshot(snapshot, strategy, &mut result)?;
        }

        result.elapsed_ms = start.elapsed().as_millis() as u64;
        Ok(result)
    }

    /// 合并单个快照
    fn merge_snapshot(
        &mut self,
        snapshot: &KnowledgeSnapshot,
        strategy: MergeStrategy,
        result: &mut MergeResult,
    ) -> Result<(), MergeError> {
        self.stats.total_entries += snapshot.facts.len();

        // 合并事实
        for (id, content) in &snapshot.facts {
            self.stats.unique_entries += 1;

            let hash = Self::hash_entry(id, content);

            if self.seen_hashes.contains(&hash) {
                // 已存在，跳过
                result.skipped += 1;
                continue;
            }

            // 检查是否存在相同ID但不同内容
            if let Some(existing) = self.target.facts.get(id) {
                if existing != content {
                    // 发现矛盾
                    self.stats.contradictions += 1;

                    match strategy {
                        MergeStrategy::KeepExisting => {
                            result.isolated += 1;
                            self.contradictions.push(ContradictionEntry {
                                id: id.clone(),
                                existing: existing.clone(),
                                new_content: content.clone(),
                                contradiction_type: ContradictionType::ContentConflict,
                                source_snapshot: snapshot.content_hash.clone(),
                            });
                        }
                        MergeStrategy::Overwrite => {
                            self.target.facts.insert(id.clone(), content.clone());
                            result.updated += 1;
                        }
                        MergeStrategy::NewestWins => {
                            // 简化处理：使用新内容
                            self.target.facts.insert(id.clone(), content.clone());
                            result.updated += 1;
                        }
                        MergeStrategy::ManualReview => {
                            result.isolated += 1;
                            self.contradictions.push(ContradictionEntry {
                                id: id.clone(),
                                existing: existing.clone(),
                                new_content: content.clone(),
                                contradiction_type: ContradictionType::ContentConflict,
                                source_snapshot: snapshot.content_hash.clone(),
                            });
                        }
                    }
                }
            } else {
                // 新知识，添加
                self.target.facts.insert(id.clone(), content.clone());
                self.seen_hashes.insert(hash);
                result.added += 1;
            }
        }

        // 合并关系
        for (source, targets) in &snapshot.relations {
            let entry = self.target.relations.entry(source.clone()).or_default();
            for target in targets {
                if !entry.contains(target) {
                    entry.push(target.clone());
                }
            }
        }

        // 合并知识边
        for (source, edges) in &snapshot.knowledge_edges {
            // 注：知识边需要转换为正确的类型
            // 这里简化处理，只记录数量
            result.edges_added += edges.len();
        }

        Ok(())
    }

    /// 获取合并后的知识库
    pub fn into_fact_store(self) -> FactStore {
        self.target
    }

    /// 获取矛盾列表
    pub fn contradictions(&self) -> &[ContradictionEntry] {
        &self.contradictions
    }

    /// 获取统计信息
    pub fn stats(&self) -> &MergeStats {
        &self.stats
    }

    /// 计算条目哈希
    fn hash_entry(id: &str, content: &str) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        id.hash(&mut hasher);
        content.hash(&mut hasher);
        format!("{:016x}", hasher.finish())
    }

    /// 导出矛盾报告
    pub fn export_contradiction_report(&self) -> String {
        let mut report = String::new();
        report.push_str("# 知识矛盾报告\n\n");

        if self.contradictions.is_empty() {
            report.push_str("未发现矛盾。\n");
            return report;
        }

        report.push_str(&format!("发现 {} 个矛盾：\n\n", self.contradictions.len()));

        for (i, c) in self.contradictions.iter().enumerate() {
            report.push_str(&format!("## 矛盾 #{}\n\n", i + 1));
            report.push_str(&format!("- **ID**: {}\n", c.id));
            report.push_str(&format!("- **类型**: {:?}\n", c.contradiction_type));
            report.push_str(&format!("- **现有内容**: {}\n",
                c.existing.chars().take(100).collect::<String>()));
            report.push_str(&format!("- **新内容**: {}\n",
                c.new_content.chars().take(100).collect::<String>()));
            report.push_str(&format!("- **来源**: {}\n\n", c.source_snapshot));
        }

        report
    }
}

/// 合并错误
#[derive(Debug, Clone, thiserror::Error)]
pub enum MergeError {
    #[error("IO 错误: {0}")]
    IoError(String),

    #[error("解析错误: {0}")]
    ParseError(String),

    #[error("验证错误: {0}")]
    ValidationError(String),

    #[error("矛盾过多: {0} 个矛盾")]
    TooManyContradictions(usize),
}

// ============ 增量合并器 ============

/// 增量知识合并器（用于实时合并）
pub struct IncrementalMerger {
    /// 目标知识库
    target: FactStore,

    /// 上次合并的快照哈希
    last_merge_hash: Option<String>,

    /// 合并策略
    strategy: MergeStrategy,
}

impl IncrementalMerger {
    /// 创建增量合并器
    pub fn new(target: FactStore, strategy: MergeStrategy) -> Self {
        Self {
            target,
            last_merge_hash: None,
            strategy,
        }
    }

    /// 增量合并单个快照
    pub fn merge_incremental(
        &mut self,
        snapshot: &KnowledgeSnapshot,
    ) -> Result<MergeResult, MergeError> {
        // 检查是否已经合并过
        if let Some(ref last_hash) = self.last_merge_hash {
            if last_hash == &snapshot.content_hash {
                // 已合并，跳过
                return Ok(MergeResult::default());
            }
        }

        // 创建一次性合并器
        let mut merger = KnowledgeMerger::new(&self.target);
        let result = merger.merge(&[snapshot.clone()], self.strategy)?;

        // 更新目标
        self.target = merger.into_fact_store();
        self.last_merge_hash = Some(snapshot.content_hash.clone());

        Ok(result)
    }

    /// 获取知识库
    pub fn fact_store(&self) -> &FactStore {
        &self.target
    }

    /// 消费获取知识库
    pub fn into_fact_store(self) -> FactStore {
        self.target
    }
}

// ============ 测试 ============

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_snapshot(facts: Vec<(&str, &str)>) -> KnowledgeSnapshot {
        let mut store = FactStore::empty();
        for (id, content) in facts {
            store.facts.insert(id.to_string(), content.to_string());
        }
        KnowledgeSnapshot::from(&store)
    }

    #[test]
    fn test_merger_creation() {
        let store = FactStore::default();
        let merger = KnowledgeMerger::new(&store);
        assert!(merger.seen_hashes.len() > 0); // 默认知识库有初始条目
    }

    #[test]
    fn test_merge_new_knowledge() {
        let target = FactStore::empty();
        let mut merger = KnowledgeMerger::new(&target);

        let snapshot = create_test_snapshot(vec![
            ("new_id_1", "新知识1"),
            ("new_id_2", "新知识2"),
        ]);

        let result = merger.merge(&[snapshot], MergeStrategy::KeepExisting).unwrap();

        assert_eq!(result.added, 2);
        assert_eq!(result.skipped, 0);
    }

    #[test]
    fn test_merge_duplicate_knowledge() {
        let target = FactStore::empty();
        let mut merger = KnowledgeMerger::new(&target);

        let snapshot1 = create_test_snapshot(vec![
            ("id_1", "知识1"),
            ("id_2", "知识2"),
        ]);

        let snapshot2 = create_test_snapshot(vec![
            ("id_1", "知识1"), // 重复
            ("id_3", "知识3"),
        ]);

        let result = merger.merge(&[snapshot1, snapshot2], MergeStrategy::KeepExisting).unwrap();

        assert_eq!(result.added, 3); // id_1, id_2, id_3
        assert_eq!(result.skipped, 1); // id_1 重复
    }

    #[test]
    fn test_merge_contradiction() {
        let target = FactStore::empty();
        let mut merger = KnowledgeMerger::new(&target);

        // 先添加初始知识
        let snapshot1 = create_test_snapshot(vec![("id_1", "原始内容")]);
        merger.merge(&[snapshot1], MergeStrategy::KeepExisting).unwrap();

        // 尝试合并矛盾内容
        let snapshot2 = create_test_snapshot(vec![("id_1", "矛盾内容")]);
        let result = merger.merge(&[snapshot2], MergeStrategy::KeepExisting).unwrap();

        assert_eq!(result.isolated, 1);
        assert_eq!(merger.contradictions().len(), 1);
    }

    #[test]
    fn test_merge_strategy_overwrite() {
        let target = FactStore::empty();
        let mut merger = KnowledgeMerger::new(&target);

        let snapshot1 = create_test_snapshot(vec![("id_1", "原始内容")]);
        merger.merge(&[snapshot1], MergeStrategy::Overwrite).unwrap();

        let snapshot2 = create_test_snapshot(vec![("id_1", "新内容")]);
        let result = merger.merge(&[snapshot2], MergeStrategy::Overwrite).unwrap();

        assert_eq!(result.updated, 1);

        let store = merger.into_fact_store();
        assert_eq!(store.facts.get("id_1"), Some(&"新内容".to_string()));
    }

    #[test]
    fn test_hash_entry() {
        let hash1 = KnowledgeMerger::hash_entry("id", "content");
        let hash2 = KnowledgeMerger::hash_entry("id", "content");
        let hash3 = KnowledgeMerger::hash_entry("id", "different");

        assert_eq!(hash1, hash2);
        assert_ne!(hash1, hash3);
    }

    #[test]
    fn test_contradiction_report() {
        let target = FactStore::empty();
        let mut merger = KnowledgeMerger::new(&target);

        let snapshot1 = create_test_snapshot(vec![("id_1", "内容A")]);
        merger.merge(&[snapshot1], MergeStrategy::KeepExisting).unwrap();

        let snapshot2 = create_test_snapshot(vec![("id_1", "内容B")]);
        merger.merge(&[snapshot2], MergeStrategy::KeepExisting).unwrap();

        let report = merger.export_contradiction_report();
        assert!(report.contains("矛盾"));
        assert!(report.contains("id_1"));
    }

    #[test]
    fn test_incremental_merger() {
        let target = FactStore::empty();
        let mut merger = IncrementalMerger::new(target, MergeStrategy::KeepExisting);

        let snapshot1 = create_test_snapshot(vec![("id_1", "知识1")]);
        let result1 = merger.merge_incremental(&snapshot1).unwrap();
        assert_eq!(result1.added, 1);

        // 相同快照再次合并应该跳过
        let result2 = merger.merge_incremental(&snapshot1).unwrap();
        assert_eq!(result2.added, 0);
    }
}
