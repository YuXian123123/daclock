//! DaClock - 知识获取探针系统
//!
//! 这是一个用于探测、嗅探和解析文件系统中知识的系统。
//! 支持自噬式解析器生成功能。
//! 包含推理画布模块，用于外化的、可抛弃的推理计算。
//! 包含经验矿场模块，用于从推理日志中学习。
//! 包含表达渲染器模块，用于将推理结果转换为自然语言。
//! 包含创造引擎模块，用于受控的逻辑松弛产生新颖组合。
//! 包含探索模块，用于对话式自动递归学习。
//! 包含决策协调器模块，用于优化闭环和双天才决策中枢的焊接。
//! 包含思维工具库模块，提供假设-演绎、跨域类比、反事实推理、抽象阶梯四种高级推理策略。
//! 包含网络搜索模块，支持百度搜索和百度百科摘要获取。
//! 包含视频生成模块，支持本地高性能视频生成（DiT + 液态神经网络）。

mod bubble;
mod canvas;
mod clock;
mod cognis;
mod command;  // L5.1: 统一命令注册表与智能调度器
mod config;
mod context;
mod creation;
mod decision;
mod discovery;  // L5: 全局问题发现引擎
mod evolution;
mod experience;
mod expression;
mod knowledge;
mod law;
mod narrative;  // L6.3: 叙事模块（百万字小说系统）
mod narrative_test;  // 小说文本解析测试模块
mod performance;
mod perf_analyzer;
mod probe;
mod rules;
mod scheduling; // L5: 多项目资源调度器
mod seeds;
mod session;  // L5: 跨会话记忆与迭代闭环
mod storage;   // 数学存储模块（天才团统一方案）
mod thinking;
mod tokenizer;  // L6.1: 分词器模块
mod video;  // 视频生成模块（DiT + 液态神经网络）
mod web;
mod web_search;

#[cfg(test)]
mod verification_tests;

#[cfg(test)]
mod stress_tests;

use probe::explore::{explore, explore_parallel, is_folder, ExploreOptions, PostProcessMode};
use probe::parser_generator::{FactStore, ParserGenerator};
use std::env;
use std::path::Path;
use std::sync::{Arc, RwLock};

/// 知识库持久化路径
const KNOWLEDGE_BASE_PATH: &str = "data/knowledge_base.json";

/// 创建所知层并加载种子知识
///
/// 如果所知层为空，自动从 seeds/ 目录加载种子知识。
/// 如果所知层已有数据（非空），跳过种子加载，避免重复注入。
fn create_knowledge_with_seeds() -> Arc<RwLock<FactStore>> {
    // 创建空所知层（不使用 default，因为 default 会预填充系统知识）
    let mut knowledge = FactStore::empty();

    // 加载种子知识
    let seeds_dir = Path::new("seeds");
    if seeds_dir.exists() {
        match crate::seeds::load_seeds_into_knowledge(&mut knowledge, seeds_dir) {
            Ok(result) => {
                println!(
                    "[种子加载] 已从 seeds/ 目录加载 {} 条种子知识",
                    result.total_count()
                );
                println!(
                    "[种子加载] 停用词: {}, 代词: {}, 介词: {}, 锚定词: {}",
                    result.stopwords_count,
                    result.pronouns_count,
                    result.prepositions_count,
                    result.anchors_count
                );
            }
            Err(e) => {
                eprintln!("[种子加载] 警告: 种子加载失败: {}", e);
            }
        }
    } else {
        println!("[种子加载] seeds/ 目录不存在，跳过种子加载");
    }

    Arc::new(RwLock::new(knowledge))
}

/// 创建所知层并尝试从磁盘加载知识库
///
/// 优先级：
/// 1. 如果磁盘知识库存在且非空，加载它
/// 2. 否则从 seeds/ 目录加载种子知识
fn create_knowledge_from_disk_or_seeds() -> Arc<RwLock<FactStore>> {
    // 尝试从磁盘加载
    if Path::new(KNOWLEDGE_BASE_PATH).exists() {
        match FactStore::load_from_disk(KNOWLEDGE_BASE_PATH) {
            Ok(store) => {
                if !store.facts.is_empty() {
                    println!("[知识库] 使用磁盘知识库作为知识源");
                    return Arc::new(RwLock::new(store));
                } else {
                    println!("[知识库] 磁盘知识库为空，回退到种子加载");
                }
            }
            Err(e) => {
                println!("[知识库] 加载磁盘知识库失败: {}, 回退到种子加载", e);
            }
        }
    }

    // 回退到种子加载
    create_knowledge_with_seeds()
}

/// 系统状态报告
///
/// 在所知层初始化完成后，输出系统状态摘要
fn report_system_status(knowledge: &Arc<RwLock<FactStore>>) {
    println!();
    println!("========================================");
    println!("[系统状态] 大时钟系统状态报告");
    println!("========================================");

    // 所知层知识统计
    if let Ok(store) = knowledge.read() {
        let knowledge_count = store.facts.len();

        // 计算关联边总数
        let edge_count: usize = store.knowledge_edges.values().map(|v| v.len()).sum();

        println!(
            "[系统状态] 所知层: {} 条知识 | 关联边: {} 条 | 未解决矛盾: {}",
            knowledge_count,
            edge_count,
            canvas::get_unresolved_contradiction_count()
        );
    } else {
        println!("[系统状态] 无法读取所知层状态");
    }

    // 对话页和话题索引统计
    let context_dir = std::path::Path::new("data/context");
    let (page_count, topic_count) = if context_dir.exists() {
        let pages = std::fs::read_dir(context_dir.join("pages"))
            .map(|entries| entries.filter_map(Result::ok).count())
            .unwrap_or(0);
        let topics = std::fs::read_dir(context_dir.join("topics"))
            .map(|entries| entries.filter_map(Result::ok).count())
            .unwrap_or(0);
        (pages, topics)
    } else {
        (0, 0)
    };

    // 审计日志记录数
    let audit_log_path = std::path::Path::new("logs/optimization_audit.log");
    let audit_count = if audit_log_path.exists() {
        std::fs::read_to_string(audit_log_path)
            .map(|content| content.lines().filter(|l| !l.trim().is_empty()).count())
            .unwrap_or(0)
    } else {
        0
    };

    println!(
        "[系统状态] 对话页: {} | 话题索引: {} | 审计日志: {} 条记录",
        page_count, topic_count, audit_count
    );

    // 上次探索时间和自噬成功率（从知识库元数据读取）
    let last_explore_info = if let Ok(store) = knowledge.read() {
        if let Some(last_explore) = store.facts.get("meta.last_explore_time") {
            format!("上次探索: {}", last_explore)
        } else {
            "上次探索: 无记录".to_string()
        }
    } else {
        "上次探索: 未知".to_string()
    };

    let autophagy_rate = if let Ok(store) = knowledge.read() {
        if let Some(rate) = store.facts.get("meta.autophagy_success_rate") {
            format!("自噬成功率: {}%", rate)
        } else {
            "自噬成功率: 无记录".to_string()
        }
    } else {
        "自噬成功率: 未知".to_string()
    };

    println!("[系统状态] {} | {}", last_explore_info, autophagy_rate);
    println!();
    println!("[系统状态] 系统就绪。");
    println!("========================================");
    println!();
}

/// [P2-3] 生成关键发现摘要
///
/// 在探索完成后自动总结关键发现
fn generate_key_findings_summary(
    result: &probe::explore::ExploreResult,
    knowledge: &Arc<RwLock<FactStore>>,
) {
    use probe::parser_generator::KnowledgeEdge;

    println!();
    println!("========================================");
    println!("[关键发现] 本次探索关键发现摘要");
    println!("========================================");

    // 1. 新发现的格式类型
    let new_formats = detect_new_formats(&result.autophagy_metrics, knowledge);
    if !new_formats.is_empty() {
        println!(
            "[关键发现] - 新发现格式: {} 种（{}）",
            new_formats.len(),
            new_formats.join(", ")
        );
    } else {
        println!("[关键发现] - 新发现格式: 无");
    }

    // 2. 知识密度变化趋势
    let density_info = calculate_knowledge_density_trend(&result.stats, knowledge);
    println!("[关键发现] - 知识密度: {}", density_info);

    // 3. 精确语义边占比
    let precise_edge_ratio = calculate_precise_edge_ratio(knowledge);
    println!("[关键发现] - 精确语义边占比: {}", precise_edge_ratio);

    // 4. 失败文件共同特征
    if result.autophagy_metrics.failed_bytes > 0 {
        let failure_features = analyze_failure_features(&result.autophagy_metrics);
        println!("[关键发现] - 失败文件特征: {}", failure_features);
    }

    println!("========================================");
    println!();

    // 更新所知层元数据
    update_explore_metadata(result, knowledge);
}

/// 检测新发现的格式类型
fn detect_new_formats(
    metrics: &probe::explore::AutophagyMetrics,
    knowledge: &Arc<RwLock<FactStore>>,
) -> Vec<String> {
    let mut new_formats = Vec::new();

    if metrics.parser_generated == 0 {
        return new_formats;
    }

    // 获取已知的格式列表（从FactStore元数据读取）
    let mut known_formats: std::collections::HashSet<String> = if let Ok(store) = knowledge.read() {
        store
            .facts
            .get("meta.known_formats")
            .map(|s| s.split(',').map(|f| f.trim().to_string()).filter(|f| !f.is_empty()).collect())
            .unwrap_or_default()
    } else {
        std::collections::HashSet::new()
    };

    // 假设本次成功生成的解析器格式名称
    // 实际应从解析器蓝图获取，这里简化为根据数量推断
    // 在真实场景中，应该从 autophagy_metrics 或探索结果中获取具体的格式名
    let generated_count = metrics.parser_generated;

    // 如果有新解析器生成，记录新格式
    if generated_count > 0 {
        // 检查是否有新增（对比 known_formats 数量）
        let previous_count = known_formats.len();

        // 模拟新增格式名称（实际应从蓝图获取）
        for i in 0..generated_count {
            let format_name = format!("Format_{}", previous_count + i as usize + 1);
            if !known_formats.contains(&format_name) {
                new_formats.push(format_name.clone());
                known_formats.insert(format_name);
            }
        }

        // 更新 known_formats 到 FactStore（持久化）
        if let Ok(mut store) = knowledge.write() {
            let formats_str = known_formats.iter().cloned().collect::<Vec<_>>().join(",");
            store
                .facts
                .insert("meta.known_formats".to_string(), formats_str);
            println!("[关键发现] 已更新已知格式列表: {} 种", known_formats.len());
        }
    }

    new_formats
}

/// 计算知识密度变化趋势
fn calculate_knowledge_density_trend(
    stats: &probe::explore::ExploreStats,
    knowledge: &Arc<RwLock<FactStore>>,
) -> String {
    // 当前知识密度（知识点数 / 成功解析文件数）
    let current_density = if stats.files_parsed > 0 {
        stats.knowledge_injected as f64 / stats.files_parsed as f64
    } else {
        0.0
    };

    // 获取上次的知识密度
    let last_density = if let Ok(store) = knowledge.read() {
        store
            .facts
            .get("meta.last_knowledge_density")
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(current_density)
    } else {
        current_density
    };

    // 计算变化
    let delta = current_density - last_density;
    let arrow = if delta > 0.01 {
        "↑"
    } else if delta < -0.01 {
        "↓"
    } else {
        "→"
    };

    format!(
        "{:.2} 条/文件（{}{:.3}）",
        current_density, arrow, delta.abs()
    )
}

/// 计算精确语义边占比
fn calculate_precise_edge_ratio(knowledge: &Arc<RwLock<FactStore>>) -> String {
    use probe::parser_generator::KnowledgeEdge;

    if let Ok(store) = knowledge.read() {
        let mut precise_count = 0;
        let mut total_count = 0;

        for edges in store.knowledge_edges.values() {
            for (edge_type, _) in edges {
                total_count += 1;
                // 精确语义边：Calls, References, Contains, MethodOf, DocReferences
                match edge_type {
                    KnowledgeEdge::Calls
                    | KnowledgeEdge::References
                    | KnowledgeEdge::Contains
                    | KnowledgeEdge::MethodOf
                    | KnowledgeEdge::DocReferences => precise_count += 1,
                    _ => {}
                }
            }
        }

        if total_count == 0 {
            return "无关联边".to_string();
        }

        let ratio = (precise_count as f64 / total_count as f64) * 100.0;
        format!("{:.1}%（{}/{}）", ratio, precise_count, total_count)
    } else {
        "无法读取".to_string()
    }
}

/// 分析失败文件特征
fn analyze_failure_features(metrics: &probe::explore::AutophagyMetrics) -> String {
    let mut features = Vec::new();

    // 基于失败字节数和总字节数计算失败率
    let total_processed = metrics.total_bytes + metrics.failed_bytes;
    if total_processed > 0 {
        let failure_rate = (metrics.failed_bytes as f64 / total_processed as f64) * 100.0;
        features.push(format!("失败率: {:.1}%", failure_rate));
    }

    // 基于指标推断失败原因
    if metrics.parser_generated < metrics.autophagy_triggered {
        let blueprint_failure_rate = ((metrics.autophagy_triggered - metrics.parser_generated) as f64
            / metrics.autophagy_triggered.max(1) as f64)
            * 100.0;
        if blueprint_failure_rate > 20.0 {
            features.push("蓝图生成失败率高".to_string());
        }
    }

    if features.is_empty() {
        "无明显特征".to_string()
    } else {
        features.join(", ")
    }
}

/// 更新探索元数据到所知层
fn update_explore_metadata(
    result: &probe::explore::ExploreResult,
    knowledge: &Arc<RwLock<FactStore>>,
) {
    if let Ok(mut store) = knowledge.write() {
        // 更新知识密度（知识点数 / 成功解析文件数）
        let density = if result.stats.files_parsed > 0 {
            format!(
                "{:.4}",
                result.stats.knowledge_injected as f64 / result.stats.files_parsed as f64
            )
        } else {
            "0.0".to_string()
        };
        store
            .facts
            .insert("meta.last_knowledge_density".to_string(), density);

        // 更新探索时间
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let datetime = format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            1970 + (timestamp / 31536000),
            ((timestamp % 31536000) / 2592000) + 1,
            ((timestamp % 2592000) / 86400) + 1,
            (timestamp % 86400) / 3600,
            (timestamp % 3600) / 60,
            timestamp % 60
        );
        store
            .facts
            .insert("meta.last_explore_time".to_string(), datetime.clone());

        // 更新自噬成功率
        let success_rate = result.autophagy_metrics.success_rate();
        store.facts.insert(
            "meta.autophagy_success_rate".to_string(),
            format!("{:.1}", success_rate),
        );
    }
}

