//! 解析缓存 - 避免重复的认知素提取计算
//!
//! 使用文件内容的SHA256哈希作为缓存键，存储提取的认知素列表。
//! 支持LRU淘汰策略，默认缓存最多1000条记录。

use std::collections::HashMap;
use std::time::Instant;
use sha2::{Sha256, Digest};

use super::CogniParticle;

/// 缓存条目
#[derive(Debug, Clone)]
pub struct CacheEntry {
    /// 认知素列表
    pub particles: Vec<CogniParticle>,
    /// 文件路径（用于日志）
    pub file_path: String,
    /// 提取时间
    pub extracted_at: Instant,
    /// 内容大小（字节）
    pub content_size: usize,
}

/// 缓存统计信息
#[derive(Debug, Clone, Default)]
pub struct CacheStats {
    /// 缓存命中次数
    pub hits: u64,
    /// 缓存未命中次数
    pub misses: u64,
    /// 当前缓存条目数
    pub entries: usize,
    /// 总命中字节数（节省的解析工作量）
    pub bytes_saved: u64,
}

impl CacheStats {
    /// 计算命中率
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 {
            return 0.0;
        }
        (self.hits as f64 / total as f64) * 100.0
    }
}

/// 解析缓存（LRU淘汰）
#[derive(Debug)]
pub struct ParseCache {
    /// 缓存存储：内容哈希 -> 缓存条目
    cache: HashMap<[u8; 32], CacheEntry>,
    /// LRU访问顺序（最近访问的在末尾）
    access_order: Vec<[u8; 32]>,
    /// 最大条目数
    max_entries: usize,
    /// 统计信息
    stats: CacheStats,
}

impl Default for ParseCache {
    fn default() -> Self {
        Self::new(1000)
    }
}

impl ParseCache {
    /// 创建新的解析缓存
    ///
    /// # 参数
    /// - `max_entries`: 最大缓存条目数
    pub fn new(max_entries: usize) -> Self {
        Self {
            cache: HashMap::new(),
            access_order: Vec::new(),
            max_entries,
            stats: CacheStats::default(),
        }
    }

