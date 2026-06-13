//! 日志挖掘与匿名化模块
//!
//! 从日志目录中读取推理日志，剥离所有具体实体信息，
//! 只保留抽象的结构模式。

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tokio::fs;

/// 匿名化的推理记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnonymizedRecord {
    /// 问题类型特征
    pub problem_features: Vec<String>,
    /// 推理路径拓扑（有向图骨架）
    pub path_topology: PathTopology,
    /// 推理结果
    pub outcome: Outcome,
    /// 来源文件（仅用于统计，不包含在模式分析中）
    #[serde(skip)]
    pub source_file: Option<PathBuf>,
}

/// 推理路径拓扑 - 抽象的有向图结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathTopology {
    /// 节点数量
    pub node_count: usize,
    /// 边数量
    pub edge_count: usize,
    /// 最大深度
    pub max_depth: usize,
    /// 分支因子列表
    pub branching_factors: Vec<usize>,
    /// 边类型分布
    pub edge_type_distribution: EdgeTypeDistribution,
}

/// 边类型分布
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdgeTypeDistribution {
    /// 演绎边数量
    pub deduction_count: usize,
    /// 归纳边数量
    pub induction_count: usize,
    /// 类比边数量
    pub analogy_count: usize,
    /// 反问边数量
    pub question_count: usize,
}

/// 推理结果类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    /// 完全成功
    Success,
    /// 部分成功
    PartialSuccess,
    /// 失败
    Failure,
}

/// 从日志目录中读取最近的推理日志，返回匿名化的推理记录流
///
/// # 参数
/// - `log_dir`: 日志目录路径
/// - `max_files`: 最大处理的日志文件数
///
/// # 返回
/// - 匿名化的推理记录列表
pub async fn mine_logs(
    log_dir: &Path,
    max_files: usize,
) -> Result<Vec<AnonymizedRecord>, super::ExperienceError> {
    // 检查目录是否存在
    if !log_dir.exists() {
        println!("[经验矿场] 日志目录不存在，创建中: {}", log_dir.display());
        fs::create_dir_all(log_dir).await.map_err(|e| {
            super::ExperienceError::LogDirNotFound(format!("{}: {}", log_dir.display(), e))
        })?;
        return Ok(Vec::new());
    }

    // 读取目录中的所有日志文件
    let mut entries = fs::read_dir(log_dir)
        .await
        .map_err(|e| super::ExperienceError::LogReadError(format!("无法读取目录: {}", e)))?;

    let mut log_files: Vec<PathBuf> = Vec::new();

    while let Ok(Some(entry)) = entries.next_entry().await {
        let path = entry.path();
        if path
            .extension()
            .is_some_and(|ext| ext == "log" || ext == "json")
        {
            log_files.push(path);
        }
    }

    // 按修改时间排序（最新的在前）
    log_files.sort_by(|a, b| {
        b.metadata()
            .and_then(|m| m.modified())
            .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
            .cmp(
                &a.metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH),
            )
    });

    // 只处理最近的 max_files 个文件
    let files_to_process: Vec<_> = log_files.into_iter().take(max_files).collect();

    println!(
        "[经验矿场] 找到 {} 个日志文件，将处理 {} 个",
        files_to_process.len(),
        files_to_process.len().min(max_files)
    );

    let mut records = Vec::new();

    for file_path in files_to_process {
        match process_log_file(&file_path).await {
            Ok(mut file_records) => {
                // 标记来源文件
                for record in &mut file_records {
                    record.source_file = Some(file_path.clone());
                }
                records.extend(file_records);
            }
            Err(e) => {
                eprintln!(
                    "[经验矿场] 警告: 处理文件 {} 失败: {}",
                    file_path.display(),
                    e
                );
            }
        }
    }

    Ok(records)
}

/// 处理单个日志文件
async fn process_log_file(path: &Path) -> Result<Vec<AnonymizedRecord>, super::ExperienceError> {
    let content = fs::read_to_string(path)
        .await
        .map_err(|e| super::ExperienceError::LogReadError(format!("{}: {}", path.display(), e)))?;

    // 尝试解析为JSON格式
    if let Ok(log_entries) = serde_json::from_str::<Vec<LogEntry>>(&content) {
        return Ok(anonymize_log_entries(log_entries, path));
    }

    // 尝试解析为文本格式
    let records = parse_text_log(&content, path);
    Ok(records)
}