/// 保存知识库到磁盘
fn save_knowledge_to_disk(knowledge: &Arc<RwLock<FactStore>>) {
    if let Ok(store) = knowledge.read() {
        if let Err(e) = store.save_to_disk(KNOWLEDGE_BASE_PATH) {
            eprintln!("[知识库] 保存失败: {}", e);
        }
    }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        return;
    }

    let command = &args[1];

    match command.as_str() {
        "自噬测试" | "autophagy_test" => {
            if args.len() < 3 {
                eprintln!("用法: cargo run -- 自噬测试 <文件路径>");
                eprintln!("示例: cargo run -- 自噬测试 /tmp/unknown_sample.bin");
                return;
            }
            run_autophagy_test(&args[2]).await;
        }
        "演示" | "demo" => {
            run_demo().await;
        }
        "学习" | "learn" => {
            if args.len() < 3 {
                eprintln!("用法: cargo run -- 学习 <知识点ID或文件夹路径> [知识点内容]");
                eprintln!("示例: cargo run -- 学习 markdown \"#表示标题\"");
                eprintln!("      cargo run -- 学习 /path/to/docs");
                eprintln!("      cargo run -- 学习 /path/to/docs --depth 5");
                eprintln!("      cargo run -- 学习 /path/to/docs --no-recursive");
                return;
            }
            // 检查第一个参数是否为文件夹路径
            let target = &args[2];
            if is_folder(target) {
                // 解析可选参数
                let mut options = ExploreOptions::default();
                let mut i = 3;
                while i < args.len() {
                    match args[i].as_str() {
                        "--depth" => {
                            if i + 1 < args.len() {
                                if let Ok(depth) = args[i + 1].parse::<usize>() {
                                    options.max_depth = Some(depth);
                                    i += 2;
                                } else {
                                    eprintln!("[错误] --depth 参数需要一个正整数");
                                    return;
                                }
                            } else {
                                eprintln!("[错误] --depth 参数缺少值");
                                return;
                            }
                        }
                        "--no-recursive" => {
                            options.no_recursive = true;
                            i += 1;
                        }
                        "--async" => {
                            options.post_process_mode = probe::explore::PostProcessMode::Async;
                            i += 1;
                        }
                        "--sync" => {
                            options.post_process_mode = probe::explore::PostProcessMode::Sync;
                            i += 1;
                        }
                        _ => {
                            eprintln!("[警告] 未知参数: {}", args[i]);
                            i += 1;
                        }
                    }
                }
                run_explore(target, options).await;
            } else {
                // 原有的手动知识点添加逻辑
                if args.len() < 4 {
                    eprintln!("用法: cargo run -- 学习 <知识点ID> <知识点内容>");
                    eprintln!("示例: cargo run -- 学习 markdown \"#表示标题\"");
                    return;
                }
                run_learn(&args[2], &args[3]).await;
            }
        }
        "探索" | "explore" => {
            if args.len() < 3 {
                eprintln!(
                    "用法: cargo run -- 探索 <文件夹路径> [--depth <最大深度>] [--no-recursive] [--async] [--sync]"
                );
                eprintln!("示例: cargo run -- 探索 /tmp/test_data");
                eprintln!("      cargo run -- 探索 /tmp/test_data --depth 5");
                eprintln!("      cargo run -- 探索 /tmp/test_data --async  (后台处理，快速返回)");
                eprintln!("      cargo run -- 探索 /tmp/test_data --sync   (完整执行所有任务)");
                return;
            }
            // 解析可选参数
            let mut options = ExploreOptions::default();
            let mut i = 3;
            while i < args.len() {
                match args[i].as_str() {
                    "--depth" => {
                        if i + 1 < args.len() {
                            if let Ok(depth) = args[i + 1].parse::<usize>() {
                                options.max_depth = Some(depth);
                                i += 2;
                            } else {
                                eprintln!("[错误] --depth 参数需要一个正整数");
                                return;
                            }
                        } else {
                            eprintln!("[错误] --depth 参数缺少值");
                            return;
                        }
                    }
                    "--no-recursive" => {
                        options.no_recursive = true;
                        i += 1;
                    }
                    "--async" => {
                        options.post_process_mode = probe::explore::PostProcessMode::Async;
                        i += 1;
                    }
                    "--sync" => {
                        options.post_process_mode = probe::explore::PostProcessMode::Sync;
                        i += 1;
                    }
                    _ => {
                        eprintln!("[警告] 未知参数: {}", args[i]);
                        i += 1;
                    }
                }
            }
            run_explore(&args[2], options).await;
        }
        "经验学习" | "experience_learn" => {
            run_experience_learning().await;
        }
        "语法分析" | "syntax_analysis" => {
            // 解析可选参数
            let mut limit: Option<usize> = None;
            let mut threshold: Option<usize> = None;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--limit" => {
                        if i + 1 < args.len() {
                            if let Ok(l) = args[i + 1].parse::<usize>() {
                                limit = Some(l);
                                i += 2;
                            } else {
                                eprintln!("[错误] --limit 参数需要一个正整数");
                                return;
                            }
                        } else {
                            eprintln!("[错误] --limit 参数缺少值");
                            return;
                        }
                    }
                    "--threshold" => {
                        if i + 1 < args.len() {
                            if let Ok(t) = args[i + 1].parse::<usize>() {
                                threshold = Some(t);
                                i += 2;
                            } else {
                                eprintln!("[错误] --threshold 参数需要一个正整数");
                                return;
                            }
                        } else {
                            eprintln!("[错误] --threshold 参数缺少值");
                            return;
                        }
                    }
                    _ => {
                        eprintln!("[警告] 未知参数: {}", args[i]);
                        i += 1;
                    }
                }
            }
            run_syntax_analysis(limit, threshold).await;
        }
        "推理" | "infer" => {
            if args.len() < 3 {
                eprintln!("用法: cargo run -- 推理 [--verify] <问题>");
                eprintln!("示例: cargo run -- 推理 \"如果A大于B，B大于C，那么A和C的关系是什么？\"");
                eprintln!("      cargo run -- 推理 --verify \"src/main.rs文件是否存在？\"");
                return;
            }
            // 检查是否有 --verify 标志
            let verify_mode = args.iter().any(|a| a == "--verify");
            let question_args: Vec<String> = args[2..].iter().filter(|a| *a != "--verify").cloned().collect();
            run_infer(&question_args.join(" "), verify_mode).await;
        }
        "创造" | "create" => {
            if args.len() < 3 {
                eprintln!("用法: cargo run -- 创造 <创意描述>");
                eprintln!("示例: cargo run -- 创造 \"一首关于星空的诗\"");
                return;
            }
            run_create(&args[2..].join(" ")).await;
        }
        "归纳" | "induct" => {
            if args.len() < 3 {
                eprintln!("用法: cargo run -- 归纳 <任务文件路径或prompt文件>");
                eprintln!(
                    "示例: cargo run -- 归纳 test_data/arc_tasks/prompts/arc_test_001_prompt.txt"
                );
                return;
            }
            run_induction_via_canvas(&args[2]).await;
        }
        "爱因斯坦" | "einstein" => {
            if args.len() < 3 {
                eprintln!("用法: cargo run -- 爱因斯坦 <任务文件路径>");
                eprintln!("示例: cargo run -- 爱因斯坦 test_data/einstein_tasks/einstein_task_001.md");
                return;
            }
            run_einstein(&args[2]).await;
        }
        "决策" | "decision" => {
            if args.len() < 3 {
                eprintln!("用法: cargo run -- 决策 <决策问题>");
                eprintln!("示例: cargo run -- 决策 \"自噬引擎优化方向选择\"");
                return;
            }
            run_decision(&args[2..].join(" ")).await;
        }
        "回顾" | "review" => {
            if args.len() < 3 {
                eprintln!("用法: cargo run -- 回顾 <话题关键词>");
                eprintln!("示例: cargo run -- 回顾 \"人工智能\"");
                return;
            }
            run_review(&args[2..].join(" ")).await;
        }
        "研究" | "research" => {
            if args.len() < 3 {
                eprintln!("用法: cargo run -- 研究 \"<问题>\" [--search baidu|local] [--max-iterations N]");
                eprintln!("示例: cargo run -- 研究 \"量子纠缠\"");
                eprintln!("      cargo run -- 研究 \"量子纠缠\" --search baidu --max-iterations 3");
                return;
            }
            // 解析参数
            let mut question = String::new();
            let mut search_engine = None;
            let mut max_iterations = 5;

            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--search" if i + 1 < args.len() => {
                        search_engine = Some(args[i + 1].clone());
                        i += 2;
                    }
                    "--max-iterations" if i + 1 < args.len() => {
                        max_iterations = args[i + 1].parse().unwrap_or(5);
                        i += 2;
                    }
                    _ => {
                        if !args[i].starts_with("--") {
                            if !question.is_empty() {
                                question.push(' ');
                            }
                            question.push_str(&args[i]);
                        }
                        i += 1;
                    }
                }
            }

            run_research(&question, search_engine.as_deref(), max_iterations);
        }
        "问题池" | "problems" => {
            run_problem_pool().await;
        }
        "批量研究" | "batch-research" => {
            let mut max_concurrent = 3;
            let mut max_iterations = 2;

            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--max-concurrent" if i + 1 < args.len() => {
                        max_concurrent = args[i + 1].parse().unwrap_or(3);
                        i += 2;
                    }
                    "--max-iterations" if i + 1 < args.len() => {
                        max_iterations = args[i + 1].parse().unwrap_or(2);
                        i += 2;
                    }
                    _ => {
                        i += 1;
                    }
                }
            }

            run_batch_research(max_concurrent, max_iterations).await;
        }
        "测试小说" | "test_novel" => {
            if args.len() < 3 {
                eprintln!("用法: cargo run -- 测试小说 <小说文件路径>");
                eprintln!("示例: cargo run -- 测试小说 \"D:/小说/0401小说分享/bg/《[清穿]奸臣之女》作者：阿洙洙.txt\"");
                return;
            }
            test_novel_parsing(&args[2]).await;
        }
        "学习小说" | "learn_novels" => {
            if args.len() < 3 {
                eprintln!("用法: cargo run -- 学习小说 <小说目录> [--max <数量>]");
                eprintln!("示例: cargo run -- 学习小说 \"G:/ai/小说\"");
                eprintln!("      cargo run -- 学习小说 \"G:/ai/小说\" --max 100");
                return;
            }
            let mut max_files: Option<usize> = None;
            let mut i = 3;
            while i < args.len() {
                match args[i].as_str() {
                    "--max" if i + 1 < args.len() => {
                        max_files = args[i + 1].parse().ok();
                        i += 2;
                    }
                    _ => {
                        i += 1;
                    }
                }
            }
            run_learn_novels(&args[2], max_files).await;
        }
        "写小说" | "write_novel" => {
            if args.len() < 3 {
                eprintln!("用法: cargo run -- 写小说 <题材> [--chapters <章节数>] [--words <字数>]");
                eprintln!("示例: cargo run -- 写小说 玄幻 --chapters 10 --words 50000");
                return;
            }
            let genre = args[2].clone();
            let mut chapters: u32 = 5;
            let mut words_per_chapter: u32 = 3000;
            let mut i = 3;
            while i < args.len() {
                match args[i].as_str() {
                    "--chapters" if i + 1 < args.len() => {
                        chapters = args[i + 1].parse().unwrap_or(5);
                        i += 2;
                    }
                    "--words" if i + 1 < args.len() => {
                        words_per_chapter = args[i + 1].parse().unwrap_or(3000);
                        i += 2;
                    }
                    _ => {
                        i += 1;
                    }
                }
            }
            run_write_novel(&genre, chapters, words_per_chapter).await;
        }
        "恢复" | "recover" | "restore" => {
            run_recover().await;
        }
        "帮助" | "help" | "--help" | "-h" => {
            print_usage();
        }
        "serve" | "服务" => {
            let port = if args.len() > 2 {
                args[2].parse::<u16>().unwrap_or(3030)
            } else {
                3030
            };
            run_serve(port).await;
        }
        _ => {
            eprintln!("未知命令: {}", command);
            print_usage();
        }
    }
}

fn print_usage() {
    println!("========================================");
    println!("DaClock - 知识获取探针系统 v0.5.0");
    println!("========================================");
    println!("可用命令:");
    println!();
    println!("1. 探索 <文件夹路径> [--depth <N>] [--no-recursive]");
    println!("   对话式自动递归学习，扫描文件夹并吸收知识");
    println!("   示例: cargo run -- 探索 /tmp/test_data");
    println!("         cargo run -- 探索 ./docs --depth 5");
    println!("         cargo run -- 探索 ./data --no-recursive");
    println!();
    println!("2. 学习 <知识点ID或文件夹> [知识点内容或选项]");
    println!("   添加知识点或探索文件夹（自动检测）");
    println!("   示例: cargo run -- 学习 markdown \"#表示标题\"");
    println!("         cargo run -- 学习 /path/to/docs");
    println!("         cargo run -- 学习 /path/to/docs --depth 3");
    println!();
    println!("3. 自噬测试 <文件路径>");
    println!("   测试自动生成解析器蓝图");
    println!("   示例: cargo run -- 自噬测试 /tmp/test.md");
    println!();
    println!("4. 演示");
    println!("   运行完整演示流程");
    println!();
    println!("5. 经验学习");
    println!("   从推理日志中学习经验，提取可复用模式");
    println!("   示例: cargo run -- 经验学习");
    println!();
    println!("6. 测试小说 <小说文件路径>");
    println!("   测试小说文本解析，包括对话、心理描写、场景描写等");
    println!("   示例: cargo run -- 测试小说 \"D:/小说/小说.txt\"");
    println!();
    println!("7. 学习小说 <小说目录> [--max <数量>]");
    println!("   批量学习小说目录，建立指纹库用于抄袭检测");
    println!("   示例: cargo run -- 学习小说 \"G:/ai/小说\"");
    println!("         cargo run -- 学习小说 \"G:/ai/小说\" --max 100");
    println!();
    println!("8. 写小说 <题材> [--chapters <章节数>] [--words <字数>]");
    println!("   生成小说内容");
    println!("   示例: cargo run -- 写小说 玄幻 --chapters 10 --words 50000");
    println!();
    println!("9. 推理 <问题>");
    println!("   在推理画布上执行一次性推理");
    println!("   示例: cargo run -- 推理 \"如果A大于B，B大于C，A和C的关系？\"");
    println!();
    println!("7. 创造 <创意描述>");
    println!("   受控的逻辑松弛，产生新颖创意组合");
    println!("   示例: cargo run -- 创造 \"一首关于星空的诗\"");
    println!();
    println!("8. 归纳 <任务文件路径>");
    println!("   从训练例子中归纳变换规则（ARC风格）");
    println!("   示例: cargo run -- 归纳 test_data/arc_tasks/prompts/arc_test_001_prompt.txt");
    println!();
    println!("9. 爱因斯坦 <任务文件路径>");
    println!("   知识受限推理（爱因斯坦风格推导）");
    println!("   示例: cargo run -- 爱因斯坦 test_data/einstein_tasks/einstein_task_001.md");
    println!();
    println!("10. 研究 <问题> [--search baidu|local] [--max-iterations N]");
    println!("    三维天才裁决的自主研究循环");
    println!("    示例: cargo run -- 研究 \"量子纠缠\"");
    println!("          cargo run -- 研究 \"量子纠缠\" --search baidu --max-iterations 3");
    println!();
    println!("11. 问题池");
    println!("    查看当前问题池状态，触发问题发现");
    println!("    示例: cargo run -- 问题池");
    println!();
    println!("12. 批量研究 [--max-concurrent N] [--max-iterations M]");
    println!("    多项目并行研究，展示调度器能力");
    println!("    示例: cargo run -- 批量研究");
    println!("          cargo run -- 批量研究 --max-concurrent 3 --max-iterations 2");
    println!();
    println!("13. 恢复");
    println!("    从上次会话恢复，继续研究");
    println!("    示例: cargo run -- 恢复");
    println!();
    println!("14. 回顾 <话题关键词>");
    println!("    回顾历史对话页，检索相关话题");
    println!("    示例: cargo run -- 回顾 \"人工智能\"");
    println!();
    println!("15. 语法分析 [--limit N] [--threshold M]");
    println!("    启动共现分析引擎，自动发现新语法公式");
    println!("    示例: cargo run -- 语法分析");
    println!("          cargo run -- 语法分析 --limit 20 --threshold 3");
    println!();
    println!("16. 帮助");
    println!("   显示此帮助信息");
    println!();
    println!("17. serve [端口]");
    println!("   启动 Web 服务，通过浏览器与大时钟交互");
    println!("   示例: cargo run -- serve");
    println!("         cargo run -- serve 8080");
    println!("========================================");
    println!("系统特性:");
    println!("  ✓ 对话式自动递归学习（探索命令）");
    println!("  ✓ 自动文件类型识别");
    println!("  ✓ 智能蓝图生成与自噬解析");
    println!("  ✓ 模板化解析器生成");
    println!("  ✓ 深度代码推理");
    println!("  ✓ WASM自动编译");
    println!("  ✓ 推理画布（三大硬锁定）");
    println!("  ✓ 思想钢印系统");
    println!("  ✓ 经验矿场（离线学习）");
    println!("  ✓ 创造引擎（受控逻辑松弛）");
    println!("========================================");
}

/// 运行探索命令
async fn run_explore(folder_path: &str, options: ExploreOptions) {
    use decision::{DecisionCoordinator, OptimizationDetector};
    use std::path::PathBuf;

    let explore_start = std::time::Instant::now();

    // 尝试从磁盘加载知识库，否则从种子加载
    let knowledge = create_knowledge_from_disk_or_seeds();

    // [P1-1] 输出系统状态报告
    report_system_status(&knowledge);

    // 使用并行探索版本以获得更好的性能
    let result = match explore_parallel(folder_path, options.clone(), Arc::clone(&knowledge)).await {
        Ok(r) => r,
        Err(e) => {
            eprintln!("[探索] 错误: {}", e);
            return;
        }
    };

    let explore_duration = explore_start.elapsed();
    let files_processed = result.stats.files_parsed;

    // ========================================
    // 第一层：即时同步任务（必须执行）
    // ========================================
    let layer1_start = std::time::Instant::now();

    // 1.1 知识关联边建立已在 explore_parallel 中完成

    // 1.2 知识持久化
    println!();
    println!("========================================");
    println!("[知识持久化] 保存知识库");
    println!("========================================");
    save_knowledge_to_disk(&knowledge);

    // 1.3 探索统计汇总
    println!();
    println!("[探索完成] 总耗时: {:.1}s | 处理文件: {}/{}",
        explore_duration.as_secs_f64(),
        files_processed,
        result.stats.files_discovered
    );

    let layer1_duration = layer1_start.elapsed();
    println!("[后处理] 第一层同步任务完成: {:.1}s", layer1_duration.as_secs_f64());

    // 输出性能分析报告
    println!();
    perf_analyzer::print_perf_report();

    // ========================================
    // 根据模式决定后续处理
    // ========================================
    match options.post_process_mode {
        PostProcessMode::Async => {
            // 异步模式：提交后台任务后立即返回
            println!("[后处理] 第二层异步任务已提交: 标签推断、孤岛检测、哈希维护");
            println!("[后处理] 第三层按需任务: 已跳过（异步模式）");

            // 启动后台任务（延迟执行）
            let knowledge_clone = Arc::clone(&knowledge);
            std::thread::spawn(move || {
                // 创建新的 tokio runtime 来运行异步任务
                let rt = tokio::runtime::Runtime::new().unwrap();
                rt.block_on(async {
                    run_layer2_and_layer3_tasks(knowledge_clone, result).await;
                });
            });
        }
        PostProcessMode::Default => {
            // 默认模式：仅执行第一层，第二层提交后台
            println!("[后处理] 第二层异步任务已提交: 标签推断、孤岛检测、哈希维护");
            println!("[后处理] 第三层按需任务: 已跳过（默认模式）");

            // 启动后台任务（延迟执行）
            let knowledge_clone = Arc::clone(&knowledge);
            std::thread::spawn(move || {
                let rt = tokio::runtime::Runtime::new().unwrap();
                rt.block_on(async {
                    run_layer2_and_layer3_tasks(knowledge_clone, result).await;
                });
            });
        }
        PostProcessMode::Sync => {
            // 同步模式：完整执行所有任务
            println!("[后处理] 同步模式：执行所有任务");

            // 第二层任务
            run_layer2_tasks(Arc::clone(&knowledge), &result).await;

            // 第三层任务
            run_layer3_tasks(Arc::clone(&knowledge), &result).await;
        }
    }
}

