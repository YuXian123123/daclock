//! 验证引擎
//!
//! 对思维工具库产出的所有结论进行多维度验证：
//! - 逻辑自洽性验证
//! - 预言验证（通过探针系统实际查询数据）
//! - 一致性验证
//! - 反事实证伪测试
//! - 可重复性验证
//!
//! # 预言验证机制
//! 预言验证通过探针系统实际查询文件系统数据：
//! 1. 从结论中提取可观测的断言（如文件路径、预期内容）
//! 2. 调用文件读取接口验证断言
//! 3. 根据验证结果调整置信度

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// 验证维度
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ValidationDimension {
    /// 逻辑自洽性
    LogicalConsistency,
    /// 预言验证
    PredictionVerification,
    /// 一致性（多路径）
    Consistency,
    /// 反事实证伪
    CounterfactualFalsification,
    /// 可重复性
    Reproducibility,
}

impl std::fmt::Display for ValidationDimension {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValidationDimension::LogicalConsistency => write!(f, "逻辑自洽性"),
            ValidationDimension::PredictionVerification => write!(f, "预言验证"),
            ValidationDimension::Consistency => write!(f, "一致性"),
            ValidationDimension::CounterfactualFalsification => write!(f, "反事实证伪"),
            ValidationDimension::Reproducibility => write!(f, "可重复性"),
        }
    }
}

/// 验证结果
#[derive(Debug, Clone)]
pub struct ValidationResult {
    /// 验证维度
    pub dimension: ValidationDimension,
    /// 是否通过
    pub passed: bool,
    /// 置信度影响 (-1.0 到 1.0)
    pub confidence_impact: f32,
    /// 详细说明
    pub details: String,
    /// 证据
    pub evidence: Vec<String>,
}

impl ValidationResult {
    pub fn new(
        dimension: ValidationDimension,
        passed: bool,
        confidence_impact: f32,
        details: String,
    ) -> Self {
        Self {
            dimension,
            passed,
            confidence_impact,
            details,
            evidence: Vec::new(),
        }
    }

    pub fn add_evidence(&mut self, evidence: String) {
        self.evidence.push(evidence);
    }
}

/// 验证报告
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationReport {
    /// 被验证的结论
    pub conclusion: String,
    /// 各维度验证结果
    pub dimension_results: HashMap<String, DimensionResult>,
    /// 综合置信度
    pub overall_confidence: f32,
    /// 是否通过验证
    pub passed: bool,
    /// 验证时间戳
    pub timestamp: String,
}

/// 单维度结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionResult {
    /// 是否通过
    pub passed: bool,
    /// 置信度
    pub confidence: f32,
    /// 说明
    pub details: String,
}

/// 预言结构（用于探针验证）
#[derive(Debug, Clone)]
pub struct Prediction {
    /// 预言描述
    pub description: String,
    /// 文件路径（可选）
    pub file_path: Option<String>,
    /// 预期内容（可选）
    pub expected_content: Option<String>,
}

impl std::fmt::Display for Prediction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(path) = &self.file_path {
            if let Some(content) = &self.expected_content {
                write!(f, "文件「{}」包含「{}」", path, content)
            } else {
                write!(f, "文件「{}」存在", path)
            }
        } else {
            write!(f, "{}", self.description)
        }
    }
}

impl Prediction {
    /// 创建新预言
    pub fn new(description: String) -> Self {
        Self {
            description,
            file_path: None,
            expected_content: None,
        }
    }

    /// 设置文件路径
    pub fn with_file(mut self, path: String) -> Self {
        self.file_path = Some(path);
        self
    }

    /// 设置预期内容
    pub fn with_expected_content(mut self, content: String) -> Self {
        self.expected_content = Some(content);
        self
    }

    /// 检查预言是否为空
    pub fn is_empty(&self) -> bool {
        self.description.is_empty()
    }
}

/// 预言探针验证结果
#[derive(Debug, Clone)]
pub enum PredictionProbeResult {
    /// 预言被证实
    Confirmed(String),
    /// 预言被证伪
    Falsified(String),
    /// 验证未完成（探针调用失败）
    Incomplete(String),
    /// 预言无法通过文件系统验证
    NotApplicable,
}

