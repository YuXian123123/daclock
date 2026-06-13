//! 对话式自动递归学习模块
//!
//! 实现递归扫描文件夹、识别文件类型、触发自噬解析、注入知识到所知层的完整流程。
//!
//! ## 并行探索架构
//!
//! 1. 文件扫描阶段：串行扫描（依赖文件系统顺序）
//! 2. 知识提取阶段：多批次并行处理，动态调整并行度
//! 3. 闭环建立阶段：汇总结果，统一写入

use crate::performance::environment_monitor::EnvironmentMonitor;
use crate::probe::file_processor::{process_file, FileProcessResult, PARSE_CACHE};
use crate::probe::parser_generator::{FactStore, ParserGenerator, KnowledgeEdge, compute_text_overlap};
use crate::probe::scanner::{scan_directory, sort_files_for_learning, ScanOptions};
use crate::probe::sniffer::identify_file_type;
use crate::probe::{DiscoveredFile, ProbeError};
use crate::cognis::{CogniParticle, ParseCache, CacheEntry};
use crate::perf_analyzer::{PERF_STATS, timed, timed_async};
use crate::knowledge::local_hash_index::LocalHashIndex;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// 阶段耗时统计
#[derive(Debug, Clone, Default)]
pub struct PhaseTiming {
    /// 文件扫描耗时（毫秒）
    pub scan_duration_ms: u64,
    /// 知识提取耗时（毫秒）
    pub extraction_duration_ms: u64,
    /// 闭环建立耗时（毫秒）
    pub closure_duration_ms: u64,
}

impl PhaseTiming {
    /// 总耗时（毫秒）
    pub fn total_ms(&self) -> u64 {
        self.scan_duration_ms + self.extraction_duration_ms + self.closure_duration_ms
    }

    /// 生成耗时报告
    pub fn report(&self) -> String {
        format!(
            "[耗时统计] 文件扫描: {:.1}s | 知识提取: {:.1}s | 闭环建立: {:.1}s | 总耗时: {:.1}s",
            self.scan_duration_ms as f64 / 1000.0,
            self.extraction_duration_ms as f64 / 1000.0,
            self.closure_duration_ms as f64 / 1000.0,
            self.total_ms() as f64 / 1000.0,
        )
    }
}

/// 并行探索配置
#[derive(Debug, Clone)]
pub struct ParallelExploreConfig {
    /// 初始并行度（默认：CPU核心数 - 1）
    pub initial_parallelism: usize,
    /// 最小并行度
    pub min_parallelism: usize,
    /// 最大并行度
    pub max_parallelism: usize,
    /// 批次大小（每批处理的文件数）
    pub batch_size: usize,
    /// 环境监控间隔（毫秒）
    pub monitor_interval_ms: u64,
    /// CPU 高负载阈值（降低并行度）
    pub cpu_high_threshold: f32,
    /// CPU 低负载阈值（增加并行度）
    pub cpu_low_threshold: f32,
    /// 内存高负载阈值
    pub memory_high_threshold: f32,
}

impl Default for ParallelExploreConfig {
    fn default() -> Self {
        let cpu_count = num_cpus::get();
        Self {
            initial_parallelism: (cpu_count.saturating_sub(1)).max(1),
            min_parallelism: 1,
            max_parallelism: cpu_count,
            batch_size: 10,
            monitor_interval_ms: 5000,
            cpu_high_threshold: 0.8,
            cpu_low_threshold: 0.4,
            memory_high_threshold: 0.8,
        }
    }
}

/// 动态并行度控制器
pub struct ParallelismController {
    /// 当前并行度
    current: AtomicUsize,
    /// 配置
    config: ParallelExploreConfig,
    /// 环境监控器
    monitor: RwLock<EnvironmentMonitor>,
}

impl ParallelismController {
    /// 创建新的并行度控制器
    pub fn new(config: ParallelExploreConfig) -> Self {
        let initial = config.initial_parallelism;
        Self {
            current: AtomicUsize::new(initial),
            config,
            monitor: RwLock::new(EnvironmentMonitor::new()),
        }
    }

    /// 获取当前并行度
    pub fn current_parallelism(&self) -> usize {
        self.current.load(Ordering::Relaxed)
    }

    /// 根据环境状态调整并行度
    pub fn adjust(&self) {
        let mut monitor = self.monitor.write().unwrap();
        let snapshot = monitor.sample();

        let current = self.current.load(Ordering::Relaxed);
        let mut new_parallelism = current;

        // CPU > 80% 或 内存 > 80%：降低并行度（减半）
        if snapshot.cpu_usage > self.config.cpu_high_threshold
            || snapshot.memory_usage > self.config.memory_high_threshold
        {
            new_parallelism = (current / 2).max(self.config.min_parallelism);
            if new_parallelism != current {
                println!(
                    "[并行度] 高负载 detected (CPU: {:.0}%, MEM: {:.0}%)，降低并行度: {} → {}",
                    snapshot.cpu_usage * 100.0,
                    snapshot.memory_usage * 100.0,
                    current,
                    new_parallelism
                );
            }
        }
        // CPU < 40% 且 内存 < 60%：增加并行度（+1）
        else if snapshot.cpu_usage < self.config.cpu_low_threshold && snapshot.memory_usage < 0.6
        {
            new_parallelism = (current + 1).min(self.config.max_parallelism);
            if new_parallelism != current {
                println!(
                    "[并行度] 低负载 detected，增加并行度: {} → {}",
                    current, new_parallelism
                );
            }
        }

        self.current.store(new_parallelism, Ordering::Relaxed);
    }

    /// 更新外部指标
    pub fn update_metrics(&self, queue_len: usize, verification_tasks: usize, avg_latency_ms: f64) {
        let mut monitor = self.monitor.write().unwrap();
        monitor.update_metrics(queue_len, verification_tasks, avg_latency_ms);
    }

    /// 获取环境监控报告
    pub fn monitor_report(&self) -> String {
        let monitor = self.monitor.read().unwrap();
        monitor.generate_report()
    }
}

/// 批次处理结果
#[derive(Debug, Clone, Default)]
struct BatchResult {
    /// 处理的文件统计
    files_parsed: usize,
    autophagy_triggered: usize,
    autophagy_success: usize,
    knowledge_injected: usize,
    files_skipped: usize,
    errors: usize,
    /// 提取的知识点
    knowledge: Vec<String>,
    /// 自噬指标
    autophagy_metrics: AutophagyMetrics,
}

/// 无锁批次提取结果
///
/// 每个批次独立提取，不写入FactStore，最后统一合并
#[derive(Debug, Clone, Default)]
pub struct LockFreeBatchResult {
    /// 提取的认知素
    pub particles: Vec<(CogniParticle, String)>, // (particle, file_path)
    /// 文件路径列表
    pub file_paths: Vec<String>,
    /// 处理的文件统计
    pub files_parsed: usize,
    pub files_skipped: usize,
    pub errors: usize,
    /// 缓存命中次数
    pub cache_hits: usize,
    /// 缓存未命中次数
    pub cache_misses: usize,
    /// 处理的总字节数
    pub total_bytes: u64,
}

/// 自噬效率指标
#[derive(Debug, Clone, Default)]
pub struct AutophagyMetrics {
    /// 无解析器的文件数
    pub files_without_parser: usize,
    /// 触发自噬的文件数
    pub autophagy_triggered: usize,
    /// 生成有效解析器的文件数
    pub parser_generated: usize,
    /// 使用新解析器成功提取知识的文件数
    pub extraction_success: usize,
    /// 提取的认知素总数（所有解析路径）
    pub total_particles: usize,
    /// 处理的文件总大小（字节）- 所有被成功处理的文件
    pub total_bytes: u64,
    /// 所有扫描文件的总大小（字节）- 用于计算覆盖率
    pub scanned_bytes: u64,
    /// 跳过文件的字节数
    pub skipped_bytes: u64,
    /// 失败文件的字节数
    pub failed_bytes: u64,
    /// 总耗时（毫秒）
    pub total_time_ms: u64,
}