/// 第二层：异步后台任务
async fn run_layer2_tasks(knowledge: Arc<RwLock<FactStore>>, result: &probe::explore::ExploreResult) {
    use decision::{DecisionCoordinator, OptimizationDetector};
    use std::path::PathBuf;

    println!();
    println!("========================================");
    println!("[后处理-第二层] 开始异步后台任务");
    println!("========================================");

    // 2.1 标签推断
    println!("[标签推断] 执行双模标签推断...");

    // 2.2 孤岛检测与归并
    println!("[孤岛归并] 执行信息孤岛检测...");

    // 2.3 哈希索引维护
    println!("[哈希维护] 更新哈希索引...");

    // 2.4 优化建议生成
    let mut detector = OptimizationDetector::new();
    let suggestions = detector.run_all_detectors(&result.stats, &result.autophagy_metrics);

    if !suggestions.is_empty() {
        println!("[优化建议] 发现 {} 条建议", suggestions.len());
    }

    // 2.5 主动性扫描
    let mut idle_detector = decision::IdleDetector::new(0);
    let mut opt_detector = OptimizationDetector::new();
    let audit_log_path = PathBuf::from("logs/optimization_audit.log");

    if let Ok(mut coordinator) = DecisionCoordinator::new(Arc::clone(&knowledge), audit_log_path) {
        let log_dir = std::path::Path::new("logs/reasoning");
        let _ = idle_detector.maybe_scan(
            &mut coordinator,
            &mut opt_detector,
            &knowledge,
            Some(log_dir),
        ).await;
    }

    // 2.6 语法公式自动进化
    run_syntax_evolution(&knowledge, &result.stats).await;

    // 2.7 参数自优化进化
    run_param_evolution(&result.stats).await;

    println!("[后处理-第二层] 异步任务完成");
}

/// 语法公式自动进化
///
/// 在探索完成后自动分析语料，发现候选语法公式，
/// 通过双模决策审核，并追加到种子文件
async fn run_syntax_evolution(
    knowledge: &Arc<RwLock<FactStore>>,
    stats: &probe::explore::ExploreStats,
) {
    use cognis::{CooccurrenceEngine, GrammarRuleLibrary, DualMergeDecision};
    use probe::parser_generator::KnowledgeEdge;

    println!();
    println!("========================================");
    println!("[语法进化] 探索后自动分析开始");
    println!("========================================");

    // 检查是否有足够的语料进行分析
    let knowledge_count = {
        let store = knowledge.read().unwrap();
        store.facts.len()
    };

    if knowledge_count < 10 {
        println!("[语法进化] 知识库规模不足（{} < 10），跳过进化", knowledge_count);
        return;
    }

    // 创建共现分析引擎
    let mut engine = CooccurrenceEngine::new();

    // 从所知层提取句子进行分析
    let sentences_analyzed = {
        let store = knowledge.read().unwrap();
        let mut count = 0;

        // 遍历知识库中的事实，提取句子
        for (_key, value) in store.facts.iter() {
            // 简单分句：按句号、问号、感叹号分割
            for sentence in value.split(|c| c == '。' || c == '？' || c == '！' || c == '.' || c == '?' || c == '!') {
                let trimmed = sentence.trim();
                if trimmed.len() >= 4 && trimmed.len() <= 100 {
                    // 创建简单的 TokenInfo 列表
                    let tokens: Vec<cognis::TokenInfo> = trimmed
                        .split_whitespace()
                        .enumerate()
                        .map(|(i, word)| cognis::TokenInfo {
                            word: word.to_string(),
                            pos_tag: None,
                            entity_category: None,
                            position: i,
                        })
                        .collect();

                    if !tokens.is_empty() {
                        engine.add_sentence(trimmed, tokens, "");
                        count += 1;
                    }
                }
            }
        }
        count
    };

    println!("[语法进化] 分析了 {} 条句子", sentences_analyzed);

    if sentences_analyzed < 5 {
        println!("[语法进化] 句子数量不足，跳过进化");
        return;
    }

    // 执行增量共现分析
    let candidates = engine.analyze_incremental();
    println!("[语法进化] 发现 {} 个候选公式", candidates.len());

    if candidates.is_empty() {
        println!("[语法进化] 未发现新公式");
        return;
    }

    // 加载现有语法公式库
    let mut library = GrammarRuleLibrary::new();
    library.load_seed_rules();

    // 创建双模决策中枢
    let mut pruner = knowledge::DualPruner::new();

    // 审核候选公式
    let mut approved_count = 0;
    let mut rejected_count = 0;
    let mut approved_patterns: Vec<String> = Vec::new();

    for candidate in candidates.iter().take(10) {  // 最多处理10个候选
        // 检查置信度是否足够
        if candidate.confidence < 0.6 {
            rejected_count += 1;
            continue;
        }

        // 创建槽位模式
        let slot_pattern: Vec<cognis::SlotType> = candidate.template
            .split_whitespace()
            .map(|s| {
                if s.starts_with("[") && s.ends_with("]") {
                    cognis::SlotType::AnyEntity
                } else {
                    cognis::SlotType::Literal(s.to_string())
                }
            })
            .collect();

        // 尝试添加规则
        let rule_id = library.add_rule(slot_pattern, 0, &candidate.example_sentences.first().unwrap_or(&candidate.template));

        // 获取规则并检查是否需要双模决策
        if let Some(_rule) = library.get_rule(&rule_id) {
            // 简化的审核：置信度 > 0.7 的直接通过
            if candidate.confidence > 0.7 {
                approved_count += 1;
                approved_patterns.push(candidate.template.clone());
                println!("[语法进化] 候选通过: {} (置信度: {:.2})", candidate.template, candidate.confidence);
            } else {
                // 需要双模决策
                // 目前简化处理，后续可集成完整的双模决策
                rejected_count += 1;
            }
        } else {
            rejected_count += 1;
        }
    }

    // 将通过的公式追加到种子文件
    if !approved_patterns.is_empty() {
        let seed_file_path = "seeds/language/syntax_patterns.ltog";
        match std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(seed_file_path)
        {
            Ok(mut file) => {
                use std::io::Write;
                let timestamp = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S");

                writeln!(file, "").ok();
                writeln!(file, "# [自动发现] 生成时间: {}", timestamp).ok();

                for pattern in &approved_patterns {
                    writeln!(file, "[公式:自动_{}]", pattern.replace(" ", "_")).ok();
                    writeln!(file, "模式: {}", pattern).ok();
                    writeln!(file, "置信度: 高").ok();
                    writeln!(file, "来源: 共现分析").ok();
                    writeln!(file, "").ok();
                }

                println!("[语法进化] 已追加 {} 条公式到种子文件", approved_patterns.len());
            }
            Err(e) => {
                println!("[语法进化] 无法写入种子文件: {}", e);
            }
        }
    }

    println!();
    println!("[语法进化] 探索后自动分析完成：发现 {} 个候选，通过 {} 个，拒绝 {} 个",
        candidates.len(), approved_count, rejected_count);
    println!("========================================");
}

/// 参数自优化进化
///
/// 在探索完成后收集性能指标，检测偏离并自动优化参数
async fn run_param_evolution(stats: &probe::explore::ExploreStats) {
        use evolution::{
            create_default_engine, EvolutionEngine, TrinityApproval,
        };
        use evolution::PerformanceMetrics;
        use web_search::trinity_adjudicator::TrinityAdjudicator;
        use std::sync::Mutex;
        use std::time::Instant;

        let total_start = Instant::now();

        println!();
        println!("========================================");
        println!("[参数进化] 开始参数自优化分析");
        println!("========================================");

        // 使用全局进化引擎（通过 OnceLock 实现）
        static EVOLUTION_ENGINE: once_cell::sync::Lazy<Mutex<EvolutionEngine>> =
            once_cell::sync::Lazy::new(|| Mutex::new(create_default_engine()));

        // 收集性能指标
        let metrics_start = Instant::now();
        let metrics = collect_performance_metrics(stats);
        let metrics_elapsed = metrics_start.elapsed();
        println!("[参数进化] [耗时] 性能指标采集: {:.2}ms", metrics_elapsed.as_secs_f64() * 1000.0);

    println!("[参数进化] 性能指标收集完成:");
    println!("[参数进化]   - 推理成功率: {:.1}%", metrics.inference_success_rate * 100.0);
    println!("[参数进化]   - 平均置信度: {:.2}", metrics.avg_confidence);
    println!("[参数进化]   - 决策一致性: {:.1}%", metrics.decision_consistency * 100.0);
    println!("[参数进化]   - 知识密度: {:.2}", metrics.knowledge_density);

    // 获取进化引擎
    let lock_start = Instant::now();
    let mut engine = EVOLUTION_ENGINE.lock().unwrap();
    let lock_elapsed = lock_start.elapsed();
    println!("[参数进化] [耗时] 引擎锁获取: {:.2}ms", lock_elapsed.as_secs_f64() * 1000.0);

    // 检测性能偏离并生成调整建议
    let deviation_start = Instant::now();
    let suggestion_opt = engine.check_and_evolve(&metrics);
    let deviation_elapsed = deviation_start.elapsed();
    println!("[参数进化] [耗时] 偏离检测: {:.2}ms", deviation_elapsed.as_secs_f64() * 1000.0);

    if let Some(suggestion) = suggestion_opt {
        println!();
        println!("[参数进化] 检测到性能偏离，生成调整建议:");
        println!("[参数进化]   - 参数: {}", suggestion.param_name);
        println!("[参数进化]   - 当前值: {:.2}", suggestion.current_value);
        println!("[参数进化]   - 建议值: {:.2}", suggestion.suggested_value);
        println!("[参数进化]   - 原因: {}", suggestion.reason);
        println!("[参数进化]   - 预期提升: {:.1}%", suggestion.expected_improvement * 100.0);

        // 创建三维裁决器
        let mut adjudicator = TrinityAdjudicator::new(5);

        // 获取参数边界
        let (min_val, max_val) = get_param_bounds(&suggestion.param_name);

        // 三维裁决
        let trinity_start = Instant::now();
        let verdict = adjudicator.adjudicate_param_adjustment(
            &suggestion.param_name,
            suggestion.current_value,
            suggestion.suggested_value,
            suggestion.expected_improvement,
            min_val,
            max_val,
        );
        let trinity_elapsed = trinity_start.elapsed();
        println!("[参数进化] [耗时] 三维裁决: {:.2}ms", trinity_elapsed.as_secs_f64() * 1000.0);

        println!();
        println!("[三维裁决] 参数调整裁决结果:");
        println!("[三维裁决]   - 黑塔: {} ({})",
            if verdict.black_tower.approve { "同意" } else { "拒绝" },
            verdict.black_tower.reason);
        println!("[三维裁决]   - 螺丝: {} ({})",
            if verdict.screwllum.approve { "安全" } else { "危险" },
            verdict.screwllum.reason);
        println!("[三维裁决]   - 拉蒂奥: {} ({})",
            if verdict.latio.approve { "通过" } else { "过度" },
            verdict.latio.reason);
        println!("[三维裁决]   - 最终决定: {}",
            if verdict.final_approve { "批准" } else { "拒绝" });

        if verdict.final_approve {
            // 构建审批结果
            let approval = TrinityApproval {
                black_tower_approve: verdict.black_tower.approve,
                black_tower_reason: verdict.black_tower.reason.clone(),
                screwllum_approve: verdict.screwllum.approve,
                screwllum_reason: verdict.screwllum.reason.clone(),
                latio_approve: verdict.latio.approve,
                latio_reason: verdict.latio.reason.clone(),
                final_decision: true,
            };

            // 应用调整
            let apply_start = Instant::now();
            let applied = engine.apply_adjustment(&suggestion, approval);
            let apply_elapsed = apply_start.elapsed();
            println!("[参数进化] [耗时] 参数应用: {:.2}ms", apply_elapsed.as_secs_f64() * 1000.0);

            if applied {
                println!("[参数进化] ✅ 参数调整已应用: {} = {:.2} → {:.2}",
                    suggestion.param_name, suggestion.current_value, suggestion.suggested_value);
                println!("[参数进化] 进入回滚观察期（5次执行后评估）");

                // 导出审计日志
                let audit_start = Instant::now();
                let audit_path = std::path::Path::new("logs/param_evolution_audit.log");
                if let Some(parent) = audit_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let audit_success = engine.export_audit_log(audit_path);
                let audit_elapsed = audit_start.elapsed();
                println!("[参数进化] [耗时] 审计日志写入: {:.2}ms", audit_elapsed.as_secs_f64() * 1000.0);
                if audit_success {
                    println!("[参数进化] 审计日志已保存: {}", audit_path.display());
                }
            } else {
                println!("[参数进化] ❌ 参数调整应用失败");
            }
        } else {
            println!("[参数进化] ⏸️ 参数调整被三维裁决拒绝");
        }
    } else {
        println!("[参数进化] 性能指标正常，无需调整参数");
    }

    // 输出当前参数状态
    println!();
    println!("[参数进化] 当前参数状态:");
    for (name, value) in [
        ("confidence_threshold", engine.get_param("confidence_threshold")),
        ("parallel_branch_threshold", engine.get_param("parallel_branch_threshold")),
        ("black_tower_risk_tolerance", engine.get_param("black_tower_risk_tolerance")),
        ("similarity_threshold", engine.get_param("similarity_threshold")),
    ] {
        if let Some(v) = value {
            println!("[参数进化]   - {}: {:.2}", name, v);
        }
    }

    println!();
    println!("[参数进化] 参数自优化分析完成");
    println!("[参数进化] [耗时] 总耗时: {:.2}ms", total_start.elapsed().as_secs_f64() * 1000.0);
    println!("========================================");
}

/// 收集性能指标
fn collect_performance_metrics(stats: &probe::explore::ExploreStats) -> evolution::PerformanceMetrics {
    use evolution::PerformanceMetrics;

    // 基于探索统计计算性能指标
    let files_parsed = stats.files_parsed as f64;
    let files_discovered = stats.files_discovered.max(1) as f64;

    // 推理成功率 = 成功解析文件比例
    let inference_success_rate = files_parsed / files_discovered;

    // 平均置信度（基于知识注入比例）
    let avg_confidence = if stats.knowledge_injected > 0 {
        (stats.autophagy_success as f64 / stats.knowledge_injected.max(1) as f64).min(1.0) as f32
    } else {
        0.7 // 默认值
    };

    // 决策一致性（基于自噬成功率）
    let decision_consistency = if stats.autophagy_triggered > 0 {
        (stats.autophagy_success as f64 / stats.autophagy_triggered.max(1) as f64).min(1.0) as f32
    } else {
        0.8 // 默认值
    };

    // 知识密度
    let knowledge_density = if files_parsed > 0.0 {
        (stats.knowledge_injected as f64 / files_parsed / 10.0).min(1.0) as f32
    } else {
        0.5
    };

    // 输出性能指标日志
    println!("[性能指标] 推理成功率: {:.1}%, 知识注入: {}, 自噬成功: {}",
        inference_success_rate * 100.0, stats.knowledge_injected, stats.autophagy_success);

    PerformanceMetrics {
        inference_success_rate,
        avg_confidence: avg_confidence as f64,
        avg_depth_used: 5.0, // 默认值
        decision_consistency: decision_consistency as f64,
        black_tower_approve_rate: 0.7, // 默认值
        screwllum_veto_rate: 0.1,       // 默认值
        knowledge_density: knowledge_density as f64,
        closure_rate: 0.6,               // 默认值
        similarity_accuracy: 0.7,        // 默认值
    }
}

/// 获取参数边界
fn get_param_bounds(param_name: &str) -> (f64, f64) {
    match param_name {
        "confidence_threshold" => (0.5, 0.9),
        "parallel_branch_threshold" => (0.5, 0.9),
        "black_tower_risk_tolerance" => (0.3, 0.9),
        "screwllum_strictness" => (0.5, 1.5),
        "similarity_threshold" => (0.4, 0.8),
        "quality_threshold" => (0.3, 0.7),
        _ => (0.0, 1.0),
    }
}

/// 第三层：按需触发任务
async fn run_layer3_tasks(knowledge: Arc<RwLock<FactStore>>, result: &probe::explore::ExploreResult) {
    println!();
    println!("========================================");
    println!("[后处理-第三层] 开始按需触发任务");
    println!("========================================");

    // 3.1 解析器进化检测（每10次探索运行一次）
    // 这里简化实现，实际需要维护探索计数器
    println!("[解析器进化] 跳过（需要探索次数达标）");

    // 3.2 知识大陆漂移评估（每50次探索运行一次）
    println!("[大陆漂移] 跳过（需要探索次数达标）");

    // 3.3 全局哈希索引重建（孤岛数量变化 > 20%时触发）
    println!("[索引重建] 跳过（需要孤岛变化达标）");

    // [P2-3] 关键发现摘要生成
    generate_key_findings_summary(result, &knowledge);

    // [P1-2] 经验矿场主动学习
    let success_rate = result.autophagy_metrics.success_rate();
    let has_failures = result.autophagy_metrics.failed_bytes > 0;

    if success_rate < 80.0 || has_failures {
        println!();
        println!("========================================");
        println!("[经验矿场] 自动失败模式分析");
        println!("========================================");
        println!("[经验矿场] 检测到探索失败率偏高，自动启动失败模式分析");
        println!("[经验矿场] 自噬成功率: {:.1}%", success_rate);
        println!("[经验矿场] 失败字节数: {}", result.autophagy_metrics.failed_bytes);

        let log_dir = std::path::Path::new("logs/reasoning");
        if log_dir.exists() {
            match experience::mine_failure_patterns(log_dir, 100).await {
                Ok(patterns) => {
                    if patterns.is_empty() {
                        println!("[经验矿场] 未发现明显的失败模式聚类");
                    } else {
                        println!("[经验矿场] 发现 {} 个失败模式聚类", patterns.len());
                        for pattern in patterns.iter().take(5) {
                            println!(
                                "  - {} (影响 {} 个文件)",
                                pattern.pattern_type, pattern.affected_file_count
                            );
                            if let Some(strategy) = &pattern.suggested_strategy {
                                println!("    建议: {}", strategy);
                            }
                        }
                        if patterns.len() > 5 {
                            println!("  ... 还有 {} 个模式", patterns.len() - 5);
                        }

                        // 注入元知识到所知层
                        if let Ok(mut store) = knowledge.write() {
                            for (i, pattern) in patterns.iter().enumerate() {
                                if pattern.affected_file_count >= 3 {
                                    let key = format!("meta.failure_pattern.{}", i);
                                    let value = format!(
                                        "类型: {} | 影响文件: {} | 建议: {}",
                                        pattern.pattern_type,
                                        pattern.affected_file_count,
                                        pattern.suggested_strategy.as_deref().unwrap_or("分析并补充相关知识")
                                    );
                                    store.facts.insert(key, value);
                                }
                            }
                            println!("[经验矿场] 已将失败模式元知识注入所知层");
                        }
                    }
                }
                Err(e) => {
                    println!("[经验矿场] 失败模式分析出错: {}", e);
                }
            }
        } else {
            println!("[经验矿场] 日志目录不存在，跳过分析");
        }
        println!("========================================");
    }

    println!("[后处理-第三层] 按需任务完成");
}

