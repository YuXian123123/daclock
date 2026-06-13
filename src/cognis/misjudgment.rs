//! 误判管理系统
//!
//! 提供误判记录、分类、分析和纠正机制。
//!
//! ## 核心功能
//!
//! - 误判分类：按类型、严重程度、来源分类
//! - 误判记录：持久化存储误判事件
//! - 误判分析：统计分析、趋势识别
//! - 纠正机制：自动纠正建议、人工审核流程

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

/// 误判类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MisjudgmentType {
    /// 实体误识别：将非实体识别为实体
    FalsePositiveEntity,

    /// 实体漏识别：未能识别真实实体
    FalseNegativeEntity,

    /// 关系误判：错误的关系提取
    FalseRelation,

    /// 属性误判：错误的属性提取
    FalseAttribute,

    /// 语义消歧错误：错误的语义消歧
    SemanticDisambiguationError,

    /// 自指误判：将非自指误判为自指
    FalseSelfReference,

    /// 格式误判：格式识别错误
    FormatMisjudgment,

    /// 模糊匹配错误：Levenshtein 匹配错误
    FuzzyMatchError,

    /// 类别误判：实体类别错误
    CategoryMisjudgment,

    /// 其他误判
    Other,
}

impl std::fmt::Display for MisjudgmentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FalsePositiveEntity => write!(f, "实体误识别"),
            Self::FalseNegativeEntity => write!(f, "实体漏识别"),
            Self::FalseRelation => write!(f, "关系误判"),
            Self::FalseAttribute => write!(f, "属性误判"),
            Self::SemanticDisambiguationError => write!(f, "语义消歧错误"),
            Self::FalseSelfReference => write!(f, "自指误判"),
            Self::FormatMisjudgment => write!(f, "格式误判"),
            Self::FuzzyMatchError => write!(f, "模糊匹配错误"),
            Self::CategoryMisjudgment => write!(f, "类别误判"),
            Self::Other => write!(f, "其他误判"),
        }
    }
}

/// 误判严重程度
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Severity {
    /// 轻微：不影响主要功能
    Minor,

    /// 中等：影响部分功能
    Moderate,

    /// 严重：影响核心功能
    Severe,

    /// 致命：导致系统崩溃或数据损坏
    Critical,
}

impl std::fmt::Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Minor => write!(f, "轻微"),
            Self::Moderate => write!(f, "中等"),
            Self::Severe => write!(f, "严重"),
            Self::Critical => write!(f, "致命"),
        }
    }
}

/// 误判来源
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MisjudgmentSource {
    /// 认知素解析器
    CognisParser,

    /// 模式匹配
    PatternMatching,

    /// 模糊匹配
    FuzzyMatching,

    /// 语义消歧
    SemanticDisambiguation,

    /// 自指检测
    SelfReferenceDetection,

    /// 格式检测
    FormatDetection,

    /// 类别推断
    CategoryInference,

    /// 用户反馈
    UserFeedback,

    /// 三天才裁决
    TrinityAdjudicator,

    /// 其他
    Other,
}

/// 纠正状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CorrectionStatus {
    /// 待纠正
    Pending,

    /// 纠正中
    InProgress,

    /// 已纠正
    Corrected,

    /// 已确认（人工确认）
    Confirmed,

    /// 已忽略
    Ignored,

    /// 无法纠正
    Uncorrectable,
}

/// 误判记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MisjudgmentRecord {
    /// 唯一ID
    pub id: u64,

    /// 误判类型
    pub misjudgment_type: MisjudgmentType,

    /// 严重程度
    pub severity: Severity,

    /// 来源
    pub source: MisjudgmentSource,

    /// 原始输入
    pub original_input: String,

    /// 错误结果
    pub wrong_result: String,

    /// 正确结果（如果已知）
    pub correct_result: Option<String>,

    /// 上下文信息
    pub context: HashMap<String, String>,

    /// 时间戳
    pub timestamp: DateTime<Utc>,

    /// 纠正状态
    pub correction_status: CorrectionStatus,

    /// 纠正时间
    pub corrected_at: Option<DateTime<Utc>>,

    /// 纠正方法
    pub correction_method: Option<String>,

    /// 影响范围（受影响的认知素ID列表）
    pub affected_particles: Vec<u64>,

    /// 备注
    pub notes: String,

    /// 出现次数（相同误判的重复次数）
    pub occurrence_count: u64,
}