    /// 计算内容的SHA256哈希
    ///
    /// # 参数
    /// - `content`: 文件内容字节
    ///
    /// # 返回
    /// 32字节的SHA256哈希值
    pub fn compute_hash(content: &[u8]) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(content);
        hasher.finalize().into()
    }

    /// 查询缓存
    ///
    /// # 参数
    /// - `hash`: 内容哈希
    ///
    /// # 返回
    /// 如果命中，返回缓存的条目引用；否则返回None
    pub fn get(&mut self, hash: [u8; 32]) -> Option<&CacheEntry> {
        if self.cache.contains_key(&hash) {
            // 更新LRU顺序
            self.access_order.retain(|h| *h != hash);
            self.access_order.push(hash);
            self.stats.hits += 1;
            if let Some(entry) = self.cache.get(&hash) {
                self.stats.bytes_saved += entry.content_size as u64;
            }
            self.cache.get(&hash)
        } else {
            self.stats.misses += 1;
            None
        }
    }

    /// 查询缓存（返回克隆，避免借用问题）
    pub fn get_cloned(&mut self, hash: [u8; 32]) -> Option<CacheEntry> {
        if self.cache.contains_key(&hash) {
            // 更新LRU顺序
            self.access_order.retain(|h| *h != hash);
            self.access_order.push(hash);
            self.stats.hits += 1;
            if let Some(entry) = self.cache.get(&hash) {
                self.stats.bytes_saved += entry.content_size as u64;
                Some(entry.clone())
            } else {
                None
            }
        } else {
            self.stats.misses += 1;
            None
        }
    }

    /// 插入缓存
    ///
    /// # 参数
    /// - `hash`: 内容哈希
    /// - `entry`: 缓存条目
    pub fn insert(&mut self, hash: [u8; 32], entry: CacheEntry) {
        // 如果已存在，先移除旧的
        if self.cache.contains_key(&hash) {
            self.cache.remove(&hash);
            self.access_order.retain(|h| *h != hash);
        }

        // 检查是否需要淘汰
        while self.cache.len() >= self.max_entries {
            self.evict_lru();
        }

        // 插入新条目
        self.cache.insert(hash, entry);
        self.access_order.push(hash);
        self.stats.entries = self.cache.len();
    }

    /// 淘汰最久未使用的条目
    fn evict_lru(&mut self) {
        if let Some(old_hash) = self.access_order.first().copied() {
            self.cache.remove(&old_hash);
            self.access_order.remove(0);
        }
    }

    /// 清空缓存
    pub fn clear(&mut self) {
        self.cache.clear();
        self.access_order.clear();
        self.stats.entries = 0;
    }

    /// 获取当前缓存大小
    pub fn len(&self) -> usize {
        self.cache.len()
    }

    /// 检查缓存是否为空
    pub fn is_empty(&self) -> bool {
        self.cache.is_empty()
    }

    /// 获取统计信息
    pub fn stats(&self) -> &CacheStats {
        &self.stats
    }

    /// 生成缓存报告
    pub fn report(&self) -> String {
        format!(
            "[解析缓存统计] 条目: {} / {} | 命中: {} | 未命中: {} | 命中率: {:.1}% | 节省解析: {:.1} KB",
            self.cache.len(),
            self.max_entries,
            self.stats.hits,
            self.stats.misses,
            self.stats.hit_rate(),
            self.stats.bytes_saved as f64 / 1024.0
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_hash() {
        let content1 = b"hello world";
        let content2 = b"hello world";
        let content3 = b"hello world!";

        let hash1 = ParseCache::compute_hash(content1);
        let hash2 = ParseCache::compute_hash(content2);
        let hash3 = ParseCache::compute_hash(content3);

        // 相同内容应该产生相同哈希
        assert_eq!(hash1, hash2);
        // 不同内容应该产生不同哈希
        assert_ne!(hash1, hash3);
    }

    #[test]
    fn test_cache_insert_and_get() {
        let mut cache = ParseCache::new(100);
        let content = b"test content";
        let hash = ParseCache::compute_hash(content);

        let entry = CacheEntry {
            particles: vec![],
            file_path: "test.rs".to_string(),
            extracted_at: Instant::now(),
            content_size: content.len(),
        };

        cache.insert(hash, entry);
        assert_eq!(cache.len(), 1);

        let result = cache.get(hash);
        assert!(result.is_some());
        assert_eq!(result.unwrap().file_path, "test.rs");
        assert_eq!(cache.stats().hits, 1);
    }

    #[test]
    fn test_cache_miss() {
        let mut cache = ParseCache::new(100);
        let hash = [0u8; 32];

        let result = cache.get(hash);
        assert!(result.is_none());
        assert_eq!(cache.stats().misses, 1);
    }

    #[test]
    fn test_lru_eviction() {
        let mut cache = ParseCache::new(3);

        // 插入3个条目
        for i in 0..3 {
            let hash = [i; 32];
            let entry = CacheEntry {
                particles: vec![],
                file_path: format!("file_{}.rs", i),
                extracted_at: Instant::now(),
                content_size: 100,
            };
            cache.insert(hash, entry);
        }
        assert_eq!(cache.len(), 3);

        // 插入第4个条目，应该淘汰第1个
        let hash4 = [4; 32];
        let entry4 = CacheEntry {
            particles: vec![],
            file_path: "file_4.rs".to_string(),
            extracted_at: Instant::now(),
            content_size: 100,
        };
        cache.insert(hash4, entry4);
        assert_eq!(cache.len(), 3);

        // 第一个条目应该被淘汰
        let hash1 = [0; 32];
        assert!(cache.get(hash1).is_none());

        // 最后一个条目应该存在
        assert!(cache.get(hash4).is_some());
    }

    #[test]
    fn test_cache_clear() {
        let mut cache = ParseCache::new(100);
        let hash = ParseCache::compute_hash(b"test");
        let entry = CacheEntry {
            particles: vec![],
            file_path: "test.rs".to_string(),
            extracted_at: Instant::now(),
            content_size: 4,
        };
        cache.insert(hash, entry);
        assert_eq!(cache.len(), 1);

        cache.clear();
        assert!(cache.is_empty());
    }

    #[test]
    fn test_hit_rate() {
        let stats = CacheStats {
            hits: 7,
            misses: 3,
            entries: 10,
            bytes_saved: 1000,
        };
        assert!((stats.hit_rate() - 70.0).abs() < 0.1);
    }
}
