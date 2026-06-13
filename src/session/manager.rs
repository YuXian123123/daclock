//! 跨会话管理器
//!
//! 实现定期自动保存和启动时自动恢复，支持跨会话持续迭代。
//!
//! # 架构
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────┐
//! │                    CrossSessionManager                      │
//! ├─────────────────────────────────────────────────────────────┤
//! │  ┌─────────────┐     ┌─────────────┐     ┌─────────────┐   │
//! │  │ 运行时状态  │ ──→ │ 快照生成器  │ ──→ │ 持久化存储  │   │
//! │  └─────────────┘     └─────────────┘     └─────────────┘   │
//! │         ↑                   │                   │          │
//! │         │                   ↓                   ↓          │
//! │  ┌─────────────┐     ┌─────────────┐     ┌─────────────┐   │
//! │  │ 自动保存    │ ←── │ 恢复管理器  │ ←── │ 历史管理    │   │
//! │  └─────────────┘     └─────────────┘     └─────────────┘   │
//! └─────────────────────────────────────────────────────────────┘
//! ```
//!
//! # 使用示例
//!
//! ```ignore
//! use session::manager::CrossSessionManager;
//!
//! // 创建管理器
//! let mut manager = CrossSessionManager::new("./sessions")?;
//!
//! // 尝试恢复上次会话
//! if let Some(snapshot) = manager.recover()? {
//!     println!("恢复会话: {}", snapshot.metadata.session_id);
//! }
//!
//! // 定期自动保存
//! manager.maybe_auto_save(&knowledge)?;
//!
//! // 关闭时保存
//! manager.save_on_shutdown(&knowledge)?;
//! ```

use super::snapshot::*;
use crate::probe::parser_generator::FactStore;
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::Instant;

/// 跨会话管理器
pub struct CrossSessionManager {
    /// 快照存储目录
    snapshot_dir: PathBuf,

    /// 自动保存间隔（秒）
    auto_save_interval_secs: u64,

    /// 上次保存时间
    last_save: Option<Instant>,

    /// 最大历史快照数
    max_history_snapshots: usize,

    /// 会话开始时间
    session_start: Instant,

    /// 当前会话ID
    current_session_id: String,

    /// 快照计数器
    snapshot_count: u64,

    /// 是否启用压缩
    enable_compression: bool,

    /// 恢复策略
    recovery_strategy: RecoveryStrategy,
}

/// 恢复策略
#[derive(Debug, Clone)]
pub enum RecoveryStrategy {
    /// 完全恢复 - 恢复所有状态
    FullRecovery,
    /// 选择性恢复 - 只恢复核心状态
    SelectiveRecovery {
        /// 最大恢复的历史条目数
        max_history_entries: usize,
    },
    /// 增量恢复 - 按需加载
    IncrementalRecovery,
}

/// 管理器配置
#[derive(Debug, Clone)]
pub struct ManagerConfig {
    /// 快照存储目录
    pub snapshot_dir: PathBuf,

    /// 自动保存间隔（秒）
    pub auto_save_interval_secs: u64,

    /// 最大历史快照数
    pub max_history_snapshots: usize,

    /// 是否启用压缩
    pub enable_compression: bool,

    /// 恢复策略
    pub recovery_strategy: RecoveryStrategy,
}

impl Default for ManagerConfig {
    fn default() -> Self {
        Self {
            snapshot_dir: PathBuf::from("sessions"),
            auto_save_interval_secs: 60,
            max_history_snapshots: 10,
            enable_compression: false,
            recovery_strategy: RecoveryStrategy::FullRecovery,
        }
    }
}

// ============ 核心实现 ============

impl CrossSessionManager {
    /// 创建新的跨会话管理器
    pub fn new<P: AsRef<Path>>(snapshot_dir: P) -> Result<Self, SessionError> {
        Self::with_config(ManagerConfig {
            snapshot_dir: snapshot_dir.as_ref().to_path_buf(),
            ..Default::default()
        })
    }