impl MisjudgmentRecord {
    /// 创建新的误判记录
    pub fn new(
        id: u64,
        misjudgment_type: MisjudgmentType,
        severity: Severity,
        source: MisjudgmentSource,
        original_input: &str,
        wrong_result: &str,
    ) -> Self {
        Self {
            id,
            misjudgment_type,
            severity,
            source,
            original_input: original_input.to_string(),
            wrong_result: wrong_result.to_string(),
            correct_result: None,
            context: HashMap::new(),
            timestamp: Utc::now(),
            correction_status: CorrectionStatus::Pending,
            corrected_at: None,
            correction_method: None,
            affected_particles: Vec::new(),
            notes: String::new(),
            occurrence_count: 1,
        }
    }

    /// 设置正确结果
    pub fn with_correct_result(mut self, correct: &str) -> Self {
        self.correct_result = Some(correct.to_string());
        self
    }

    /// 添加上下文信息
    pub fn with_context(mut self, key: &str, value: &str) -> Self {
        self.context.insert(key.to_string(), value.to_string());
        self
    }

    /// 设置影响范围
    pub fn with_affected_particles(mut self, particles: Vec<u64>) -> Self {
        self.affected_particles = particles;
        self
    }

    /// 设置备注
    pub fn with_notes(mut self, notes: &str) -> Self {
        self.notes = notes.to_string();
        self
    }

    /// 标记为已纠正
    pub fn mark_corrected(&mut self, method: &str) {
        self.correction_status = CorrectionStatus::Corrected;
        self.corrected_at = Some(Utc::now());
        self.correction_method = Some(method.to_string());
    }

    /// 标记为已确认
    pub fn mark_confirmed(&mut self) {
        self.correction_status = CorrectionStatus::Confirmed;
    }

    /// 标记为已忽略
    pub fn mark_ignored(&mut self) {
        self.correction_status = CorrectionStatus::Ignored;
    }

    /// 增加出现次数
    pub fn increment_occurrence(&mut self) {
        self.occurrence_count += 1;
    }
}

/// 纠正建议
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrectionSuggestion {
    /// 建议ID
    pub id: u64,

    /// 关联的误判记录ID
    pub misjudgment_id: u64,

    /// 建议类型
    pub suggestion_type: SuggestionType,

    /// 建议描述
    pub description: String,

    /// 建议代码（如果有）
    pub code_snippet: Option<String>,

    /// 置信度 [0.0, 1.0]
    pub confidence: f32,

    /// 是否已应用
    pub applied: bool,
}

/// 纠正建议类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SuggestionType {
    /// 添加模式规则
    AddPatternRule,

    /// 修改模式规则
    ModifyPatternRule,

    /// 添加黑名单
    AddBlacklist,

    /// 移除黑名单
    RemoveBlacklist,

    /// 调整模糊匹配阈值
    AdjustFuzzyThreshold,

    /// 添加语义消歧规则
    AddDisambiguationRule,

    /// 修改类别定义
    ModifyCategoryDefinition,

    /// 人工审核
    ManualReview,

    /// 其他
    Other,
}

/// 误判统计
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MisjudgmentStats {
    /// 总误判数
    pub total: u64,

    /// 按类型统计
    pub by_type: HashMap<MisjudgmentType, u64>,

    /// 按严重程度统计
    pub by_severity: HashMap<Severity, u64>,

    /// 按来源统计
    pub by_source: HashMap<MisjudgmentSource, u64>,

    /// 按纠正状态统计
    pub by_status: HashMap<CorrectionStatus, u64>,

    /// 待纠正数
    pub pending_count: u64,

    /// 已纠正数
    pub corrected_count: u64,

    /// 平均出现次数
    pub avg_occurrence: f64,

    /// 高频误判（出现次数 >= 5）
    pub high_frequency_count: u64,
}

