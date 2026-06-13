//! 审计日志模块
//!
//! 记录所有优化决策，只增不改，永不删除

use super::types::{OptimizationSuggestion, SingleDecision, RiskLevel, DecisionAction};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// 审计日志条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    /// 条目ID
    pub id: String,
    /// 时间戳
    pub timestamp: u64,
    /// 决策类型
    pub decision_type: String,
    /// 建议详情
    pub suggestion: OptimizationSuggestion,
    /// 风险等级
    pub risk_level: RiskLevel,
    /// 决策动作
    pub action: DecisionAction,
    /// 决策理由
    pub rationale: String,
    /// 执行结果
    pub execution_result: String,
    /// 是否成功
    pub success: bool,
    /// 宪法违规（如有）
    pub constitution_violation: Option<String>,
}

/// 审计日志
pub struct AuditLog {
    /// 日志文件路径
    log_path: PathBuf,
    /// 当前条目计数
    entry_count: usize,
}

impl AuditLog {
    /// 创建新的审计日志
    ///
    /// 如果文件不存在，创建并写入 [INIT] 初始化记录
    /// 如果文件已存在，追加 [START] 会话开始记录
    pub fn new(log_path: PathBuf) -> std::io::Result<Self> {
        // 确保目录存在
        if let Some(parent) = log_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        // 如果文件已存在，计算已有条目数并追加启动记录
        let entry_count = if log_path.exists() {
            let count = Self::count_entries(&log_path)?;
            // 追加会话开始记录
            let file = OpenOptions::new()
                .append(true)
                .open(&log_path)?;
            let mut writer = BufWriter::new(file);
            let datetime = Self::format_timestamp(timestamp);
            writeln!(writer, "[{}] [START] 决策协调器会话开始。", datetime)?;
            count
        } else {
            // 创建文件并写入初始化记录
            let file = File::create(&log_path)?;
            let mut writer = BufWriter::new(file);
            let datetime = Self::format_timestamp(timestamp);
            writeln!(writer, "[{}] [INIT] 审计日志初始化完成。决策协调器已启动。", datetime)?;
            0
        };

        Ok(Self { log_path, entry_count })
    }

    /// 格式化时间戳为 ISO 8601 格式
    fn format_timestamp(timestamp: u64) -> String {
        // 使用 chrono 或简单格式化
        // 这里使用简单格式化，避免引入新依赖
        let secs = timestamp;
        let days = secs / 86400;
        let remaining = secs % 86400;
        let hours = remaining / 3600;
        let minutes = (remaining % 3600) / 60;
        let seconds = remaining % 60;
        // 从 1970-01-01 开始计算日期
        let (year, month, day) = Self::days_to_date(days);
        format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", year, month, day, hours, minutes, seconds)
    }