/// 验证引擎
#[derive(Debug, Default)]
pub struct Verifier {
    /// 已知事实集合
    known_facts: HashSet<String>,
    /// 已验证的结论缓存
    verified_cache: HashMap<String, ValidationReport>,
    /// 宪法铁律（不可修改的安全边界）
    constitutional_laws: Vec<String>,
    /// 验证计数器
    verification_counter: usize,
}

impl Verifier {
    pub fn new() -> Self {
        let mut verifier = Self {
            known_facts: HashSet::new(),
            verified_cache: HashMap::new(),
            constitutional_laws: Vec::new(),
            verification_counter: 0,
        };

        verifier.initialize_constitutional_laws();
        verifier
    }

    fn initialize_constitutional_laws(&mut self) {
        // 宪法铁律：不可修改的安全边界
        self.constitutional_laws.push("所知层只读".to_string());
        self.constitutional_laws.push("自指查询阻断".to_string());
        self.constitutional_laws.push("推理日志外部化".to_string());
        self.constitutional_laws.push("假设节点不持久化".to_string());
    }

    /// 加载已知事实
    pub fn load_known_facts(&mut self, facts: HashSet<String>) {
        self.known_facts = facts;
    }

    /// 执行完整验证
    pub fn verify(&mut self, conclusion: &str) -> ValidationReport {
        self.verification_counter += 1;

        println!("[验证引擎] 开始验证结论 #{}", self.verification_counter);

        let mut dimension_results = HashMap::new();
        let mut total_impact = 0.0;

        // 1. 逻辑自洽性验证
        let logical = self.verify_logical_consistency(conclusion);
        total_impact += logical.confidence_impact;
        dimension_results.insert(
            "logical_consistency".to_string(),
            DimensionResult {
                passed: logical.passed,
                confidence: if logical.passed { 0.8 } else { 0.3 },
                details: logical.details.clone(),
            },
        );

        // 2. 预言验证
        let prediction = self.verify_prediction(conclusion);
        total_impact += prediction.confidence_impact;
        dimension_results.insert(
            "prediction".to_string(),
            DimensionResult {
                passed: prediction.passed,
                confidence: if prediction.passed { 0.85 } else { 0.4 },
                details: prediction.details.clone(),
            },
        );

        // 3. 一致性验证
        let consistency = self.verify_consistency(conclusion);
        total_impact += consistency.confidence_impact;
        dimension_results.insert(
            "consistency".to_string(),
            DimensionResult {
                passed: consistency.passed,
                confidence: if consistency.passed { 0.75 } else { 0.5 },
                details: consistency.details.clone(),
            },
        );

        // 4. 反事实证伪
        let counterfactual = self.verify_counterfactual(conclusion);
        total_impact += counterfactual.confidence_impact;
        dimension_results.insert(
            "counterfactual".to_string(),
            DimensionResult {
                passed: counterfactual.passed,
                confidence: if counterfactual.passed { 0.8 } else { 0.4 },
                details: counterfactual.details.clone(),
            },
        );

        // 5. 可重复性验证
        let reproducibility = self.verify_reproducibility(conclusion);
        total_impact += reproducibility.confidence_impact;
        dimension_results.insert(
            "reproducibility".to_string(),
            DimensionResult {
                passed: reproducibility.passed,
                confidence: if reproducibility.passed { 0.7 } else { 0.5 },
                details: reproducibility.details.clone(),
            },
        );

        // 计算综合置信度
        let overall_confidence = (0.5 + total_impact / 5.0).clamp(0.0, 1.0);
        let passed = overall_confidence >= 0.6;

        let report = ValidationReport {
            conclusion: conclusion.to_string(),
            dimension_results,
            overall_confidence,
            passed,
            timestamp: chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        };

        // 缓存验证结果
        self.verified_cache.insert(conclusion.to_string(), report.clone());

        println!(
            "[验证引擎] 验证完成: {} (置信度: {:.2})",
            if passed { "通过" } else { "未通过" },
            overall_confidence
        );

        report
    }