    /// 使用配置创建管理器
    pub fn with_config(config: ManagerConfig) -> Result<Self, SessionError> {
        // 确保快照目录存在
        fs::create_dir_all(&config.snapshot_dir).map_err(|e| {
            SessionError::IoError(format!("无法创建快照目录: {}", e))
        })?;

        // 确保子目录存在
        let history_dir = config.snapshot_dir.join("history");
        fs::create_dir_all(&history_dir).map_err(|e| {
            SessionError::IoError(format!("无法创建历史目录: {}", e))
        })?;

        Ok(Self {
            snapshot_dir: config.snapshot_dir,
            auto_save_interval_secs: config.auto_save_interval_secs,
            last_save: None,
            max_history_snapshots: config.max_history_snapshots,
            session_start: Instant::now(),
            current_session_id: generate_session_id(),
            snapshot_count: 0,
            enable_compression: config.enable_compression,
            recovery_strategy: config.recovery_strategy,
        })
    }

    /// 创建快照
    pub fn create_snapshot(
        &self,
        knowledge: &FactStore,
        params: &[crate::evolution::EvolvableParam],
        baselines: &HashMap<String, f64>,
        stats: &SessionStats,
        source: SnapshotSource,
    ) -> SessionSnapshot {
        let mut snapshot = SessionSnapshot::new(knowledge)
            .with_source(source)
            .with_evolution(params, baselines);

        snapshot.stats = stats.clone();
        snapshot
    }

    /// 保存快照到磁盘
    pub fn save_snapshot(&mut self, snapshot: &SessionSnapshot) -> Result<PathBuf, SessionError> {
        let timestamp = snapshot.metadata.timestamp;
        let filename = format!("session_{}.json", timestamp);
        let path = self.snapshot_dir.join(&filename);

        // 序列化快照
        let content = serde_json::to_string_pretty(snapshot).map_err(|e| {
            SessionError::SerializationError(format!("序列化失败: {}", e))
        })?;

        // 写入文件
        let file = File::create(&path).map_err(|e| {
            SessionError::IoError(format!("创建文件失败: {}", e))
        })?;

        let mut writer = BufWriter::new(file);
        writer.write_all(content.as_bytes()).map_err(|e| {
            SessionError::IoError(format!("写入文件失败: {}", e))
        })?;
        writer.flush().map_err(|e| {
            SessionError::IoError(format!("刷新文件失败: {}", e))
        })?;

        // 更新 latest.json 软链接（Windows 使用复制）
        let latest_path = self.snapshot_dir.join("latest.json");
        fs::copy(&path, &latest_path).map_err(|e| {
            SessionError::IoError(format!("更新 latest.json 失败: {}", e))
        })?;

        // 保存到历史目录
        let history_path = self.snapshot_dir.join("history").join(&filename);
        fs::copy(&path, &history_path).ok(); // 忽略错误

        // 清理旧快照
        self.cleanup_old_snapshots()?;

        // 更新状态
        self.last_save = Some(Instant::now());
        self.snapshot_count += 1;

        println!(
            "[跨会话管理器] 快照已保存: {} (大小: {} KB)",
            filename,
            content.len() / 1024
        );

        Ok(path)
    }

    /// 自动保存检查
    pub fn maybe_auto_save(
        &mut self,
        knowledge: &FactStore,
        params: &[crate::evolution::EvolvableParam],
        baselines: &HashMap<String, f64>,
        stats: &SessionStats,
    ) -> Result<bool, SessionError> {
        // 检查是否需要保存
        let should_save = match self.last_save {
            None => true,
            Some(last) => last.elapsed().as_secs() >= self.auto_save_interval_secs,
        };

        if !should_save {
            return Ok(false);
        }

        // 创建并保存快照
        let snapshot = self.create_snapshot(
            knowledge,
            params,
            baselines,
            stats,
            SnapshotSource::AutoSave,
        );

        self.save_snapshot(&snapshot)?;
        Ok(true)
    }

    /// 关闭时保存
    pub fn save_on_shutdown(
        &mut self,
        knowledge: &FactStore,
        params: &[crate::evolution::EvolvableParam],
        baselines: &HashMap<String, f64>,
        stats: &SessionStats,
    ) -> Result<PathBuf, SessionError> {
        let snapshot = self.create_snapshot(
            knowledge,
            params,
            baselines,
            stats,
            SnapshotSource::ShutdownSave,
        );

        self.save_snapshot(&snapshot)
    }

