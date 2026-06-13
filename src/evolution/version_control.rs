//! 参数版本控制
//!
//! 提供参数配置的版本管理、持久化和回滚功能。

use super::evolvable_param::{EvolvableParam, ParamSnapshot, ParamModule};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// 版本配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigVersion {
    /// 版本号
    pub version: String,
    /// 时间戳
    pub timestamp: String,
    /// 参数快照
    pub params: HashMap<String, f64>,
    /// 变更说明
    pub change_description: String,
    /// 触发原因
    pub trigger_reason: String,
}

/// 审计日志条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEntry {
    /// 时间戳
    pub timestamp: String,
    /// 事件类型
    pub event_type: AuditEventType,
    /// 参数名称
    pub param_name: String,
    /// 旧值
    pub old_value: f64,
    /// 新值
    pub new_value: f64,
    /// 原因
    pub reason: String,
    /// 是否成功
    pub success: bool,
}

/// 审计事件类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AuditEventType {
    /// 参数调整
    Adjustment,
    /// 回滚
    Rollback,
    /// 三维裁决
    TrinityAdjudication,
    /// 性能偏离检测
    DeviationDetected,
    /// 版本保存
    VersionSaved,
}

/// 参数版本控制器
pub struct ParamVersionControl {
    /// 版本目录
    version_dir: PathBuf,
    /// 当前版本
    current_version: String,
    /// 版本历史
    version_history: Vec<ConfigVersion>,
    /// 审计日志
    audit_log: Vec<AuditLogEntry>,
    /// 最大历史版本数
    max_history: usize,
}

impl ParamVersionControl {
    /// 创建新的版本控制器
    pub fn new(version_dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(version_dir)?;

        Ok(Self {
            version_dir: version_dir.to_path_buf(),
            current_version: "v0".to_string(),
            version_history: Vec::new(),
            audit_log: Vec::new(),
            max_history: 50,
        })
    }

    /// 保存当前配置版本
    pub fn save_version(
        &mut self,
        params: &HashMap<String, EvolvableParam>,
        description: &str,
        trigger: &str,
    ) -> io::Result<String> {
        // 生成版本号
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
        let version = format!("v{}", timestamp);

        // 提取参数值
        let param_values: HashMap<String, f64> = params
            .iter()
            .map(|(name, param)| (name.clone(), param.current_value))
            .collect();

        let config_version = ConfigVersion {
            version: version.clone(),
            timestamp: timestamp.clone(),
            params: param_values,
            change_description: description.to_string(),
            trigger_reason: trigger.to_string(),
        };

        // 写入文件
        let version_path = self.version_dir.join(format!("{}.toml", version));
        self.write_version_file(&version_path, &config_version)?;

        // 记录审计日志
        self.log_audit(AuditLogEntry {
            timestamp: timestamp.clone(),
            event_type: AuditEventType::VersionSaved,
            param_name: "all".to_string(),
            old_value: 0.0,
            new_value: 0.0,
            reason: description.to_string(),
            success: true,
        });

        // 更新历史
        self.version_history.push(config_version);
        self.current_version = version.clone();

        // 清理旧版本
        self.cleanup_old_versions()?;

        Ok(version)
    }

    /// 写入版本文件
    fn write_version_file(&self, path: &Path, version: &ConfigVersion) -> io::Result<()> {
        let mut file = fs::File::create(path)?;

        // 简单的 TOML 格式
        writeln!(file, "# 参数配置版本: {}", version.version)?;
        writeln!(file, "# 时间: {}", version.timestamp)?;
        writeln!(file, "# 变更: {}", version.change_description)?;
        writeln!(file, "# 触发: {}", version.trigger_reason)?;
        writeln!(file)?;

        for (name, value) in &version.params {
            writeln!(file, "{} = {:.6}", name, value)?;
        }

        Ok(())
    }

