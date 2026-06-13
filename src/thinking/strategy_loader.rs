//! 策略加载器 - 从 Markdown 文档加载思维策略
//!
//! 功能：
//! - 解析策略 Markdown 文档
//! - 热加载策略更新
//! - 策略版本管理

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// 策略元信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyMeta {
    pub id: String,
    pub version: String,
    pub problem_types: Vec<String>,
    pub complexity_level: ComplexityLevel,
    pub created_at: String,
    pub updated_at: String,
}

/// 复杂度级别
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComplexityLevel {
    Minimal = 1,
    Standard = 2,
    Deep = 3,
    Exhaustive = 5,
}

impl ComplexityLevel {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "minimal" => ComplexityLevel::Minimal,
            "standard" => ComplexityLevel::Standard,
            "deep" => ComplexityLevel::Deep,
            "exhaustive" => ComplexityLevel::Exhaustive,
            _ => ComplexityLevel::Standard,
        }
    }

    pub fn weight(&self) -> usize {
        *self as usize
    }
}

/// 策略步骤
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyStep {
    pub order: usize,
    pub description: String,
    pub sub_steps: Vec<String>,
}

/// 安全约束
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConstraints {
    /// 是否允许修改所知层
    pub allow_modify_knowledge: bool,
    /// 是否允许创建子画布
    pub allow_create_subcanvas: bool,
    /// 子画布继承约束
    pub subcanvas_inheritance: String,
    /// 特殊限制
    pub special_restrictions: String,
}

impl Default for SecurityConstraints {
    fn default() -> Self {
        Self {
            allow_modify_knowledge: false,
            allow_create_subcanvas: false,
            subcanvas_inheritance: String::new(),
            special_restrictions: String::new(),
        }
    }
}

/// 策略文档
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyDocument {
    pub meta: StrategyMeta,
    pub preconditions: Vec<String>,
    pub steps: Vec<StrategyStep>,
    pub output_format: String,
    pub security_constraints: SecurityConstraints,
    pub success_cases: Vec<String>,
    pub failure_cases: Vec<String>,
    pub evolution_history: Vec<String>,
    pub raw_content: String,
    pub file_path: PathBuf,
    pub last_modified: Option<SystemTime>,
}

/// 策略加载器
pub struct StrategyLoader {
    strategies_dir: PathBuf,
    strategies: HashMap<String, StrategyDocument>,
    watch_enabled: bool,
}

impl StrategyLoader {
    /// 创建策略加载器
    pub fn new(strategies_dir: impl AsRef<Path>) -> Self {
        Self {
            strategies_dir: strategies_dir.as_ref().to_path_buf(),
            strategies: HashMap::new(),
            watch_enabled: false,
        }
    }

    /// 加载所有策略
    pub fn load_all(&mut self) -> Result<usize, String> {
        if !self.strategies_dir.exists() {
            std::fs::create_dir_all(&self.strategies_dir)
                .map_err(|e| format!("创建策略目录失败: {}", e))?;
            return Ok(0);
        }

        let mut loaded = 0;
        for entry in std::fs::read_dir(&self.strategies_dir)
            .map_err(|e| format!("读取策略目录失败: {}", e))?
        {
            let entry = entry.map_err(|e| format!("读取目录项失败: {}", e))?;
            let path = entry.path();

            if path.extension().map(|e| e == "md").unwrap_or(false) {
                // 跳过模板文件
                if path.file_name().map(|n| n == "_template.md").unwrap_or(false) {
                    continue;
                }
                if let Ok(doc) = self.parse_strategy_file(&path) {
                    self.strategies.insert(doc.meta.id.clone(), doc);
                    loaded += 1;
                }
            }
        }

        Ok(loaded)
    }