    /// 将天数转换为年月日
    fn days_to_date(days: u64) -> (u64, u64, u64) {
        // 简化的日期计算，从 1970-01-01 开始
        let mut year = 1970u64;
        let mut remaining_days = days;

        loop {
            let days_in_year = if Self::is_leap_year(year) { 366 } else { 365 };
            if remaining_days < days_in_year {
                break;
            }
            remaining_days -= days_in_year;
            year += 1;
        }

        let month_days = if Self::is_leap_year(year) {
            [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        } else {
            [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        };

        let mut month = 1u64;
        for &days_in_month in &month_days {
            if remaining_days < days_in_month {
                break;
            }
            remaining_days -= days_in_month;
            month += 1;
        }

        let day = remaining_days + 1;
        (year, month, day)
    }

    /// 判断闰年
    fn is_leap_year(year: u64) -> bool {
        (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
    }

    /// 添加审计条目
    pub fn append(&mut self, entry: AuditEntry) -> std::io::Result<String> {
        let file = OpenOptions::new()
            .append(true)
            .open(&self.log_path)?;

        let mut writer = BufWriter::new(file);
        let json = serde_json::to_string(&entry)?;
        writeln!(writer, "{}", json)?;

        self.entry_count += 1;
        Ok(entry.id.clone())
    }

    /// 记录决策
    pub fn log_decision(
        &mut self,
        decision: &SingleDecision,
        suggestion: &OptimizationSuggestion,
        constitution_violation: Option<String>,
    ) -> std::io::Result<String> {
        let entry = AuditEntry {
            id: format!("audit_{}", uuid::Uuid::new_v4().simple()),
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            decision_type: format!("{:?}", decision.action),
            suggestion: suggestion.clone(),
            risk_level: decision.risk_level,
            action: decision.action.clone(),
            rationale: decision.rationale.clone(),
            execution_result: format!("{:?}", decision.execution_status),
            success: decision.execution_status == super::types::ExecutionStatus::Success,
            constitution_violation,
        };

        self.append(entry)
    }

    /// 获取条目数量
    pub fn entry_count(&self) -> usize {
        self.entry_count
    }

    /// 读取所有条目
    pub fn read_all(&self) -> std::io::Result<Vec<AuditEntry>> {
        let file = File::open(&self.log_path)?;
        let reader = BufReader::new(file);
        let mut entries = Vec::new();

        for line in reader.lines() {
            let line = line?;
            if let Ok(entry) = serde_json::from_str::<AuditEntry>(&line) {
                entries.push(entry);
            }
        }

        Ok(entries)
    }

    /// 查找最近的条目
    pub fn find_recent(&self, count: usize) -> std::io::Result<Vec<AuditEntry>> {
        let mut entries = self.read_all()?;
        entries.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        entries.truncate(count);
        Ok(entries)
    }

    /// 按风险等级统计
    pub fn stats_by_risk_level(&self) -> std::io::Result<std::collections::HashMap<RiskLevel, usize>> {
        let entries = self.read_all()?;
        let mut stats = std::collections::HashMap::new();

        for entry in entries {
            *stats.entry(entry.risk_level).or_insert(0) += 1;
        }

        Ok(stats)
    }

    /// 计算已有条目数
    fn count_entries(path: &PathBuf) -> std::io::Result<usize> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let mut count = 0;

        for line in reader.lines() {
            if line?.trim().starts_with('{') {
                count += 1;
            }
        }

        Ok(count)
    }
}

impl AuditEntry {
    /// 创建新的审计条目
    pub fn new(
        decision_type: String,
        suggestion: OptimizationSuggestion,
        risk_level: RiskLevel,
        action: DecisionAction,
    ) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        Self {
            id: format!("audit_{}", timestamp),
            timestamp,
            decision_type,
            suggestion,
            risk_level,
            action,
            rationale: String::new(),
            execution_result: String::new(),
            success: false,
            constitution_violation: None,
        }
    }

    /// 设置执行结果
    pub fn with_result(mut self, result: String, success: bool) -> Self {
        self.execution_result = result;
        self.success = success;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_audit_log_creation() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");
        let log = AuditLog::new(log_path.clone()).unwrap();
        assert_eq!(log.entry_count(), 0);
        // 验证文件存在
        assert!(log_path.exists());
    }

    #[test]
    fn test_audit_log_init_record() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");

        // 确认文件在初始化前不存在
        assert!(!log_path.exists());

        let _log = AuditLog::new(log_path.clone()).unwrap();

        // 确认文件在初始化后存在
        assert!(log_path.exists());

        // 确认文件包含初始化记录
        let content = std::fs::read_to_string(&log_path).unwrap();
        assert!(content.contains("[INIT] 审计日志初始化完成"), "内容: {}", content);
    }

    #[test]
    fn test_audit_log_start_record_on_reopen() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");

        // 第一次创建，写入 INIT
        let _log1 = AuditLog::new(log_path.clone()).unwrap();
        let content1 = std::fs::read_to_string(&log_path).unwrap();
        assert!(content1.contains("[INIT]"));