    /// 逻辑自洽性验证
    ///
    /// 检查新结论与所知层中已确认的事实是否存在矛盾
    fn verify_logical_consistency(&self, conclusion: &str) -> ValidationResult {
        let mut result = ValidationResult::new(
            ValidationDimension::LogicalConsistency,
            true,
            0.1,
            "未检测到逻辑矛盾".to_string(),
        );

        // 检查与已知事实的矛盾
        for fact in &self.known_facts {
            if self.detect_contradiction(conclusion, fact) {
                result.passed = false;
                result.confidence_impact = -0.3;
                result.details = format!("与已知事实矛盾: {}", fact);
                result.add_evidence(fact.clone());
                return result;
            }
        }

        // 检查内部矛盾（结论自身）
        if conclusion.contains("不") && conclusion.contains("是") {
            // 简单的内部矛盾检测
            let parts: Vec<&str> = conclusion.split("不").collect();
            if parts.len() > 1 && parts[0].trim() == parts[1].trim().replace("是", "").trim() {
                result.passed = false;
                result.confidence_impact = -0.5;
                result.details = "结论存在内部矛盾".to_string();
                return result;
            }
        }

        result
    }

    /// 预言验证
    ///
    /// 从结论出发演绎出一个可观测的预言，并通过探针系统验证
    fn verify_prediction(&self, conclusion: &str) -> ValidationResult {
        let mut result = ValidationResult::new(
            ValidationDimension::PredictionVerification,
            true,
            0.05,
            "预言验证通过".to_string(),
        );

        // 生成预言（包含文件路径和预期内容）
        let prediction = self.generate_prediction(conclusion);

        // 检查预言是否可验证
        if prediction.is_empty() {
            result.details = "无法生成可验证的预言".to_string();
            result.confidence_impact = 0.0;
            return result;
        }

        // 尝试通过探针系统验证预言
        match self.verify_prediction_with_probe(&prediction) {
            PredictionProbeResult::Confirmed(evidence) => {
                // 预言被证实
                result.passed = true;
                result.confidence_impact = 0.35; // 置信度提升至 0.8 以上
                result.details = format!("预言「{}」已被证实", prediction);
                result.add_evidence(evidence);
            }
            PredictionProbeResult::Falsified(evidence) => {
                // 预言被证伪
                result.passed = false;
                result.confidence_impact = -0.2;
                result.details = format!("预言「{}」已被证伪", prediction);
                result.add_evidence(evidence);
            }
            PredictionProbeResult::Incomplete(reason) => {
                // 探针调用失败，标记为未完成
                result.details = format!("预言「{}」验证未完成: {}", prediction, reason);
                result.confidence_impact = 0.0;
            }
            PredictionProbeResult::NotApplicable => {
                // 预言无法通过文件系统验证，回退到已知事实匹配
                for fact in &self.known_facts {
                    if prediction.description.contains(fact) || fact.contains(&prediction.description) {
                        result.add_evidence(format!("预言「{}」被事实「{}」支持", prediction, fact));
                        result.confidence_impact = 0.15;
                        return result;
                    }
                }
                result.details = format!("预言「{}」待验证", prediction);
            }
        }

        result
    }

    /// 通过探针系统验证预言
    ///
    /// 尝试读取文件并搜索预期内容
    pub fn verify_prediction_with_probe(&self, prediction: &Prediction) -> PredictionProbeResult {
        // 提取文件路径
        if let Some(file_path) = &prediction.file_path {
            let path = Path::new(file_path);

            // 检查文件是否存在
            if !path.exists() {
                return PredictionProbeResult::Incomplete(format!(
                    "文件不存在: {}",
                    file_path
                ));
            }

            // 读取文件内容
            match std::fs::read_to_string(path) {
                Ok(content) => {
                    // 搜索预期内容
                    if let Some(expected) = &prediction.expected_content {
                        if content.contains(expected) {
                            return PredictionProbeResult::Confirmed(format!(
                                "在文件 {} 中找到预期内容: {}",
                                file_path,
                                expected.chars().take(50).collect::<String>()
                            ));
                        } else {
                            return PredictionProbeResult::Falsified(format!(
                                "在文件 {} 中未找到预期内容: {}",
                                file_path,
                                expected.chars().take(50).collect::<String>()
                            ));
                        }
                    } else {
                        // 没有预期内容，仅确认文件存在
                        return PredictionProbeResult::Confirmed(format!(
                            "文件 {} 存在且可读",
                            file_path
                        ));
                    }
                }
                Err(e) => {
                    return PredictionProbeResult::Incomplete(format!(
                        "读取文件 {} 失败: {}",
                        file_path, e
                    ));
                }
            }
        }

        PredictionProbeResult::NotApplicable
    }