/// 误判管理器
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MisjudgmentManager {
    /// 误判记录
    records: HashMap<u64, MisjudgmentRecord>,

    /// 纠正建议
    suggestions: HashMap<u64, CorrectionSuggestion>,

    /// 下一个记录ID
    next_id: u64,

    /// 下一个建议ID
    next_suggestion_id: u64,

    /// 最近误判队列（用于快速访问）
    recent_queue: VecDeque<u64>,

    /// 最近队列最大长度
    max_recent: usize,

    /// 误判索引：按类型索引
    type_index: HashMap<MisjudgmentType, Vec<u64>>,

    /// 误判索引：按来源索引
    source_index: HashMap<MisjudgmentSource, Vec<u64>>,

    /// 误判索引：按纠正状态索引
    status_index: HashMap<CorrectionStatus, Vec<u64>>,
}

impl Default for MisjudgmentManager {
    fn default() -> Self {
        Self {
            records: HashMap::new(),
            suggestions: HashMap::new(),
            next_id: 1,
            next_suggestion_id: 1,
            recent_queue: VecDeque::new(),
            max_recent: 100,
            type_index: HashMap::new(),
            source_index: HashMap::new(),
            status_index: HashMap::new(),
        }
    }
}

impl MisjudgmentManager {
    /// 创建新的误判管理器
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置最近队列最大长度
    pub fn with_max_recent(mut self, max: usize) -> Self {
        self.max_recent = max;
        self
    }

    /// 记录误判
    pub fn record(
        &mut self,
        misjudgment_type: MisjudgmentType,
        severity: Severity,
        source: MisjudgmentSource,
        original_input: &str,
        wrong_result: &str,
    ) -> u64 {
        // 检查是否已存在相同误判
        let existing_id = self.find_similar(misjudgment_type, source, original_input, wrong_result);

        if let Some(id) = existing_id {
            // 增加出现次数
            if let Some(record) = self.records.get_mut(&id) {
                record.increment_occurrence();
            }
            return id;
        }

        // 创建新记录
        let id = self.next_id;
        self.next_id += 1;

        let record = MisjudgmentRecord::new(
            id,
            misjudgment_type,
            severity,
            source,
            original_input,
            wrong_result,
        );

        // 更新索引
        self.type_index
            .entry(misjudgment_type)
            .or_default()
            .push(id);
        self.source_index.entry(source).or_default().push(id);
        self.status_index
            .entry(CorrectionStatus::Pending)
            .or_default()
            .push(id);

        // 更新最近队列
        self.recent_queue.push_back(id);
        if self.recent_queue.len() > self.max_recent {
            self.recent_queue.pop_front();
        }

        self.records.insert(id, record);
        id
    }

    /// 记录误判（带完整信息）
    pub fn record_full(&mut self, record: MisjudgmentRecord) -> u64 {
        let id = if record.id == 0 {
            self.next_id
        } else {
            record.id
        };
        self.next_id = self.next_id.max(id + 1);

        // 更新索引
        self.type_index
            .entry(record.misjudgment_type)
            .or_default()
            .push(id);
        self.source_index
            .entry(record.source)
            .or_default()
            .push(id);
        self.status_index
            .entry(record.correction_status)
            .or_default()
            .push(id);

        // 更新最近队列
        self.recent_queue.push_back(id);
        if self.recent_queue.len() > self.max_recent {
            self.recent_queue.pop_front();
        }

        self.records.insert(id, record);
        id
    }