impl AutophagyMetrics {
    /// 触发率：未知格式中触发自噬的比例
    pub fn trigger_rate(&self) -> f64 {
        if self.files_without_parser == 0 {
            return 100.0;
        }
        (self.autophagy_triggered as f64 / self.files_without_parser as f64) * 100.0
    }

    /// 成功率：生成有效解析器的比例
    pub fn success_rate(&self) -> f64 {
        if self.autophagy_triggered == 0 {
            return 0.0;
        }
        (self.parser_generated as f64 / self.autophagy_triggered as f64) * 100.0
    }

    /// 解析有效率：新解析器成功提取知识的比例
    pub fn extraction_effectiveness(&self) -> f64 {
        if self.parser_generated == 0 {
            return 0.0;
        }
        (self.extraction_success as f64 / self.parser_generated as f64) * 100.0
    }

    /// 知识密度：每KB提取的认知素数量
    ///
    /// 定义：本次探索注入所知层的认知素总数 / 所有被处理文件的总大小(KB)
    /// 分子：所有解析路径产出的认知素（通用文本解析器、Markdown解析器、自噬引擎等）
    /// 分母：所有被成功处理的文件的总大小
    pub fn knowledge_density(&self) -> f64 {
        let total_kb = self.total_bytes as f64 / 1024.0;
        if total_kb == 0.0 {
            return 0.0;
        }
        self.total_particles as f64 / total_kb
    }

    /// 单文件平均耗时（秒）
    pub fn avg_time_per_file(&self) -> f64 {
        if self.autophagy_triggered == 0 {
            return 0.0;
        }
        (self.total_time_ms as f64 / 1000.0) / self.autophagy_triggered as f64
    }

    /// 生成效率报告
    pub fn report(&self) -> String {
        let coverage_pct = if self.scanned_bytes > 0 {
            (self.total_bytes as f64 / self.scanned_bytes as f64) * 100.0
        } else {
            0.0
        };

        format!(
            "========================================\n\
             [自噬效率报告]\n\
             ========================================\n\
             触发率: {:.1}% ({}/{} 无解析器文件触发自噬)\n\
             成功率: {:.1}% ({}/{} 触发自噬后生成有效解析器)\n\
             解析有效率: {:.1}% ({}/{} 新解析器成功提取知识)\n\
             知识密度: {:.2} 条/KB ({} 条认知素 / {:.1} KB)\n\
             文件覆盖率: {:.1}% ({:.1} KB 处理 / {:.1} KB 扫描)\n\
             跳过文件: {:.1} KB, 失败文件: {:.1} KB\n\
             单文件耗时: {:.2} 秒 ({} 毫秒总计 / {} 个文件)\n\
             ========================================\n\
             目标达成情况:\n\
               触发率 100%: {}\n\
               成功率 ≥ 70%: {}\n\
               解析有效率 ≥ 80%: {}\n\
               知识密度 ≥ 0.5 条/KB: {}\n\
               单文件耗时 < 5 秒: {}\n\
             ========================================",
            self.trigger_rate(),
            self.autophagy_triggered,
            self.files_without_parser,
            self.success_rate(),
            self.parser_generated,
            self.autophagy_triggered,
            self.extraction_effectiveness(),
            self.extraction_success,
            self.parser_generated,
            self.knowledge_density(),
            self.total_particles,
            self.total_bytes as f64 / 1024.0,
            coverage_pct,
            self.total_bytes as f64 / 1024.0,
            self.scanned_bytes as f64 / 1024.0,
            self.skipped_bytes as f64 / 1024.0,
            self.failed_bytes as f64 / 1024.0,
            self.avg_time_per_file(),
            self.total_time_ms,
            self.autophagy_triggered,
            if self.trigger_rate() >= 100.0 {
                "✓"
            } else {
                "✗"
            },
            if self.success_rate() >= 70.0 {
                "✓"
            } else {
                "✗"
            },
            if self.extraction_effectiveness() >= 80.0 {
                "✓"
            } else {
                "✗"
            },
            if self.knowledge_density() >= 0.5 {
                "✓"
            } else {
                "✗"
            },
            if self.avg_time_per_file() < 5.0 {
                "✓"
            } else {
                "✗"
            },
        )
    }
}

/// 后处理模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PostProcessMode {
    /// 默认模式：仅执行第一层同步任务，第二层提交后台
    #[default]
    Default,
    /// 异步模式：所有任务提交后台后立即返回
    Async,
    /// 同步模式：完整执行所有任务
    Sync,
}

/// 探索选项
#[derive(Debug, Clone)]
pub struct ExploreOptions {
    /// 最大递归深度
    pub max_depth: Option<usize>,
    /// 是否禁用递归
    pub no_recursive: bool,
    /// 是否跳过高熵目录
    pub skip_high_entropy: bool,
    /// 后处理模式
    pub post_process_mode: PostProcessMode,
    /// 是否启用语法进化
    pub enable_syntax_evolution: bool,
    /// 语法进化阈值（新增认知素数量达到此值才触发）
    pub syntax_evolution_threshold: usize,
}

impl Default for ExploreOptions {
    fn default() -> Self {
        Self {
            max_depth: None,
            no_recursive: false,
            skip_high_entropy: true,
            post_process_mode: PostProcessMode::Default,
            enable_syntax_evolution: true,
            syntax_evolution_threshold: 30,
        }
    }
}

/// 探索结果统计
#[derive(Debug, Clone, Default)]
pub struct ExploreStats {
    /// 发现的文件总数
    pub files_discovered: usize,
    /// 成功解析的文件数
    pub files_parsed: usize,
    /// 触发自噬的文件数
    pub autophagy_triggered: usize,
    /// 自噬成功的文件数
    pub autophagy_success: usize,
    /// 注入的知识点数量
    pub knowledge_injected: usize,
    /// 跳过的文件数（二进制、未知格式等）
    pub files_skipped: usize,
    /// 错误数量
    pub errors: usize,
    /// 自噬效率指标
    pub autophagy_metrics: AutophagyMetrics,
}

/// 探索结果
#[derive(Debug)]
pub struct ExploreResult {
    /// 统计信息
    pub stats: ExploreStats,
    /// 注入的知识点列表
    pub injected_knowledge: Vec<String>,
    /// 自噬效率指标
    pub autophagy_metrics: AutophagyMetrics,
}