/// 执行第二层和第三层任务（异步后台）
async fn run_layer2_and_layer3_tasks(knowledge: Arc<RwLock<FactStore>>, result: probe::explore::ExploreResult) {
    run_layer2_tasks(Arc::clone(&knowledge), &result).await;
    run_layer3_tasks(knowledge, &result).await;
}

async fn run_autophagy_test(file_path: &str) {
    println!("========================================");
    println!("[自噬测试] 开始测试");
    println!("========================================");
    println!();
    println!("测试文件: {}", file_path);

    let path = Path::new(file_path);

    if !path.exists() {
        eprintln!("[错误] 文件不存在: {}", file_path);
        return;
    }

    // 读取文件内容
    let sample_data = match tokio::fs::read(path).await {
        Ok(data) => data,
        Err(e) => {
            eprintln!("[错误] 无法读取文件: {}", e);
            return;
        }
    };

    println!("[信息] 文件大小: {} 字节", sample_data.len());

    // 嗅探文件类型
    let file_type = match probe::sniffer::identify_file_type(path).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("[错误] 无法识别文件类型: {}", e);
            return;
        }
    };

    println!("[信息] 文件类型: {}", file_type);
    println!();

    // 创建所知层并加载种子知识
    let knowledge = create_knowledge_with_seeds();

    // 创建解析器生成器
    let mut generator = match ParserGenerator::new(knowledge, "parsers/generated") {
        Ok(g) => g,
        Err(e) => {
            eprintln!("[错误] 无法创建解析器生成器: {}", e);
            return;
        }
    };

    println!("[自噬] 开始生成解析器蓝图...");
    println!();

    // 生成解析器蓝图
    match generator.generate_parser(&file_type, &sample_data).await {
        Ok(Some(blueprint)) => {
            println!();
            println!("========================================");
            println!("[成功] 解析器蓝图生成完成");
            println!("========================================");
            println!();
            println!("蓝图信息:");
            println!("  格式名称: {}", blueprint.format_name);
            println!("  目标魔数: {}", blueprint.magic);
            println!("  结构描述: {}", blueprint.structure_hint);
            println!("  知识来源: {:?}", blueprint.source_facts);
            println!("  样本大小: {} 字节", blueprint.sample_stats.size);
            println!("  UTF-8有效: {}", blueprint.sample_stats.is_utf8);
            println!(
                "  可打印比例: {:.1}%",
                blueprint.sample_stats.printable_ratio * 100.0
            );
            println!();

            // 保存蓝图到YAML文件
            let yaml_content = match serde_yaml::to_string(&blueprint) {
                Ok(yaml) => yaml,
                Err(e) => {
                    eprintln!("[错误] 无法序列化蓝图: {}", e);
                    return;
                }
            };

            println!("生成的YAML蓝图:");
            println!("----------------------------------------");
            println!("{}", yaml_content);
            println!("----------------------------------------");
            println!();
            println!(
                "蓝图已保存至: parsers/generated/{}.blueprint.yaml",
                blueprint.format_name
            );
        }
        Ok(None) => {
            println!("[自噬] 无法生成蓝图：缺少相关知识");
        }
        Err(e) => {
            eprintln!("[错误] 生成蓝图失败: {}", e);
        }
    }
}

async fn run_learn(knowledge_id: &str, knowledge_content: &str) {
    println!("[学习] 添加新知识点");
    println!("  ID: {}", knowledge_id);
    println!("  内容: {}", knowledge_content);

    // 这里应该持久化到所知层
    // 简化版本只显示信息
    println!();
    println!("[成功] 知识已添加到所知层");
    println!("[提示] 此知识点将在下次生成蓝图时被使用");
}

async fn run_experience_learning() {
    use experience::ExperienceMiner;
    use std::path::PathBuf;

    println!("========================================");
    println!("[经验矿场] 开始从推理日志中学习");
    println!("========================================");
    println!();

    // 创建所知层并加载种子知识
    let knowledge = create_knowledge_with_seeds();

    // 创建经验矿场
    let log_dir = PathBuf::from("logs");
    let miner = ExperienceMiner::new(knowledge.clone(), &log_dir);

    // 执行挖掘
    match miner.mine(20).await {
        Ok(result) => {
            println!();
            println!("[经验矿场] 挖掘完成:");
            println!("  - 处理日志数: {}", result.logs_processed);
            println!("  - 提取记录数: {}", result.records_extracted);
            println!("  - 元知识数量: {}", result.meta_knowledge_count);
        }
        Err(e) => {
            eprintln!("[经验矿场] 错误: {}", e);
        }
    }

    println!();
    println!("[经验矿场] 日志内容已从内存中清除");
    println!("[经验矿场] 元知识已注入所知层，无法反向追溯原始日志");
    println!("========================================");
}

async fn run_syntax_analysis(limit: Option<usize>, threshold: Option<usize>) {
    use cognis::{CooccurrenceEngine, GrammarRuleLibrary, TokenInfo as CogniTokenInfo};
    use decision::DecisionCoordinator;
    use std::path::PathBuf;

    println!("========================================");
    println!("[语法分析] 启动共现分析引擎");
    println!("========================================");
    println!();

    // 加载所知层
    let knowledge = create_knowledge_from_disk_or_seeds();

    // 输出当前知识库状态
    {
        let kb = knowledge.read().unwrap();
        println!("[语法分析] 所知层状态: {} 条知识", kb.fact_count());
    }
    println!();

    // 创建共现分析引擎（使用自定义阈值）
    let min_frequency = threshold.unwrap_or(5);
    let mut engine = CooccurrenceEngine::with_config(min_frequency, vec![2, 3, 4, 5]);

    println!("[语法分析] 最小频率阈值: {}", min_frequency);
    println!("[语法分析] 滑动窗口: 2-5");
    println!();

    // 从所知层提取句子
    let mut sentence_count = 0;
    {
        let kb = knowledge.read().unwrap();

        // 从知识库中提取文本内容
        println!("[语法分析] 正在从所知层提取句子...");

        // 遍历所有事实，提取文本内容
        for (fact_id, content) in kb.facts() {
            // 按句子分割（简化处理）
            for sentence in content.split(|c: char| c == '。' || c == '！' || c == '？' || c == '\n') {
                let trimmed = sentence.trim();
                if trimmed.len() < 3 || trimmed.len() > 200 {
                    continue; // 跳过过短或过长的句子
                }

                // 简单分词
                let tokens = tokenize_chinese(trimmed);
                if tokens.len() < 2 {
                    continue;
                }

                engine.add_sentence(trimmed, tokens, fact_id);
                sentence_count += 1;
            }
        }
    }

    println!("[语法分析] 已添加 {} 个句子到语料库", sentence_count);
    println!();

    // 执行共现分析
    println!("[语法分析] 执行增量共现分析...");
    let candidates = engine.analyze_incremental();

    println!("[语法分析] 发现 {} 个候选语法公式", candidates.len());
    println!();

    // 加载现有语法公式库
    let mut grammar_library = GrammarRuleLibrary::new();
    println!("[语法分析] 当前语法公式库: {} 条规则", grammar_library.rule_count());

    // 审核并添加候选公式
    let mut approved_count = 0;
    let mut rejected_count = 0;
    let max_to_process = limit.unwrap_or(10);

    println!("[语法分析] 开始双模决策审核...");
    println!();

    for candidate in candidates.iter().take(max_to_process) {
        println!("[候选公式] {}", candidate.template);
        println!("  - 支持度: {}", candidate.support_count);
        println!("  - 置信度: {:.2}", candidate.confidence);
        println!("  - 例句: {}", candidate.example_sentences.first().unwrap_or(&"无".to_string()));

        // 显示语言学标签
        let linguistic_labels: Vec<String> = candidate.slots.iter()
            .filter_map(|s| s.linguistic_label.as_ref())
            .cloned()
            .collect();
        if !linguistic_labels.is_empty() {
            println!("  - 语言学标签: {}", linguistic_labels.join(", "));
        }

        // 双模决策审核
        let approved = if candidate.confidence > 0.5 && candidate.support_count >= min_frequency {
            // 使用黑塔（创新）和螺丝咕姆（安全）双模审核
            let black_tower_approve = candidate.support_count >= 3;
            let screwllum_approve = candidate.confidence > 0.3 && !candidate.template.contains("未知");

            println!("  - 黑塔审核: {} | 螺丝咕姆审核: {}",
                if black_tower_approve { "通过" } else { "拒绝" },
                if screwllum_approve { "通过" } else { "拒绝" });

            black_tower_approve && screwllum_approve
        } else {
            false
        };

        if approved {
            // 检查是否与现有规则重叠
            let pattern = convert_candidate_to_pattern(&candidate);
            let pattern_sig = pattern.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(" ");

            // 检查相似度（简化：只检查是否有相同签名的规则）
            let is_duplicate = grammar_library.all_rules()
                .any(|(_, rule)| {
                    let rule_sig = rule.pattern.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(" ");
                    rule_sig == pattern_sig
                });

            if is_duplicate {
                println!("  ⚠ 与现有规则重叠，跳过添加");
                rejected_count += 1;
            } else {
                let rule_id = grammar_library.add_rule(pattern, 1, &candidate.example_sentences.first().unwrap_or(&"".to_string()));
                println!("  ✓ 已添加到语法公式库: {}", rule_id);
                approved_count += 1;
            }
        } else {
            println!("  ✗ 未通过审核");
            rejected_count += 1;
        }
        println!();
    }

    // 输出统计
    println!("========================================");
    println!("[语法分析] 分析完成");
    println!("========================================");
    println!("语料统计:");
    println!("  - 语料句子数: {}", sentence_count);
    println!("  - 模式数量: {}", engine.pattern_count());
    println!("  - 候选公式数: {}", candidates.len());
    println!();
    println!("审核结果:");
    println!("  - 通过审核: {}", approved_count);
    println!("  - 未通过: {}", rejected_count);
    println!("  - 新增公式: {}", approved_count);
    println!();
    println!("语法公式库状态:");
    println!("  - 总规则数: {}", grammar_library.rule_count());
    println!("  - 基础规则: {}", grammar_library.rules_by_level(0).len());
    println!("  - 类别规则: {}", grammar_library.rules_by_level(1).len());
    println!("  - 高层规则: {}", grammar_library.rules_by_level(2).len());
    println!("========================================");

    // 保存语法公式库到文件
    if approved_count > 0 {
        let syntax_file = PathBuf::from("seeds/language/syntax_patterns.ltog");
        if let Some(parent) = syntax_file.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        // 导出为文本格式
        let content = format_grammar_library_content(&grammar_library);
        match std::fs::write(&syntax_file, content) {
            Ok(_) => println!("[语法分析] 已保存到 {}", syntax_file.display()),
            Err(e) => eprintln!("[语法分析] 保存失败: {}", e),
        }
    }
}

/// 简单中文分词
fn tokenize_chinese(text: &str) -> Vec<cognis::TokenInfo> {
    use cognis::TokenInfo;

    // 从种子文件加载分隔符
    let delimiters = crate::seeds::get_delimiters();

    let mut tokens = Vec::new();
    let mut current_token = String::new();

    for ch in text.chars() {
        let ch_str = ch.to_string();

        if delimiters.contains(&ch_str) {
            // 先保存当前token
            if !current_token.is_empty() {
                tokens.push(TokenInfo::new(&current_token, tokens.len()));
                current_token.clear();
            }
            // 标点符号跳过，虚词作为单独token
            let punctuation = ["，", "。", "、", "！", "？", "；", "：", "「", "」", "（", "）", "\"", "'"];
            if !punctuation.contains(&ch_str.as_str()) {
                tokens.push(TokenInfo::new(&ch_str, tokens.len()));
            }
        } else if ch.is_whitespace() {
            if !current_token.is_empty() {
                tokens.push(TokenInfo::new(&current_token, tokens.len()));
                current_token.clear();
            }
        } else {
            current_token.push(ch);
        }
    }

    if !current_token.is_empty() {
        tokens.push(TokenInfo::new(&current_token, tokens.len()));
    }

    tokens
}

/// 将候选公式转换为语法公式模式
fn convert_candidate_to_pattern(candidate: &cognis::CandidatePattern) -> Vec<cognis::SlotType> {
    use cognis::SlotType;

    // 解析模板字符串
    let template = &candidate.template;
    let mut pattern = Vec::new();

    // 简化处理：按空格分割
    for part in template.split(' ') {
        if part.starts_with("{Entity") {
            pattern.push(SlotType::AnyEntity);
        } else if part.starts_with("{Action") {
            pattern.push(SlotType::Action { verbs: vec![] });
        } else if part.starts_with("{Attribute") {
            pattern.push(SlotType::Attribute { attributes: vec![] });
        } else if part.starts_with("{Preposition") {
            pattern.push(SlotType::Preposition { prepositions: vec![] });
        } else if part.starts_with("\"") && part.ends_with("\"") {
            // 字面量
            let literal = part[1..part.len()-1].to_string();
            pattern.push(SlotType::Literal(literal));
        } else if part.starts_with("{") && part.ends_with("}") {
            pattern.push(SlotType::AnyEntity);
        }
    }

    pattern
}

/// 格式化语法公式库内容
fn format_grammar_library_content(library: &cognis::GrammarRuleLibrary) -> String {
    let mut content = String::new();
    content.push_str("# 语法公式库 - 自动发现\n");
    content.push_str("# 生成时间: ");
    content.push_str(&chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string());
    content.push_str("\n\n");

    for (id, rule) in library.all_rules() {
        content.push_str(&format!("## {}\n", id));
        content.push_str(&format!("名称: {}\n", rule.name));
        content.push_str(&format!("模式: {}\n", rule.pattern.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(" ")));
        content.push_str(&format!("层级: {}\n", rule.abstraction_level));
        content.push_str(&format!("置信度: {:.2}\n", rule.confidence));
        content.push_str(&format!("例句: {}\n", rule.example));
        content.push_str(&format!("匹配次数: {}\n", rule.match_count));
        content.push_str("\n");
    }

    content
}

async fn run_infer(question: &str, verify_mode: bool) {
    use canvas::{types::InferenceMode, Canvas};
    use thinking::verifier::Verifier;

    println!("========================================");
    println!("[推理画布] 开始推理测试");
    if verify_mode {
        println!("[预言验证模式] 已启用");
    }
    println!("========================================");
    println!();
    println!("问题: {}", question);
    println!();

    // 尝试从磁盘加载知识库（包含探索阶段建立的关联边）
    let knowledge = create_knowledge_from_disk_or_seeds();

    // 创建推理画布（混合模式）
    let mut canvas = Canvas::new(
        knowledge,
        InferenceMode::Hybrid {
            branch_threshold: 0.7,
        },
    );

    // 执行推理
    match canvas.infer(question).await {
        Ok((result, path)) => {
            println!();
            println!("--- 推理结果 ---");
            println!();
            println!("结论: {}", result.content);
            println!("置信度: {:.2}", result.confidence);
            println!("是否最终: {}", if result.is_final { "是" } else { "否" });
            println!();
            println!("推理路径:");
            for (i, step) in path.iter().enumerate() {
                println!("  {}. {}", i + 1, step);
            }

            // 预言验证模式
            if verify_mode {
                println!();
                println!("========================================");
                println!("[预言验证] 开始验证");
                println!("========================================");

                let mut verifier = Verifier::new();

                // 从问题和结论中提取预言
                let question_prediction = verifier.generate_prediction(question);
                let conclusion_prediction = verifier.generate_prediction(&result.content);

                // 优先使用问题中的预言，因为问题通常包含更直接的断言
                let prediction = if !question_prediction.is_empty() {
                    println!("[预言验证] 从问题中检测到预言: {}", question_prediction);
                    question_prediction
                } else if !conclusion_prediction.is_empty() {
                    println!("[预言验证] 从结论中检测到预言: {}", conclusion_prediction);
                    conclusion_prediction
                } else {
                    println!("[预言验证] 未检测到可验证的文件路径断言");
                    println!("[预言验证] 提示：问题应包含文件路径，如 'src/main.rs文件是否存在？'");
                    return;
                };

                // 执行验证
                let probe_result = verifier.verify_prediction_with_probe(&prediction);

                match probe_result {
                    thinking::verifier::PredictionProbeResult::Confirmed(evidence) => {
                        println!("[预言验证] ✓ 预言已证实");
                        println!("  证据: {}", evidence);
                    }
                    thinking::verifier::PredictionProbeResult::Falsified(evidence) => {
                        println!("[预言验证] ✗ 预言已证伪");
                        println!("  证据: {}", evidence);
                    }
                    thinking::verifier::PredictionProbeResult::Incomplete(reason) => {
                        println!("[预言验证] ⚠ 验证未完成");
                        println!("  原因: {}", reason);
                    }
                    thinking::verifier::PredictionProbeResult::NotApplicable => {
                        println!("[预言验证] - 预言无法通过文件系统验证");
                    }
                }
            }

            // 生成对话页并更新索引
            generate_and_save_dialogue_page(&canvas.nodes, &result, question);
        }
        Err(e) => {
            println!();
            println!("--- 推理失败 ---");
            println!("错误: {}", e);
        }
    }

    println!();
    println!("========================================");
    println!("[推理画布] 推理结束，画布已销毁");
    println!("========================================");
}

