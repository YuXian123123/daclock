//! 经验矿场模块
//!
//! 从外部推理日志中提取可复用的推理模式，存入所知层。
//! 核心原则：
//! 1. 推理日志外部化保存，不被探针自动扫描

// 部分API待经验矿场强化阶段启用
#![allow(dead_code)]
//! 2. 经验学习是用户触发的离线过程
//! 3. 学习产物是抽象的推理模式，不包含任何具体实例

pub mod integration;
pub mod label_evolution;
pub mod miner;
pub mod pattern;

use crate::probe::parser_generator::FactStore;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

/// 失败模式 - 从推理日志中归纳的失败模式
#[derive(Debug, Clone)]
pub struct FailurePattern {
    /// 失败类型（如"闭环验证失败"、"格式检测错误"）
    pub pattern_type: String,
    /// 受影响的文件数量
    pub affected_file_count: usize,
    /// 失败文件的共同特征
    pub common_features: Vec<String>,
    /// 建议的优化策略
    pub suggested_strategy: Option<String>,
}

/// 经验矿场 - 从推理日志中挖掘可复用模式
pub struct ExperienceMiner {
    /// 所知层引用（使用 RwLock 支持并发读写）
    knowledge: Arc<RwLock<FactStore>>,
    /// 日志目录路径
    log_dir: PathBuf,
}

/// 挖掘结果
#[derive(Debug, Clone)]
pub struct MiningResult {
    /// 处理的日志数量
    pub logs_processed: usize,
    /// 提取的匿名化记录数
    pub records_extracted: usize,
    /// 归纳出的元知识数量
    pub meta_knowledge_count: usize,
    /// 成功注入的数量
    pub injected_count: usize,
}

impl ExperienceMiner {
    /// 创建新的经验矿场
    pub fn new(knowledge: Arc<RwLock<FactStore>>, log_dir: &Path) -> Self {
        Self {
            knowledge,
            log_dir: log_dir.to_path_buf(),
        }
    }

    /// 执行完整的经验挖掘流程
    ///
    /// # 参数
    /// - `max_files`: 最大处理的日志文件数
    ///
    /// # 返回
    /// - 挖掘结果统计
    pub async fn mine(&self, max_files: usize) -> Result<MiningResult, ExperienceError> {
        println!("[经验矿场] 开始从推理日志中挖掘经验...");
        println!("[经验矿场] 日志目录: {}", self.log_dir.display());

        // Step 1: 读取并匿名化日志
        let records = miner::mine_logs(&self.log_dir, max_files).await?;
        println!("[经验矿场] 已匿名化 {} 条推理记录", records.len());

        if records.is_empty() {
            println!("[经验矿场] 没有找到可分析的日志文件");
            return Ok(MiningResult {
                logs_processed: 0,
                records_extracted: 0,
                meta_knowledge_count: 0,
                injected_count: 0,
            });
        }

        // Step 2: 归纳推理模式
        let knowledge_read = self.knowledge.read().unwrap();
        let meta_knowledge = pattern::induce_patterns(&records, &*knowledge_read).await?;
        println!("[经验矿场] 归纳出 {} 条推理元知识", meta_knowledge.len());

        // Step 3: 计算统计信息
        let logs_processed = records
            .iter()
            .map(|r| r.source_file.as_ref())
            .collect::<std::collections::HashSet<_>>()
            .len();
        let records_extracted = records.len();
        let meta_knowledge_count = meta_knowledge.len();

        // 清除临时数据（日志内容从内存中移除）
        drop(records);

        Ok(MiningResult {
            logs_processed,
            records_extracted,
            meta_knowledge_count,
            injected_count: 0, // 将在 integration 中更新
        })
    }
}