/// 日志条目（JSON格式）
#[derive(Debug, Clone, Deserialize)]
struct LogEntry {
    /// 步骤编号（将被匿名化）
    #[serde(default)]
    step: usize,
    /// 操作描述
    action: String,
    /// 节点列表（将被匿名化）
    #[serde(default)]
    nodes: Vec<usize>,
    /// 置信度变化
    #[serde(default)]
    confidence_delta: f32,
}

/// 匿名化日志条目
fn anonymize_log_entries(entries: Vec<LogEntry>, source: &Path) -> Vec<AnonymizedRecord> {
    if entries.is_empty() {
        return Vec::new();
    }

    // 提取问题特征
    let problem_features = extract_problem_features(&entries);

    // 构建路径拓扑
    let path_topology = build_path_topology(&entries);

    // 判断结果
    let outcome = determine_outcome(&entries);

    vec![AnonymizedRecord {
        problem_features,
        path_topology,
        outcome,
        source_file: Some(source.to_path_buf()),
    }]
}

/// 解析文本格式日志
fn parse_text_log(content: &str, source: &Path) -> Vec<AnonymizedRecord> {
    let lines: Vec<&str> = content.lines().collect();

    if lines.is_empty() {
        return Vec::new();
    }

    // 从文本日志中提取特征
    let mut problem_features = Vec::new();
    let mut node_count = 0;
    let mut edge_count = 0;
    let mut max_depth = 0;
    let mut confidence_sum = 0.0;
    let mut confidence_count = 0;

    for line in &lines {
        // 检测推理步骤
        if line.contains("步骤") || line.contains("step") {
            node_count += 1;
        }

        // 检测边/连接
        if line.contains("→") || line.contains("->") || line.contains("推进") {
            edge_count += 1;
        }

        // 检测深度
        if line.contains("深度") || line.contains("depth") {
            if let Some(num) = extract_number(line) {
                max_depth = max_depth.max(num);
            }
        }

        // 检测置信度
        if line.contains("置信度") || line.contains("confidence") {
            if let Some(num) = extract_float(line) {
                confidence_sum += num;
                confidence_count += 1;
            }
        }

        // 检测问题类型
        if line.contains("因果") || line.contains("causal") {
            problem_features.push("causal_chain".to_string());
        }
        if line.contains("悖论") || line.contains("paradox") {
            problem_features.push("paradox".to_string());
        }
        if line.contains("类比") || line.contains("analogy") {
            problem_features.push("analogy".to_string());
        }
        if line.contains("演绎") || line.contains("deduction") {
            problem_features.push("deduction".to_string());
        }
        if line.contains("归纳") || line.contains("induction") {
            problem_features.push("induction".to_string());
        }
        if line.contains("并行") || line.contains("parallel") {
            problem_features.push("parallel_exploration".to_string());
        }
    }

    // 去重
    problem_features.sort();
    problem_features.dedup();

    // 计算平均置信度判断结果
    let avg_confidence = if confidence_count > 0 {
        confidence_sum / confidence_count as f32
    } else {
        0.5
    };

    let outcome = if avg_confidence > 0.8 {
        Outcome::Success
    } else if avg_confidence > 0.5 {
        Outcome::PartialSuccess
    } else {
        Outcome::Failure
    };

    let path_topology = PathTopology {
        node_count,
        edge_count,
        max_depth,
        branching_factors: vec![1], // 默认线性
        edge_type_distribution: EdgeTypeDistribution {
            deduction_count: edge_count / 2,
            induction_count: edge_count / 4,
            analogy_count: 0,
            question_count: edge_count / 4,
        },
    };

    vec![AnonymizedRecord {
        problem_features,
        path_topology,
        outcome,
        source_file: Some(source.to_path_buf()),
    }]
}