    /// 查找相似误判
    fn find_similar(
        &self,
        misjudgment_type: MisjudgmentType,
        source: MisjudgmentSource,
        original_input: &str,
        wrong_result: &str,
    ) -> Option<u64> {
        // 查找相同类型和来源的误判
        if let Some(ids) = self.type_index.get(&misjudgment_type) {
            for &id in ids {
                if let Some(record) = self.records.get(&id) {
                    if record.source == source
                        && record.original_input == original_input
                        && record.wrong_result == wrong_result
                    {
                        return Some(id);
                    }
                }
            }
        }
        None
    }

    /// 获取误判记录
    pub fn get(&self, id: u64) -> Option<&MisjudgmentRecord> {
        self.records.get(&id)
    }

    /// 获取误判记录（可变）
    pub fn get_mut(&mut self, id: u64) -> Option<&mut MisjudgmentRecord> {
        self.records.get_mut(&id)
    }

    /// 标记为已纠正
    pub fn mark_corrected(&mut self, id: u64, method: &str) -> bool {
        if let Some(record) = self.records.get_mut(&id) {
            let old_status = record.correction_status;
            record.mark_corrected(method);

            // 更新状态索引
            self.update_status_index(id, old_status, CorrectionStatus::Corrected);
            true
        } else {
            false
        }
    }

    /// 标记为已确认
    pub fn mark_confirmed(&mut self, id: u64) -> bool {
        if let Some(record) = self.records.get_mut(&id) {
            let old_status = record.correction_status;
            record.mark_confirmed();
            self.update_status_index(id, old_status, CorrectionStatus::Confirmed);
            true
        } else {
            false
        }
    }

    /// 标记为已忽略
    pub fn mark_ignored(&mut self, id: u64) -> bool {
        if let Some(record) = self.records.get_mut(&id) {
            let old_status = record.correction_status;
            record.mark_ignored();
            self.update_status_index(id, old_status, CorrectionStatus::Ignored);
            true
        } else {
            false
        }
    }

    /// 更新状态索引
    fn update_status_index(
        &mut self,
        id: u64,
        old_status: CorrectionStatus,
        new_status: CorrectionStatus,
    ) {
        if old_status != new_status {
            if let Some(ids) = self.status_index.get_mut(&old_status) {
                ids.retain(|&x| x != id);
            }
            self.status_index.entry(new_status).or_default().push(id);
        }
    }

    /// 添加纠正建议
    pub fn add_suggestion(
        &mut self,
        misjudgment_id: u64,
        suggestion_type: SuggestionType,
        description: &str,
        confidence: f32,
    ) -> u64 {
        let id = self.next_suggestion_id;
        self.next_suggestion_id += 1;

        let suggestion = CorrectionSuggestion {
            id,
            misjudgment_id,
            suggestion_type,
            description: description.to_string(),
            code_snippet: None,
            confidence,
            applied: false,
        };

        self.suggestions.insert(id, suggestion);
        id
    }

    /// 添加纠正建议（带代码片段）
    pub fn add_suggestion_with_code(
        &mut self,
        misjudgment_id: u64,
        suggestion_type: SuggestionType,
        description: &str,
        code_snippet: &str,
        confidence: f32,
    ) -> u64 {
        let id = self.next_suggestion_id;
        self.next_suggestion_id += 1;

        let suggestion = CorrectionSuggestion {
            id,
            misjudgment_id,
            suggestion_type,
            description: description.to_string(),
            code_snippet: Some(code_snippet.to_string()),
            confidence,
            applied: false,
        };

        self.suggestions.insert(id, suggestion);
        id
    }

    /// 应用纠正建议
    pub fn apply_suggestion(&mut self, suggestion_id: u64) -> bool {
        if let Some(suggestion) = self.suggestions.get_mut(&suggestion_id) {
            suggestion.applied = true;

            // 同时更新关联的误判记录
            let misjudgment_id = suggestion.misjudgment_id;
            if let Some(record) = self.records.get_mut(&misjudgment_id) {
                if record.correction_status == CorrectionStatus::Pending {
                    record.mark_corrected(&suggestion.description);
                }
            }
            true
        } else {
            false
        }
    }