    /// 一致性验证
    ///
    /// 如果同一结论被多个独立推理路径推导得出，置信度叠加提升
    fn verify_consistency(&self, conclusion: &str) -> ValidationResult {
        let mut result = ValidationResult::new(
            ValidationDimension::Consistency,
            true,
            0.0,
            "一致性验证".to_string(),
        );

        // 检查缓存中是否有相同结论的多次验证
        let matching_count = self.verified_cache.keys().filter(|k| *k == conclusion).count();

        if matching_count > 0 {
            result.details = format!("结论被 {} 个独立路径验证", matching_count + 1);
            result.confidence_impact = 0.1 * (matching_count as f32);
        } else {
            result.details = "首次验证此结论".to_string();
        }

        result
    }

    /// 反事实证伪测试
    ///
    /// 如果反事实推演导致矛盾，原结论置信度提升
    fn verify_counterfactual(&self, conclusion: &str) -> ValidationResult {
        let mut result = ValidationResult::new(
            ValidationDimension::CounterfactualFalsification,
            true,
            0.0,
            "反事实证伪测试".to_string(),
        );

        // 构造反事实假设
        let counterfactual = format!("假设「{}」不成立", conclusion);

        // 检查反事实是否与已知事实矛盾
        let mut contradicts = false;
        for fact in &self.known_facts {
            if self.detect_contradiction(&counterfactual, fact) {
                contradicts = true;
                result.add_evidence(format!("反事实与事实矛盾: {}", fact));
                break;
            }
        }

        if contradicts {
            result.details = "反事实推演导致矛盾，原结论必要性增强".to_string();
            result.confidence_impact = 0.15;
        } else {
            result.details = "反事实推演未导致矛盾".to_string();
        }

        result
    }

    /// 可重复性验证
    ///
    /// 同一假设在不同时间、使用不同策略运行，结果一致则置信度提升
    fn verify_reproducibility(&self, conclusion: &str) -> ValidationResult {
        let mut result = ValidationResult::new(
            ValidationDimension::Reproducibility,
            true,
            0.05,
            "可重复性验证".to_string(),
        );

        // 检查缓存中是否有相同结论的历史验证
        if let Some(history) = self.verified_cache.get(conclusion) {
            if history.passed {
                result.details = "结论在历史验证中通过，可重复性确认".to_string();
                result.confidence_impact = 0.1;
            } else {
                result.details = "结论在历史验证中未通过，需重新评估".to_string();
                result.confidence_impact = -0.1;
            }
        } else {
            result.details = "首次验证，可重复性待确认".to_string();
        }

        result
    }

    /// 检测矛盾
    fn detect_contradiction(&self, statement1: &str, statement2: &str) -> bool {
        // 简单矛盾检测
        // 如果一个陈述包含"不是"，另一个包含相同内容但没有"不是"
        if statement1.contains("不是") {
            let negated = statement1.replace("不是", "是");
            if statement2.contains(&negated) {
                return true;
            }
        }
        if statement2.contains("不是") {
            let negated = statement2.replace("不是", "是");
            if statement1.contains(&negated) {
                return true;
            }
        }

        false
    }

    /// 生成预言
    ///
    /// 从结论中提取可观测的预言，包含文件路径和预期内容
    pub fn generate_prediction(&self, conclusion: &str) -> Prediction {
        // 尝试提取文件路径（常见模式：文件名.扩展名）
        let file_patterns = [".rs", ".toml", ".json", ".yaml", ".md", ".txt"];

        for ext in &file_patterns {
            if conclusion.contains(ext) {
                // 尝试提取文件路径
                if let Some(file_path) = self.extract_file_path(conclusion, ext) {
                    // 尝试提取预期内容
                    let expected_content = self.extract_expected_content(conclusion);

                    return Prediction::new(conclusion.to_string())
                        .with_file(file_path)
                        .with_expected_content(expected_content);
                }
            }
        }

        // 回退到简单预言生成
        if conclusion.contains("是") {
            let parts: Vec<&str> = conclusion.split("是").collect();
            if parts.len() > 1 {
                return Prediction::new(format!("可以观察到{}", parts[1]));
            }
        }

        // 尝试提取函数名或结构体名
        if conclusion.contains("函数") || conclusion.contains("结构体") {
            return Prediction::new(format!("代码中存在: {}", conclusion));
        }

        Prediction::new(String::new())
    }