/// 提取问题特征
fn extract_problem_features(entries: &[LogEntry]) -> Vec<String> {
    let mut features = Vec::new();

    for entry in entries {
        let action_lower = entry.action.to_lowercase();

        if action_lower.contains("因果") || action_lower.contains("causal") {
            features.push("causal_chain".to_string());
        }
        if action_lower.contains("悖论") || action_lower.contains("paradox") {
            features.push("paradox".to_string());
        }
        if action_lower.contains("类比") || action_lower.contains("analogy") {
            features.push("analogy".to_string());
        }
        if action_lower.contains("演绎") || action_lower.contains("deduction") {
            features.push("deduction".to_string());
        }
        if action_lower.contains("归纳") || action_lower.contains("induction") {
            features.push("induction".to_string());
        }
        if action_lower.contains("并行") || action_lower.contains("parallel") {
            features.push("parallel_exploration".to_string());
        }
        if action_lower.contains("线性") || action_lower.contains("linear") {
            features.push("linear_chain".to_string());
        }
        if action_lower.contains("分支") || action_lower.contains("branch") {
            features.push("branching".to_string());
        }
    }

    features.sort();
    features.dedup();
    features
}

/// 构建路径拓扑
fn build_path_topology(entries: &[LogEntry]) -> PathTopology {
    let node_count = entries.len();
    let edge_count = entries
        .iter()
        .filter(|e| e.action.contains("推进") || e.action.contains("→"))
        .count();

    let max_depth = entries.iter().map(|e| e.step).max().unwrap_or(node_count);

    // 计算分支因子
    let branching_factors = vec![1]; // 简化处理

    PathTopology {
        node_count,
        edge_count,
        max_depth,
        branching_factors,
        edge_type_distribution: EdgeTypeDistribution {
            deduction_count: edge_count / 2,
            induction_count: edge_count / 4,
            analogy_count: 0,
            question_count: edge_count / 4,
        },
    }
}

/// 判断推理结果
fn determine_outcome(entries: &[LogEntry]) -> Outcome {
    let total_delta: f32 = entries.iter().map(|e| e.confidence_delta).sum();

    let final_confidence = 1.0 + total_delta;

    if final_confidence > 0.8 {
        Outcome::Success
    } else if final_confidence > 0.5 {
        Outcome::PartialSuccess
    } else {
        Outcome::Failure
    }
}

/// 从字符串中提取整数
fn extract_number(s: &str) -> Option<usize> {
    s.chars()
        .filter(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse()
        .ok()
}

/// 从字符串中提取浮点数
fn extract_float(s: &str) -> Option<f32> {
    let chars: String = s
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    chars.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_anonymized_record_creation() {
        let record = AnonymizedRecord {
            problem_features: vec!["causal_chain".to_string()],
            path_topology: PathTopology {
                node_count: 5,
                edge_count: 4,
                max_depth: 3,
                branching_factors: vec![1, 2, 1],
                edge_type_distribution: EdgeTypeDistribution {
                    deduction_count: 3,
                    induction_count: 1,
                    analogy_count: 0,
                    question_count: 0,
                },
            },
            outcome: Outcome::Success,
            source_file: None,
        };

        assert_eq!(record.problem_features.len(), 1);
        assert_eq!(record.path_topology.node_count, 5);
        assert_eq!(record.outcome, Outcome::Success);
    }

    #[test]
    fn test_extract_number() {
        assert_eq!(extract_number("深度: 5"), Some(5));
        assert_eq!(extract_number("step 10"), Some(10));
    }

    #[test]
    fn test_determine_outcome() {
        let entries = vec![
            LogEntry {
                step: 1,
                action: "test".to_string(),
                nodes: vec![],
                confidence_delta: -0.1,
            },
            LogEntry {
                step: 2,
                action: "test".to_string(),
                nodes: vec![],
                confidence_delta: -0.1,
            },
        ];
        assert_eq!(determine_outcome(&entries), Outcome::PartialSuccess);

        let entries2 = vec![LogEntry {
            step: 1,
            action: "test".to_string(),
            nodes: vec![],
            confidence_delta: 0.0,
        }];
        assert_eq!(determine_outcome(&entries2), Outcome::Success);
    }

    #[tokio::test]
    async fn test_mine_logs_empty_dir() {
        let result = mine_logs(Path::new("/tmp/nonexistent_logs_test"), 10).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }
}
