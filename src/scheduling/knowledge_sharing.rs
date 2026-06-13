//! 项目间知识共享
//!
//! 实现项目间安全的知识共享，确保共享的知识通过验证。

use super::project::ResearchProject;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 知识共享器
#[derive(Debug, Clone, Default)]
pub struct KnowledgeSharing {
    /// 共享历史
    pub sharing_history: Vec<SharingRecord>,

    /// 验证失败次数
    pub validation_failures: usize,

    /// 成功共享次数
    pub successful_shares: usize,
}

/// 共享的知识
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedKnowledge {
    /// 来源项目ID
    pub source_project_id: String,

    /// 知识内容
    pub knowledge: HashMap<String, String>,

    /// 知识类型标签
    pub knowledge_types: Vec<String>,

    /// 共享时间戳
    pub shared_at: u64,

    /// 验证状态
    pub validation_status: ValidationStatus,
}

/// 验证状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValidationStatus {
    /// 待验证
    Pending,

    /// 验证通过
    Validated,

    /// 验证失败
    Failed,

    /// 已跳过验证
    Skipped,
}

/// 共享结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharingResult {
    /// 是否成功
    pub success: bool,

    /// 共享的知识数量
    pub knowledge_count: usize,

    /// 验证失败的数量
    pub failed_count: usize,

    /// 结果消息
    pub message: String,
}

/// 共享记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharingRecord {
    /// 记录ID
    pub id: String,

    /// 来源项目ID
    pub source_project_id: String,

    /// 目标（全局知识库）
    pub target: String,

    /// 共享的知识数量
    pub knowledge_count: usize,

    /// 共享时间戳
    pub timestamp: u64,

    /// 是否成功
    pub success: bool,
}

impl KnowledgeSharing {
    /// 创建新的知识共享器
    pub fn new() -> Self {
        Self::default()
    }

    /// 从项目提取可共享的知识
    pub fn extract_knowledge(&self, project: &ResearchProject) -> SharedKnowledge {
        // 提取项目的私有知识
        let knowledge = project.private_knowledge.clone();

        // 确定知识类型
        let knowledge_types = self.classify_knowledge(&knowledge);

        SharedKnowledge {
            source_project_id: project.id.clone(),
            knowledge,
            knowledge_types,
            shared_at: current_timestamp(),
            validation_status: ValidationStatus::Pending,
        }
    }

    /// 验证知识是否可以安全共享
    pub fn validate_for_sharing(&self, shared: &SharedKnowledge) -> bool {
        // 检查是否有危险内容
        let dangerous_patterns = [
            "密码", "password", "secret", "token", "api_key",
            "私钥", "private_key", "credential",
        ];

        for (key, value) in &shared.knowledge {
            let combined = format!("{} {}", key.to_lowercase(), value.to_lowercase());

            for pattern in &dangerous_patterns {
                if combined.contains(pattern) {
                    println!("[知识共享] ⚠️ 检测到敏感内容，拒绝共享: {}", key);
                    return false;
                }
            }
        }

        // 检查知识是否为空
        if shared.knowledge.is_empty() {
            return false;
        }

        true
    }

    /// 执行知识共享
    pub fn share_knowledge(
        &mut self,
        shared: &mut SharedKnowledge,
        global_knowledge: &mut HashMap<String, String>,
    ) -> SharingResult {
        // 验证
        if !self.validate_for_sharing(shared) {
            shared.validation_status = ValidationStatus::Failed;
            self.validation_failures += 1;

            return SharingResult {
                success: false,
                knowledge_count: 0,
                failed_count: shared.knowledge.len(),
                message: "知识验证失败".to_string(),
            };
        }

        // 执行共享
        let mut shared_count = 0;
        for (key, value) in &shared.knowledge {
            // 使用命名空间避免冲突
            let namespaced_key = format!("project://{}/{}", shared.source_project_id, key);

            if !global_knowledge.contains_key(&namespaced_key) {
                global_knowledge.insert(namespaced_key, value.clone());
                shared_count += 1;
            }
        }

        // 更新状态
        shared.validation_status = ValidationStatus::Validated;
        self.successful_shares += shared_count;

        // 记录共享历史
        let record = SharingRecord {
            id: format!("share_{}", uuid::Uuid::new_v4()),
            source_project_id: shared.source_project_id.clone(),
            target: "global".to_string(),
            knowledge_count: shared_count,
            timestamp: current_timestamp(),
            success: true,
        };
        self.sharing_history.push(record);

        // 限制历史大小
        if self.sharing_history.len() > 100 {
            self.sharing_history.remove(0);
        }

        SharingResult {
            success: true,
            knowledge_count: shared_count,
            failed_count: 0,
            message: format!("成功共享 {} 条知识", shared_count),
        }
    }

    /// 分类知识类型
    fn classify_knowledge(&self, knowledge: &HashMap<String, String>) -> Vec<String> {
        let mut types = Vec::new();

        for value in knowledge.values() {
            let value_lower = value.to_lowercase();

            if value_lower.contains("函数") || value_lower.contains("function") {
                if !types.contains(&"代码".to_string()) {
                    types.push("代码".to_string());
                }
            }
            if value_lower.contains("概念") || value_lower.contains("定义") {
                if !types.contains(&"概念".to_string()) {
                    types.push("概念".to_string());
                }
            }
            if value_lower.contains("模式") || value_lower.contains("模式") {
                if !types.contains(&"模式".to_string()) {
                    types.push("模式".to_string());
                }
            }
            if value_lower.contains("api") || value_lower.contains("接口") {
                if !types.contains(&"API".to_string()) {
                    types.push("API".to_string());
                }
            }
        }

        if types.is_empty() {
            types.push("通用".to_string());
        }

        types
    }

