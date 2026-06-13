//! 性能分析器 - 用于诊断各阶段耗时

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::RwLock;
use std::collections::HashMap;
use std::time::Instant;

/// 性能计数器
#[derive(Debug, Default)]
pub struct PerfCounter {
    /// 总耗时（毫秒）
    pub total_ms: AtomicU64,
    /// 调用次数
    pub call_count: AtomicU64,
    /// 最大单次耗时（毫秒）
    pub max_ms: AtomicU64,
    /// 最小单次耗时（毫秒）
    pub min_ms: AtomicU64,
}

impl PerfCounter {
    pub fn record(&self, elapsed_ms: u64) {
        self.total_ms.fetch_add(elapsed_ms, Ordering::Relaxed);
        self.call_count.fetch_add(1, Ordering::Relaxed);

        // 更新最大值
        let mut current_max = self.max_ms.load(Ordering::Relaxed);
        while elapsed_ms > current_max {
            match self.max_ms.compare_exchange_weak(
                current_max,
                elapsed_ms,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(new) => current_max = new,
            }
        }

        // 更新最小值
        let mut current_min = self.min_ms.load(Ordering::Relaxed);
        if current_min == 0 || elapsed_ms < current_min {
            while current_min == 0 || elapsed_ms < current_min {
                match self.min_ms.compare_exchange_weak(
                    current_min,
                    elapsed_ms,
                    Ordering::Relaxed,
                    Ordering::Relaxed,
                ) {
                    Ok(_) => break,
                    Err(new) => current_min = new,
                }
            }
        }
    }

    pub fn avg_ms(&self) -> f64 {
        let count = self.call_count.load(Ordering::Relaxed);
        if count == 0 {
            return 0.0;
        }
        self.total_ms.load(Ordering::Relaxed) as f64 / count as f64
    }

    pub fn report(&self, name: &str) -> String {
        let total = self.total_ms.load(Ordering::Relaxed);
        let count = self.call_count.load(Ordering::Relaxed);
        let max = self.max_ms.load(Ordering::Relaxed);
        let min = self.min_ms.load(Ordering::Relaxed);

        format!(
            "{}: 总耗时={}ms, 调用次数={}, 平均={:.2}ms, 最大={}ms, 最小={}ms",
            name, total, count, self.avg_ms(), max, min
        )
    }
}

/// 性能统计器
#[derive(Debug)]
pub struct PerfStats {
    // === 闭环建立阶段 ===
    /// 哈希索引查询
    pub hash_index_lookup: PerfCounter,
    /// 黑塔预判
    pub black_tower_prune: PerfCounter,
    /// 螺丝咕姆验证
    pub screwllum_verify: PerfCounter,
    /// 精确相似度计算
    pub similarity_compute: PerfCounter,
    /// RwLock获取（写入）
    pub rwlock_write: PerfCounter,
    /// RwLock获取（读取）
    pub rwlock_read: PerfCounter,
    /// 知识写入
    pub knowledge_write: PerfCounter,
    /// 关联边建立
    pub edge_create: PerfCounter,

    // === 认知素提取阶段 ===
    /// 文件读取
    pub file_read: PerfCounter,
    /// 内容解析
    pub content_parse: PerfCounter,
    /// Rust源码解析
    pub rust_parse: PerfCounter,
    /// Python源码解析
    pub python_parse: PerfCounter,
    /// 缓存查询
    pub cache_lookup: PerfCounter,
    /// 缓存写入
    pub cache_write: PerfCounter,

    // === 并行提取阶段 ===
    /// 任务调度
    pub task_schedule: PerfCounter,
    /// 结果合并
    pub result_merge: PerfCounter,
    /// 批次处理
    pub batch_process: PerfCounter,
}

impl Default for PerfStats {
    fn default() -> Self {
        Self {
            hash_index_lookup: PerfCounter::default(),
            black_tower_prune: PerfCounter::default(),
            screwllum_verify: PerfCounter::default(),
            similarity_compute: PerfCounter::default(),
            rwlock_write: PerfCounter::default(),
            rwlock_read: PerfCounter::default(),
            knowledge_write: PerfCounter::default(),
            edge_create: PerfCounter::default(),
            file_read: PerfCounter::default(),
            content_parse: PerfCounter::default(),
            rust_parse: PerfCounter::default(),
            python_parse: PerfCounter::default(),
            cache_lookup: PerfCounter::default(),
            cache_write: PerfCounter::default(),
            task_schedule: PerfCounter::default(),
            result_merge: PerfCounter::default(),
            batch_process: PerfCounter::default(),
        }
    }
}