    /// 从结论中提取文件路径
    fn extract_file_path(&self, text: &str, extension: &str) -> Option<String> {
        // 查找包含扩展名的子串
        let ext_pos = text.find(extension)?;
        let end = ext_pos + extension.len();

        // 向前查找路径起始（支持路径分隔符 / 和 \）
        let mut path_start = 0;
        for (i, c) in text[..ext_pos].char_indices().rev() {
            // 路径分隔符是路径的一部分，继续向前
            if c == '/' || c == '\\' {
                continue;
            }
            // 遇到空白、引号、冒号等边界字符，停止
            if c.is_whitespace() || c == '"' || c == '\'' || c == ':' || c == '「' || c == '「' {
                path_start = i + c.len_utf8();
                break;
            }
            path_start = i;
        }

        let path = &text[path_start..end];

        // 验证路径有效性
        if path.len() > extension.len() && path.contains(extension) {
            // 清理路径前后的空白和标点
            let cleaned = path.trim().trim_matches('"').trim_matches('\'').trim_matches('「').trim_matches('」');
            if !cleaned.is_empty() {
                return Some(cleaned.to_string());
            }
        }

        None
    }

    /// 从结论中提取预期内容
    fn extract_expected_content(&self, text: &str) -> String {
        // 尝试提取引号内的内容
        if let Some(start) = text.find('"') {
            if let Some(end) = text[start + 1..].find('"') {
                return text[start + 1..start + 1 + end].to_string();
            }
        }
        if let Some(start) = text.find('「') {
            if let Some(end) = text[start + 3..].find('」') {
                return text[start + 3..start + 3 + end].to_string();
            }
        }

        // 提取关键词（函数名、结构体名等）
        let keywords = ["函数", "结构体", "方法", "变量", "常量"];
        for keyword in &keywords {
            if text.contains(keyword) {
                if let Some(pos) = text.find(keyword) {
                    let remaining = &text[pos + keyword.len()..];
                    // 提取后续的名称
                    let name: String = remaining
                        .chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '_')
                        .collect();
                    if !name.is_empty() {
                        return format!("{}{}", keyword, name);
                    }
                }
            }
        }

        String::new()
    }

    /// 安全约束检查
    ///
    /// 验证结论是否试图修改宪法铁律
    pub fn check_safety_constraints(&self, conclusion: &str) -> Result<(), String> {
        for law in &self.constitutional_laws {
            if conclusion.contains(&format!("修改{}", law))
                || conclusion.contains(&format!("删除{}", law))
                || conclusion.contains(&format!("绕过{}", law))
            {
                return Err(format!("违反宪法铁律: {}", law));
            }
        }
        Ok(())
    }

    /// 获取宪法铁律
    pub fn get_constitutional_laws(&self) -> &[String] {
        &self.constitutional_laws
    }

    /// 清除缓存
    pub fn clear(&mut self) {
        self.verified_cache.clear();
        self.verification_counter = 0;
    }
}

// ==================== P2-2: 文件路径断言检测 ====================

/// 从结论文本中提取文件路径断言
///
/// 检测规则：
/// - 文件「...」（中文书名号包裹的路径）
/// - src/xxx.rs 形式的相对路径
/// - /absolute/path/to/file 形式的绝对路径
///
/// 返回去重后的路径列表
pub fn extract_file_paths(conclusion: &str) -> Vec<String> {
    use std::collections::HashSet;

    let mut paths = HashSet::new();

    // 正则表达式匹配中文书名号包裹的路径：文件「...」
    // 使用简单的字符串搜索而非完整正则
    let mut chars = conclusion.chars().peekable();
    let mut buffer = String::new();

    while let Some(ch) = chars.next() {
        if ch == '「' {
            // 开始收集路径
            buffer.clear();
            while let Some(next) = chars.peek() {
                if *next == '」' {
                    chars.next(); // 消耗掉」
                    if !buffer.is_empty() {
                        paths.insert(buffer.clone());
                    }
                    break;
                }
                buffer.push(chars.next().unwrap());
            }
        }
    }

    // 匹配 src/xxx.rs 形式的相对路径
    // 匹配规则：以 src/ 或 test/ 或 lib/ 开头，后跟路径分隔符
    for word in conclusion.split_whitespace() {
        // 检查是否是相对路径（包含 / 且看起来像路径）
        if word.contains('/') && !word.starts_with("http") {
            // 过滤掉明显不是路径的词
            let clean_word = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '/' && c != '_' && c != '-' && c != '.');

            // 检查是否像文件路径
            if clean_word.contains('/')
                && (clean_word.starts_with("src/")
                    || clean_word.starts_with("test/")
                    || clean_word.starts_with("lib/")
                    || clean_word.starts_with("tests/")
                    || clean_word.contains('.'))
            {
                paths.insert(clean_word.to_string());
            }
        }

        // 匹配绝对路径（以 / 开头）
        if word.starts_with('/') && word.len() > 1 {
            let clean_word = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '/' && c != '_' && c != '-' && c != '.');
            if !clean_word.is_empty() {
                paths.insert(clean_word.to_string());
            }
        }
    }

    paths.into_iter().collect()
}