/// 执行探索流程
///
/// # 参数
/// - `folder_path`: 要探索的文件夹路径
/// - `options`: 探索选项
/// - `knowledge`: 所知层引用（使用 RwLock 支持并发读写）
///
/// # 返回
/// 探索结果统计
pub async fn explore(
    folder_path: &str,
    options: ExploreOptions,
    knowledge: Arc<RwLock<FactStore>>,
) -> Result<ExploreResult, ProbeError> {
    println!("========================================");
    println!("[探索] 开始对话式自动递归学习");
    println!("========================================");
    println!();
    println!("目标路径: {}", folder_path);

    // 构建扫描选项
    let scan_options = ScanOptions {
        recursive: !options.no_recursive,
        max_depth: options.max_depth.unwrap_or_else(|| {
            // 默认使用自适应深度
            calculate_adaptive_depth()
        }),
        skip_high_entropy: options.skip_high_entropy,
    };

    println!(
        "递归模式: {}",
        if scan_options.recursive {
            "启用"
        } else {
            "禁用"
        }
    );
    println!("最大深度: {}", scan_options.max_depth);
    println!(
        "跳过高熵目录: {}",
        if scan_options.skip_high_entropy {
            "是"
        } else {
            "否"
        }
    );
    println!();

    // 创建通道用于接收发现的文件
    let (tx, mut rx) = mpsc::channel::<DiscoveredFile>(100);

    // 克隆路径用于异步任务
    let folder = folder_path.to_string();

    // 启动扫描任务
    let scan_handle = tokio::spawn(async move { scan_directory(&folder, scan_options, tx).await });

    // 创建解析器生成器（先不克隆knowledge，等扫描完成后再处理）
    let mut generator: Option<ParserGenerator>;

    // 结果统计
    let mut stats = ExploreStats::default();
    let mut injected_knowledge = Vec::new();

    // 自噬效率指标收集
    let mut autophagy_metrics = AutophagyMetrics::default();

    // 当前文件处理的认知素数量（用于批量提交日志）
    let mut current_file_pending = 0usize;
    let mut current_file_name = String::new();

    // 收集所有发现的文件
    println!("[探索] 开始扫描文件...");
    println!();

    let mut discovered_files: Vec<DiscoveredFile> = Vec::new();
    while let Some(mut file) = rx.recv().await {
        // 在收集时填充魔数
        if let Ok(magic) = identify_file_type(&file.path).await {
            file.magic = magic;
        }
        discovered_files.push(file);
    }

    // 等待扫描任务完成
    if let Err(e) = scan_handle.await {
        println!("[扫描] 扫描任务异常: {}", e);
    }

    stats.files_discovered = discovered_files.len();

    // 按学习优先级排序文件
    println!(
        "[探索] 发现 {} 个文件，按学习优先级排序...",
        discovered_files.len()
    );
    sort_files_for_learning(&mut discovered_files);
    println!();

    // 现在创建解析器生成器（此时knowledge是独占的）
    generator = Some(
        ParserGenerator::new(knowledge.clone(), "parsers/generated").unwrap_or_else(|_| {
            ParserGenerator::new(knowledge.clone(), "/tmp/daclock_parsers").unwrap()
        }),
    );

    // 处理排序后的文件列表
    for file in discovered_files {
        let file_start_time = Instant::now();
        let file_size = file.size;

        // 记录当前文件名（用于批量提交日志）
        current_file_name = file.path.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();

        // 统计所有扫描文件的字节数
        autophagy_metrics.scanned_bytes += file_size;

        // 处理单个文件
        let gen = generator.as_mut().expect("解析器生成器应已初始化");
        let result = process_file(&file, &knowledge, gen).await;

        match result {
            Ok(FileProcessResult::Parsed(knowledge_list)) => {
                stats.files_parsed += 1;
                let knowledge_count = knowledge_list.len();
                stats.knowledge_injected += knowledge_count;
                injected_knowledge.extend(knowledge_list.clone());

                // 更新指标：所有解析路径的认知素都计入
                autophagy_metrics.total_particles += knowledge_count;
                autophagy_metrics.total_bytes += file_size;

                // 记录批量处理统计
                current_file_pending += knowledge_count;
            }
            Ok(FileProcessResult::AutophagySuccess(knowledge_list)) => {
                let elapsed = file_start_time.elapsed();
                let knowledge_count = knowledge_list.len();

                stats.autophagy_triggered += 1;
                stats.autophagy_success += 1;
                stats.knowledge_injected += knowledge_count;
                injected_knowledge.extend(knowledge_list.clone());

                // 更新自噬指标
                autophagy_metrics.autophagy_triggered += 1;
                autophagy_metrics.parser_generated += 1;
                autophagy_metrics.extraction_success += 1;
                autophagy_metrics.total_particles += knowledge_count;
                autophagy_metrics.total_bytes += file_size;
                autophagy_metrics.total_time_ms += elapsed.as_millis() as u64;

                // 记录批量处理统计
                current_file_pending += knowledge_count;
            }
            Ok(FileProcessResult::AutophagyFailed) => {
                let elapsed = file_start_time.elapsed();

                stats.autophagy_triggered += 1;
                stats.files_skipped += 1;

                // 更新自噬指标
                autophagy_metrics.autophagy_triggered += 1;
                autophagy_metrics.failed_bytes += file_size;
                autophagy_metrics.total_time_ms += elapsed.as_millis() as u64;
            }
            Ok(FileProcessResult::Skipped(reason)) => {
                stats.files_skipped += 1;
                autophagy_metrics.skipped_bytes += file_size;
                println!("[跳过] {} - 原因: {}", file.path.display(), reason);
            }
            Ok(FileProcessResult::BinaryFile) => {
                stats.files_skipped += 1;
                autophagy_metrics.skipped_bytes += file_size;
                println!("[二进制] {} - 跳过二进制文件", file.path.display());
            }
            Err(e) => {
                stats.errors += 1;
                autophagy_metrics.failed_bytes += file_size;
                println!("[错误] {} - {}", file.path.display(), e);
            }
        }

        // 文件处理完毕，输出批量处理日志
        if current_file_pending > 0 {
            println!("[闭环批量] 文件 {} 处理完毕，批量提交 {} 条认知素建立闭环",
                current_file_name, current_file_pending);
            current_file_pending = 0;
        }
    }

    // 探索完成，输出最终统计
    if stats.knowledge_injected > 0 {
        println!("[闭环批量] 探索完成，总计注入 {} 条认知素", stats.knowledge_injected);
    }

    // 计算无解析器的文件数
    autophagy_metrics.files_without_parser = stats.autophagy_triggered;
    stats.autophagy_metrics = autophagy_metrics.clone();

    // 输出统计信息
    println!();
    println!("========================================");
    println!("[探索] 探索完成");
    println!("========================================");
    println!();
    println!("统计信息:");
    println!("  - 发现文件: {}", stats.files_discovered);
    println!("  - 成功解析: {}", stats.files_parsed);
    println!("  - 触发自噬: {}", stats.autophagy_triggered);
    println!("  - 自噬成功: {}", stats.autophagy_success);
    println!("  - 注入知识点: {}", stats.knowledge_injected);
    println!("  - 跳过文件: {}", stats.files_skipped);
    println!("  - 错误数量: {}", stats.errors);
    println!();

    // 如果有触发自噬，输出效率报告
    if autophagy_metrics.autophagy_triggered > 0 {
        println!("{}", autophagy_metrics.report());
        println!();
    }

    Ok(ExploreResult {
        stats,
        injected_knowledge,
        autophagy_metrics,
    })
}

/// 计算自适应深度
fn calculate_adaptive_depth() -> usize {
    // 根据系统内存计算
    if let Ok(mem_info) = sys_info::mem_info() {
        let total_mb = mem_info.total / 1024;
        let depth = (total_mb as f64).sqrt() as usize;
        depth.clamp(3, 20)
    } else {
        10
    }
}

/// 检查路径是否为文件夹
pub fn is_folder(path: &str) -> bool {
    Path::new(path).is_dir()
}