    /// 获取最近误判
    pub fn get_recent(&self, limit: usize) -> Vec<&MisjudgmentRecord> {
        self.recent_queue
            .iter()
            .rev()
            .take(limit)
            .filter_map(|&id| self.records.get(&id))
            .collect()
    }

    /// 获取待纠正误判
    pub fn get_pending(&self) -> Vec<&MisjudgmentRecord> {
        self.status_index
            .get(&CorrectionStatus::Pending)
            .map(|ids| ids.iter().filter_map(|&id| self.records.get(&id)).collect())
            .unwrap_or_default()
    }

    /// 按类型获取误判
    pub fn get_by_type(&self, misjudgment_type: MisjudgmentType) -> Vec<&MisjudgmentRecord> {
        self.type_index
            .get(&misjudgment_type)
            .map(|ids| ids.iter().filter_map(|&id| self.records.get(&id)).collect())
            .unwrap_or_default()
    }

    /// 按来源获取误判
    pub fn get_by_source(&self, source: MisjudgmentSource) -> Vec<&MisjudgmentRecord> {
        self.source_index
            .get(&source)
            .map(|ids| ids.iter().filter_map(|&id| self.records.get(&id)).collect())
            .unwrap_or_default()
    }

    /// 获取统计信息
    pub fn stats(&self) -> MisjudgmentStats {
        let mut stats = MisjudgmentStats::default();

        for record in self.records.values() {
            stats.total += 1;

            *stats.by_type.entry(record.misjudgment_type).or_default() += 1;
            *stats.by_severity.entry(record.severity).or_default() += 1;
            *stats.by_source.entry(record.source).or_default() += 1;
            *stats.by_status.entry(record.correction_status).or_default() += 1;

            if record.correction_status == CorrectionStatus::Pending {
                stats.pending_count += 1;
            }
            if record.correction_status == CorrectionStatus::Corrected
                || record.correction_status == CorrectionStatus::Confirmed
            {
                stats.corrected_count += 1;
            }

            if record.occurrence_count >= 5 {
                stats.high_frequency_count += 1;
            }
        }

        if stats.total > 0 {
            let total_occurrence: u64 = self.records.values().map(|r| r.occurrence_count).sum();
            stats.avg_occurrence = total_occurrence as f64 / stats.total as f64;
        }

        stats
    }

    /// 生成纠正建议（自动分析）
    pub fn generate_suggestions(&mut self) -> Vec<u64> {
        // 先收集需要处理的误判信息，避免借用冲突
        let pending_records: Vec<(u64, MisjudgmentType, String, String)> = self
            .records
            .values()
            .filter(|r| r.correction_status == CorrectionStatus::Pending)
            .map(|r| {
                (
                    r.id,
                    r.misjudgment_type,
                    r.wrong_result.clone(),
                    r.original_input.clone(),
                )
            })
            .collect();

        let mut suggestion_ids = Vec::new();

        for (record_id, misjudgment_type, wrong_result, original_input) in pending_records {
            // 根据误判类型生成建议
            let suggestion_id = match misjudgment_type {
                MisjudgmentType::FalsePositiveEntity => {
                    // 建议添加黑名单
                    self.add_suggestion(
                        record_id,
                        SuggestionType::AddBlacklist,
                        &format!("将 '{}' 添加到实体黑名单", wrong_result),
                        0.8,
                    )
                }
                MisjudgmentType::FalseNegativeEntity => {
                    // 建议添加模式规则
                    self.add_suggestion(
                        record_id,
                        SuggestionType::AddPatternRule,
                        &format!("添加模式规则以识别 '{}'", original_input),
                        0.7,
                    )
                }
                MisjudgmentType::FuzzyMatchError => {
                    // 建议调整阈值
                    self.add_suggestion(
                        record_id,
                        SuggestionType::AdjustFuzzyThreshold,
                        "调整模糊匹配阈值",
                        0.6,
                    )
                }
                MisjudgmentType::SemanticDisambiguationError => {
                    // 建议添加消歧规则
                    self.add_suggestion(
                        record_id,
                        SuggestionType::AddDisambiguationRule,
                        "添加语义消歧规则",
                        0.7,
                    )
                }
                MisjudgmentType::CategoryMisjudgment => {
                    // 建议修改类别定义
                    self.add_suggestion(
                        record_id,
                        SuggestionType::ModifyCategoryDefinition,
                        "修改类别定义",
                        0.6,
                    )
                }
                _ => {
                    // 其他类型建议人工审核
                    self.add_suggestion(
                        record_id,
                        SuggestionType::ManualReview,
                        "需要人工审核",
                        0.5,
                    )
                }
            };
            suggestion_ids.push(suggestion_id);
        }

        suggestion_ids
    }