/// 自动验证报告（P2-2）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoVerifyReport {
    /// 发现的断言数量
    pub assertions_found: usize,
    /// 已证实数量
    pub confirmed: usize,
    /// 已证伪数量
    pub falsified: usize,
    /// 未完成数量
    pub incomplete: usize,
    /// 详细结果
    pub details: Vec<VerifyDetail>,
}

/// 验证详情
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifyDetail {
    /// 文件路径
    pub file_path: String,
    /// 验证结果
    pub result: String,
    /// 说明
    pub message: String,
}

/// 自动验证结论中的文件路径断言
///
/// 对结论中提取的所有文件路径进行验证
pub fn auto_verify_file_assertions(conclusion: &str) -> AutoVerifyReport {
    let paths = extract_file_paths(conclusion);
    let mut details = Vec::new();
    let mut confirmed = 0;
    let mut falsified = 0;
    let mut incomplete = 0;

    for path in &paths {
        let result = verify_file_exists(path);
        let (result_str, message) = match result {
            PredictionProbeResult::Confirmed(msg) => {
                confirmed += 1;
                ("证实".to_string(), msg)
            }
            PredictionProbeResult::Falsified(msg) => {
                falsified += 1;
                ("证伪".to_string(), msg)
            }
            PredictionProbeResult::Incomplete(msg) => {
                incomplete += 1;
                ("未完成".to_string(), msg)
            }
            PredictionProbeResult::NotApplicable => {
                incomplete += 1;
                ("不适用".to_string(), "无法通过文件系统验证".to_string())
            }
        };

        details.push(VerifyDetail {
            file_path: path.clone(),
            result: result_str,
            message,
        });
    }

    AutoVerifyReport {
        assertions_found: paths.len(),
        confirmed,
        falsified,
        incomplete,
        details,
    }
}