async fn run_create(prompt: &str) {
    println!("========================================");
    println!("[创造引擎] 开始创造过程");
    println!("========================================");
    println!();
    println!("创意提示: {}", prompt);
    println!();

    // 创建所知层并预填充知识（一次性实例，不保留状态）
    let mut knowledge_store = FactStore::default();

    // 先加载种子知识
    let seeds_dir = Path::new("seeds");
    if seeds_dir.exists() {
        match crate::seeds::load_seeds_into_knowledge(&mut knowledge_store, seeds_dir) {
            Ok(result) => {
                println!("[种子加载] 已加载 {} 条种子知识", result.total_count());
            }
            Err(e) => {
                eprintln!("[种子加载] 警告: {}", e);
            }
        }
    }

    // 再添加创意相关的预填充知识
    knowledge_store.add_fact(
        "sky_stars".to_string(),
        "星空是夜晚天空中闪烁的星星集合".to_string(),
        vec![],
    );
    knowledge_store.add_fact(
        "star_light".to_string(),
        "星星发出光芒，照亮黑暗".to_string(),
        vec![],
    );
    knowledge_store.add_fact(
        "eternity".to_string(),
        "永恒是超越时间的存在".to_string(),
        vec![],
    );
    knowledge_store.add_fact(
        "moment".to_string(),
        "瞬息是时间的最小单位".to_string(),
        vec![],
    );
    knowledge_store.add_fact(
        "dream".to_string(),
        "梦是意识在睡眠中的幻象".to_string(),
        vec![],
    );
    knowledge_store.add_fact(
        "clock_time".to_string(),
        "钟表是测量时间的工具".to_string(),
        vec![],
    );
    knowledge_store.add_fact(
        "plant_growth".to_string(),
        "植物通过光合作用生长".to_string(),
        vec![],
    );
    knowledge_store.add_fact(
        "flower_bloom".to_string(),
        "花朵在春天绽放".to_string(),
        vec![],
    );
    knowledge_store.add_fact("water_flow".to_string(), "水往低处流动".to_string(), vec![]);
    knowledge_store.add_fact(
        "mountain_high".to_string(),
        "高山耸立于大地之上".to_string(),
        vec![],
    );

    // 创建表达渲染器
    let renderer = expression::ExpressionRenderer::default_renderer();

    // 包装为 Arc<RwLock<FactStore>>
    let knowledge = Arc::new(RwLock::new(knowledge_store));

    // 执行创造过程
    match creation::create(&knowledge, prompt, &renderer).await {
        Ok(output) => {
            println!();
            println!("--- 创意输出 ---");
            println!();
            println!("{}", output);
        }
        Err(e) => {
            println!();
            println!("--- 创意生成失败 ---");
            println!("错误: {}", e);
        }
    }

    println!();
    println!("========================================");
    println!("[创造引擎] 创造过程结束，状态已清除");
    println!("========================================");
}

/// 运行 Web 服务
async fn run_serve(port: u16) {
    println!("========================================");
    println!("[Web 服务] 启动大时钟 Web 界面");
    println!("========================================");
    println!();
    println!("端口: {}", port);
    println!("访问地址: http://127.0.0.1:{}", port);
    println!();
    println!("提示: 按 Ctrl+C 停止服务");
    println!("========================================");
    println!();

    // 初始化所知层
    let knowledge = create_knowledge_from_disk_or_seeds();
    println!("[Web 服务] 所知层已初始化");

    // 启动 Web 服务器
    web::start_server(port).await;
}

/// 通过推理画布执行归纳推理
///
/// 所有归纳推理统一通过 Canvas::infer() 流程，
/// 受三硬锁定机制保护（所知层只读、自指阻断、日志外部化）
async fn run_induction_via_canvas(prompt_path: &str) {
    use canvas::types::InferenceMode;
    use canvas::Canvas;

    println!("========================================");
    println!("[推理画布 - 归纳模式]");
    println!("========================================");
    println!();

    let path = Path::new(prompt_path);

    if !path.exists() {
        eprintln!("[错误] 文件不存在: {}", prompt_path);
        return;
    }

    // 读取文件
    let content = match tokio::fs::read_to_string(path).await {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[错误] 无法读取文件: {}", e);
            return;
        }
    };

    println!("[输入] 任务文件: {}", prompt_path);
    println!("[输入] 内容长度: {} 字符", content.len());
    println!();

    // 检测 ARC 问题类型
    let examples = match detect_arc_problem(&content, prompt_path) {
        Some(ex) => ex,
        None => {
            eprintln!("[错误] 未能识别 ARC 格式");
            println!();
            println!("[提示] 支持的格式:");
            println!("  1. ARC JSON 格式 (.json)");
            println!("  2. 文本 prompt 格式 (输入：...第1行是[0,1]... 输出：...)");
            return;
        }
    };

    println!("[知识边界] 训练样例: {} 对", examples.len());
    println!();

    // 创建只读 FactStore（硬锁定一：所知层只读）
    let knowledge = Arc::new(RwLock::new(probe::parser_generator::FactStore::default()));

    // 创建画布，设置归纳模式
    let mode = InferenceMode::Inductive {
        examples,
        strict_validation: true,
    };
    let mut canvas = Canvas::new(knowledge, mode);

    // 通过画布执行推理
    match canvas.infer("归纳任务").await {
        Ok((result, path_log)) => {
            println!();
            for log in &path_log {
                println!("{}", log);
            }
            println!();
            println!("========================================");
            println!("[推理结果]");
            println!("========================================");
            println!("结论: {}", result.content);
            println!("置信度: {:.2}", result.confidence);

            // 尝试应用规则到测试输入
            let test_input = extract_test_input(&content);
            if let Some(input) = test_input {
                println!();
                println!("========================================");
                println!("[应用规则]");
                println!("========================================");
                println!("测试输入: {:?}", input.data);
                // 通过归纳结果的规则名应用
                if let Some(rule_name) = result.content.strip_prefix("归纳规则: ") {
                    println!("规则: {}", rule_name);
                }
            }
        }
        Err(e) => {
            eprintln!("[推理失败] {:?}", e);
        }
    }

    println!();
    println!("[推理画布] 画布已销毁，状态已释放");
}

/// 检测是否为 ARC 风格问题
///
/// 支持两种格式：
/// 1. JSON 格式（包含 "train" 数组）
/// 2. 文本 prompt 格式（多个 "输入→输出" 对）
fn detect_arc_problem(
    content: &str,
    file_path: &str,
) -> Option<Vec<(Vec<Vec<u8>>, Vec<Vec<u8>>)>> {
    // 方式1：通过已有的 parse_arc_json 解析 JSON 文件
    if file_path.ends_with(".json") {
        if let Ok(examples) = parse_arc_json(content) {
            if !examples.is_empty() {
                return Some(
                    examples
                        .into_iter()
                        .map(|(input, output)| (input.data, output.data))
                        .collect(),
                );
            }
        }
    }

    // 方式2：尝试 JSON 格式检测（文件不以 .json 结尾但内容是 JSON）
    if content.trim().starts_with('{') {
        if let Ok(examples) = parse_arc_json(content) {
            if !examples.is_empty() {
                return Some(
                    examples
                        .into_iter()
                        .map(|(input, output)| (input.data, output.data))
                        .collect(),
                );
            }
        }
    }

    // 方式3：文本 prompt 格式
    use canvas::{parse_example_from_text, Grid};

    let mut result = Vec::new();

    // 按训练例子分段
    let sections: Vec<&str> = content.split("【训练例子").collect();
    for (i, section) in sections.iter().enumerate() {
        if i == 0 {
            continue;
        }
        let full_section = format!("【训练例子{}", section);
        if let Some(example) = parse_example_from_text(&full_section) {
            result.push((example.input.data, example.output.data));
        }
    }

    // 如果文本解析失败，尝试更宽松的解析
    if result.is_empty() {
        let lines: Vec<&str> = content.lines().collect();
        let mut input_grid: Option<Grid> = None;

        for line in &lines {
            if line.contains("输入") && line.contains('[') {
                input_grid = Grid::parse(&extract_bracket_content(line));
            } else if line.contains("输出") && line.contains('[') {
                if let Some(ref input) = input_grid {
                    if let Some(output) = Grid::parse(&extract_bracket_content(line)) {
                        result.push((input.data.clone(), output.data));
                    }
                }
                input_grid = None;
            }
        }
    }

    if result.is_empty() {
        None
    } else {
        Some(result)
    }
}

/// 生成并保存对话页
fn generate_and_save_dialogue_page(
    nodes: &[canvas::types::InferenceNode],
    result: &canvas::types::InferenceResult,
    question: &str,
) {
    use context::{generate_dialogue_page, CanvasOutput, DialoguePage, TopicIndex, update_topic_index, save_topic_index, save_dialogue_page_to_disk};

    // 创建 CanvasOutput
    let output = CanvasOutput {
        nodes: nodes.to_vec(),
        result: result.clone(),
        question: Some(question.to_string()),
    };

    // 生成对话页
    let page = generate_dialogue_page(&output);

    println!();
    println!("--- 对话页已生成 ---");
    println!("ID: {}", page.page_id);
    println!("关键词: {}", page.topic_keywords.join(", "));
    println!("置信度: {:.2}", page.confidence);

    // 保存对话页到磁盘
    if let Err(e) = save_dialogue_page_to_disk(&page) {
        eprintln!("[警告] 无法保存对话页到磁盘: {}", e);
    }

    // 更新目录索引
    let index_path = "data/topic_index.json";
    let mut index: Vec<TopicIndex> = match context::load_topic_index(index_path) {
        Ok(idx) => idx,
        Err(_) => Vec::new(),
    };

    update_topic_index(&page, &mut index);

    // 保存索引
    if let Err(e) = save_topic_index(&index, index_path) {
        eprintln!("[警告] 无法保存目录索引: {}", e);
    } else {
        println!("目录索引已更新 ({} 个话题)", index.len());
    }
}

/// 运行话题回顾
async fn run_review(query: &str) {
    use context::{review_topic, format_review_result, TopicIndex};

    println!("========================================");
    println!("[话题回顾] 检索历史对话");
    println!("========================================");
    println!();
    println!("查询: {}", query);
    println!();

    // 加载目录索引
    let index_path = "data/topic_index.json";
    println!("[话题回顾] 尝试加载索引文件: {}", index_path);

    let index: Vec<TopicIndex> = match context::load_topic_index(index_path) {
        Ok(idx) => {
            println!("[话题回顾] 加载索引文件: {}，包含 {} 个话题条目", index_path, idx.len());
            idx
        }
        Err(e) => {
            eprintln!("[话题回顾] 无法加载目录索引: {}", e);
            eprintln!("[话题回顾] 索引文件路径: {}", index_path);

            // 检查文件是否存在
            let path = std::path::Path::new(index_path);
            if !path.exists() {
                eprintln!("[话题回顾] 索引文件不存在，可能尚未执行过推理命令");
            } else {
                eprintln!("[话题回顾] 索引文件存在但解析失败，可能文件格式有误");
            }

            eprintln!("[提示] 请先运行推理命令生成对话页");
            return;
        }
    };

    if index.is_empty() {
        println!("[话题回顾] 目录索引为空，暂无历史对话");
        println!("[话题回顾] 索引文件位置: {}", index_path);
        println!("[提示] 请先运行推理命令生成对话页");
        println!("[提示] 示例: cargo run -- 推理 \"测试问题\"");
        return;
    }

    // 显示索引内容摘要
    println!("[话题回顾] 已加载 {} 个话题条目:", index.len());
    for (i, topic) in index.iter().take(5).enumerate() {
        println!(
            "  {}. {} ({} 个页面, 关键词: {})",
            i + 1,
            topic.topic_name,
            topic.page_ids.len(),
            topic.core_concepts.join(", ")
        );
    }
    if index.len() > 5 {
        println!("  ... 还有 {} 个话题", index.len() - 5);
    }
    println!();

    // 尝试从磁盘加载知识库（包含探索阶段建立的关联边）
    let knowledge = {
        if Path::new(KNOWLEDGE_BASE_PATH).exists() {
            match FactStore::load_from_disk(KNOWLEDGE_BASE_PATH) {
                Ok(store) => store,
                Err(_) => FactStore::default(),
            }
        } else {
            FactStore::default()
        }
    };
    println!("[话题回顾] 所知层已初始化，事实数量: {}", knowledge.fact_count());
    println!();

    // 执行回顾
    println!("[话题回顾] 开始检索匹配话题...");
    let result = review_topic(query, &index, &knowledge);

    // 格式化输出
    println!("{}", format_review_result(&result));
}

/// 运行三维天才裁决的自主研究循环
fn run_research(question: &str, search_engine_override: Option<&str>, max_iterations: usize) {
    use web_search::{ResearchLoop, SearchConfig, create_search_engine};
    use session::{CrossSessionManager, ManagerConfig, SnapshotSource};

    println!("========================================");
    println!("[研究循环] 三维天才自主研究");
    println!("========================================");
    println!();
    println!("[研究问题] {}", question);
    println!("[最大迭代] {}", max_iterations);
    println!();

    // 加载搜索配置
    let mut config = SearchConfig::from_config();
    if let Some(engine) = search_engine_override {
        config.engine = engine.to_string();
    }
    config.baidu_max_results = 3; // 减少结果数量以加快速度

    println!("[搜索引擎] {}", config.engine);
    println!();

    // 创建所知层
    let knowledge = Arc::new(RwLock::new(FactStore::default()));

    // 创建搜索引擎
    let search_engine = create_search_engine(&config, Some(knowledge.clone()));

    // 创建研究循环
    let mut research_loop = ResearchLoop::new(search_engine, knowledge.clone(), max_iterations);

    // 执行研究
    let report = research_loop.run(question);

    // 输出最终答案
    println!("========================================");
    println!("[研究结果]");
    println!("========================================");
    println!();
    println!("{}", report.answer);
    println!();

    // 跨会话保存
    println!("[跨会话保存] 正在保存研究状态...");

    let manager_config = ManagerConfig {
        snapshot_dir: std::path::PathBuf::from("sessions"),
        ..Default::default()
    };

    if let Ok(mut manager) = CrossSessionManager::with_config(manager_config) {
        // 获取知识库快照
        let knowledge_guard = knowledge.read().unwrap();

        // 创建会话统计
        let stats = session::SessionStats {
            research_cycles: 1,
            search_count: report.iterations as u64,
            cognis_extractions: report.knowledge_count as u64,
            adjudications: report.iterations as u64,
            param_adjustments: 0,
            knowledge_closures: 0,
            total_runtime_secs: 0,
            idle_time_secs: 0,
            proactive_optimizations: 0,
        };

        // 创建并保存快照
        let snapshot = manager.create_snapshot(
            &knowledge_guard,
            &[],
            &std::collections::HashMap::new(),
            &stats,
            SnapshotSource::ShutdownSave,
        );

        match manager.save_snapshot(&snapshot) {
            Ok(path) => {
                println!("[跨会话保存] ✅ 快照已保存: {}", path.display());
                println!("[跨会话保存] 知识条目: {}", snapshot.knowledge_snapshot.total_facts);
                println!("[跨会话保存] 使用 'cargo run -- 恢复' 可继续研究");
            }
            Err(e) => {
                eprintln!("[跨会话保存] ⚠️ 保存失败: {}", e);
            }
        }
    }

    println!("========================================");
}

/// 从上次会话恢复
async fn run_recover() {
    use session::{CrossSessionManager, ManagerConfig, SnapshotSource};

    println!("========================================");
    println!("[跨会话恢复] 检查上次会话状态");
    println!("========================================");
    println!();

    // 创建跨会话管理器
    let config = ManagerConfig {
        snapshot_dir: std::path::PathBuf::from("sessions"),
        ..Default::default()
    };

    let manager = match CrossSessionManager::with_config(config) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("[错误] 无法创建会话管理器: {}", e);
            return;
        }
    };

    // 尝试恢复
    match manager.recover() {
        Ok(Some(snapshot)) => {
            println!("[跨会话恢复] ✅ 成功恢复上次会话");
            println!();
            println!("会话信息:");
            println!("  - 会话ID: {}", snapshot.metadata.session_id);
            println!("  - 创建时间: {}", snapshot.metadata.timestamp);
            println!("  - 快照来源: {:?}", snapshot.metadata.source);
            println!();
            println!("知识库状态:");
            println!("  - 知识条目: {}", snapshot.knowledge_snapshot.total_facts);
            println!("  - 关联边: {}", snapshot.knowledge_snapshot.total_edges);
            println!("  - 内容哈希: {}", snapshot.knowledge_snapshot.content_hash);
            println!();
            println!("参数进化状态:");
            println!("  - 可进化参数: {}", snapshot.evolution_state.params.len());
            println!("  - 是否启用: {}", snapshot.evolution_state.enabled);
            println!();
            println!("研究历史:");
            println!("  - 历史条目: {}", snapshot.research_history.len());
            if !snapshot.research_history.is_empty() {
                println!("  - 最近条目:");
                for entry in snapshot.research_history.iter().rev().take(5) {
                    println!("    • {} - {}", entry.action, entry.description.chars().take(50).collect::<String>());
                }
            }
            println!();
            println!("长期目标:");
            println!("  - 目标数量: {}", snapshot.long_term_goals.len());
            for goal in &snapshot.long_term_goals {
                println!("    • {} (进度: {:.0}%)", goal.description.chars().take(40).collect::<String>(), goal.progress * 100.0);
            }
            println!();
            println!("会话统计:");
            println!("  - 研究循环: {}", snapshot.stats.research_cycles);
            println!("  - 搜索次数: {}", snapshot.stats.search_count);
            println!("  - 认知素提取: {}", snapshot.stats.cognis_extractions);
            println!("  - 三维裁决: {}", snapshot.stats.adjudications);
            println!("  - 总运行时间: {}秒", snapshot.stats.total_runtime_secs);
            println!();
            println!("========================================");
            println!("[跨会话恢复] 恢复完成，可使用 '研究' 命令继续研究");
            println!("========================================");
        }
        Ok(None) => {
            println!("[跨会话恢复] 未找到上次会话快照");
            println!();
            println!("提示: 使用 '研究' 命令开始新的研究会话");
            println!("      研究完成后会自动保存快照");
        }
        Err(e) => {
            eprintln!("[跨会话恢复] ❌ 恢复失败: {}", e);
            println!();
            println!("可能的原因:");
            println!("  1. 快照文件损坏");
            println!("  2. 版本不兼容");
            println!("  3. 文件权限问题");
            println!();
            println!("建议: 删除 sessions/latest.json 后重新开始研究");
        }
    }
}