    /// 获取共享统计
    pub fn stats(&self) -> SharingStats {
        SharingStats {
            total_shares: self.sharing_history.len(),
            successful_shares: self.successful_shares,
            failed_validations: self.validation_failures,
        }
    }
}

/// 共享统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharingStats {
    /// 总共享次数
    pub total_shares: usize,

    /// 成功共享的知识数
    pub successful_shares: usize,

    /// 验证失败次数
    pub failed_validations: usize,
}

/// 获取当前时间戳
fn current_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

// ============ 测试 ============

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::{DiscoveredProblem, ProblemSource};
    use crate::scheduling::project::{ProjectState, ProjectPriority, ProjectStats, ResourceQuota, ResearchStep};
    use chrono::Utc;

    fn create_test_project() -> ResearchProject {
        let problem = DiscoveredProblem {
            id: "test_prob".to_string(),
            statement: "测试问题".to_string(),
            source: ProblemSource::UserRequested { user_input: "test".to_string() },
            estimated_value: 0.7,
            estimated_difficulty: 0.5,
            priority_score: 0.7,
            related_nodes: vec![],
            discovered_at: Utc::now(),
        };

        ResearchProject::new(problem)
    }

    #[test]
    fn test_knowledge_sharing_creation() {
        let sharing = KnowledgeSharing::new();
        assert!(sharing.sharing_history.is_empty());
    }

    #[test]
    fn test_extract_knowledge() {
        let sharing = KnowledgeSharing::new();
        let mut project = create_test_project();

        // 添加一些私有知识
        project.private_knowledge.insert("key1".to_string(), "value1".to_string());
        project.private_knowledge.insert("key2".to_string(), "函数定义".to_string());

        let shared = sharing.extract_knowledge(&project);

        assert_eq!(shared.knowledge.len(), 2);
        assert_eq!(shared.source_project_id, project.id);
    }

    #[test]
    fn test_validate_safe_knowledge() {
        let sharing = KnowledgeSharing::new();

        let shared = SharedKnowledge {
            source_project_id: "proj_1".to_string(),
            knowledge: vec![
                ("concept".to_string(), "这是一个概念定义".to_string()),
            ].into_iter().collect(),
            knowledge_types: vec!["概念".to_string()],
            shared_at: 0,
            validation_status: ValidationStatus::Pending,
        };

        assert!(sharing.validate_for_sharing(&shared));
    }

    #[test]
    fn test_validate_dangerous_knowledge() {
        let sharing = KnowledgeSharing::new();

        let shared = SharedKnowledge {
            source_project_id: "proj_1".to_string(),
            knowledge: vec![
                ("api_key".to_string(), "secret123".to_string()),
            ].into_iter().collect(),
            knowledge_types: vec!["敏感".to_string()],
            shared_at: 0,
            validation_status: ValidationStatus::Pending,
        };

        assert!(!sharing.validate_for_sharing(&shared));
    }

    #[test]
    fn test_share_knowledge() {
        let mut sharing = KnowledgeSharing::new();
        let mut global = HashMap::new();

        let mut shared = SharedKnowledge {
            source_project_id: "proj_1".to_string(),
            knowledge: vec![
                ("key1".to_string(), "value1".to_string()),
                ("key2".to_string(), "value2".to_string()),
            ].into_iter().collect(),
            knowledge_types: vec!["通用".to_string()],
            shared_at: 0,
            validation_status: ValidationStatus::Pending,
        };

        let result = sharing.share_knowledge(&mut shared, &mut global);

        assert!(result.success);
        assert_eq!(result.knowledge_count, 2);
        assert_eq!(global.len(), 2);
    }

    #[test]
    fn test_share_knowledge_with_conflict() {
        let mut sharing = KnowledgeSharing::new();
        let mut global = HashMap::new();

        // 预先添加一个冲突的键
        global.insert("project://proj_1/key1".to_string(), "existing".to_string());

        let mut shared = SharedKnowledge {
            source_project_id: "proj_1".to_string(),
            knowledge: vec![
                ("key1".to_string(), "value1".to_string()),
                ("key2".to_string(), "value2".to_string()),
            ].into_iter().collect(),
            knowledge_types: vec!["通用".to_string()],
            shared_at: 0,
            validation_status: ValidationStatus::Pending,
        };

        let result = sharing.share_knowledge(&mut shared, &mut global);

        assert!(result.success);
        assert_eq!(result.knowledge_count, 1); // key2 被共享，key1 冲突被跳过
    }

    #[test]
    fn test_classify_knowledge() {
        let sharing = KnowledgeSharing::new();

        let knowledge = vec![
            ("func".to_string(), "这是一个函数".to_string()),
            ("concept".to_string(), "概念定义".to_string()),
        ].into_iter().collect();

        let types = sharing.classify_knowledge(&knowledge);

        assert!(types.contains(&"代码".to_string()));
        assert!(types.contains(&"概念".to_string()));
    }

    #[test]
    fn test_sharing_stats() {
        let mut sharing = KnowledgeSharing::new();

        // 执行一次共享
        let mut global = HashMap::new();
        let mut shared = SharedKnowledge {
            source_project_id: "proj_1".to_string(),
            knowledge: vec![("k".to_string(), "v".to_string())].into_iter().collect(),
            knowledge_types: vec![],
            shared_at: 0,
            validation_status: ValidationStatus::Pending,
        };

        sharing.share_knowledge(&mut shared, &mut global);

        let stats = sharing.stats();
        assert_eq!(stats.total_shares, 1);
        assert_eq!(stats.successful_shares, 1);
    }
}