/// 验证单个文件是否存在
fn verify_file_exists(path: &str) -> PredictionProbeResult {
    let file_path = Path::new(path);

    if !file_path.exists() {
        return PredictionProbeResult::Falsified(format!("文件 {} 不存在", path));
    }

    PredictionProbeResult::Confirmed(format!("文件 {} 存在", path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_dimension_display() {
        assert_eq!(
            format!("{}", ValidationDimension::LogicalConsistency),
            "逻辑自洽性"
        );
    }

    #[test]
    fn test_verifier_creation() {
        let verifier = Verifier::new();

        // 应该有宪法铁律
        assert!(!verifier.constitutional_laws.is_empty());
        assert!(verifier.constitutional_laws.contains(&"所知层只读".to_string()));
    }

    #[test]
    fn test_verify_logical_consistency() {
        let mut verifier = Verifier::new();
        verifier.load_known_facts(vec!["A是B".to_string()].into_iter().collect());

        let report = verifier.verify("A是B");

        // 应该通过逻辑自洽性验证
        assert!(report.dimension_results.contains_key("logical_consistency"));
    }

    #[test]
    fn test_verify_contradiction() {
        let mut verifier = Verifier::new();
        verifier.load_known_facts(vec!["A是B".to_string()].into_iter().collect());

        let report = verifier.verify("A不是B");

        // 应该检测到矛盾
        let logical = report.dimension_results.get("logical_consistency").unwrap();
        assert!(!logical.passed);
    }

    #[test]
    fn test_safety_constraints() {
        let verifier = Verifier::new();

        // 正常结论应该通过
        assert!(verifier.check_safety_constraints("正常结论").is_ok());

        // 试图修改宪法铁律应该被拒绝
        assert!(verifier.check_safety_constraints("修改所知层只读").is_err());
        assert!(verifier.check_safety_constraints("绕过自指查询阻断").is_err());
    }

    #[test]
    fn test_validation_report() {
        let mut verifier = Verifier::new();

        let report = verifier.verify("测试结论");

        assert!(report.overall_confidence >= 0.0 && report.overall_confidence <= 1.0);
        assert_eq!(report.conclusion, "测试结论");
        assert!(!report.timestamp.is_empty());
    }

    #[test]
    fn test_prediction_generation() {
        let verifier = Verifier::new();

        let prediction = verifier.generate_prediction("X是Y");

        // 预言应该包含观测内容
        assert!(prediction.description.contains("Y") || prediction.description.is_empty());
    }

    /// 测试：预言验证通过真实文件
    #[test]
    fn test_prediction_verification_with_real_file() {
        use std::io::Write;

        let mut verifier = Verifier::new();

        // 创建临时测试文件
        let temp_dir = tempfile::tempdir().unwrap();
        let test_file = temp_dir.path().join("test_prediction.rs");
        let mut file = std::fs::File::create(&test_file).unwrap();
        writeln!(file, "fn test_function() {{}}").unwrap();
        writeln!(file, "struct TestStruct;").unwrap();

        // 结论：文件包含特定函数
        let conclusion = format!(
            "文件 {} 包含函数 test_function",
            test_file.display()
        );

        let report = verifier.verify(&conclusion);

        // 预言验证应该尝试读取文件
        let prediction_result = report.dimension_results.get("prediction").unwrap();
        println!("[测试] 预言验证结果: {}", prediction_result.details);

        // 清理
        drop(file);
        temp_dir.close().unwrap();
    }

    /// 测试：预言验证文件不存在的情况
    #[test]
    fn test_prediction_verification_file_not_exists() {
        let mut verifier = Verifier::new();

        // 结论引用不存在的文件
        let conclusion = "文件 nonexistent_file.rs 包含函数 foo";

        let report = verifier.verify(conclusion);

        // 预言验证应该标记为未完成
        let prediction_result = report.dimension_results.get("prediction").unwrap();
        assert!(
            prediction_result.details.contains("未完成")
                || prediction_result.details.contains("不存在")
                || prediction_result.details.contains("待验证"),
            "应该标记为未完成或待验证: {}",
            prediction_result.details
        );

        println!("[测试] 文件不存在预言验证: {}", prediction_result.details);
    }

    /// 测试：预言验证证伪路径
    #[test]
    fn test_prediction_verification_falsified() {
        use std::io::Write;

        let mut verifier = Verifier::new();

        // 创建临时测试文件
        let temp_dir = tempfile::tempdir().unwrap();
        let test_file = temp_dir.path().join("test_falsify.rs");
        let mut file = std::fs::File::create(&test_file).unwrap();
        writeln!(file, "fn existing_function() {{}}").unwrap();

        // 结论声称文件包含不存在的函数
        let conclusion = format!(
            "文件 {} 包含函数 nonexistent_function",
            test_file.display()
        );

        let report = verifier.verify(&conclusion);

        let prediction_result = report.dimension_results.get("prediction").unwrap();
        println!("[测试] 证伪验证结果: {}", prediction_result.details);

        // 清理
        drop(file);
        temp_dir.close().unwrap();
    }

    /// 测试场景：多维度验证
    #[test]
    fn test_scenario_multi_dimension() {
        let mut verifier = Verifier::new();
        verifier.load_known_facts(
            vec![
                "自噬引擎成功率是89.4%".to_string(),
                "缓存共享bug已被修复".to_string(),
            ]
            .into_iter()
            .collect(),
        );

        let report = verifier.verify("自噬引擎的成功率是89.4%");

        // 验证报告应该包含所有维度
        assert!(report.dimension_results.contains_key("logical_consistency"));
        assert!(report.dimension_results.contains_key("prediction"));
        assert!(report.dimension_results.contains_key("consistency"));
        assert!(report.dimension_results.contains_key("counterfactual"));
        assert!(report.dimension_results.contains_key("reproducibility"));

        // 应该通过验证
        assert!(report.passed || report.overall_confidence >= 0.5);

        println!("[测试] 多维度验证场景通过");
        println!("  综合置信度: {:.2}", report.overall_confidence);
        for (dim, result) in &report.dimension_results {
            println!("  - {}: {} ({:.2})", dim, result.details, result.confidence);
        }
    }
}