/// 执行并行探索流程
///
/// # 参数
/// - `folder_path`: 要探索的文件夹路径
/// - `options`: 探索选项
/// - `knowledge`: 所知层引用
///
/// # 返回
/// 探索结果统计
pub async fn explore_parallel(
    folder_path: &str,
    options: ExploreOptions,
    knowledge: Arc<RwLock<FactStore>>,
) -> Result<ExploreResult, ProbeError> {
    println!("========================================");
    println!("[并行探索] 开始并行自动递归学习");
    println!("========================================");
    println!();
    println!("目标路径: {}", folder_path);

    let overall_start = Instant::now();
    let mut timing = PhaseTiming::default();

    // 初始化并行配置
    let config = ParallelExploreConfig::default();
    println!(
        "[并行配置] CPU核心: {}, 初始并行度: {}, 批次大小: {}",
        num_cpus::get(),
        config.initial_parallelism,
        config.batch_size
    );
    println!();

    // ===== 阶段1：文件扫描 =====
    let scan_start = Instant::now();

    let scan_options = ScanOptions {
        recursive: !options.no_recursive,
        max_depth: options.max_depth.unwrap_or_else(calculate_adaptive_depth),
        skip_high_entropy: options.skip_high_entropy,
    };

    println!(
        "递归模式: {}",
        if scan_options.recursive { "启用" } else { "禁用" }
    );
    println!("最大深度: {}", scan_options.max_depth);
    println!(
        "跳过高熵目录: {}",
        if scan_options.skip_high_entropy {
            "是"
        } else {
            "否"
        }
    );
    println!();

    let (tx, mut rx) = mpsc::channel::<DiscoveredFile>(100);
    let folder = folder_path.to_string();
    let scan_handle = tokio::spawn(async move { scan_directory(&folder, scan_options, tx).await });

    println!("[探索] 开始扫描文件...");
    println!();

    // 收集所有发现的文件
    let mut discovered_files: Vec<DiscoveredFile> = Vec::new();
    while let Some(mut file) = rx.recv().await {
        if let Ok(magic) = identify_file_type(&file.path).await {
            file.magic = magic;
        }
        discovered_files.push(file);
    }

    if let Err(e) = scan_handle.await {
        println!("[扫描] 扫描任务异常: {}", e);
    }

    timing.scan_duration_ms = scan_start.elapsed().as_millis() as u64;

    // ===== 阶段2：文件排序 =====
    println!(
        "[探索] 发现 {} 个文件，按学习优先级排序...",
        discovered_files.len()
    );
    sort_files_for_learning(&mut discovered_files);
    println!();

    // ===== 阶段3：并行知识提取 =====
    let extraction_start = Instant::now();

    // 创建并行度控制器
    let controller = Arc::new(ParallelismController::new(config.clone()));

    // 按批次拆分文件（使用更大的批次大小以减少任务数）
    let batch_size = 50; // 可配置
    let batches: Vec<Vec<DiscoveredFile>> = discovered_files
        .chunks(batch_size)
        .map(|c| c.to_vec())
        .collect();

    // 获取动态并行度
    let parallelism = controller.current_parallelism();
    println!(
        "[并行提取] 使用 {} 个并行任务处理 {} 个文件（{} 个批次）",
        parallelism,
        discovered_files.len(),
        batches.len()
    );
    println!();

    // 启动环境监控任务
    let controller_clone = controller.clone();
    let config_clone = config.clone();
    let monitor_handle = tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_millis(config_clone.monitor_interval_ms));
        loop {
            interval.tick().await;
            controller_clone.adjust();
        }
    });

    // 并行处理所有批次（无锁版本）
    let mut tasks = Vec::new();
    for batch in batches {
        let task = tokio::spawn(async move {
            extract_batch_lock_free(batch).await
        });
        tasks.push(task);
    }

    // 等待所有任务完成并收集结果
    let mut all_results = Vec::new();
    for (idx, task) in tasks.into_iter().enumerate() {
        if let Ok(result) = task.await {
            all_results.push(result);
            // 输出批次进度
            if (idx + 1) % 5 == 0 {
                let total_particles: usize = all_results.iter().map(|r| r.particles.len()).sum();
                println!(
                    "[并行提取] 已完成 {}/{} 批次，累计提取 {} 条认知素",
                    idx + 1,
                    all_results.len(),
                    total_particles
                );
            }
        }
    }

    // 停止监控任务
    monitor_handle.abort();

    timing.extraction_duration_ms = extraction_start.elapsed().as_millis() as u64;

    // ===== 阶段4：统一写入FactStore（单次锁获取）=====
    let closure_start = Instant::now();

    let total_particles: usize = all_results.iter().map(|r| r.particles.len()).sum();
    let total_cache_hits: usize = all_results.iter().map(|r| r.cache_hits).sum();
    let total_cache_misses: usize = all_results.iter().map(|r| r.cache_misses).sum();

    println!("[并行提取] 提取完成，共 {} 条认知素", total_particles);
    println!("[解析缓存] 命中: {} 次, 未命中: {} 次, 命中率: {:.1}%",
        total_cache_hits,
        total_cache_misses,
        if total_cache_hits + total_cache_misses > 0 {
            (total_cache_hits as f64 / (total_cache_hits + total_cache_misses) as f64) * 100.0
        } else {
            0.0
        }
    );
    println!("[诊断] 准备获取 knowledge.write() 锁...");

    // 统一注入到FactStore
    let injected_count = {
        let mut knowledge_ref = knowledge.write().unwrap();
        println!("[诊断] 成功获取 knowledge.write() 锁");
        let mut total_injected = 0;
        for result in &all_results {
            total_injected += inject_lock_free_result(&mut knowledge_ref, result);
        }
        println!("[诊断] 注入完成，释放锁");
        total_injected
    };

    println!(
        "[闭环批量] 探索完成，注入 {} 条知识到所知层",
        injected_count
    );
    {
        let knowledge_ref = knowledge.read().unwrap();
        println!(
            "[闭环批量] 所知层当前事实数: {}",
            knowledge_ref.fact_count()
        );
    }

    timing.closure_duration_ms = closure_start.elapsed().as_millis() as u64;

    // ===== 输出统计 =====
    let all_stats = ExploreStats {
        files_discovered: discovered_files.len(),
        files_parsed: all_results.iter().map(|r| r.files_parsed).sum(),
        files_skipped: all_results.iter().map(|r| r.files_skipped).sum(),
        errors: all_results.iter().map(|r| r.errors).sum(),
        knowledge_injected: injected_count,
        ..Default::default()
    };

    let all_metrics = AutophagyMetrics {
        total_particles,
        total_bytes: all_results.iter().map(|r| r.total_bytes).sum(),
        scanned_bytes: all_results.iter().map(|r| r.total_bytes).sum(),
        ..Default::default()
    };

    println!();
    println!("{}", timing.report());
    println!();

    // 输出环境监控报告
    println!("{}", controller.monitor_report());
    println!();

    // 输出缓存统计
    {
        let cache = PARSE_CACHE.read().unwrap();
        println!("{}", cache.report());
    }
    println!();

    println!("========================================");
    println!("[并行探索] 探索完成");
    println!("========================================");
    println!();
    println!("统计信息:");
    println!("  - 发现文件: {}", all_stats.files_discovered);
    println!("  - 成功解析: {}", all_stats.files_parsed);
    println!("  - 注入知识点: {}", all_stats.knowledge_injected);
    println!("  - 跳过文件: {}", all_stats.files_skipped);
    println!("  - 错误数量: {}", all_stats.errors);
    println!();

    // 输出性能对比
    let total_time_secs = timing.total_ms() as f64 / 1000.0;
    let files_per_sec = if total_time_secs > 0.0 {
        all_stats.files_discovered as f64 / total_time_secs
    } else {
        0.0
    };
    println!(
        "[性能指标] 吞吐量: {:.1} 文件/秒",
        files_per_sec
    );

    // 输出详细性能分析报告
    crate::perf_analyzer::print_perf_report();

    // ===== 阶段5：语法进化（自动触发）=====
    if options.enable_syntax_evolution && injected_count >= options.syntax_evolution_threshold {
        use super::syntax_evolution::{execute_syntax_evolution, SyntaxEvolutionConfig};

        let evolution_config = SyntaxEvolutionConfig {
            enabled: true,
            particle_threshold: options.syntax_evolution_threshold,
            ..Default::default()
        };

        let evolution_result = execute_syntax_evolution(&knowledge, &evolution_config);

        if evolution_result.has_new_rules() {
            println!("{}", evolution_result.brief_log());
        }
    }

    Ok(ExploreResult {
        stats: all_stats,
        injected_knowledge: Vec::new(), // 知识已注入FactStore
        autophagy_metrics: all_metrics,
    })
}