    /// 加载指定版本
    pub fn load_version(&self, version: &str) -> io::Result<ConfigVersion> {
        let version_path = self.version_dir.join(format!("{}.toml", version));

        if !version_path.exists() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("版本 {} 不存在", version),
            ));
        }

        let content = fs::read_to_string(&version_path)?;
        self.parse_version_file(&content, version)
    }

    /// 解析版本文件
    fn parse_version_file(&self, content: &str, version: &str) -> io::Result<ConfigVersion> {
        let mut params = HashMap::new();
        let mut timestamp = String::new();
        let mut description = String::new();
        let mut trigger = String::new();

        for line in content.lines() {
            let line = line.trim();

            if line.starts_with("# 时间:") {
                timestamp = line.trim_start_matches("# 时间:").trim().to_string();
            } else if line.starts_with("# 变更:") {
                description = line.trim_start_matches("# 变更:").trim().to_string();
            } else if line.starts_with("# 触发:") {
                trigger = line.trim_start_matches("# 触发:").trim().to_string();
            } else if let Some((key, value)) = line.split_once('=') {
                let key = key.trim();
                let value = value.trim().parse::<f64>().unwrap_or(0.0);
                params.insert(key.to_string(), value);
            }
        }

        Ok(ConfigVersion {
            version: version.to_string(),
            timestamp,
            params,
            change_description: description,
            trigger_reason: trigger,
        })
    }

    /// 回滚到指定版本
    pub fn rollback_to_version(
        &mut self,
        version: &str,
        params: &mut HashMap<String, EvolvableParam>,
    ) -> io::Result<()> {
        let old_version = self.load_version(version)?;

        // 应用参数值
        for (name, value) in &old_version.params {
            if let Some(param) = params.get_mut(name) {
                let old_value = param.current_value;
                param.current_value = *value;

                self.log_audit(AuditLogEntry {
                    timestamp: chrono::Local::now().format("%Y%m%d_%H%M%S").to_string(),
                    event_type: AuditEventType::Rollback,
                    param_name: name.clone(),
                    old_value,
                    new_value: *value,
                    reason: format!("回滚到版本 {}", version),
                    success: true,
                });
            }
        }

        self.current_version = version.to_string();
        Ok(())
    }

    /// 获取版本历史
    pub fn get_version_history(&self) -> &[ConfigVersion] {
        &self.version_history
    }

    /// 获取当前版本
    pub fn get_current_version(&self) -> &str {
        &self.current_version
    }

    /// 记录审计日志
    pub fn log_audit(&mut self, entry: AuditLogEntry) {
        self.audit_log.push(entry);
    }

    /// 记录参数调整
    pub fn log_adjustment(
        &mut self,
        param_name: &str,
        old_value: f64,
        new_value: f64,
        reason: &str,
        success: bool,
    ) {
        self.log_audit(AuditLogEntry {
            timestamp: chrono::Local::now().format("%Y%m%d_%H%M%S").to_string(),
            event_type: AuditEventType::Adjustment,
            param_name: param_name.to_string(),
            old_value,
            new_value,
            reason: reason.to_string(),
            success,
        });
    }

    /// 导出审计日志
    pub fn export_audit_log(&self, path: &Path) -> io::Result<()> {
        let mut file = fs::File::create(path)?;

        writeln!(file, "# 参数进化审计日志")?;
        writeln!(file, "# 导出时间: {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"))?;
        writeln!(file)?;

        for entry in &self.audit_log {
            writeln!(
                file,
                "[{}] {:?} {} : {} -> {} | {} | {}",
                entry.timestamp,
                entry.event_type,
                entry.param_name,
                entry.old_value,
                entry.new_value,
                entry.reason,
                if entry.success { "成功" } else { "失败" }
            )?;
        }

        Ok(())
    }

    /// 清理旧版本
    fn cleanup_old_versions(&mut self) -> io::Result<()> {
        while self.version_history.len() > self.max_history {
            if let Some(old_version) = self.version_history.first() {
                let version_path = self.version_dir.join(format!("{}.toml", old_version.version));
                let _ = fs::remove_file(&version_path);
                self.version_history.remove(0);
            }
        }
        Ok(())
    }

    /// 列出所有可用版本
    pub fn list_versions(&self) -> io::Result<Vec<String>> {
        let mut versions = Vec::new();

        for entry in fs::read_dir(&self.version_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().map_or(false, |ext| ext == "toml") {
                if let Some(stem) = path.file_stem() {
                    if let Some(name) = stem.to_str() {
                        if name.starts_with('v') {
                            versions.push(name.to_string());
                        }
                    }
                }
            }
        }

        versions.sort();
        Ok(versions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_version_control_creation() {
        let dir = tempdir().unwrap();
        let vc = ParamVersionControl::new(dir.path());
        assert!(vc.is_ok());
    }

    #[test]
    fn test_save_version() {
        let dir = tempdir().unwrap();
        let mut vc = ParamVersionControl::new(dir.path()).unwrap();

        let mut params = HashMap::new();
        params.insert(
            "test_param".to_string(),
            EvolvableParam::new("test_param", 0.7, 0.5, 0.9, 0.05, ParamModule::Canvas),
        );

        let version = vc.save_version(&params, "测试版本", "单元测试");
        assert!(version.is_ok());

        let version = version.unwrap();
        assert!(version.starts_with('v'));
    }

    #[test]
    fn test_load_version() {
        let dir = tempdir().unwrap();
        let mut vc = ParamVersionControl::new(dir.path()).unwrap();

        let mut params = HashMap::new();
        params.insert(
            "test_param".to_string(),
            EvolvableParam::new("test_param", 0.7, 0.5, 0.9, 0.05, ParamModule::Canvas),
        );

        let version = vc.save_version(&params, "测试版本", "单元测试").unwrap();
        let loaded = vc.load_version(&version);

        assert!(loaded.is_ok());
        let loaded = loaded.unwrap();
        assert_eq!(loaded.params.get("test_param"), Some(&0.7));
    }

    #[test]
    fn test_rollback() {
        let dir = tempdir().unwrap();
        let mut vc = ParamVersionControl::new(dir.path()).unwrap();

        let mut params = HashMap::new();
        params.insert(
            "test_param".to_string(),
            EvolvableParam::new("test_param", 0.7, 0.5, 0.9, 0.05, ParamModule::Canvas),
        );

        // 保存初始版本
        let version = vc.save_version(&params, "初始版本", "单元测试").unwrap();

        // 修改参数
        params.get_mut("test_param").unwrap().current_value = 0.8;

        // 回滚
        let result = vc.rollback_to_version(&version, &mut params);
        assert!(result.is_ok());
        assert_eq!(params.get("test_param").unwrap().current_value, 0.7);
    }

    #[test]
    fn test_audit_log() {
        let dir = tempdir().unwrap();
        let mut vc = ParamVersionControl::new(dir.path()).unwrap();

        vc.log_adjustment("test_param", 0.7, 0.75, "测试调整", true);
        assert_eq!(vc.audit_log.len(), 1);

        let export_path = dir.path().join("audit.log");
        let result = vc.export_audit_log(&export_path);
        assert!(result.is_ok());
        assert!(export_path.exists());
    }
}
