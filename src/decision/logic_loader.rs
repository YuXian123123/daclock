//! 决策逻辑加载器
//!
//! 从 genius_council/ 目录加载决策逻辑文档，解析关键参数。
//! 支持黑塔和螺丝咕姆的决策风格配置。

use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// 决策逻辑配置
#[derive(Debug, Clone)]
pub struct DecisionLogicConfig {
    /// 黑塔决策参数
    pub black_tower: BlackTowerConfig,
    /// 螺丝咕姆决策参数
    pub screwllum: ScrewllumConfig,
    /// 分歧解决规则
    pub dispute_rules: Vec<DisputeRule>,
}

/// 黑塔决策参数
#[derive(Debug, Clone)]
pub struct BlackTowerConfig {
    /// 突破性评分阈值（0-10）
    pub breakthrough_threshold: f32,
    /// 可行性阈值（0-100%）
    pub feasibility_threshold: f32,
    /// 风险容忍度（0-1）
    pub risk_tolerance: f32,
    /// 优先决策领域
    pub priority_domains: Vec<String>,
}

impl Default for BlackTowerConfig {
    fn default() -> Self {
        Self {
            breakthrough_threshold: 5.0,
            feasibility_threshold: 30.0,
            risk_tolerance: 0.7,
            priority_domains: vec![
                "功能架构设计".to_string(),
                "突破性创新方案选择".to_string(),
                "算法直觉判断".to_string(),
                "模块间接口设计".to_string(),
                "性能优化策略".to_string(),
                "新技术引入决策".to_string(),
            ],
        }
    }
}

/// 螺丝咕姆决策参数
#[derive(Debug, Clone)]
pub struct ScrewllumConfig {
    /// 零容忍领域
    pub zero_tolerance_domains: Vec<String>,
    /// 验证严格度（0-1）
    pub verification_strictness: f32,
    /// 安全边界检查启用
    pub security_boundary_check: bool,
}

impl Default for ScrewllumConfig {
    fn default() -> Self {
        Self {
            zero_tolerance_domains: vec![
                "安全边界修改".to_string(),
                "思想钢印修改".to_string(),
                "自指阻断修改".to_string(),
            ],
            verification_strictness: 1.0,
            security_boundary_check: true,
        }
    }
}

/// 分歧解决规则
#[derive(Debug, Clone)]
pub struct DisputeRule {
    /// 分歧类型
    pub dispute_type: String,
    /// 黑塔立场
    pub black_tower_stance: String,
    /// 螺丝咕姆立场
    pub screwllum_stance: String,
    /// 解决方式
    pub resolution: String,
}

/// 决策逻辑加载器
pub struct DecisionLogicLoader {
    /// 文档目录路径
    docs_path: String,
}

impl DecisionLogicLoader {
    /// 创建新的加载器
    pub fn new(docs_path: &str) -> Self {
        Self {
            docs_path: docs_path.to_string(),
        }
    }

    /// 使用默认路径创建加载器
    pub fn default_loader() -> Self {
        Self::new("genius_council")
    }

    /// 加载所有决策逻辑配置
    pub fn load(&self) -> Result<DecisionLogicConfig, DecisionLogicError> {
        let mut config = DecisionLogicConfig {
            black_tower: BlackTowerConfig::default(),
            screwllum: ScrewllumConfig::default(),
            dispute_rules: Vec::new(),
        };

        // 加载黑塔决策逻辑
        let black_tower_path = Path::new(&self.docs_path).join("BLACK_TOWER_DECISION_LOGIC.md");
        if black_tower_path.exists() {
            let content = fs::read_to_string(&black_tower_path)
                .map_err(|e| DecisionLogicError::LoadError(e.to_string()))?;
            config.black_tower = self.parse_black_tower_logic(&content);
        }

        // 加载螺丝咕姆决策逻辑
        let screwllum_path = Path::new(&self.docs_path).join("SCREWLLUM_DECISION_LOGIC.md");
        if screwllum_path.exists() {
            let content = fs::read_to_string(&screwllum_path)
                .map_err(|e| DecisionLogicError::LoadError(e.to_string()))?;
            config.screwllum = self.parse_screwllum_logic(&content);
        }

        // 加载分歧解决协议
        let dispute_path = Path::new(&self.docs_path).join("DISPUTE_RESOLUTION_PROTOCOL.md");
        if dispute_path.exists() {
            let content = fs::read_to_string(&dispute_path)
                .map_err(|e| DecisionLogicError::LoadError(e.to_string()))?;
            config.dispute_rules = self.parse_dispute_rules(&content);
        }

        Ok(config)
    }