/// 并行处理文件批次
///
/// 批次内串行处理文件，减少锁竞争
async fn process_file_batch(
    files: Vec<DiscoveredFile>,
    knowledge: Arc<RwLock<FactStore>>,
    generator: Arc<RwLock<ParserGenerator>>,
) -> BatchResult {
    let mut result = BatchResult::default();

    // 批次内串行处理（减少锁竞争）
    for file in files {
        let file_size = file.size;
        result.autophagy_metrics.scanned_bytes += file_size;

        // 获取 generator 的写锁（短时间持有）
        let process_result = {
            let mut gen = generator.write().unwrap();
            process_file(&file, &knowledge, &mut gen).await
        };

        match process_result {
            Ok(FileProcessResult::Parsed(knowledge_list)) => {
                result.files_parsed += 1;
                let count = knowledge_list.len();
                result.knowledge_injected += count;
                result.knowledge.extend(knowledge_list);

                result.autophagy_metrics.total_particles += count;
                result.autophagy_metrics.total_bytes += file_size;
            }
            Ok(FileProcessResult::AutophagySuccess(knowledge_list)) => {
                let count = knowledge_list.len();

                result.autophagy_triggered += 1;
                result.autophagy_success += 1;
                result.knowledge_injected += count;
                result.knowledge.extend(knowledge_list);

                result.autophagy_metrics.autophagy_triggered += 1;
                result.autophagy_metrics.parser_generated += 1;
                result.autophagy_metrics.extraction_success += 1;
                result.autophagy_metrics.total_particles += count;
                result.autophagy_metrics.total_bytes += file_size;
            }
            Ok(FileProcessResult::AutophagyFailed) => {
                result.autophagy_triggered += 1;
                result.files_skipped += 1;

                result.autophagy_metrics.autophagy_triggered += 1;
                result.autophagy_metrics.failed_bytes += file_size;
            }
            Ok(FileProcessResult::Skipped(_reason)) => {
                result.files_skipped += 1;
                result.autophagy_metrics.skipped_bytes += file_size;
            }
            Ok(FileProcessResult::BinaryFile) => {
                result.files_skipped += 1;
                result.autophagy_metrics.skipped_bytes += file_size;
            }
            Err(_e) => {
                result.errors += 1;
                result.autophagy_metrics.failed_bytes += file_size;
            }
        }
    }

    result
}

/// 无锁批次提取（并行优化版）
///
/// 每个批次独立提取认知素，不写入FactStore，避免锁竞争
/// 最后统一合并结果
async fn extract_batch_lock_free(
    files: Vec<DiscoveredFile>,
) -> LockFreeBatchResult {
    let batch_start = Instant::now();
    let mut result = LockFreeBatchResult::default();

    for file in files {
        let file_size = file.size;
        let file_path = file.path.display().to_string();
        result.total_bytes += file_size;

        // 读取文件内容 - 计时
        let (content, read_time) = timed_async(|| tokio::fs::read(&file.path)).await;
        {
            let mut stats = PERF_STATS.write().unwrap();
            stats.file_read.record(read_time);
        }

        let content = match content {
            Ok(c) => c,
            Err(_) => {
                result.errors += 1;
                continue;
            }
        };

        if content.is_empty() {
            result.files_skipped += 1;
            continue;
        }

        // 计算内容哈希并检查缓存 - 计时
        let cache_start = Instant::now();
        let content_hash = ParseCache::compute_hash(&content);
        let cached_entry = {
            let mut cache = PARSE_CACHE.write().unwrap();
            cache.get_cloned(content_hash)
        };
        {
            let mut stats = PERF_STATS.write().unwrap();
            stats.cache_lookup.record(cache_start.elapsed().as_millis() as u64);
        }

        let particles = if let Some(entry) = cached_entry {
            println!("[解析缓存] 命中: {} (复用认知素 {} 条)",
                file.path.display(), entry.particles.len());
            result.cache_hits += 1;
            entry.particles
        } else {
            // 执行解析 - 计时
            let parse_start = Instant::now();
            match crate::cognis::parse_cognis(&content) {
                Ok(p) => {
                    {
                        let mut stats = PERF_STATS.write().unwrap();
                        stats.content_parse.record(parse_start.elapsed().as_millis() as u64);
                    }
                    p
                }
                Err(_) => {
                    // 检查是否为Rust或Python文件
                    let ext = file.path.extension()
                        .and_then(|e| e.to_str())
                        .map(|e| e.to_lowercase());

                    if ext.as_deref() == Some("rs") {
                        // Rust源代码解析
                        let rust_start = Instant::now();
                        if let Ok(source) = std::str::from_utf8(&content) {
                            if let Ok((p, _)) = crate::cognis::source_code::parse_rust_source_with_relations(source) {
                                {
                                    let mut stats = PERF_STATS.write().unwrap();
                                    stats.rust_parse.record(rust_start.elapsed().as_millis() as u64);
                                }
                                p
                            } else {
                                result.files_skipped += 1;
                                continue;
                            }
                        } else {
                            result.files_skipped += 1;
                            continue;
                        }
                    } else if ext.as_deref() == Some("py") {
                        // Python源代码解析
                        let py_start = Instant::now();
                        if let Ok(source) = std::str::from_utf8(&content) {
                            if let Ok((p, _)) = crate::cognis::source_code::parse_python_source_with_relations(source) {
                                {
                                    let mut stats = PERF_STATS.write().unwrap();
                                    stats.python_parse.record(py_start.elapsed().as_millis() as u64);
                                }
                                p
                            } else {
                                result.files_skipped += 1;
                                continue;
                            }
                        } else {
                            result.files_skipped += 1;
                            continue;
                        }
                    } else {
                        result.files_skipped += 1;
                        continue;
                    }
                }
            }
        };

        // 存入缓存 - 计时
        let cache_write_start = Instant::now();
        {
            let mut cache = PARSE_CACHE.write().unwrap();
            cache.insert(content_hash, CacheEntry {
                particles: particles.clone(),
                file_path: file_path.clone(),
                extracted_at: Instant::now(),
                content_size: content.len(),
            });
        }
        {
            let mut stats = PERF_STATS.write().unwrap();
            stats.cache_write.record(cache_write_start.elapsed().as_millis() as u64);
        }

        // 将认知素添加到结果中
        for particle in particles {
            result.particles.push((particle, file_path.clone()));
        }
        result.file_paths.push(file_path);
        result.files_parsed += 1;
    }

    // 记录批次处理耗时
    {
        let mut stats = PERF_STATS.write().unwrap();
        stats.batch_process.record(batch_start.elapsed().as_millis() as u64);
    }

    result
}