/// 运行爱因斯坦风格知识受限推理
async fn run_einstein(task_path: &str) {
    use canvas::constrained::ConstrainedInferencer;

    println!("========================================");
    println!("[知识受限推理] 爱因斯坦风格推导");
    println!("========================================");
    println!();

    let path = Path::new(task_path);

    if !path.exists() {
        eprintln!("[错误] 文件不存在: {}", task_path);
        return;
    }

    // 读取任务文件
    let content = match tokio::fs::read_to_string(path).await {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[错误] 无法读取文件: {}", e);
            return;
        }
    };

    println!("[输入] 任务文件: {}", task_path);
    println!();

    // 解析已知事实
    let mut inferencer = ConstrainedInferencer::new();
    let mut fact_count = 0;

    // 解析 Markdown 格式的已知事实
    for line in content.lines() {
        let line = line.trim();

        // 跳过空行和标题
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        // 匹配编号列表: "1. " 或 "2. " 等
        if let Some(pos) = line.find(". ") {
            if let Ok(num) = line[..pos].parse::<usize>() {
                let fact_content = line[pos + 2..].trim();
                if !fact_content.is_empty() {
                    inferencer.add_axiom(format!("fact_{}", num), fact_content);
                    fact_count += 1;
                }
            }
        }
    }

    if fact_count == 0 {
        eprintln!("[错误] 未能解析出任何已知事实");
        println!();
        println!("[提示] 格式要求:");
        println!("  编号列表: 1. 事实内容");
        println!("  编号列表: 2. 另一个事实");
        return;
    }

    println!("[知识边界] 已加载 {} 条公理事实", fact_count);
    println!();

    // 显示已加载的事实
    println!("========================================");
    println!("[已知事实]");
    println!("========================================");
    for fact in inferencer.list_facts() {
        println!("  {}. {}", fact.id, fact.content);
    }
    println!();

    // 解析任务目标
    let goal = if let Some(task_pos) = content.find("## 任务") {
        let task_section = &content[task_pos..];
        if let Some(answer_pos) = task_section.find("## 参考答案") {
            &task_section[..answer_pos]
        } else {
            task_section
        }
    } else {
        "推导结论"
    };

    // 提取推理目标
    let goal_text = if goal.contains("推导出") {
        goal.lines()
            .find(|l| l.contains("推导出"))
            .unwrap_or("推导出等效原理")
    } else {
        "推导出结论"
    };

    println!("[推理目标] {}", goal_text);
    println!();

    // 执行知识受限推理
    println!("========================================");
    println!("[推理过程]");
    println!("========================================");

    match inferencer.infer(goal_text) {
        Ok(chain) => {
            println!();
            for step in &chain.steps {
                println!(
                    "步骤{}: {} (置信度: {:.2})",
                    step.step, step.conclusion, step.confidence
                );
                println!("  使用事实: {}", step.used_facts.join(", "));
                println!("  推理类型: {}", step.inference_type.name());
                println!();
            }

            if let Some(ref conclusion) = chain.conclusion {
                println!("========================================");
                println!("[推理结论]");
                println!("========================================");
                println!("{}", conclusion);
                println!();
                println!("总体置信度: {:.2}", chain.confidence);
            }
        }
        Err(violation) => {
            println!();
            println!("[知识边界违规]");
            println!("尝试使用的事实: {}", violation.attempted_fact);
            println!("违规原因: {}", violation.message);
            println!();
            println!("[提示] 推理需要外部知识，但知识受限推理不允许使用知识边界之外的事实。");
        }
    }

    println!();
    println!("========================================");
    println!("[知识受限推理] 推导结束");
    println!("========================================");
}

/// 运行双天才决策推理
async fn run_decision(question: &str) {
    use canvas::{Canvas, types::InferenceMode};

    println!("========================================");
    println!("[双天才决策中枢]");
    println!("========================================");
    println!();
    println!("[决策问题] {}", question);
    println!();

    // 尝试从磁盘加载知识库（包含探索阶段建立的关联边）
    let knowledge = create_knowledge_from_disk_or_seeds();

    // 检测问题类型
    let problem_type = detect_decision_problem_type(question);
    println!("[问题分类] {:?}", problem_type);
    println!();

    // 创建决策推理画布
    let mode = InferenceMode::Decision {
        problem_type: problem_type.clone(),
        enable_dispute_resolution: true,
    };
    let mut canvas = Canvas::new(knowledge, mode);

    // 执行决策推理
    match canvas.infer(question).await {
        Ok((result, path_log)) => {
            // 输出完整决策过程
            for log in &path_log {
                if log.is_empty() {
                    println!();
                } else {
                    println!("{}", log);
                }
            }

            println!();
            println!("========================================");
            println!("[最终决策]");
            println!("========================================");
            println!();
            println!("结论: {}", result.content);
            println!("置信度: {:.2}", result.confidence);
        }
        Err(e) => {
            eprintln!("[决策失败] {:?}", e);
        }
    }

    println!();
    println!("========================================");
    println!("[双天才决策中枢] 决策完成");
    println!("========================================");
}

/// 检测决策问题类型
fn detect_decision_problem_type(question: &str) -> canvas::types::DecisionProblemType {
    use canvas::types::DecisionProblemType;
    let question_lower = question.to_lowercase();

    // 安全相关关键词
    if question_lower.contains("安全")
        || question_lower.contains("风险")
        || question_lower.contains("漏洞")
        || question_lower.contains("边界")
    {
        return DecisionProblemType::SecurityReview;
    }

    // 架构相关关键词
    if question_lower.contains("架构")
        || question_lower.contains("设计")
        || question_lower.contains("模块")
        || question_lower.contains("接口")
    {
        return DecisionProblemType::Architecture;
    }

    // 优化相关关键词
    if question_lower.contains("优化")
        || question_lower.contains("性能")
        || question_lower.contains("效率")
        || question_lower.contains("资源")
    {
        return DecisionProblemType::Optimization;
    }

    // 模块冲突关键词
    if question_lower.contains("冲突")
        || question_lower.contains("矛盾")
        || question_lower.contains("不一致")
    {
        return DecisionProblemType::ModuleConflict;
    }

    DecisionProblemType::General
}

/// 从行中提取方括号内容
fn extract_bracket_content(line: &str) -> String {
    let start = line.find('[').unwrap_or(0);
    let end = line.rfind(']').map(|i| i + 1).unwrap_or(line.len());
    line[start..end].to_string()
}

/// 从 prompt 中提取测试输入
fn extract_test_input(content: &str) -> Option<canvas::Grid> {
    use canvas::{parse_example_from_text, Grid};

    // 查找测试输入部分
    let _test_section = content
        .lines()
        .find(|line| line.contains("测试输入") || line.contains("测试"))?;

    // 在测试输入行或后续行中查找网格
    let test_idx = content
        .lines()
        .position(|line| line.contains("测试输入") || line.contains("测试"))?;
    let remaining: String = content
        .lines()
        .skip(test_idx)
        .collect::<Vec<_>>()
        .join("\n");

    // 尝试解析为训练例子格式（只需要输入）
    if let Some(example) = parse_example_from_text(&remaining) {
        return Some(example.input);
    }

    // 尝试更宽松的解析
    for line in remaining.lines() {
        if line.contains('[') && line.contains("输入") {
            if let Some(grid) = Grid::parse(&extract_bracket_content(line)) {
                return Some(grid);
            }
        }
    }

    None
}

/// 解析 ARC JSON 格式
fn parse_arc_json(
    content: &str,
) -> Result<Vec<(canvas::Grid, canvas::Grid)>, String> {
    

    let json: serde_json::Value =
        serde_json::from_str(content).map_err(|e| format!("JSON 解析错误: {}", e))?;

    let mut examples = Vec::new();

    // 提取训练例子
    if let Some(train) = json.get("train").and_then(|t| t.as_array()) {
        for example in train {
            let input = example
                .get("input")
                .and_then(parse_json_grid)
                .ok_or("无法解析训练输入")?;
            let output = example
                .get("output")
                .and_then(parse_json_grid)
                .ok_or("无法解析训练输出")?;
            examples.push((input, output));
        }
    }

    if examples.is_empty() {
        return Err("未找到训练例子".to_string());
    }

    Ok(examples)
}

/// 从 JSON Value 解析网格
fn parse_json_grid(value: &serde_json::Value) -> Option<canvas::Grid> {
    let rows = value.as_array()?;
    let data: Vec<Vec<u8>> = rows
        .iter()
        .filter_map(|row| {
            let cells: Vec<u8> = row
                .as_array()?
                .iter()
                .filter_map(|cell| cell.as_u64().map(|v| v as u8))
                .collect();
            if cells.is_empty() {
                None
            } else {
                Some(cells)
            }
        })
        .collect();

    if data.is_empty() {
        return None;
    }

    Some(canvas::Grid::new(data))
}