    /// 从磁盘恢复
    pub fn recover(&self) -> Result<Option<SessionSnapshot>, SessionError> {
        let latest_path = self.snapshot_dir.join("latest.json");

        if !latest_path.exists() {
            println!("[跨会话管理器] 未找到上次会话，启动新会话");
            return Ok(None);
        }

        // 尝试读取快照
        match self.load_snapshot(&latest_path) {
            Ok(snapshot) => {
                // 验证快照
                if let Err(e) = snapshot.validate() {
                    println!("[跨会话管理器] 快照验证失败: {}，尝试恢复上一个有效快照", e);
                    return self.recover_from_history();
                }

                println!(
                    "[跨会话管理器] 已恢复会话: {} (知识条目: {})",
                    snapshot.metadata.session_id,
                    snapshot.knowledge_snapshot.total_facts
                );

                Ok(Some(snapshot))
            }
            Err(e) => {
                println!("[跨会话管理器] 加载快照失败: {}，尝试恢复上一个有效快照", e);
                self.recover_from_history()
            }
        }
    }

    /// 从历史记录恢复
    fn recover_from_history(&self) -> Result<Option<SessionSnapshot>, SessionError> {
        let history_dir = self.snapshot_dir.join("history");

        if !history_dir.exists() {
            return Ok(None);
        }

        // 读取所有历史快照文件
        let mut entries: Vec<_> = fs::read_dir(&history_dir)
            .map_err(|e| SessionError::IoError(format!("读取历史目录失败: {}", e)))?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map_or(false, |ext| ext == "json"))
            .collect();

        // 按修改时间排序（最新的优先）
        entries.sort_by(|a, b| {
            b.metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
                .cmp(
                    &a.metadata()
                        .and_then(|m| m.modified())
                        .unwrap_or(std::time::SystemTime::UNIX_EPOCH),
                )
        });

        // 尝试恢复每一个快照
        for entry in entries.iter().take(5) {
            if let Ok(snapshot) = self.load_snapshot(&entry.path()) {
                if snapshot.validate().is_ok() {
                    println!(
                        "[跨会话管理器] 从历史记录恢复: {}",
                        entry.path().file_name().unwrap_or_default().to_string_lossy()
                    );
                    return Ok(Some(snapshot));
                }
            }
        }

        Ok(None)
    }

    /// 加载快照
    fn load_snapshot(&self, path: &Path) -> Result<SessionSnapshot, SessionError> {
        let file = File::open(path).map_err(|e| {
            SessionError::IoError(format!("打开快照失败: {}", e))
        })?;

        let reader = BufReader::new(file);
        let snapshot: SessionSnapshot = serde_json::from_reader(reader).map_err(|e| {
            SessionError::DeserializationError(format!("解析快照失败: {}", e))
        })?;

        Ok(snapshot)
    }

    /// 清理旧快照
    fn cleanup_old_snapshots(&self) -> Result<(), SessionError> {
        let history_dir = self.snapshot_dir.join("history");

        if !history_dir.exists() {
            return Ok(());
        }

        // 读取所有历史快照
        let mut entries: Vec<_> = fs::read_dir(&history_dir)
            .map_err(|e| SessionError::IoError(format!("读取历史目录失败: {}", e)))?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map_or(false, |ext| ext == "json"))
            .collect();

        // 按修改时间排序
        entries.sort_by(|a, b| {
            b.metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
                .cmp(
                    &a.metadata()
                        .and_then(|m| m.modified())
                        .unwrap_or(std::time::SystemTime::UNIX_EPOCH),
                )
        });

        // 删除超出数量的旧快照
        for entry in entries.iter().skip(self.max_history_snapshots) {
            if let Err(e) = fs::remove_file(entry.path()) {
                println!("[跨会话管理器] 删除旧快照失败: {}", e);
            }
        }

        Ok(())
    }

    /// 获取会话统计
    pub fn get_session_stats(&self) -> ManagerStats {
        ManagerStats {
            current_session_id: self.current_session_id.clone(),
            session_duration_secs: self.session_start.elapsed().as_secs(),
            snapshot_count: self.snapshot_count,
            last_save_elapsed_secs: self.last_save.map_or(u64::MAX, |t| t.elapsed().as_secs()),
        }
    }

    /// 检查是否有上次会话
    pub fn has_previous_session(&self) -> bool {
        self.snapshot_dir.join("latest.json").exists()
    }

    /// 获取快照目录
    pub fn snapshot_dir(&self) -> &Path {
        &self.snapshot_dir
    }

    /// 获取当前会话ID
    pub fn current_session_id(&self) -> &str {
        &self.current_session_id
    }
}