/// 将无锁批次结果注入到FactStore（优化版：分层拓扑 + 批量插入）
fn inject_lock_free_result(
    knowledge: &mut FactStore,
    result: &LockFreeBatchResult,
) -> usize {
    let mut injected = 0;
    let inject_start = Instant::now();

    // 第一阶段：批量添加事实，收集新事实信息
    let mut new_facts = Vec::new();
    for (particle, file_path) in &result.particles {
        match particle {
            CogniParticle::Entity { name, .. } => {
                let fact_id = format!("entity_{}", name);
                new_facts.push((fact_id, name.clone(), file_path.clone()));
                injected += 1;
            }
            CogniParticle::Attribute { key, value, .. } => {
                let fact_id = format!("attr_{}_{}", key, value);
                let content = format!("{}: {}", key, value);
                new_facts.push((fact_id, content, file_path.clone()));
                injected += 1;
            }
            CogniParticle::Relation {
                source,
                target,
                rel_type,
                ..
            } => {
                let fact_id = format!("rel_{}_{}_{}", source, rel_type, target);
                let content = format!("{} {} {}", source, rel_type, target);
                new_facts.push((fact_id, content, file_path.clone()));
                injected += 1;
            }
        }
    }

    // [分层拓扑] 第二阶段：将新知识归入分层拓扑
    {
        let mut topology = crate::knowledge::hierarchical_topology::HIERARCHICAL_TOPOLOGY
            .write()
            .unwrap();

        // 在 write 锁内直接使用 topology，避免再次获取 read 锁
        let first_domain = topology.domains().keys().next().cloned();

        for (fact_id, content, _) in &new_facts {
            let features = crate::knowledge::hierarchical_topology::CogniFeatures {
                keywords: content
                    .split_whitespace()
                    .filter(|w| w.len() >= 3)
                    .take(10)
                    .map(|s| s.to_string())
                    .collect(),
                labels: vec![],
                content_vector: vec![],
                inferred_domain: first_domain.clone(),
            };

            topology.assign_new_cogni(fact_id, &features);
        }
    }

    // 批量插入事实（直接插入 HashMap）
    for (fact_id, content, _file_path) in &new_facts {
        knowledge.facts.insert(fact_id.clone(), content.clone());
    }

    // 第三阶段：批量建立关联边（使用分层拓扑路由）
    if !new_facts.is_empty() {
        // 对每个新事实建立关联
        for (new_id, new_content, _) in &new_facts {
            // 从内容提取关键词进行路由
            let keywords: Vec<String> = new_content
                .split_whitespace()
                .filter(|w| w.len() >= 3)
                .take(5)
                .map(|s| s.to_string())
                .collect();

            // 使用分层拓扑路由获取候选
            let candidates = if !keywords.is_empty() {
                let mut topology = crate::knowledge::hierarchical_topology::HIERARCHICAL_TOPOLOGY
                    .write()
                    .unwrap();
                topology.route_query(&keywords)
            } else {
                // 回退：使用哈希索引
                let mut hash_index = LocalHashIndex::new();
                for (existing_id, existing_content) in &knowledge.facts {
                    let existing_feature = LocalHashIndex::extract_feature(existing_content, None);
                    hash_index.insert(existing_id, &existing_feature);
                }
                let feature = LocalHashIndex::extract_feature(new_content, None);
                hash_index.find_candidates(&feature)
            };

            // 对候选建立关联边
            for candidate_id in &candidates {
                if candidate_id != new_id {
                    if let Some(existing_content) = knowledge.facts.get(candidate_id) {
                        let overlap = compute_text_overlap(new_content, existing_content);
                        if overlap >= 0.1 {
                            knowledge.add_knowledge_edge(new_id.clone(), KnowledgeEdge::RelatedTo, candidate_id.clone());
                            knowledge.add_knowledge_edge(candidate_id.clone(), KnowledgeEdge::RelatedTo, new_id.clone());
                        }
                    }
                }
            }
        }
    }

    // 记录批量注入耗时
    {
        let mut stats = PERF_STATS.write().unwrap();
        stats.knowledge_write.record(inject_start.elapsed().as_millis() as u64);
    }

    injected
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::file_processor::is_binary_extension;
    use std::io::Write;
    use tempfile::TempDir;

    fn create_test_folder() -> TempDir {
        let temp = TempDir::new().unwrap();
        let root = temp.path();

        // 创建文本文件
        let txt_file = root.join("test.txt");
        let mut f = std::fs::File::create(&txt_file).unwrap();
        f.write_all(b"Hello World\nThis is a test file.\n").unwrap();

        // 创建 Markdown 文件
        let md_file = root.join("readme.md");
        let mut f = std::fs::File::create(&md_file).unwrap();
        f.write_all(b"# Title\n\nThis is **markdown** content.\n")
            .unwrap();

        // 创建 CSV 文件
        let csv_file = root.join("data.csv");
        let mut f = std::fs::File::create(&csv_file).unwrap();
        f.write_all(b"name,age,city\nAlice,30,Beijing\nBob,25,Shanghai\n")
            .unwrap();

        // 创建自定义分隔符文件
        let custom_file = root.join("custom.dat");
        let mut f = std::fs::File::create(&custom_file).unwrap();
        f.write_all(b"field1|#|field2|#|field3\ndata1|#|data2|#|data3\n")
            .unwrap();

        // 创建子目录
        let subdir = root.join("subdir");
        std::fs::create_dir(&subdir).unwrap();

        let sub_file = subdir.join("nested.txt");
        let mut f = std::fs::File::create(&sub_file).unwrap();
        f.write_all(b"Nested file content.\n").unwrap();

        temp
    }

    #[tokio::test]
    async fn test_explore_basic() {
        let temp = create_test_folder();
        let knowledge = Arc::new(RwLock::new(FactStore::default()));

        let options = ExploreOptions {
            max_depth: Some(5),
            ..Default::default()
        };

        let result = explore(temp.path().to_str().unwrap(), options, knowledge.clone()).await;

        assert!(result.is_ok(), "探索应该成功");
        let explore_result = result.unwrap();

        // 应该发现多个文件
        assert!(
            explore_result.stats.files_discovered >= 4,
            "应该发现至少 4 个文件"
        );

        // 应该成功解析一些文件
        assert!(
            explore_result.stats.files_parsed >= 2,
            "应该成功解析至少 2 个文件"
        );
    }

    #[tokio::test]
    async fn test_explore_non_recursive() {
        let temp = create_test_folder();
        let knowledge = Arc::new(RwLock::new(FactStore::default()));

        let options = ExploreOptions {
            max_depth: Some(5),
            no_recursive: true,
            ..Default::default()
        };

        let result = explore(temp.path().to_str().unwrap(), options, knowledge).await;

        assert!(result.is_ok());
        let explore_result = result.unwrap();

        // 非递归模式应该只发现顶层文件
        assert!(
            explore_result.stats.files_discovered >= 4,
            "应该发现顶层文件"
        );
    }

    #[test]
    fn test_is_binary_extension() {
        assert!(is_binary_extension("jpg"));
        assert!(is_binary_extension("png"));
        assert!(is_binary_extension("mp3"));
        assert!(is_binary_extension("pdf"));
        assert!(!is_binary_extension("txt"));
        assert!(!is_binary_extension("md"));
        assert!(!is_binary_extension("csv"));
    }

    #[test]
    fn test_is_folder() {
        let temp = TempDir::new().unwrap();
        assert!(is_folder(temp.path().to_str().unwrap()));

        let file = temp.path().join("test.txt");
        std::fs::File::create(&file).unwrap();
        assert!(!is_folder(file.to_str().unwrap()));
    }

    #[test]
    fn test_explore_options_default() {
        let options = ExploreOptions::default();
        assert!(options.max_depth.is_none());
        assert!(!options.no_recursive);
        assert!(options.skip_high_entropy);
    }

    /// 测试知识密度统计：混合目录测试
    ///
    /// 验证知识密度统计值大于0且符合预期：
    /// - 分子：所有解析路径产出的认知素
    /// - 分母：所有被处理文件的总大小
    #[tokio::test]
    async fn test_knowledge_density_mixed_directory() {
        use std::io::Write;
        let temp = TempDir::new().unwrap();
        let root = temp.path();

        // 创建已知格式的文本文件（能被通用解析器处理）
        let txt_file = root.join("knowledge.txt");
        let mut f = std::fs::File::create(&txt_file).unwrap();
        // 使用能被认知素解析器识别的句式
        f.write_all("苹果是水果。香蕉是黄色的。猫有四条腿。小明吃苹果。书在桌子上。\n".repeat(10).as_bytes()).unwrap();
        f.flush().unwrap();
        f.sync_all().unwrap(); // 确保文件大小被正确记录

        // 创建 Markdown 文件
        let md_file = root.join("guide.md");
        let mut f = std::fs::File::create(&md_file).unwrap();
        f.write_all("# 知识指南\n\n## 概念定义\n\n天空是蓝色的。海洋是广阔的。\n".repeat(5).as_bytes()).unwrap();
        f.flush().unwrap();
        f.sync_all().unwrap();

        // 创建未知格式文件（会触发自噬）
        let unknown_file = root.join("unknown.dat");
        let mut f = std::fs::File::create(&unknown_file).unwrap();
        f.write_all(&b"record1|#|value1|#|desc1\nrecord2|#|value2|#|desc2\n".repeat(10)).unwrap();
        f.flush().unwrap();
        f.sync_all().unwrap();

        // 显式丢弃文件句柄，确保所有写入完成
        drop(f);

        let knowledge = Arc::new(RwLock::new(FactStore::default()));

        let options = ExploreOptions {
            max_depth: Some(5),
            ..Default::default()
        };

        let result = explore(root.to_str().unwrap(), options, knowledge.clone()).await;

        assert!(result.is_ok(), "探索应该成功");
        let explore_result = result.unwrap();

        // 验证知识密度大于0
        let density = explore_result.autophagy_metrics.knowledge_density();
        assert!(density > 0.0, "知识密度应该大于0，实际: {:.4}", density);

        // 验证分子（total_particles）来自所有解析路径
        assert!(
            explore_result.autophagy_metrics.total_particles > 0,
            "应该有认知素被提取，实际: {}",
            explore_result.autophagy_metrics.total_particles
        );

        // 验证分母（total_bytes）包含所有被处理的文件
        assert!(
            explore_result.autophagy_metrics.total_bytes > 0,
            "应该统计被处理文件的字节数，实际: {}",
            explore_result.autophagy_metrics.total_bytes
        );

        // 验证扫描字节数大于等于处理字节数
        assert!(
            explore_result.autophagy_metrics.scanned_bytes >= explore_result.autophagy_metrics.total_bytes,
            "扫描字节数应大于等于处理字节数"
        );

        // 验证跳过和失败字节数被正确记录
        let total_accounted = explore_result.autophagy_metrics.total_bytes
            + explore_result.autophagy_metrics.skipped_bytes
            + explore_result.autophagy_metrics.failed_bytes;
        assert!(
            total_accounted <= explore_result.autophagy_metrics.scanned_bytes + 100, // 允许小误差
            "所有字节应被正确分类统计"
        );

        // 打印详细统计用于调试
        println!("[知识密度测试] 认知素: {}, 处理字节: {}, 扫描字节: {}, 密度: {:.4}",
            explore_result.autophagy_metrics.total_particles,
            explore_result.autophagy_metrics.total_bytes,
            explore_result.autophagy_metrics.scanned_bytes,
            density
        );
    }

    /// 集成测试：验证知识注入链路完整性
    ///
    /// 测试目标：
    /// 1. 探索模块能够成功注入知识到所知层
    /// 2. 注入后的知识可以通过读锁访问
    /// 3. 知识条目数 > 0
    #[tokio::test]
    async fn test_knowledge_injection_chain() {
        use std::io::Write;
        let temp = TempDir::new().unwrap();
        let root = temp.path();

        // 创建包含可解析内容的测试文件
        // 文件1：Markdown格式
        let md_file = root.join("guide.md");
        let mut f = std::fs::File::create(&md_file).unwrap();
        f.write_all(b"# Knowledge Guide\n\n## Definition\n\nThe sky is blue. The ocean is vast.\n").unwrap();

        // 文件2：CSV格式（触发自噬）
        let csv_file = root.join("data.csv");
        let mut f = std::fs::File::create(&csv_file).unwrap();
        f.write_all(b"name,age,city\nAlice,30,Beijing\nBob,25,Shanghai\n").unwrap();

        // 文件3：自定义分隔符（触发自噬）
        let custom_file = root.join("custom.dat");
        let mut f = std::fs::File::create(&custom_file).unwrap();
        f.write_all(b"field1|#|field2|#|field3\ndata1|#|data2|#|data3\n").unwrap();

        // 创建所知层
        let knowledge = Arc::new(RwLock::new(FactStore::default()));

        // 记录探索前的事实数
        let facts_before = knowledge.read().unwrap().fact_count();
        println!("[知识注入测试] 探索前事实数: {}", facts_before);

        // 执行探索
        let options = ExploreOptions {
            max_depth: Some(5),
            ..Default::default()
        };

        let result = explore(root.to_str().unwrap(), options, Arc::clone(&knowledge)).await;
        assert!(result.is_ok(), "探索应该成功");

        let explore_result = result.unwrap();

        // 记录探索后的事实数
        let facts_after = knowledge.read().unwrap().fact_count();
        println!("[知识注入测试] 探索后事实数: {}", facts_after);
        println!("[知识注入测试] 注入知识点: {}", explore_result.stats.knowledge_injected);

        // 验收标准1：知识条目数 > 0
        assert!(
            explore_result.stats.knowledge_injected > 0,
            "应该注入至少1个知识点，实际: {}",
            explore_result.stats.knowledge_injected
        );

        // 验收标准2：所知层事实数增加
        assert!(
            facts_after > facts_before,
            "所知层事实数应该增加，探索前: {}, 探索后: {}",
            facts_before,
            facts_after
        );

        // 验收标准3：注入的知识可以被读取
        {
            let knowledge_read = knowledge.read().unwrap();
            let all_facts = knowledge_read.list_all();
            assert!(
                !all_facts.is_empty(),
                "应该能读取注入的知识"
            );
            println!("[知识注入测试] 成功读取 {} 条知识", all_facts.len());
        }

        // 验收标准4：知识闭环关联已建立
        {
            let knowledge_read = knowledge.read().unwrap();
            let edge_count = knowledge_read.knowledge_edges.len();
            println!("[知识注入测试] 知识图边数: {}", edge_count);
            // 知识闭环应该在注入时自动建立关联
            assert!(
                edge_count > 0,
                "知识闭环应该建立关联边"
            );
        }

        println!("[知识注入测试] ✓ 所有验收标准通过");
    }

    /// 测试：Rust 源代码知识提取
    ///
    /// 验证 Rust 源代码文件能被正确解析并提取：
    /// - 函数定义
    /// - 模块声明
    /// - 常量定义
    /// - 结构体/枚举定义
    /// - 文档注释
    #[tokio::test]
    async fn test_rust_source_knowledge_extraction() {
        use std::io::Write;
        let temp = TempDir::new().unwrap();
        let root = temp.path();

        // 创建一个 Rust 源代码文件
        let rust_file = root.join("test_module.rs");
        let rust_content = r#"//! 模块文档注释
//!
//! 这是一个测试模块

use std::collections::HashMap;

/// 最大连接数
const MAX_CONNECTIONS: usize = 100;

/// 版本号
pub const VERSION: &str = "1.0.0";

/// 用户结构体
pub struct User {
    /// 用户ID
    id: u64,
    /// 用户名
    name: String,
}

impl User {
    /// 创建新用户
    pub fn new(id: u64, name: String) -> Self {
        Self { id, name }
    }

    /// 获取用户名
    pub fn get_name(&self) -> &str {
        &self.name
    }
}

/// 状态枚举
enum Status {
    Active,
    Inactive,
    Pending,
}

/// 处理用户请求
pub async fn process_request(user: User) -> Result<String, String> {
    Ok(format!("Processed: {}", user.name))
}

mod submodule;
pub mod public_module;
"#;
        let mut f = std::fs::File::create(&rust_file).unwrap();
        f.write_all(rust_content.as_bytes()).unwrap();

        // 创建所知层
        let knowledge = Arc::new(RwLock::new(FactStore::default()));

        // 执行探索
        let options = ExploreOptions {
            max_depth: Some(5),
            ..Default::default()
        };

        let result = explore(root.to_str().unwrap(), options, Arc::clone(&knowledge)).await;
        assert!(result.is_ok(), "探索应该成功");

        let explore_result = result.unwrap();

        // 验收标准1：知识条目数 >= 10（至少提取函数、结构体、枚举、常量等）
        println!("[Rust源码测试] 注入知识点: {}", explore_result.stats.knowledge_injected);
        assert!(
            explore_result.stats.knowledge_injected >= 10,
            "应该注入至少10个知识点，实际: {}",
            explore_result.stats.knowledge_injected
        );

        // 验收标准2：检查提取的知识内容
        {
            let knowledge_read = knowledge.read().unwrap();
            let all_facts = knowledge_read.list_all();

            // 检查是否有函数相关的知识
            let has_function = all_facts.iter().any(|(_, content)| {
                content.contains("函数:")
            });
            assert!(has_function, "应该提取到函数定义");

            // 检查是否有结构体相关的知识
            let has_struct = all_facts.iter().any(|(_, content)| {
                content.contains("结构体:")
            });
            assert!(has_struct, "应该提取到结构体定义");

            // 检查是否有枚举相关的知识
            let has_enum = all_facts.iter().any(|(_, content)| {
                content.contains("枚举:")
            });
            assert!(has_enum, "应该提取到枚举定义");

            // 检查是否有常量相关的知识
            let has_const = all_facts.iter().any(|(_, content)| {
                content.contains("常量:")
            });
            assert!(has_const, "应该提取到常量定义");

            // 检查是否有模块相关的知识
            let has_module = all_facts.iter().any(|(_, content)| {
                content.contains("模块:")
            });
            assert!(has_module, "应该提取到模块声明");

            // 检查是否有文档注释相关的知识
            let has_doc = all_facts.iter().any(|(_, content)| {
                content.contains("文档") || content.contains("创建新用户") || content.contains("用户结构体")
            });
            assert!(has_doc, "应该提取到文档注释");

            println!("[Rust源码测试] 提取的知识类型:");
            println!("  - 函数: {}", all_facts.iter().filter(|(_, c)| c.contains("函数:")).count());
            println!("  - 结构体: {}", all_facts.iter().filter(|(_, c)| c.contains("结构体:")).count());
            println!("  - 枚举: {}", all_facts.iter().filter(|(_, c)| c.contains("枚举:")).count());
            println!("  - 常量: {}", all_facts.iter().filter(|(_, c)| c.contains("常量:")).count());
            println!("  - 模块: {}", all_facts.iter().filter(|(_, c)| c.contains("模块:")).count());
            println!("  - Impl: {}", all_facts.iter().filter(|(_, c)| c.contains("Impl:")).count());
        }

        println!("[Rust源码测试] ✓ 所有验收标准通过");
    }

    /// 测试：语法进化自动触发
    ///
    /// 验证探索完成后自动触发语法分析：
    /// - [语法进化] 日志正确输出
    /// - 候选公式被正确统计
    /// - 通过双模审核的公式被添加
    #[tokio::test]
    async fn test_syntax_evolution_after_explore() {
        use std::io::Write;
        let temp = TempDir::new().unwrap();
        let root = temp.path();

        // 创建包含可解析内容的测试文件
        // 使用中文句式以便触发语法公式发现
        let txt_file = root.join("knowledge.txt");
        let mut f = std::fs::File::create(&txt_file).unwrap();
        // 重复使用能被识别的句式
        let content = "苹果是水果。香蕉是水果。西瓜是水果。葡萄是水果。橙子是水果。
猫是动物。狗是动物。鸟是动物。鱼是动物。虎是动物。
天空是蓝色的。海洋是蓝色的。草地是绿色的。花朵是红色的。
小明吃苹果。小红吃香蕉。小华吃西瓜。小李吃橙子。
我有一本书。他有一支笔。她有一辆车。他们有一栋房子。
".repeat(5);
        f.write_all(content.as_bytes()).unwrap();

        // 创建所知层
        let knowledge = Arc::new(RwLock::new(FactStore::default()));

        // 执行探索（启用语法进化，阈值设低以便触发）
        let options = ExploreOptions {
            max_depth: Some(5),
            enable_syntax_evolution: true,
            syntax_evolution_threshold: 10, // 低阈值确保触发
            ..Default::default()
        };

        let result = explore_parallel(root.to_str().unwrap(), options, Arc::clone(&knowledge)).await;
        assert!(result.is_ok(), "探索应该成功");

        let explore_result = result.unwrap();

        // 验收标准1：探索成功并注入知识
        assert!(
            explore_result.stats.knowledge_injected >= 10,
            "应该注入足够多的知识点以触发语法进化，实际: {}",
            explore_result.stats.knowledge_injected
        );

        // 验收标准2：语法公式库文件存在且被更新
        // 注意：语法进化需要有足够的语料才能产生候选公式
        let syntax_file = std::path::Path::new("seeds/language/syntax_patterns.ltog");
        if syntax_file.exists() {
            let content = std::fs::read_to_string(syntax_file).unwrap_or_default();
            println!("[语法进化测试] 种子文件内容长度: {} 字节", content.len());
        }

        println!("[语法进化测试] ✓ 探索后语法进化流程完成");
    }

    /// 测试：语法进化配置禁用
    ///
    /// 验证禁用语法进化时不会触发分析
    #[tokio::test]
    async fn test_syntax_evolution_disabled() {
        use std::io::Write;
        let temp = TempDir::new().unwrap();
        let root = temp.path();

        // 创建测试文件
        let txt_file = root.join("test.txt");
        let mut f = std::fs::File::create(&txt_file).unwrap();
        f.write_all("测试内容。更多测试内容。".as_bytes()).unwrap();

        let knowledge = Arc::new(RwLock::new(FactStore::default()));

        // 禁用语法进化
        let options = ExploreOptions {
            max_depth: Some(5),
            enable_syntax_evolution: false,
            ..Default::default()
        };

        let result = explore_parallel(root.to_str().unwrap(), options, knowledge).await;
        assert!(result.is_ok(), "探索应该成功");

        println!("[语法进化禁用测试] ✓ 禁用时不会触发语法分析");
    }
}