    /// 解析策略文件
    fn parse_strategy_file(&self, path: &Path) -> Result<StrategyDocument, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("读取文件失败: {}", e))?;

        let last_modified = std::fs::metadata(path)
            .ok()
            .and_then(|m| m.modified().ok());

        self.parse_strategy_content(&content, path.to_path_buf(), last_modified)
    }

    /// 解析策略内容
    fn parse_strategy_content(
        &self,
        content: &str,
        path: PathBuf,
        last_modified: Option<SystemTime>,
    ) -> Result<StrategyDocument, String> {
        // 解析元信息
        let meta = self.parse_meta_section(content)?;

        // 解析前置条件
        let preconditions = self.parse_preconditions(content);

        // 解析步骤
        let steps = self.parse_steps(content);

        // 解析案例
        let success_cases = self.parse_cases(content, "成功案例");
        let failure_cases = self.parse_cases(content, "失败案例");

        // 解析进化历史
        let evolution_history = self.parse_evolution_history(content);

        // 解析安全约束
        let security_constraints = self.parse_security_constraints(content);

        Ok(StrategyDocument {
            meta,
            preconditions,
            steps,
            output_format: String::new(),
            security_constraints,
            success_cases,
            failure_cases,
            evolution_history,
            raw_content: content.to_string(),
            file_path: path,
            last_modified,
        })
    }

    /// 解析元信息部分
    fn parse_meta_section(&self, content: &str) -> Result<StrategyMeta, String> {
        let mut id = String::new();
        let mut version = "1.0.0".to_string();
        let mut problem_types = Vec::new();
        let mut complexity = ComplexityLevel::Standard;
        let mut created_at = String::new();
        let mut updated_at = String::new();

        for line in content.lines() {
            if line.starts_with("- **ID**:") {
                id = line.split(':').nth(1)
                    .map(|s| s.trim().trim_matches('`').to_string())
                    .unwrap_or_default();
            } else if line.starts_with("- **版本**:") {
                version = line.split(':').nth(1)
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
            } else if line.starts_with("- **适用问题类型**:") {
                problem_types = line.split(':').nth(1)
                    .map(|s| s.trim().split(',')
                        .map(|t| t.trim().to_string())
                        .collect())
                    .unwrap_or_default();
            } else if line.starts_with("- **复杂度级别**:") {
                complexity = line.split(':').nth(1)
                    .map(|s| ComplexityLevel::from_str(s.trim()))
                    .unwrap_or(ComplexityLevel::Standard);
            } else if line.starts_with("- **创建时间**:") {
                created_at = line.split(':').nth(1)
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
            } else if line.starts_with("- **最后更新**:") {
                updated_at = line.split(':').nth(1)
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
            }
        }

        if id.is_empty() {
            return Err("策略缺少 ID".to_string());
        }

        Ok(StrategyMeta {
            id,
            version,
            problem_types,
            complexity_level: complexity,
            created_at,
            updated_at,
        })
    }

    /// 解析前置条件
    fn parse_preconditions(&self, content: &str) -> Vec<String> {
        let mut conditions = Vec::new();
        let mut in_section = false;

        for line in content.lines() {
            if line.contains("## 前置条件") {
                in_section = true;
                continue;
            }
            if in_section && line.starts_with("## ") {
                break;
            }
            if in_section && line.starts_with("- [") {
                conditions.push(line.trim_start_matches("- [x] ")
                    .trim_start_matches("- [ ] ")
                    .to_string());
            }
        }

        conditions
    }

    /// 解析执行步骤
    fn parse_steps(&self, content: &str) -> Vec<StrategyStep> {
        let mut steps = Vec::new();
        let mut in_section = false;
        let mut current_step: Option<StrategyStep> = None;

        for line in content.lines() {
            if line.contains("## 执行步骤") {
                in_section = true;
                continue;
            }
            if in_section && line.starts_with("## ") {
                break;
            }
            if in_section {
                // 主步骤: "1. 步骤描述" 或 "1. **步骤名**: 描述"
                if let Some(rest) = line.strip_prefix(|c: char| c.is_ascii_digit()) {
                    if rest.starts_with(". ") || rest.starts_with(". **") {
                        if let Some(step) = current_step.take() {
                            steps.push(step);
                        }
                        let desc = rest.trim_start_matches(". ")
                            .trim_start_matches(". **")
                            .trim_end_matches("**")
                            .to_string();
                        current_step = Some(StrategyStep {
                            order: steps.len() + 1,
                            description: desc,
                            sub_steps: Vec::new(),
                        });
                    }
                }
                // 子步骤: "   - 子步骤描述"
                else if line.starts_with("   - ") && current_step.is_some() {
                    current_step.as_mut().unwrap()
                        .sub_steps.push(line.trim_start_matches("   - ").to_string());
                }
            }
        }

        if let Some(step) = current_step {
            steps.push(step);
        }

        steps
    }

    /// 解析案例
    fn parse_cases(&self, content: &str, section_name: &str) -> Vec<String> {
        let mut cases = Vec::new();
        let mut in_section = false;

        for line in content.lines() {
            if line.contains(&format!("## {}", section_name)) {
                in_section = true;
                continue;
            }
            if in_section && line.starts_with("## ") {
                break;
            }
            if in_section && line.starts_with("- ") {
                cases.push(line.trim_start_matches("- ").to_string());
            }
        }

        cases
    }

    /// 解析进化历史
    fn parse_evolution_history(&self, content: &str) -> Vec<String> {
        self.parse_cases(content, "进化历史")
    }

    /// 解析安全约束
    fn parse_security_constraints(&self, content: &str) -> SecurityConstraints {
        let mut constraints = SecurityConstraints::default();
        let mut in_section = false;

        for line in content.lines() {
            if line.contains("## 安全约束") {
                in_section = true;
                continue;
            }
            if in_section && line.starts_with("## ") {
                break;
            }
            if in_section && line.starts_with("- **") {
                // 解析字段
                if line.contains("允许修改所知层") {
                    constraints.allow_modify_knowledge = line.contains("是");
                } else if line.contains("允许创建子画布") {
                    constraints.allow_create_subcanvas = line.contains("是");
                } else if line.contains("子画布继承约束") {
                    constraints.subcanvas_inheritance = line.split(':')
                        .nth(1)
                        .map(|s| s.trim().to_string())
                        .unwrap_or_default();
                } else if line.contains("特殊限制") {
                    constraints.special_restrictions = line.split(':')
                        .nth(1)
                        .map(|s| s.trim().to_string())
                        .unwrap_or_default();
                }
            }
        }

        constraints
    }

    /// 获取策略
    pub fn get_strategy(&self, id: &str) -> Option<&StrategyDocument> {
        self.strategies.get(id)
    }

    /// 获取所有策略
    pub fn get_all_strategies(&self) -> &HashMap<String, StrategyDocument> {
        &self.strategies
    }

    /// 按问题类型查找策略
    pub fn find_by_problem_type(&self, problem_type: &str) -> Vec<&StrategyDocument> {
        self.strategies.values()
            .filter(|s| s.meta.problem_types.iter()
                .any(|t| t.contains(problem_type) || problem_type.contains(t)))
            .collect()
    }

    /// 按复杂度查找策略
    pub fn find_by_complexity(&self, max_complexity: ComplexityLevel) -> Vec<&StrategyDocument> {
        self.strategies.values()
            .filter(|s| s.meta.complexity_level.weight() <= max_complexity.weight())
            .collect()
    }

    /// 热重载策略
    pub fn hot_reload(&mut self) -> Result<usize, String> {
        let mut reloaded = 0;

        // 收集需要重载的策略文件路径
        let to_reload: Vec<(String, PathBuf)> = self.strategies.iter()
            .filter_map(|(id, doc)| {
                let current_modified = std::fs::metadata(&doc.file_path)
                    .ok()
                    .and_then(|m| m.modified().ok());

                if current_modified != doc.last_modified {
                    Some((id.clone(), doc.file_path.clone()))
                } else {
                    None
                }
            })
            .collect();

        // 执行重载
        for (id, path) in to_reload {
            if let Ok(new_doc) = self.parse_strategy_file(&path) {
                self.strategies.insert(id.clone(), new_doc);
                reloaded += 1;
                println!("[策略加载器] 热重载策略: {}", id);
            }
        }

        Ok(reloaded)
    }

    /// 启用文件监视
    pub fn enable_watch(&mut self, enable: bool) {
        self.watch_enabled = enable;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_meta_section() {
        let content = r#"
# 测试策略

## 元信息
- **ID**: `strategy.test.example`
- **版本**: 1.0.0
- **适用问题类型**: TestProblem
- **复杂度级别**: Standard
- **创建时间**: 2026-05-27
- **最后更新**: 2026-05-27
"#;
        let loader = StrategyLoader::new("/tmp");
        let meta = loader.parse_meta_section(content).unwrap();

        assert_eq!(meta.id, "strategy.test.example");
        assert_eq!(meta.version, "1.0.0");
        assert_eq!(meta.complexity_level, ComplexityLevel::Standard);
    }

    #[test]
    fn test_complexity_weight() {
        assert_eq!(ComplexityLevel::Minimal.weight(), 1);
        assert_eq!(ComplexityLevel::Standard.weight(), 2);
        assert_eq!(ComplexityLevel::Deep.weight(), 3);
        assert_eq!(ComplexityLevel::Exhaustive.weight(), 5);
    }

    #[test]
    fn test_complexity_from_str() {
        assert_eq!(ComplexityLevel::from_str("minimal"), ComplexityLevel::Minimal);
        assert_eq!(ComplexityLevel::from_str("STANDARD"), ComplexityLevel::Standard);
        assert_eq!(ComplexityLevel::from_str("Deep"), ComplexityLevel::Deep);
        assert_eq!(ComplexityLevel::from_str("exhaustive"), ComplexityLevel::Exhaustive);
        assert_eq!(ComplexityLevel::from_str("unknown"), ComplexityLevel::Standard);
    }

    #[test]
    fn test_parse_preconditions() {
        let content = r#"
## 前置条件
- [x] 条件一
- [ ] 条件二
"#;
        let loader = StrategyLoader::new("/tmp");
        let conditions = loader.parse_preconditions(content);

        assert_eq!(conditions.len(), 2);
        assert!(conditions.contains(&"条件一".to_string()));
        assert!(conditions.contains(&"条件二".to_string()));
    }

    #[test]
    fn test_parse_steps() {
        let content = r#"
## 执行步骤
1. 第一步描述
2. 第二步描述
   - 子步骤2.1
   - 子步骤2.2
3. 第三步描述
"#;
        let loader = StrategyLoader::new("/tmp");
        let steps = loader.parse_steps(content);

        assert_eq!(steps.len(), 3);
        assert_eq!(steps[0].description, "第一步描述");
        assert_eq!(steps[1].sub_steps.len(), 2);
    }

    #[test]
    fn test_parse_cases() {
        let content = r#"
## 成功案例
- 案例1: 描述
- 案例2: 另一个描述

## 失败案例
- 失败1: 原因
"#;
        let loader = StrategyLoader::new("/tmp");
        let success = loader.parse_cases(content, "成功案例");
        let failure = loader.parse_cases(content, "失败案例");

        assert_eq!(success.len(), 2);
        assert_eq!(failure.len(), 1);
    }
}