        // 第二次打开，追加 START
        let _log2 = AuditLog::new(log_path.clone()).unwrap();
        let content2 = std::fs::read_to_string(&log_path).unwrap();
        assert!(content2.contains("[INIT]"));
        assert!(content2.contains("[START] 决策协调器会话开始"), "内容: {}", content2);
    }

    #[test]
    fn test_audit_log_append() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");
        let mut log = AuditLog::new(log_path).unwrap();

        let entry = AuditEntry::new(
            "test".to_string(),
            OptimizationSuggestion::new(
                "detector".to_string(),
                super::super::types::SuggestionType::AddSeedKnowledge,
                "test".to_string(),
            ),
            RiskLevel::Low,
            DecisionAction::AutoExecute,
        );

        log.append(entry).unwrap();
        assert_eq!(log.entry_count(), 1);
    }

    #[test]
    fn test_audit_log_append_only_never_delete() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");
        let mut log = AuditLog::new(log_path).unwrap();

        // 添加多条记录
        for i in 0..5 {
            let entry = AuditEntry::new(
                format!("test_{}", i),
                OptimizationSuggestion::new(
                    "detector".to_string(),
                    super::super::types::SuggestionType::AddSeedKnowledge,
                    format!("test {}", i),
                ),
                RiskLevel::Low,
                DecisionAction::AutoExecute,
            );
            log.append(entry).unwrap();
        }

        assert_eq!(log.entry_count(), 5);

        // 验证所有记录都可以读取
        let entries = log.read_all().unwrap();
        assert_eq!(entries.len(), 5);

        // 验证顺序和时间戳递增
        for i in 0..4 {
            assert!(entries[i].timestamp <= entries[i + 1].timestamp);
        }
    }

    #[test]
    fn test_audit_log_find_recent() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");
        let mut log = AuditLog::new(log_path).unwrap();

        // 添加多条记录
        for i in 0..10 {
            let entry = AuditEntry::new(
                format!("test_{}", i),
                OptimizationSuggestion::new(
                    "detector".to_string(),
                    super::super::types::SuggestionType::AddSeedKnowledge,
                    format!("test {}", i),
                ),
                RiskLevel::Low,
                DecisionAction::AutoExecute,
            );
            log.append(entry).unwrap();
        }

        // 获取最近3条
        let recent = log.find_recent(3).unwrap();
        assert_eq!(recent.len(), 3);
    }

    #[test]
    fn test_audit_log_stats_by_risk_level() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");
        let mut log = AuditLog::new(log_path).unwrap();

        // 添加不同风险等级的记录
        let risk_levels = vec![RiskLevel::Low, RiskLevel::Medium, RiskLevel::High, RiskLevel::Low];
        for (i, risk) in risk_levels.into_iter().enumerate() {
            let entry = AuditEntry::new(
                format!("test_{}", i),
                OptimizationSuggestion::new(
                    "detector".to_string(),
                    super::super::types::SuggestionType::AddSeedKnowledge,
                    format!("test {}", i),
                ),
                risk,
                DecisionAction::AutoExecute,
            );
            log.append(entry).unwrap();
        }

        let stats = log.stats_by_risk_level().unwrap();
        assert_eq!(*stats.get(&RiskLevel::Low).unwrap_or(&0), 2);
        assert_eq!(*stats.get(&RiskLevel::Medium).unwrap_or(&0), 1);
        assert_eq!(*stats.get(&RiskLevel::High).unwrap_or(&0), 1);
    }

    #[test]
    fn test_audit_log_persists_after_reopen() {
        let dir = tempdir().unwrap();
        let log_path = dir.path().join("audit.log");

        // 创建日志并添加记录
        {
            let mut log = AuditLog::new(log_path.clone()).unwrap();
            let entry = AuditEntry::new(
                "test".to_string(),
                OptimizationSuggestion::new(
                    "detector".to_string(),
                    super::super::types::SuggestionType::AddSeedKnowledge,
                    "test".to_string(),
                ),
                RiskLevel::Low,
                DecisionAction::AutoExecute,
            );
            log.append(entry).unwrap();
        }

        // 重新打开日志
        let log = AuditLog::new(log_path).unwrap();
        assert_eq!(log.entry_count(), 1);
    }
}