    /// 解析黑塔决策逻辑
    fn parse_black_tower_logic(&self, content: &str) -> BlackTowerConfig {
        let mut config = BlackTowerConfig::default();

        // 解析突破性阈值
        if let Some(threshold) = self.extract_number(content, "突破性") {
            config.breakthrough_threshold = threshold;
        }

        // 解析可行性阈值
        if let Some(threshold) = self.extract_number(content, "可行性") {
            config.feasibility_threshold = threshold;
        }

        // 解析优先决策领域
        let domains = self.extract_list(content, "优先决策领域");
        if !domains.is_empty() {
            config.priority_domains = domains;
        }

        config
    }

    /// 解析螺丝咕姆决策逻辑
    fn parse_screwllum_logic(&self, content: &str) -> ScrewllumConfig {
        let mut config = ScrewllumConfig::default();

        // 解析零容忍领域
        let domains = self.extract_list(content, "绝对约束");
        if !domains.is_empty() {
            config.zero_tolerance_domains = domains;
        }

        config
    }

    /// 解析分歧解决规则
    fn parse_dispute_rules(&self, content: &str) -> Vec<DisputeRule> {
        let mut rules = Vec::new();

        // 查找表格格式的分歧规则
        for line in content.lines() {
            if line.contains("|") && line.contains("vs") {
                let parts: Vec<&str> = line.split("|").collect();
                if parts.len() >= 4 {
                    rules.push(DisputeRule {
                        dispute_type: parts.get(1).unwrap_or(&"").trim().to_string(),
                        black_tower_stance: parts.get(2).unwrap_or(&"").trim().to_string(),
                        screwllum_stance: parts.get(3).unwrap_or(&"").trim().to_string(),
                        resolution: parts.get(4).unwrap_or(&"").trim().to_string(),
                    });
                }
            }
        }

        rules
    }

    /// 从文本中提取数字
    fn extract_number(&self, content: &str, keyword: &str) -> Option<f32> {
        for line in content.lines() {
            if line.contains(keyword) {
                // 尝试提取数字
                for part in line.split(|c: char| !c.is_numeric() && c != '.' && c != '%') {
                    if let Ok(num) = part.trim().parse::<f32>() {
                        return Some(num);
                    }
                }
            }
        }
        None
    }

    /// 从文本中提取列表
    fn extract_list(&self, content: &str, section: &str) -> Vec<String> {
        let mut items = Vec::new();
        let mut in_section = false;

        for line in content.lines() {
            if line.contains(section) {
                in_section = true;
                continue;
            }

            if in_section {
                // 检测列表项（以 - 或 * 开头）
                let trimmed = line.trim();
                if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
                    let item = trimmed[2..].trim().to_string();
                    if !item.is_empty() {
                        items.push(item);
                    }
                } else if trimmed.starts_with("#") || trimmed.is_empty() {
                    // 遇到新标题或空行，结束当前节
                    if !items.is_empty() {
                        break;
                    }
                }
            }
        }

        items
    }
}

/// 决策逻辑错误
#[derive(Debug, Clone)]
pub enum DecisionLogicError {
    /// 加载错误
    LoadError(String),
    /// 解析错误
    ParseError(String),
}

impl std::fmt::Display for DecisionLogicError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LoadError(msg) => write!(f, "决策逻辑加载错误: {}", msg),
            Self::ParseError(msg) => write!(f, "决策逻辑解析错误: {}", msg),
        }
    }
}

impl std::error::Error for DecisionLogicError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_black_tower_config() {
        let config = BlackTowerConfig::default();
        assert_eq!(config.breakthrough_threshold, 5.0);
        assert_eq!(config.feasibility_threshold, 30.0);
        assert!(!config.priority_domains.is_empty());
    }

    #[test]
    fn test_default_screwllum_config() {
        let config = ScrewllumConfig::default();
        assert!(config.security_boundary_check);
        assert!(!config.zero_tolerance_domains.is_empty());
    }

    #[test]
    fn test_loader_creation() {
        let loader = DecisionLogicLoader::default_loader();
        assert_eq!(loader.docs_path, "genius_council");
    }

    #[test]
    fn test_load_with_nonexistent_path() {
        let loader = DecisionLogicLoader::new("/nonexistent/path");
        let result = loader.load();
        // 应该返回默认配置，不报错
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(!config.black_tower.priority_domains.is_empty());
    }
}