impl PerfStats {
    /// 生成完整报告
    pub fn report(&self) -> String {
        let mut lines = Vec::new();

        lines.push("========================================".to_string());
        lines.push("[性能分析报告] 闭环建立阶段".to_string());
        lines.push("========================================".to_string());
        lines.push(self.hash_index_lookup.report("哈希索引查询"));
        lines.push(self.black_tower_prune.report("黑塔预判"));
        lines.push(self.screwllum_verify.report("螺丝咕姆验证"));
        lines.push(self.similarity_compute.report("精确相似度计算"));
        lines.push(self.rwlock_write.report("RwLock写锁获取"));
        lines.push(self.rwlock_read.report("RwLock读锁获取"));
        lines.push(self.knowledge_write.report("知识写入"));
        lines.push(self.edge_create.report("关联边建立"));

        lines.push("".to_string());
        lines.push("========================================".to_string());
        lines.push("[性能分析报告] 认知素提取阶段".to_string());
        lines.push("========================================".to_string());
        lines.push(self.file_read.report("文件读取"));
        lines.push(self.content_parse.report("内容解析"));
        lines.push(self.rust_parse.report("Rust源码解析"));
        lines.push(self.python_parse.report("Python源码解析"));
        lines.push(self.cache_lookup.report("缓存查询"));
        lines.push(self.cache_write.report("缓存写入"));

        lines.push("".to_string());
        lines.push("========================================".to_string());
        lines.push("[性能分析报告] 并行提取阶段".to_string());
        lines.push("========================================".to_string());
        lines.push(self.task_schedule.report("任务调度"));
        lines.push(self.result_merge.report("结果合并"));
        lines.push(self.batch_process.report("批次处理"));

        lines.join("\n")
    }

    /// 计算闭环建立总耗时
    pub fn closure_total_ms(&self) -> u64 {
        self.hash_index_lookup.total_ms.load(Ordering::Relaxed)
            + self.black_tower_prune.total_ms.load(Ordering::Relaxed)
            + self.screwllum_verify.total_ms.load(Ordering::Relaxed)
            + self.similarity_compute.total_ms.load(Ordering::Relaxed)
            + self.rwlock_write.total_ms.load(Ordering::Relaxed)
            + self.rwlock_read.total_ms.load(Ordering::Relaxed)
            + self.knowledge_write.total_ms.load(Ordering::Relaxed)
            + self.edge_create.total_ms.load(Ordering::Relaxed)
    }

    /// 计算认知素提取总耗时
    pub fn extraction_total_ms(&self) -> u64 {
        self.file_read.total_ms.load(Ordering::Relaxed)
            + self.content_parse.total_ms.load(Ordering::Relaxed)
            + self.rust_parse.total_ms.load(Ordering::Relaxed)
            + self.python_parse.total_ms.load(Ordering::Relaxed)
            + self.cache_lookup.total_ms.load(Ordering::Relaxed)
            + self.cache_write.total_ms.load(Ordering::Relaxed)
    }
}

use once_cell::sync::Lazy;

/// 全局性能统计实例
pub static PERF_STATS: Lazy<RwLock<PerfStats>> =
    Lazy::new(|| RwLock::new(PerfStats::default()));

/// 计时辅助宏（用函数代替宏）
pub fn timed<F, R>(f: F) -> (R, u64)
where
    F: FnOnce() -> R,
{
    let start = Instant::now();
    let result = f();
    let elapsed_ms = start.elapsed().as_millis() as u64;
    (result, elapsed_ms)
}

/// 计时异步操作
pub async fn timed_async<F, Fut, R>(f: F) -> (R, u64)
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = R>,
{
    let start = Instant::now();
    let result = f().await;
    let elapsed_ms = start.elapsed().as_millis() as u64;
    (result, elapsed_ms)
}

/// 输出性能报告
pub fn print_perf_report() {
    let stats = PERF_STATS.read().unwrap();
    println!("{}", stats.report());

    // 输出占比分析
    let closure_total = stats.closure_total_ms();
    let extraction_total = stats.extraction_total_ms();
    let total = closure_total + extraction_total;

    if total > 0 {
        println!();
        println!("========================================");
        println!("[性能分析报告] 耗时占比");
        println!("========================================");
        println!("闭环建立: {}ms ({:.1}%)", closure_total, (closure_total as f64 / total as f64) * 100.0);
        println!("认知素提取: {}ms ({:.1}%)", extraction_total, (extraction_total as f64 / total as f64) * 100.0);
    }
}