/// 管理器统计
#[derive(Debug, Clone)]
pub struct ManagerStats {
    /// 当前会话ID
    pub current_session_id: String,
    /// 会话持续时间（秒）
    pub session_duration_secs: u64,
    /// 快照数量
    pub snapshot_count: u64,
    /// 距上次保存时间（秒）
    pub last_save_elapsed_secs: u64,
}

/// 会话错误
#[derive(Debug, Clone, thiserror::Error)]
pub enum SessionError {
    #[error("IO 错误: {0}")]
    IoError(String),

    #[error("序列化错误: {0}")]
    SerializationError(String),

    #[error("反序列化错误: {0}")]
    DeserializationError(String),

    #[error("快照验证失败: {0}")]
    ValidationError(String),

    #[error("恢复失败: {0}")]
    RecoveryError(String),
}

// ============ 测试 ============

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_manager_creation() {
        let temp_dir = TempDir::new().unwrap();
        let manager = CrossSessionManager::new(temp_dir.path());
        assert!(manager.is_ok());
    }

    #[test]
    fn test_save_and_recover() {
        let temp_dir = TempDir::new().unwrap();
        let mut manager = CrossSessionManager::new(temp_dir.path()).unwrap();

        // 创建并保存快照
        let knowledge = FactStore::default();
        let snapshot = manager.create_snapshot(
            &knowledge,
            &[],
            &HashMap::new(),
            &SessionStats::default(),
            SnapshotSource::ManualSave,
        );

        let result = manager.save_snapshot(&snapshot);
        assert!(result.is_ok());

        // 恢复快照
        let recovered = manager.recover();
        assert!(recovered.is_ok());
        assert!(recovered.unwrap().is_some());
    }

    #[test]
    fn test_auto_save_timing() {
        let temp_dir = TempDir::new().unwrap();
        let mut manager = CrossSessionManager::new(temp_dir.path()).unwrap();

        let knowledge = FactStore::default();

        // 第一次应该保存
        let result = manager.maybe_auto_save(
            &knowledge,
            &[],
            &HashMap::new(),
            &SessionStats::default(),
        );
        assert!(result.is_ok());
        assert!(result.unwrap());

        // 立即再次检查不应该保存
        let result = manager.maybe_auto_save(
            &knowledge,
            &[],
            &HashMap::new(),
            &SessionStats::default(),
        );
        assert!(result.is_ok());
        assert!(!result.unwrap());
    }

    #[test]
    fn test_no_previous_session() {
        let temp_dir = TempDir::new().unwrap();
        let manager = CrossSessionManager::new(temp_dir.path()).unwrap();

        // 新目录不应该有上次会话
        let has_previous = manager.has_previous_session();
        assert!(!has_previous);

        // 恢复应该返回 None
        let recovered = manager.recover().unwrap();
        assert!(recovered.is_none());
    }

    #[test]
    fn test_cleanup_old_snapshots() {
        let temp_dir = TempDir::new().unwrap();
        let config = ManagerConfig {
            snapshot_dir: temp_dir.path().to_path_buf(),
            max_history_snapshots: 2,
            ..Default::default()
        };

        let mut manager = CrossSessionManager::with_config(config).unwrap();
        let knowledge = FactStore::default();

        // 保存多个快照
        for _ in 0..5 {
            let snapshot = manager.create_snapshot(
                &knowledge,
                &[],
                &HashMap::new(),
                &SessionStats::default(),
                SnapshotSource::AutoSave,
            );
            manager.save_snapshot(&snapshot).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }

        // 检查历史目录中的快照数量
        let history_dir = temp_dir.path().join("history");
        let count = fs::read_dir(&history_dir)
            .unwrap()
            .filter(|e| e.as_ref().unwrap().path().extension().unwrap() == "json")
            .count();

        // 应该只保留最多 2 个
        assert!(count <= 2);
    }

    #[test]
    fn test_session_stats() {
        let temp_dir = TempDir::new().unwrap();
        let mut manager = CrossSessionManager::new(temp_dir.path()).unwrap();

        let knowledge = FactStore::default();
        let snapshot = manager.create_snapshot(
            &knowledge,
            &[],
            &HashMap::new(),
            &SessionStats::default(),
            SnapshotSource::AutoSave,
        );
        manager.save_snapshot(&snapshot).unwrap();

        let stats = manager.get_session_stats();
        assert!(stats.snapshot_count >= 1);
        assert!(!stats.current_session_id.is_empty());
    }
}