/// 从推理日志中挖掘失败模式聚类
///
/// # 参数
/// - `log_dir`: 日志目录路径
/// - `max_files`: 最大处理的日志文件数
///
/// # 返回
/// - 失败模式列表
pub async fn mine_failure_patterns(
    log_dir: &Path,
    max_files: usize,
) -> Result<Vec<FailurePattern>, ExperienceError> {
    // 检查目录是否存在
    if !log_dir.exists() {
        return Ok(Vec::new());
    }

    // 读取并匿名化日志
    let records = miner::mine_logs(log_dir, max_files).await?;

    // 筛选失败记录
    let failed_records: Vec<_> = records
        .iter()
        .filter(|r| r.outcome == miner::Outcome::Failure)
        .collect();

    if failed_records.is_empty() {
        return Ok(Vec::new());
    }

    // 按问题特征聚类
    let mut pattern_map: std::collections::HashMap<String, Vec<&miner::AnonymizedRecord>> =
        std::collections::HashMap::new();

    for record in &failed_records {
        // 使用问题特征作为聚类键
        let key = if record.problem_features.is_empty() {
            "unknown_failure".to_string()
        } else {
            record.problem_features.join(",")
        };

        pattern_map.entry(key).or_default().push(record);
    }

    // 转换为失败模式列表
    let mut patterns = Vec::new();
    for (pattern_type, records) in pattern_map {
        let affected_file_count = records.len();

        // 提取共同特征
        let mut all_features: Vec<String> = records
            .iter()
            .flat_map(|r| r.problem_features.clone())
            .collect();
        all_features.sort();
        all_features.dedup();

        // 根据模式类型建议优化策略
        let suggested_strategy = suggest_strategy(&pattern_type);

        patterns.push(FailurePattern {
            pattern_type: pattern_type.clone(),
            affected_file_count,
            common_features: all_features,
            suggested_strategy,
        });
    }

    // 按影响文件数排序
    patterns.sort_by(|a, b| b.affected_file_count.cmp(&a.affected_file_count));

    Ok(patterns)
}

/// 根据失败模式类型建议优化策略
fn suggest_strategy(pattern_type: &str) -> Option<String> {
    if pattern_type.contains("paradox") {
        Some("添加悖论处理规则".to_string())
    } else if pattern_type.contains("causal_chain") {
        Some("增强因果链推理能力".to_string())
    } else if pattern_type.contains("analogy") {
        Some("扩展类比知识库".to_string())
    } else if pattern_type.contains("induction") {
        Some("补充归纳推理种子知识".to_string())
    } else if pattern_type.contains("deduction") {
        Some("增强演绎推理规则".to_string())
    } else {
        None
    }
}

/// 经验矿场错误类型
#[derive(Debug, Clone)]
pub enum ExperienceError {
    /// 日志目录不存在
    LogDirNotFound(String),
    /// 日志读取失败
    LogReadError(String),
    /// 模式归纳失败
    PatternInductionError(String),
    /// 元知识注入失败
    InjectionError(String),
}

impl std::fmt::Display for ExperienceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LogDirNotFound(path) => write!(f, "日志目录不存在: {}", path),
            Self::LogReadError(msg) => write!(f, "日志读取失败: {}", msg),
            Self::PatternInductionError(msg) => write!(f, "模式归纳失败: {}", msg),
            Self::InjectionError(msg) => write!(f, "元知识注入失败: {}", msg),
        }
    }
}

impl std::error::Error for ExperienceError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mining_result_creation() {
        let result = MiningResult {
            logs_processed: 10,
            records_extracted: 25,
            meta_knowledge_count: 5,
            injected_count: 5,
        };

        assert_eq!(result.logs_processed, 10);
        assert_eq!(result.meta_knowledge_count, 5);
    }

    #[test]
    fn test_experience_error_display() {
        let error = ExperienceError::LogDirNotFound("/logs".to_string());
        assert!(error.to_string().contains("日志目录不存在"));
    }

    #[test]
    fn test_failure_pattern_creation() {
        let pattern = FailurePattern {
            pattern_type: "paradox".to_string(),
            affected_file_count: 5,
            common_features: vec!["causal_chain".to_string()],
            suggested_strategy: Some("添加悖论处理规则".to_string()),
        };

        assert_eq!(pattern.pattern_type, "paradox");
        assert_eq!(pattern.affected_file_count, 5);
    }

    #[test]
    fn test_suggest_strategy() {
        assert_eq!(suggest_strategy("paradox"), Some("添加悖论处理规则".to_string()));
        assert_eq!(suggest_strategy("causal_chain"), Some("增强因果链推理能力".to_string()));
        assert_eq!(suggest_strategy("unknown"), None);
    }

    #[tokio::test]
    async fn test_mine_failure_patterns_empty_dir() {
        let result = mine_failure_patterns(Path::new("/tmp/nonexistent_failure_patterns_test"), 10).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }
}