    /// 清除已纠正的记录
    pub fn clear_corrected(&mut self) -> usize {
        let corrected_ids: Vec<u64> = self
            .records
            .iter()
            .filter(|(_, r)| r.correction_status == CorrectionStatus::Corrected)
            .map(|(&id, _)| id)
            .collect();

        let count = corrected_ids.len();

        for id in &corrected_ids {
            self.records.remove(id);
            for ids in self.type_index.values_mut() {
                ids.retain(|&x| x != *id);
            }
            for ids in self.source_index.values_mut() {
                ids.retain(|&x| x != *id);
            }
            for ids in self.status_index.values_mut() {
                ids.retain(|&x| x != *id);
            }
        }

        self.recent_queue.retain(|&id| !corrected_ids.contains(&id));

        count
    }

    /// 获取误判总数
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// 是否为空
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

impl std::fmt::Display for MisjudgmentStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "=== 误判统计 ===")?;
        writeln!(f, "总误判数: {}", self.total)?;
        writeln!(f, "待纠正: {}", self.pending_count)?;
        writeln!(f, "已纠正: {}", self.corrected_count)?;
        writeln!(f, "高频误判: {}", self.high_frequency_count)?;
        writeln!(f, "平均出现次数: {:.2}", self.avg_occurrence)?;

        writeln!(f, "\n按类型:")?;
        for (t, count) in &self.by_type {
            writeln!(f, "  {}: {}", t, count)?;
        }

        writeln!(f, "\n按严重程度:")?;
        for (s, count) in &self.by_severity {
            writeln!(f, "  {}: {}", s, count)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_misjudgment_record_creation() {
        let record = MisjudgmentRecord::new(
            1,
            MisjudgmentType::FalsePositiveEntity,
            Severity::Moderate,
            MisjudgmentSource::CognisParser,
            "测试输入",
            "错误结果",
        );

        assert_eq!(record.id, 1);
        assert_eq!(record.misjudgment_type, MisjudgmentType::FalsePositiveEntity);
        assert_eq!(record.severity, Severity::Moderate);
        assert_eq!(record.correction_status, CorrectionStatus::Pending);
        assert_eq!(record.occurrence_count, 1);
    }

    #[test]
    fn test_misjudgment_record_with_methods() {
        let record = MisjudgmentRecord::new(
            1,
            MisjudgmentType::FalseRelation,
            Severity::Severe,
            MisjudgmentSource::PatternMatching,
            "A是B",
            "错误关系",
        )
        .with_correct_result("正确关系")
        .with_context("file", "test.rs")
        .with_notes("测试备注");

        assert_eq!(record.correct_result, Some("正确关系".to_string()));
        assert_eq!(record.context.get("file"), Some(&"test.rs".to_string()));
        assert_eq!(record.notes, "测试备注");
    }

    #[test]
    fn test_misjudgment_manager_new() {
        let manager = MisjudgmentManager::new();
        assert!(manager.is_empty());
        assert_eq!(manager.len(), 0);
    }

    #[test]
    fn test_misjudgment_manager_record() {
        let mut manager = MisjudgmentManager::new();

        let id = manager.record(
            MisjudgmentType::FalsePositiveEntity,
            Severity::Minor,
            MisjudgmentSource::CognisParser,
            "测试",
            "错误",
        );

        assert!(id > 0);
        assert_eq!(manager.len(), 1);

        let record = manager.get(id).unwrap();
        assert_eq!(record.misjudgment_type, MisjudgmentType::FalsePositiveEntity);
    }

    #[test]
    fn test_misjudgment_manager_duplicate() {
        let mut manager = MisjudgmentManager::new();

        let id1 = manager.record(
            MisjudgmentType::FalsePositiveEntity,
            Severity::Minor,
            MisjudgmentSource::CognisParser,
            "测试",
            "错误",
        );

        let id2 = manager.record(
            MisjudgmentType::FalsePositiveEntity,
            Severity::Minor,
            MisjudgmentSource::CognisParser,
            "测试",
            "错误",
        );

        // 相同误判应该返回相同ID
        assert_eq!(id1, id2);
        assert_eq!(manager.len(), 1);

        // 出现次数应该增加
        let record = manager.get(id1).unwrap();
        assert_eq!(record.occurrence_count, 2);
    }

    #[test]
    fn test_misjudgment_manager_mark_corrected() {
        let mut manager = MisjudgmentManager::new();

        let id = manager.record(
            MisjudgmentType::FalsePositiveEntity,
            Severity::Minor,
            MisjudgmentSource::CognisParser,
            "测试",
            "错误",
        );

        let result = manager.mark_corrected(id, "添加黑名单");
        assert!(result);

        let record = manager.get(id).unwrap();
        assert_eq!(record.correction_status, CorrectionStatus::Corrected);
        assert!(record.corrected_at.is_some());
    }

    #[test]
    fn test_misjudgment_manager_stats() {
        let mut manager = MisjudgmentManager::new();

        manager.record(
            MisjudgmentType::FalsePositiveEntity,
            Severity::Minor,
            MisjudgmentSource::CognisParser,
            "测试1",
            "错误1",
        );

        manager.record(
            MisjudgmentType::FalseNegativeEntity,
            Severity::Severe,
            MisjudgmentSource::PatternMatching,
            "测试2",
            "错误2",
        );

        let stats = manager.stats();
        assert_eq!(stats.total, 2);
        assert_eq!(stats.pending_count, 2);
        assert_eq!(stats.by_type.get(&MisjudgmentType::FalsePositiveEntity), Some(&1));
        assert_eq!(stats.by_type.get(&MisjudgmentType::FalseNegativeEntity), Some(&1));
    }

    #[test]
    fn test_misjudgment_manager_get_pending() {
        let mut manager = MisjudgmentManager::new();

        let id1 = manager.record(
            MisjudgmentType::FalsePositiveEntity,
            Severity::Minor,
            MisjudgmentSource::CognisParser,
            "测试1",
            "错误1",
        );

        let id2 = manager.record(
            MisjudgmentType::FalseNegativeEntity,
            Severity::Severe,
            MisjudgmentSource::PatternMatching,
            "测试2",
            "错误2",
        );

        let pending = manager.get_pending();
        assert_eq!(pending.len(), 2);

        // 纠正一个
        manager.mark_corrected(id1, "已纠正");

        let pending = manager.get_pending();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].id, id2);
    }

    #[test]
    fn test_misjudgment_manager_get_by_type() {
        let mut manager = MisjudgmentManager::new();

        manager.record(
            MisjudgmentType::FalsePositiveEntity,
            Severity::Minor,
            MisjudgmentSource::CognisParser,
            "测试1",
            "错误1",
        );

        manager.record(
            MisjudgmentType::FalseNegativeEntity,
            Severity::Severe,
            MisjudgmentSource::PatternMatching,
            "测试2",
            "错误2",
        );

        manager.record(
            MisjudgmentType::FalsePositiveEntity,
            Severity::Moderate,
            MisjudgmentSource::FuzzyMatching,
            "测试3",
            "错误3",
        );

        let fp_records = manager.get_by_type(MisjudgmentType::FalsePositiveEntity);
        assert_eq!(fp_records.len(), 2);

        let fn_records = manager.get_by_type(MisjudgmentType::FalseNegativeEntity);
        assert_eq!(fn_records.len(), 1);
    }

    #[test]
    fn test_misjudgment_manager_add_suggestion() {
        let mut manager = MisjudgmentManager::new();

        let record_id = manager.record(
            MisjudgmentType::FalsePositiveEntity,
            Severity::Minor,
            MisjudgmentSource::CognisParser,
            "测试",
            "错误",
        );

        let suggestion_id = manager.add_suggestion(
            record_id,
            SuggestionType::AddBlacklist,
            "添加到黑名单",
            0.8,
        );

        assert!(suggestion_id > 0);
    }

    #[test]
    fn test_misjudgment_manager_apply_suggestion() {
        let mut manager = MisjudgmentManager::new();

        let record_id = manager.record(
            MisjudgmentType::FalsePositiveEntity,
            Severity::Minor,
            MisjudgmentSource::CognisParser,
            "测试",
            "错误",
        );

        let suggestion_id = manager.add_suggestion(
            record_id,
            SuggestionType::AddBlacklist,
            "添加到黑名单",
            0.8,
        );

        let result = manager.apply_suggestion(suggestion_id);
        assert!(result);

        // 检查误判记录也被更新
        let record = manager.get(record_id).unwrap();
        assert_eq!(record.correction_status, CorrectionStatus::Corrected);
    }

    #[test]
    fn test_misjudgment_manager_generate_suggestions() {
        let mut manager = MisjudgmentManager::new();

        manager.record(
            MisjudgmentType::FalsePositiveEntity,
            Severity::Minor,
            MisjudgmentSource::CognisParser,
            "测试1",
            "错误1",
        );

        manager.record(
            MisjudgmentType::FalseNegativeEntity,
            Severity::Severe,
            MisjudgmentSource::PatternMatching,
            "测试2",
            "错误2",
        );

        let suggestion_ids = manager.generate_suggestions();
        assert_eq!(suggestion_ids.len(), 2);
    }

    #[test]
    fn test_misjudgment_manager_get_recent() {
        let mut manager = MisjudgmentManager::new();

        for i in 0..5 {
            manager.record(
                MisjudgmentType::FalsePositiveEntity,
                Severity::Minor,
                MisjudgmentSource::CognisParser,
                &format!("测试{}", i),
                &format!("错误{}", i),
            );
        }

        let recent = manager.get_recent(3);
        assert_eq!(recent.len(), 3);
    }

    #[test]
    fn test_misjudgment_manager_clear_corrected() {
        let mut manager = MisjudgmentManager::new();

        let id1 = manager.record(
            MisjudgmentType::FalsePositiveEntity,
            Severity::Minor,
            MisjudgmentSource::CognisParser,
            "测试1",
            "错误1",
        );

        manager.record(
            MisjudgmentType::FalseNegativeEntity,
            Severity::Severe,
            MisjudgmentSource::PatternMatching,
            "测试2",
            "错误2",
        );

        manager.mark_corrected(id1, "已纠正");

        let count = manager.clear_corrected();
        assert_eq!(count, 1);
        assert_eq!(manager.len(), 1);
    }

    #[test]
    fn test_misjudgment_stats_display() {
        let mut manager = MisjudgmentManager::new();

        manager.record(
            MisjudgmentType::FalsePositiveEntity,
            Severity::Minor,
            MisjudgmentSource::CognisParser,
            "测试",
            "错误",
        );

        let stats = manager.stats();
        let display = format!("{}", stats);

        assert!(display.contains("误判统计"));
        assert!(display.contains("总误判数: 1"));
    }
}