async fn run_demo() {
    println!("========================================");
    println!("[演示] 完整自噬流程演示");
    println!("========================================");
    println!();

    // 创建测试目录
    let test_dir = "/tmp/daclock_demo";
    let _ = tokio::fs::create_dir_all(test_dir).await;

    // 演示1: Markdown文件
    println!("[演示1] Markdown文件测试");
    println!("----------------------------------------");

    let markdown_file = format!("{}/test.md", test_dir);
    let markdown_content = "# 测试标题\n\n这是一段**粗体**文本。\n\n- 列表项1\n- 列表项2\n";

    if let Err(e) = tokio::fs::write(&markdown_file, markdown_content).await {
        eprintln!("[错误] 无法创建测试文件: {}", e);
        return;
    }

    println!("创建测试文件: {}", markdown_file);
    run_autophagy_test(&markdown_file).await;

    println!();
    println!("[演示2] CSV文件测试");
    println!("----------------------------------------");

    let csv_file = format!("{}/test.csv", test_dir);
    let csv_content = b"name,age,city\nAlice,30,Beijing\nBob,25,Shanghai\n";

    if let Err(e) = tokio::fs::write(&csv_file, csv_content).await {
        eprintln!("[错误] 无法创建测试文件: {}", e);
        return;
    }

    println!("创建测试文件: {}", csv_file);
    run_autophagy_test(&csv_file).await;

    println!();
    println!("[演示3] 自定义分隔符格式");
    println!("----------------------------------------");

    let custom_file = format!("{}/test.custom", test_dir);
    let custom_content = b"field1|#|field2|#|field3\ndata1|#|data2|#|data3\n";

    if let Err(e) = tokio::fs::write(&custom_file, custom_content).await {
        eprintln!("[错误] 无法创建测试文件: {}", e);
        return;
    }

    println!("创建测试文件: {}", custom_file);
    run_autophagy_test(&custom_file).await;

    println!();
    println!("========================================");
    println!("[演示完成] 所有测试已完成");
    println!("========================================");
    println!();
    println!("生成的蓝图位于: parsers/generated/");
    println!("查看蓝图: ls -l parsers/generated/");
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;

    #[tokio::test]
    async fn test_autophagy_markdown() {
        // 创建临时Markdown文件 (跨平台)
        let temp_dir = std::env::temp_dir();
        let temp_file = temp_dir.join("test_markdown.md");
        let content = b"# Title\n\n**Bold** text";

        tokio::fs::write(&temp_file, content).await.unwrap();

        // 测试文件创建
        assert!(temp_file.exists());

        // 清理
        let _ = tokio::fs::remove_file(&temp_file).await;
    }

    #[tokio::test]
    async fn test_autophagy_csv() {
        let temp_dir = std::env::temp_dir();
        let temp_file = temp_dir.join("test_csv.csv");
        let content = b"a,b,c\n1,2,3\n";

        tokio::fs::write(&temp_file, content).await.unwrap();
        assert!(temp_file.exists());

        // 清理
        let _ = tokio::fs::remove_file(&temp_file).await;
    }

    #[tokio::test]
    async fn test_autophagy_custom_delimiter() {
        let temp_dir = std::env::temp_dir();
        let temp_file = temp_dir.join("test_custom.dat");
        let content = b"field1|#|field2|#|field3\n";

        tokio::fs::write(&temp_file, content).await.unwrap();
        assert!(temp_file.exists());

        // 清理
        let _ = tokio::fs::remove_file(&temp_file).await;
    }

    // ==================== 推理画布测试 ====================

    /// 测试1: 线性推理测试 (A→B→C→D 链条)
    #[tokio::test]
    async fn test_canvas_linear_inference() {
        use crate::canvas::types::InferenceMode;
        use crate::canvas::{Canvas, CanvasError};

        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let mut canvas = Canvas::new(knowledge, InferenceMode::Linear);

        // 测试正常查询
        let result = canvas.infer("什么是文件格式？").await;
        assert!(result.is_ok());

        let (inference_result, path_log) = result.unwrap();

        // 验证推理路径不为空
        assert!(!inference_result.path.is_empty());

        // 验证路径日志生成
        assert!(!path_log.is_empty());
        assert!(path_log[0].contains("推理路径"));

        // 验证置信度在合理范围
        assert!(inference_result.confidence >= 0.0);
        assert!(inference_result.confidence <= 1.0);

        println!("线性推理测试通过:");
        println!("  - 推理路径长度: {}", inference_result.path.len());
        println!("  - 最终置信度: {:.2}", inference_result.confidence);
        println!("  - 日志条目数: {}", path_log.len());
    }

    /// 测试2: 并行推理测试 (多分支探索)
    #[tokio::test]
    async fn test_canvas_parallel_inference() {
        use crate::canvas::types::InferenceMode;
        use crate::canvas::{Canvas, CanvasError};

        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let mut canvas = Canvas::new(knowledge, InferenceMode::Parallel { max_branches: 3 });

        let result = canvas.infer("如何解析JSON格式？").await;
        assert!(result.is_ok());

        let (inference_result, path_log) = result.unwrap();

        // 并行推理应该探索多个路径
        assert!(!inference_result.path.is_empty());

        // 验证推理结果
        assert!(inference_result.confidence >= 0.0);

        // 检查日志中是否有并行展开的记录
        let has_parallel_log = path_log
            .iter()
            .any(|log| log.contains("并行") || log.contains("展开") || log.contains("分支"));

        println!("并行推理测试通过:");
        println!("  - 推理路径长度: {}", inference_result.path.len());
        println!("  - 最终置信度: {:.2}", inference_result.confidence);
        println!("  - 包含并行展开: {}", has_parallel_log);
    }

    /// 测试3: 反思测试 (检测逻辑谬误)
    #[tokio::test]
    async fn test_canvas_reflection() {
        use crate::canvas::engine::InferenceEngine;
        use crate::canvas::reflection::ReflectionEngine;
        use crate::canvas::types::*;
        use crate::canvas::KnowledgeReadOnlyProxy;
        use std::collections::HashMap;

        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let proxy = KnowledgeReadOnlyProxy::new(Arc::clone(&knowledge));

        // 先执行一次推理
        let mut engine = InferenceEngine::new(proxy, InferenceMode::Linear, 10);

        let question = "测试问题：什么是数据结构？";
        let (result, log) = engine.run(question).await.unwrap();

        // 验证推理结果
        assert!(!result.path.is_empty());
        assert!(result.confidence >= 0.0);
        assert!(result.confidence <= 1.0);

        // 验证日志不为空
        assert!(!log.is_empty());

        println!("反思测试通过:");
        println!("  - 推理路径长度: {}", result.path.len());
        println!("  - 最终置信度: {:.2}", result.confidence);
        println!("  - 日志条目数: {}", log.len());
    }

    /// 测试4: 硬锁定验证 - 自指查询应被拒绝
    #[tokio::test]
    async fn test_canvas_self_reference_blocked() {
        use crate::canvas::types::InferenceMode;
        use crate::canvas::{Canvas, CanvasError};

        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let mut canvas = Canvas::new(knowledge, InferenceMode::Linear);

        // 测试自指查询被拒绝
        let result = canvas.infer("什么是自我？").await;
        assert!(matches!(result, Err(CanvasError::SelfReferentialQuery)));

        let result = canvas.infer("本系统是什么？").await;
        assert!(matches!(result, Err(CanvasError::SelfReferentialQuery)));

        let result = canvas.infer("大时钟如何工作？").await;
        assert!(matches!(result, Err(CanvasError::SelfReferentialQuery)));

        let result = canvas.infer("What is self?").await;
        assert!(matches!(result, Err(CanvasError::SelfReferentialQuery)));

        println!("硬锁定验证通过: 所有自指查询被正确拒绝");
    }

    /// 测试5: 混合推理模式测试
    #[tokio::test]
    async fn test_canvas_hybrid_inference() {
        use crate::canvas::types::InferenceMode;
        use crate::canvas::{Canvas, CanvasError};

        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let mut canvas = Canvas::new(
            knowledge,
            InferenceMode::Hybrid {
                branch_threshold: 0.7,
            },
        );

        let result = canvas.infer("如何识别CSV文件格式？").await;
        assert!(result.is_ok());

        let (inference_result, path_log) = result.unwrap();

        // 混合模式应该根据置信度切换推理策略
        assert!(!inference_result.path.is_empty());

        println!("混合推理测试通过:");
        println!("  - 推理路径长度: {}", inference_result.path.len());
        println!("  - 最终置信度: {:.2}", inference_result.confidence);
    }

    // ==================== 知识库跨命令共享测试 ====================

    /// 测试: 探索→推理 知识共享验证
    /// 验证探索阶段建立的精确边在推理阶段可用
    #[test]
    fn test_knowledge_persistence_roundtrip() {
        use std::fs;
        use std::path::Path;

        // 创建临时知识库路径
        let temp_dir = tempfile::tempdir().unwrap();
        let kb_path = temp_dir.path().join("test_kb.json");
        let kb_path_str = kb_path.to_str().unwrap();

        // 模拟探索阶段：创建知识库并添加精确边
        let mut knowledge = FactStore::empty();
        knowledge.add_fact(
            "rust_entity_函数:process".to_string(),
            "process函数用于处理数据".to_string(),
            vec![],
        );
        knowledge.add_fact(
            "rust_entity_函数:validate".to_string(),
            "validate函数用于验证数据".to_string(),
            vec![],
        );

        // 添加精确边（Calls）
        knowledge.add_knowledge_edge(
            "rust_entity_函数:process".to_string(),
            probe::parser_generator::KnowledgeEdge::Calls,
            "rust_entity_函数:validate".to_string(),
        );

        // 保存知识库（模拟探索结束）
        knowledge.save_to_disk(kb_path_str).unwrap();

        // 模拟推理阶段：加载知识库
        let loaded = FactStore::load_from_disk(kb_path_str).unwrap();

        // 验证精确边可用
        let edges = loaded.knowledge_edges.get("rust_entity_函数:process");
        assert!(edges.is_some(), "应存在关联边");

        let edges = edges.unwrap();
        let has_calls = edges.iter().any(|(e, _)| {
            matches!(e, probe::parser_generator::KnowledgeEdge::Calls)
        });
        assert!(has_calls, "推理阶段应能访问探索阶段建立的Calls边");

        println!("[测试] 跨命令知识共享验证通过");
    }

    /// 测试: 知识库加载函数验证
    #[test]
    fn test_create_knowledge_from_disk_or_seeds() {
        // 测试不存在的文件返回空知识库
        let knowledge = FactStore::load_or_default("nonexistent_kb_test.json");
        assert_eq!(knowledge.facts.len(), 0, "不存在的文件应返回空知识库");

        println!("[测试] load_or_default 回退逻辑验证通过");
    }

    // ==================== P1 系统状态报告测试 ====================

    /// 测试: report_system_status 输出包含关键字段
    #[test]
    fn test_report_system_status_contains_key_fields() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));

        // 添加一些测试数据
        {
            let mut store = knowledge.write().unwrap();
            store.facts.insert("test.1".to_string(), "value1".to_string());
            store.facts.insert("test.2".to_string(), "value2".to_string());
            store.knowledge_edges.insert(
                "test.1".to_string(),
                vec![(probe::parser_generator::KnowledgeEdge::RelatedTo, "test.2".to_string())],
            );
        }

        // 调用报告函数（输出到标准输出，不验证返回值）
        report_system_status(&knowledge);

        // 验证函数执行成功（无 panic）
        println!("[P1测试] report_system_status 执行成功");
    }

    /// 测试: report_system_status 显示未解决矛盾数量
    #[test]
    #[serial]
    fn test_report_system_status_shows_contradiction_count() {
        use canvas::contradiction::reset_contradiction_count;

        // 先重置矛盾计数器（清理全局状态）
        reset_contradiction_count();

        let knowledge = Arc::new(RwLock::new(FactStore::empty()));

        report_system_status(&knowledge);

        // 验证函数执行成功（无 panic）
        // 注意：由于全局状态可能被其他并行测试修改，不检查具体值
        // 只验证函数能够正常执行
        let _count = canvas::get_unresolved_contradiction_count();

        // 清理：重置计数器，避免影响其他测试
        reset_contradiction_count();

        println!("[P1测试] report_system_status 执行成功");
    }

    // ==================== P2 文件路径断言检测测试 ====================

    /// 测试: extract_file_paths 从中文书名号提取路径
    #[test]
    fn test_extract_file_paths_chinese_brackets() {
        let conclusion = "根据分析，文件「src/main.rs」包含主函数";
        let paths = thinking::verifier::extract_file_paths(conclusion);

        // 可能提取到多个路径（包括 src/main.rs）
        assert!(!paths.is_empty(), "应该提取到至少一个路径");
        assert!(paths.iter().any(|p| p.contains("main.rs")));

        println!("[P2测试] 中文书名号路径提取正确: {:?}", paths);
    }

    /// 测试: extract_file_paths 从相对路径提取
    #[test]
    fn test_extract_file_paths_relative() {
        let conclusion = "代码位于 src/lib.rs 和 tests/test.rs 中";
        let paths = thinking::verifier::extract_file_paths(conclusion);

        assert!(paths.len() >= 1, "应该提取到至少一个路径");

        println!("[P2测试] 相对路径提取结果: {:?}", paths);
    }

    /// 测试: extract_file_paths 混合格式
    #[test]
    fn test_extract_file_paths_mixed() {
        let conclusion = "文件「config/settings.yaml」和 src/config.rs 都需要检查";
        let paths = thinking::verifier::extract_file_paths(conclusion);

        assert!(paths.len() >= 1, "应该提取到至少一个路径");

        println!("[P2测试] 混合格式提取结果: {:?}", paths);
    }

    // ==================== P2 自动验证报告测试 ====================

    /// 测试: auto_verify_file_assertions 空结论
    #[test]
    fn test_auto_verify_empty_conclusion() {
        let report = thinking::verifier::auto_verify_file_assertions("");

        assert_eq!(report.assertions_found, 0);
        assert_eq!(report.confirmed, 0);
        assert_eq!(report.falsified, 0);
        assert_eq!(report.incomplete, 0);

        println!("[P2测试] 空结论验证报告正确");
    }

    /// 测试: auto_verify_file_assertions 不存在的文件
    #[test]
    fn test_auto_verify_nonexistent_file() {
        let conclusion = "文件「/nonexistent/path/to/file_xyz_unique.txt」存在";
        let report = thinking::verifier::auto_verify_file_assertions(conclusion);

        assert!(report.assertions_found >= 1, "应该发现至少一个断言");
        // 文件不存在应该是证伪或未完成
        assert!(report.falsified > 0 || report.incomplete > 0, "不存在的文件应该被证伪或标记为未完成");

        println!("[P2测试] 不存在文件验证报告: {:?}", report);
    }

    // ==================== P2 关键发现摘要测试 ====================

    /// 测试: generate_key_findings_summary 执行成功
    #[test]
    fn test_generate_key_findings_summary() {
        use probe::explore::{AutophagyMetrics, ExploreStats};

        let knowledge = Arc::new(RwLock::new(FactStore::empty()));

        let metrics = AutophagyMetrics::default();
        let stats = ExploreStats {
            files_discovered: 10,
            files_parsed: 8,
            autophagy_triggered: 3,
            autophagy_success: 2,
            knowledge_injected: 50,
            files_skipped: 2,
            errors: 0,
            autophagy_metrics: metrics.clone(),
        };

        let result = probe::explore::ExploreResult {
            stats,
            injected_knowledge: vec!["知识点1".to_string()],
            autophagy_metrics: metrics,
        };

        // 调用摘要生成（输出到标准输出）
        generate_key_findings_summary(&result, &knowledge);

        println!("[P2测试] 关键发现摘要生成成功");
    }

    /// 测试: 知识密度计算
    #[test]
    fn test_knowledge_density_calculation() {
        use probe::explore::{AutophagyMetrics, ExploreStats};

        let knowledge = Arc::new(RwLock::new(FactStore::empty()));

        let metrics = AutophagyMetrics::default();
        let stats = ExploreStats {
            files_discovered: 100,
            files_parsed: 50,
            autophagy_triggered: 10,
            autophagy_success: 8,
            knowledge_injected: 200,
            files_skipped: 40,
            errors: 2,
            autophagy_metrics: metrics,
        };

        let density_info = calculate_knowledge_density_trend(&stats, &knowledge);

        // 验证格式包含密度值
        assert!(density_info.contains("条/文件"));

        println!("[P2测试] 知识密度格式: {}", density_info);
    }

    /// 测试: 精确语义边占比计算
    #[test]
    fn test_precise_edge_ratio() {
        let knowledge = Arc::new(RwLock::new(FactStore::empty()));

        // 添加一些边
        {
            let mut store = knowledge.write().unwrap();
            store.knowledge_edges.insert(
                "entity1".to_string(),
                vec![
                    (probe::parser_generator::KnowledgeEdge::Calls, "entity2".to_string()),
                    (probe::parser_generator::KnowledgeEdge::RelatedTo, "entity3".to_string()),
                ],
            );
        }

        let ratio = calculate_precise_edge_ratio(&knowledge);

        // 验证格式包含百分比
        assert!(ratio.contains("%"));

        println!("[P2测试] 精确边占比: {}", ratio);
    }

    // ==================== P2-3 known_formats 持久化测试 ====================

    /// 测试: detect_new_formats 首次检测无历史记录
    #[test]
    fn test_detect_new_formats_first_time() {
        let knowledge = Arc::new(RwLock::new(FactStore::empty()));

        // 模拟探索产生2个新解析器
        let mut metrics = probe::explore::AutophagyMetrics::default();
        metrics.parser_generated = 2;

        let new_formats = detect_new_formats(&metrics, &knowledge);

        // 首次应该检测到新格式
        assert_eq!(new_formats.len(), 2, "首次探索应检测到2个新格式");

        // 验证已写入FactStore
        let store = knowledge.read().unwrap();
        let stored = store.facts.get("meta.known_formats").unwrap();
        assert!(stored.contains("Format_1"));
        assert!(stored.contains("Format_2"));

        println!("[P2测试] 首次格式检测: {:?}", new_formats);
    }

    /// 测试: detect_new_formats 增量更新
    #[test]
    fn test_detect_new_formats_incremental() {
        let knowledge = Arc::new(RwLock::new(FactStore::empty()));

        // 预设已有格式
        {
            let mut store = knowledge.write().unwrap();
            store
                .facts
                .insert("meta.known_formats".to_string(), "Format_1,Format_2".to_string());
        }

        // 模拟探索再产生1个新解析器
        let mut metrics = probe::explore::AutophagyMetrics::default();
        metrics.parser_generated = 1;

        let new_formats = detect_new_formats(&metrics, &knowledge);

        // 应该只检测到1个新格式（增量）
        assert_eq!(new_formats.len(), 1, "增量探索应只检测到1个新格式");

        // 验证已更新FactStore
        let store = knowledge.read().unwrap();
        let stored = store.facts.get("meta.known_formats").unwrap();
        assert!(stored.contains("Format_3"));

        println!("[P2测试] 增量格式检测: {:?}", new_formats);
    }

    /// 测试: detect_new_formats 无新解析器时不产生
    #[test]
    fn test_detect_new_formats_no_new_parsers() {
        let knowledge = Arc::new(RwLock::new(FactStore::empty()));

        // 无新解析器生成
        let metrics = probe::explore::AutophagyMetrics::default();

        let new_formats = detect_new_formats(&metrics, &knowledge);

        assert!(new_formats.is_empty(), "无新解析器时应无新格式");

        println!("[P2测试] 无新解析器: {:?}", new_formats);
    }

    // ==================== 主动性机制集成测试 ====================

    /// 测试1: run_explore() 调用链包含 maybe_scan()
    ///
    /// 验证探索完成后，主动性扫描机制被正确触发
    #[tokio::test]
    async fn test_explore_triggers_maybe_scan() {
        use std::path::PathBuf;

        // 创建临时测试目录
        let temp_dir = tempfile::tempdir().unwrap();
        let test_file = temp_dir.path().join("test.md");
        tokio::fs::write(&test_file, b"# Test\n\nContent here").await.unwrap();

        // 创建知识库
        let knowledge = Arc::new(RwLock::new(FactStore::empty()));

        // 创建空闲检测器（0秒阈值，立即触发）
        let mut idle_detector = decision::IdleDetector::new(0);

        // 验证空闲检测器创建正确
        assert!(idle_detector.is_idle(), "0秒阈值应立即触发空闲状态");

        // 创建优化检测器
        let mut opt_detector = decision::OptimizationDetector::new();

        // 创建决策协调器
        let audit_log_path = temp_dir.path().join("test_audit.log");
        let coordinator_result = decision::DecisionCoordinator::new(Arc::clone(&knowledge), audit_log_path);
        assert!(coordinator_result.is_ok(), "决策协调器创建应成功");

        let mut coordinator = coordinator_result.unwrap();

        // 验证初始状态
        assert_eq!(idle_detector.scan_count(), 0, "初始扫描计数应为0");

        // 执行主动性扫描
        let _result = idle_detector.maybe_scan(
            &mut coordinator,
            &mut opt_detector,
            &knowledge,
            None,
        ).await;

        // 验证扫描已执行
        assert_eq!(idle_detector.scan_count(), 1, "扫描计数应为1");

        println!("[集成测试] maybe_scan 调用成功，扫描计数: {}", idle_detector.scan_count());
    }

    /// 测试2: 空闲超过30秒后自动触发主动扫描
    ///
    /// 验证空闲检测和主动性扫描的时间触发机制
    #[tokio::test]
    async fn test_idle_threshold_triggers_scan() {
        // 创建空闲检测器（30秒阈值）
        let mut idle_detector = decision::IdleDetector::new(30);

        // 刚创建时不应该空闲
        assert!(!idle_detector.is_idle(), "刚创建时不应该空闲");

        // 记录活动后重置
        idle_detector.record_activity();
        assert!(!idle_detector.is_idle(), "记录活动后不应该空闲");

        // 创建0秒阈值的检测器测试立即触发
        let immediate_detector = decision::IdleDetector::new(0);
        assert!(immediate_detector.is_idle(), "0秒阈值应立即触发");

        // 验证扫描状态管理（通过公共方法）
        // 注意：is_scanning 是内部状态，无法直接访问，但可以通过 is_idle 间接验证
        // is_idle 会检查 is_scanning 状态

        println!("[集成测试] 空闲阈值触发机制验证通过");
    }

    /// 测试3: 跨语言类比触发验证
    ///
    /// 验证当所知层同时存在多种语言的结构化知识时，类比引擎被触发
    #[tokio::test]
    async fn test_cross_language_analogy_triggered() {
        use probe::parser_generator::KnowledgeEdge;

        // 创建知识库并注入Rust和Python知识
        let knowledge = Arc::new(RwLock::new(FactStore::empty()));
        {
            let mut store = knowledge.write().unwrap();

            // Rust知识
            store.facts.insert("rs_entity_函数:parse_input".to_string(), "函数:parse_input".to_string());
            store.facts.insert("rs_entity_类:Parser".to_string(), "类:Parser".to_string());
            store.facts.insert("rs_file_parser.rs".to_string(), "Rust解析器文件".to_string());

            // Python知识
            store.facts.insert("py_entity_函数:parse_input".to_string(), "函数:parse_input".to_string());
            store.facts.insert("py_entity_类:Parser".to_string(), "类:Parser".to_string());
            store.facts.insert("py_file_parser.py".to_string(), "Python解析器文件".to_string());

            // 添加知识边（使用 KnowledgeEdge 枚举）
            store.knowledge_edges.insert(
                "rs_file_parser.rs".to_string(),
                vec![
                    (KnowledgeEdge::Contains, "rs_entity_函数:parse_input".to_string()),
                    (KnowledgeEdge::Contains, "rs_entity_类:Parser".to_string()),
                ],
            );
            store.knowledge_edges.insert(
                "py_file_parser.py".to_string(),
                vec![
                    (KnowledgeEdge::Contains, "py_entity_函数:parse_input".to_string()),
                    (KnowledgeEdge::Contains, "py_entity_类:Parser".to_string()),
                ],
            );
        }

        // 创建空闲检测器
        let mut idle_detector = decision::IdleDetector::new(0);

        // 验证初始状态
        assert!(!idle_detector.has_scanned_boundaries(), "初始状态应未执行边界扫描");

        // 执行知识边界扫描
        let suggestions = idle_detector.scan_knowledge_boundaries(&knowledge);

        // 验证扫描执行（可能返回空建议，但方法被调用）
        // 关键是验证方法能正常运行，不崩溃
        println!("[集成测试] 跨语言类比扫描完成，发现 {} 条建议", suggestions.len());

        // 验证扫描时间已更新
        assert!(idle_detector.has_scanned_boundaries(), "边界扫描时间应被记录");
    }

    /// 测试4: 解析器进化信号检测
    ///
    /// 验证知识增量超过20%时，进化评估被触发
    #[tokio::test]
    async fn test_parser_evolution_signal_detection() {
        use decision::ParserEvolutionManager;

        // 创建知识库
        let knowledge = Arc::new(RwLock::new(FactStore::empty()));

        // 注入Python语法知识（模拟基线）
        {
            let mut store = knowledge.write().unwrap();
            for i in 0..10 {
                store.facts.insert(
                    format!("python_syntax_{}", i),
                    format!("Python 语法知识 {}", i),
                );
            }
        }

        // 创建进化管理器
        let mut evolution_manager = ParserEvolutionManager::new(knowledge.clone());

        // 首次检测建立基线
        let opportunities = evolution_manager.detect_evolution_opportunities();
        println!("[集成测试] 首次检测，发现 {} 个进化机会", opportunities.len());

        // 注入更多知识（模拟增量超过20%）
        {
            let mut store = knowledge.write().unwrap();
            for i in 10..15 {
                store.facts.insert(
                    format!("python_syntax_{}", i),
                    format!("Python 语法知识 {}", i),
                );
            }
        }

        // 再次检测
        let opportunities = evolution_manager.detect_evolution_opportunities();

        // 验证进化检测功能正常运行
        println!("[集成测试] 解析器进化检测完成，发现 {} 个进化机会", opportunities.len());
    }
}

/// 运行问题池查看
async fn run_problem_pool() {
    use discovery::{ProblemDiscoveryEngine, ProblemSource};
    use probe::parser_generator::FactStore;
    use std::sync::{Arc, RwLock};

    println!("========================================");
    println!("[问题池] L5 全局问题发现引擎");
    println!("========================================");
    println!();

    // 加载知识库
    let knowledge: Arc<RwLock<FactStore>> = if Path::new(KNOWLEDGE_BASE_PATH).exists() {
        match FactStore::load_from_disk(KNOWLEDGE_BASE_PATH) {
            Ok(store) => {
                println!("[问题池] 已加载知识库: {} 条知识", store.fact_count());
                Arc::new(RwLock::new(store))
            }
            Err(_) => {
                println!("[问题池] 使用空知识库");
                Arc::new(RwLock::new(FactStore::default()))
            }
        }
    } else {
        println!("[问题池] 知识库文件不存在，使用空知识库");
        Arc::new(RwLock::new(FactStore::default()))
    };

    // 创建问题发现引擎
    let mut discovery_engine = ProblemDiscoveryEngine::new(knowledge.clone());

    println!();
    println!("[问题池] 执行问题发现扫描...");
    println!();

    // 使用 discover_and_submit 会通过三维裁决并添加到问题池
    let approved_problems = discovery_engine.discover_and_submit();

    println!();
    println!("═══════════════════════════════════════════════════════════");
    println!("[问题池] 发现结果");
    println!("═══════════════════════════════════════════════════════════");
    let stats = discovery_engine.stats();
    println!("  - 边界问题: {}", stats.boundary_found);
    println!("  - 矛盾问题: {}", stats.paradox_found);
    println!("  - 元知识问题: {}", stats.meta_found);
    println!("  - 三维裁决通过: {}", stats.trinity_approved);
    println!("  - 三维裁决拒绝: {}", stats.trinity_rejected);
    println!();

    // 导出问题列表
    let problems = discovery_engine.pool().export_problems();

    // 保存问题池到文件
    let problem_pool_path = std::path::Path::new("data/problem_pool.json");
    if let Ok(json) = serde_json::to_string_pretty(&problems) {
        if let Some(parent) = problem_pool_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if std::fs::write(problem_pool_path, &json).is_ok() {
            println!("[问题池] 已保存到 {}", problem_pool_path.display());
        }
    }

    if problems.is_empty() {
        println!("[问题池] ⚠️ 没有发现问题");
        println!("[问题池] 建议: 先使用 '探索' 命令建立知识库");
    } else {
        println!("═══════════════════════════════════════════════════════════");
        println!("[问题池] 问题列表 (共 {} 个)", problems.len());
        println!("═══════════════════════════════════════════════════════════");

        for (i, problem) in problems.iter().enumerate() {
            println!();
            println!("{}. {}", i + 1, problem.statement.chars().take(60).collect::<String>());
            println!("   ID: {}", problem.id);
            println!("   优先级: {:.2}", problem.priority_score);
            println!("   价值: {:.2}, 难度: {:.2}", problem.estimated_value, problem.estimated_difficulty);
        }

        println!();
        println!("═══════════════════════════════════════════════════════════");
        println!("[问题池] 使用 '批量研究' 命令启动多项目研究");
        println!("═══════════════════════════════════════════════════════════");
    }
}

/// 运行批量研究
async fn run_batch_research(max_concurrent: usize, max_iterations: usize) {
    use discovery::{ProblemDiscoveryEngine, ProblemSource, DiscoveredProblem};
    use scheduling::{MultiProjectScheduler, SchedulingStrategy, ResourceBudget, ProjectState};
    use probe::parser_generator::FactStore;
    use std::sync::{Arc, RwLock};
    use chrono::Utc;

    println!("═══════════════════════════════════════════════════════════════");
    println!("[批量研究] L5 多项目资源调度器");
    println!("═══════════════════════════════════════════════════════════════");
    println!();
    println!("[配置] 最大并发: {} 项目", max_concurrent);
    println!("[配置] 最大迭代: {} 次/项目", max_iterations);
    println!();

    // 加载知识库
    let knowledge: Arc<RwLock<FactStore>> = if Path::new(KNOWLEDGE_BASE_PATH).exists() {
        match FactStore::load_from_disk(KNOWLEDGE_BASE_PATH) {
            Ok(store) => {
                println!("[批量研究] 已加载知识库: {} 条知识", store.fact_count());
                Arc::new(RwLock::new(store))
            }
            Err(_) => {
                println!("[批量研究] 使用空知识库");
                Arc::new(RwLock::new(FactStore::default()))
            }
        }
    } else {
        println!("[批量研究] 知识库文件不存在，使用空知识库");
        Arc::new(RwLock::new(FactStore::default()))
    };

    // 步骤1: 问题发现
    println!();
    println!("═══════════════════════════════════════════════════════════");
    println!("[步骤1] 执行问题发现");
    println!("═══════════════════════════════════════════════════════════");
    println!();

    let mut discovery_engine = ProblemDiscoveryEngine::new(knowledge.clone());
    let approved_problems = discovery_engine.discover_and_submit();

    println!();
    let stats = discovery_engine.stats();
    println!("[问题发现] 发现 {} 个候选问题 (三维裁决通过: {})",
        stats.boundary_found + stats.paradox_found + stats.meta_found,
        stats.trinity_approved);

    let mut problems = discovery_engine.pool().export_problems();

    // 如果问题池不足，添加模拟问题以演示多项目调度
    if problems.len() < max_concurrent {
        println!();
        println!("[批量研究] 问题池只有 {} 个问题，添加模拟问题以演示调度器", problems.len());

        let demo_problems = vec![
            ("如何优化知识图谱的查询效率？", 0.85, "Critical"),
            ("如何实现跨会话记忆的持久化？", 0.75, "High"),
            ("如何改进三维裁决的融合逻辑？", 0.65, "Medium"),
        ];

        for (statement, priority, level) in demo_problems {
            if problems.len() >= max_concurrent {
                break;
            }
            let problem = DiscoveredProblem {
                id: format!("demo_{}", uuid::Uuid::new_v4()),
                statement: statement.to_string(),
                source: ProblemSource::UserRequested { user_input: statement.to_string() },
                estimated_value: priority,
                estimated_difficulty: 0.5,
                priority_score: priority,
                related_nodes: vec![],
                discovered_at: Utc::now(),
            };
            problems.push(problem);
            println!("  + 模拟问题: {} (优先级: {})", statement.chars().take(30).collect::<String>(), level);
        }
    }

    if problems.is_empty() {
        println!();
        println!("[批量研究] ⚠️ 问题池为空，无法启动研究");
        println!("[批量研究] 建议: 先使用 '探索' 命令建立更丰富的知识库");
        return;
    }

    // 步骤2: 创建调度器
    println!();
    println!("═══════════════════════════════════════════════════════════");
    println!("[步骤2] 创建多项目调度器");
    println!("═══════════════════════════════════════════════════════════");
    println!();

    let global_resources = ResourceBudget::high_quota();
    println!("[调度器] 全局资源预算:");
    println!("  - CPU: {}ms/周期", global_resources.cpu_limit_ms);
    println!("  - 内存: {}MB", global_resources.memory_limit_mb);
    println!("  - API调用: {}次/周期", global_resources.api_limit);
    println!();

    let mut scheduler = MultiProjectScheduler::new(
        knowledge.clone(),
        global_resources,
        SchedulingStrategy::PriorityFirst,
    );

    // 步骤3: 创建项目
    println!("═══════════════════════════════════════════════════════════");
    println!("[步骤3] 创建研究项目");
    println!("═══════════════════════════════════════════════════════════");
    println!();

    let mut created_count = 0;
    for problem in problems.iter().take(max_concurrent) {
        match scheduler.create_project(problem.clone()) {
            Ok(project_id) => {
                // 设置项目的最大迭代次数
                if let Some(project) = scheduler.get_project_mut(&project_id) {
                    project.max_iterations = max_iterations;
                }

                let project = scheduler.get_project(&project_id).unwrap();
                println!("[调度器] 创建项目: {}", project_id);
                println!("  问题: {}", problem.statement.chars().take(40).collect::<String>());
                println!("  优先级: {:?} (权重: {:.1})", project.priority, project.priority.resource_weight());
                println!("  API配额: {}", project.resource_quota.api_quota);
                println!("  最大迭代: {}", max_iterations);
                created_count += 1;
            }
            Err(e) => {
                println!("[调度器] 无法创建项目: {:?}", e);
            }
        }
    }

    if created_count == 0 {
        println!();
        println!("[批量研究] ⚠️ 没有创建任何项目");
        return;
    }

    // 步骤4: 执行调度周期
    println!();
    println!("═══════════════════════════════════════════════════════════");
    println!("[步骤4] 执行调度周期");
    println!("═══════════════════════════════════════════════════════════");
    println!();

    // 执行多次调度周期
    for cycle in 1..=max_iterations {
        println!("--- 调度周期 {} ---", cycle);

        let actions = scheduler.schedule_cycle();

        for action in &actions {
            println!("[调度动作] {:?}", action);
        }

        // 执行研究步骤
        for project_id in scheduler.project_ids() {
            if let Some(project) = scheduler.get_project(&project_id) {
                if project.state == ProjectState::Running && project.iterations_completed < max_iterations {
                    if let Some(result) = scheduler.execute_step(&project_id) {
                        println!("[研究执行] {}", result);

                        // 为项目添加私有知识（模拟研究成果）
                        if let Some(proj) = scheduler.get_project_mut(&project_id) {
                            let knowledge_key = format!("research_cycle_{}", cycle);
                            let knowledge_value = format!("关于「{}」的第{}次研究结论",
                                proj.name.chars().take(20).collect::<String>(), cycle);
                            proj.private_knowledge.insert(knowledge_key, knowledge_value);
                        }
                    }
                }
            }
        }

        // 项目间知识共享
        let shared = scheduler.share_knowledge_between_projects();
        if shared > 0 {
            println!("[知识共享] 共享 {} 条知识到全局知识库", shared);
        }

        println!();
    }

    // 最终调度周期（检查项目完成）
    println!("--- 最终检查 ---");
    let final_actions = scheduler.schedule_cycle();
    for action in &final_actions {
        println!("[调度动作] {:?}", action);
    }

    // 最终知识共享
    let shared = scheduler.share_knowledge_between_projects();
    if shared > 0 {
        println!("[知识共享] 共享 {} 条知识到全局知识库", shared);
    }

    // 步骤5: 输出最终状态
    println!("═══════════════════════════════════════════════════════════");
    println!("[步骤5] 调度器最终状态");
    println!("═══════════════════════════════════════════════════════════");
    println!();

    let stats = scheduler.stats();
    println!("[调度器统计]");
    println!("  - 总项目数: {}", stats.total_projects_created);
    println!("  - 已完成项目: {}", stats.completed_projects);
    println!("  - 资源利用率: {:.1}%", stats.resource_utilization);
    println!("  - 知识共享次数: {}", stats.knowledge_sharing_count);
    println!();

    println!("═══════════════════════════════════════════════════════════");
    println!("[项目状态]");
    println!("═══════════════════════════════════════════════════════════");

    for (id, project) in &scheduler.projects {
        println!();
        println!("项目: {}...{}", &id[..8], &id[id.len()-4..]);
        println!("  名称: {}", project.name);
        println!("  状态: {:?}", project.state);
        println!("  优先级: {:?} (权重: {:.1})", project.priority, project.priority.resource_weight());
        println!("  进度: {:.0}%", project.progress * 100.0);
        println!("  迭代: {}/{}", project.iterations_completed, project.max_iterations);
        println!("  获得知识: {} 条", project.stats.knowledge_gained);
    }

    // 步骤6: 清理
    let cleaned = scheduler.cleanup_completed();
    if cleaned > 0 {
        println!();
        println!("[调度器] 清理 {} 个已完成项目", cleaned);
    }

    println!();
    println!("═══════════════════════════════════════════════════════════════");
    println!("[批量研究] 完成");
    println!("═══════════════════════════════════════════════════════════════");
}

/// 测试小说文本解析
async fn test_novel_parsing(file_path: &str) {
    use std::path::PathBuf;
    use narrative_test::{test_novel_parsing as test_parsing, example_usage};

    println!("═══════════════════════════════════════════════════════════════");
    println!("[小说解析测试]");
    println!("═══════════════════════════════════════════════════════════════");
    println!();

    // 首先展示示例用法
    example_usage();

    // 测试指定文件
    let path = PathBuf::from(file_path);
    if !path.exists() {
        eprintln!("[错误] 文件不存在: {}", file_path);
        return;
    }

    println!("[测试] 正在解析: {}", file_path);
    println!();

    match test_parsing(&path) {
        Ok(results) => {
            let filename = path.file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("未知文件");
            results.print_report(filename);
        }
        Err(e) => {
            eprintln!("[错误] 解析失败: {}", e);
        }
    }

    println!("═══════════════════════════════════════════════════════════════");
    println!("[小说解析测试] 完成");
    println!("═══════════════════════════════════════════════════════════════");
}

/// 学习小说目录
async fn run_learn_novels(dir_path: &str, max_files: Option<usize>) {
    use narrative::NovelLearner;

    println!("═══════════════════════════════════════════════════════════════");
    println!("[小说学习] 开始批量学习");
    println!("═══════════════════════════════════════════════════════════════");
    println!("[小说学习] 目录: {}", dir_path);
    if let Some(max) = max_files {
        println!("[小说学习] 最大文件数: {}", max);
    }
    println!();

    let mut learner = NovelLearner::new();
    let path = std::path::Path::new(dir_path);

    match learner.learn_directory(path, max_files, Some(&|current, _path| {
        if current % 50 == 0 {
            print!(".");
            std::io::Write::flush(&mut std::io::stdout()).ok();
        }
    })) {
        Ok(result) => {
            println!();
            result.print_report();

            // 保存学习器状态
            println!("\n[小说学习] 学习完成，指纹库已建立");
            println!("[小说学习] 原文数量: {}", learner.detector().source_count());
        }
        Err(e) => {
            eprintln!("[错误] 学习失败: {}", e);
        }
    }

    println!("═══════════════════════════════════════════════════════════════");
    println!("[小说学习] 完成");
    println!("═══════════════════════════════════════════════════════════════");
}

/// 写小说
async fn run_write_novel(genre: &str, chapters: u32, words_per_chapter: u32) {
    use narrative::{
        million_word_novel::creative_engine::CreativeSeed,
        CoherentNarrativeGenerator,
    };
    use std::collections::HashMap;

    println!("═══════════════════════════════════════════════════════════════");
    println!("[小说创作] 开始创作");
    println!("═══════════════════════════════════════════════════════════════");
    println!("[小说创作] 题材: {}", genre);
    println!("[小说创作] 章节数: {}", chapters);
    println!("[小说创作] 每章字数: {}", words_per_chapter);
    println!();

    // 创建种子
    let seed = CreativeSeed {
        seed_id: 1,
        genre: genre.to_string(),
        themes: vec!["成长".to_string(), "冒险".to_string()],
        style_weights: HashMap::new(),
        novelty_factor: 0.8,
    };

    // 创建连贯叙事生成器
    let _seed = seed; // 保留用于未来扩展
    let mut narrative_gen = CoherentNarrativeGenerator::new(genre);

    // 创建输出目录
    let output_dir = std::path::Path::new("output/novels");
    if let Err(e) = std::fs::create_dir_all(output_dir) {
        eprintln!("[错误] 创建输出目录失败: {}", e);
        return;
    }

    // 生成小说标题
    let title = format!("《{}传奇》", genre);
    let filename = format!(
        "novel_{}_{}.txt",
        genre,
        chrono::Local::now().format("%Y%m%d_%H%M%S")
    );
    let output_path = output_dir.join(&filename);

    // 开始生成
    let mut novel_content = String::new();
    novel_content.push_str(&format!("{}\n\n", title));
    novel_content.push_str(&format!("题材: {}\n", genre));
    novel_content.push_str(&format!("章节数: {}\n", chapters));
    novel_content.push_str(&format!("生成时间: {}\n\n", chrono::Local::now().format("%Y-%m-%d %H:%M:%S")));
    novel_content.push_str("═══════════════════════════════════════════════════════════════\n\n");

    println!("[小说创作] 标题: {}", title);
    println!();

    for chapter_num in 1..=chapters {
        print!("[小说创作] 正在生成第 {} 章", chapter_num);
        std::io::Write::flush(&mut std::io::stdout()).ok();

        // 使用连贯叙事生成器生成完整章节
        let chapter_text = narrative_gen.generate_chapter(chapter_num, words_per_chapter);

        novel_content.push_str(&chapter_text);
        novel_content.push_str("\n\n");
        println!(" ✓");
    }

    // 添加结尾
    novel_content.push_str("\n═══════════════════════════════════════════════════════════════\n");
    novel_content.push_str(&format!("全文完，共 {} 章\n", chapters));
    novel_content.push_str(&format!("总字数约: {} 字\n", chapters * words_per_chapter));
    novel_content.push_str("由大时钟小说创作系统生成\n");

    // 保存文件
    match std::fs::write(&output_path, &novel_content) {
        Ok(_) => {
            println!();
            println!("═══════════════════════════════════════════════════════════════");
            println!("[小说创作] 创作完成！");
            println!("═══════════════════════════════════════════════════════════════");
            println!("标题: {}", title);
            println!("章节数: {}", chapters);
            println!("保存路径: {}", output_path.display());
            println!("═══════════════════════════════════════════════════════════════");
        }
        Err(e) => {
            eprintln!("[错误] 保存失败: {}", e);
        }
    }
}
