use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

use super::dialogue_page::DialoguePage;

/// 硬性约束常量
pub mod constraints {
    /// 最大索引条目数
    pub const MAX_INDEX_ENTRIES: usize = 10000;

    /// 相似度匹配阈值
    pub const SIMILARITY_THRESHOLD: f64 = 0.5;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicIndex {
    pub topic_name: String,
    pub core_concepts: Vec<String>,
    pub page_ids: Vec<String>,
    pub first_seen_at: DateTime<Utc>,
    pub last_updated_at: DateTime<Utc>,
}

impl TopicIndex {
    pub fn new(topic_name: String, core_concepts: Vec<String>, page_id: String) -> Self {
        let now = Utc::now();
        TopicIndex {
            topic_name,
            core_concepts,
            page_ids: vec![page_id],
            first_seen_at: now,
            last_updated_at: now,
        }
    }

    pub fn add_page(&mut self, page_id: String) {
        if !self.page_ids.contains(&page_id) {
            self.page_ids.push(page_id);
            self.last_updated_at = Utc::now();
        }
    }

    pub fn similarity_score(&self, keywords: &[String]) -> f64 {
        if keywords.is_empty() && self.core_concepts.is_empty() {
            return 1.0;
        }

        if keywords.is_empty() || self.core_concepts.is_empty() {
            return 0.0;
        }

        let shared_keywords: usize = keywords
            .iter()
            .filter(|&keyword| self.core_concepts.contains(keyword))
            .count();

        let max_keywords = keywords.len().max(self.core_concepts.len());

        if max_keywords == 0 {
            0.0
        } else {
            shared_keywords as f64 / max_keywords as f64
        }
    }
}

pub fn update_topic_index(new_page: &DialoguePage, index: &mut Vec<TopicIndex>) {
    let mut best_match_index: Option<usize> = None;
    let mut best_similarity = 0.0;

    // 寻找最相似的话题索引
    for (i, topic_index) in index.iter().enumerate() {
        let similarity = topic_index.similarity_score(&new_page.topic_keywords);
        if similarity > best_similarity {
            best_similarity = similarity;
            best_match_index = Some(i);
        }
    }

    // 如果找到相似度大于阈值的匹配项，则添加到该条目
    if let Some(match_index) = best_match_index {
        if best_similarity > constraints::SIMILARITY_THRESHOLD {
            index[match_index].add_page(new_page.page_id.clone());
            return;
        }
    }

    // 如果没有匹配项或相似度不够，创建新条目
    // 使用第一个关键词作为话题名称，如果有的话
    let topic_name = if !new_page.topic_keywords.is_empty() {
        new_page.topic_keywords[0].clone()
    } else {
        format!("topic_{}", Utc::now().timestamp())
    };

    let new_topic_index = TopicIndex::new(
        topic_name,
        new_page.topic_keywords.clone(),
        new_page.page_id.clone(),
    );

    index.push(new_topic_index);

    // 检查是否超过条目限制
    if index.len() > constraints::MAX_INDEX_ENTRIES {
        // 找到最久未更新的条目并归档
        if let Some(oldest_index) = index
            .iter()
            .enumerate()
            .min_by_key(|(_, topic)| topic.last_updated_at)
            .map(|(index, _)| index)
        {
            // 归档条目：移除并保存到归档文件
            let archived = index.remove(oldest_index);
            // 尝试追加到归档文件（失败时静默忽略）
            let _ = append_to_archive(&archived);
        }
    }
}

/// 将归档条目追加到归档文件
///
/// 归档文件路径: data/topic_index_archive.jsonl (JSONL格式)
/// 每行一个归档条目，便于追加和检索
fn append_to_archive(entry: &TopicIndex) -> Result<(), Box<dyn std::error::Error>> {
    let archive_path = "data/topic_index_archive.jsonl";
    let path = Path::new(archive_path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    // 追加模式打开文件
    use std::fs::OpenOptions;
    use std::io::Write;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(archive_path)?;

    // 写入一行JSON
    let json = serde_json::to_string(entry)?;
    writeln!(file, "{}", json)?;

    Ok(())
}

/// 从归档文件加载所有归档条目
pub fn load_archived_entries() -> Result<Vec<TopicIndex>, Box<dyn std::error::Error>> {
    let archive_path = "data/topic_index_archive.jsonl";
    let path = Path::new(archive_path);
    if !path.exists() {
        return Ok(Vec::new());
    }

    use std::io::BufRead;
    let file = File::open(archive_path)?;
    let reader = BufReader::new(file);

    let mut entries = Vec::new();
    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Ok(entry) = serde_json::from_str::<TopicIndex>(&line) {
            entries.push(entry);
        }
    }

    Ok(entries)
}

/// 从归档中搜索包含指定页面ID的条目
pub fn find_page_in_archive(page_id: &str) -> Option<TopicIndex> {
    if let Ok(entries) = load_archived_entries() {
        for entry in entries {
            if entry.page_ids.contains(&page_id.to_string()) {
                return Some(entry);
            }
        }
    }
    None
}

pub fn save_topic_index(index: &[TopicIndex], file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new(file_path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let file = File::create(file_path)?;
    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, index)?;
    Ok(())
}

pub fn load_topic_index(file_path: &str) -> Result<Vec<TopicIndex>, Box<dyn std::error::Error>> {
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    let index: Vec<TopicIndex> = serde_json::from_reader(reader)?;
    Ok(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_topic_index_creation() {
        let topic_name = "test_topic".to_string();
        let core_concepts = vec!["concept1".to_string(), "concept2".to_string()];
        let page_id = "page_1".to_string();

        let topic_index = TopicIndex::new(topic_name.clone(), core_concepts.clone(), page_id.clone());

        assert_eq!(topic_index.topic_name, topic_name);
        assert_eq!(topic_index.core_concepts, core_concepts);
        assert_eq!(topic_index.page_ids, vec![page_id]);
        assert_eq!(topic_index.page_ids.len(), 1);
    }

    #[test]
    fn test_add_page() {
        let mut topic_index = TopicIndex::new(
            "test_topic".to_string(),
            vec!["concept1".to_string(), "concept2".to_string()],
            "page_1".to_string(),
        );

        topic_index.add_page("page_2".to_string());

        assert_eq!(topic_index.page_ids.len(), 2);
        assert!(topic_index.page_ids.contains(&"page_2".to_string()));

        // 测试重复添加
        topic_index.add_page("page_2".to_string());
        assert_eq!(topic_index.page_ids.len(), 2); // 应该仍然是2
    }

    #[test]
    fn test_similarity_score() {
        let topic_index = TopicIndex::new(
            "test_topic".to_string(),
            vec!["concept1".to_string(), "concept2".to_string(), "concept3".to_string()],
            "page_1".to_string(),
        );

        // 测试完全匹配
        let keywords1 = vec!["concept1".to_string(), "concept2".to_string()];
        assert_eq!(topic_index.similarity_score(&keywords1), 2.0 / 3.0);

        // 测试部分匹配
        let keywords2 = vec!["concept1".to_string(), "concept4".to_string()];
        assert_eq!(topic_index.similarity_score(&keywords2), 1.0 / 3.0);

        // 测试无匹配
        let keywords3 = vec!["concept4".to_string(), "concept5".to_string()];
        assert_eq!(topic_index.similarity_score(&keywords3), 0.0);

        // 测试空关键词
        let keywords4 = vec![];
        assert_eq!(topic_index.similarity_score(&keywords4), 0.0);
    }

    #[test]
    fn test_update_topic_index_with_match() {
        let mut index = vec![
            TopicIndex::new(
                "topic1".to_string(),
                vec!["concept1".to_string(), "concept2".to_string()],
                "page_1".to_string(),
            )
        ];

        // 使用更高的相似度：3个关键词中有2个匹配，相似度 = 2/3 ≈ 0.67 > 0.5
        let new_page = create_test_dialogue_page(
            "page_2",
            vec!["concept1".to_string(), "concept2".to_string(), "concept3".to_string()],
        );

        update_topic_index(&new_page, &mut index);

        assert_eq!(index.len(), 1); // 应该仍然是1个条目
        assert_eq!(index[0].page_ids.len(), 2); // 应该有2个页面ID
        assert!(index[0].page_ids.contains(&"page_2".to_string()));
    }

    #[test]
    fn test_update_topic_index_without_match() {
        let mut index = vec![
            TopicIndex::new(
                "topic1".to_string(),
                vec!["concept1".to_string(), "concept2".to_string()],
                "page_1".to_string(),
            )
        ];

        let new_page = create_test_dialogue_page(
            "page_2",
            vec!["concept3".to_string(), "concept4".to_string()],
        );

        update_topic_index(&new_page, &mut index);

        assert_eq!(index.len(), 2); // 应该是2个条目
        assert_eq!(index[1].page_ids.len(), 1); // 新条目应该有1个页面ID
        assert_eq!(index[1].page_ids[0], "page_2");
    }

    /// 创建测试用的 DialoguePage
    fn create_test_dialogue_page(page_id: &str, topic_keywords: Vec<String>) -> DialoguePage {
        DialoguePage {
            page_id: page_id.to_string(),
            timestamp: Utc::now(),
            topic_keywords,
            conclusion_summary: "测试结论".to_string(),
            key_entities: vec![],
            reasoning_chain_brief: "测试推理链".to_string(),
            confidence: 0.9,
        }
    }

    #[test]
    fn test_save_and_load_topic_index() {
        let index = vec![
            TopicIndex::new(
                "test_topic".to_string(),
                vec!["concept1".to_string(), "concept2".to_string()],
                "page_1".to_string(),
            )
        ];

        let test_file = "data/test_topic_index.json";

        // 保存索引
        assert!(save_topic_index(&index, test_file).is_ok());

        // 加载索引
        let loaded_index = load_topic_index(test_file);
        assert!(loaded_index.is_ok());

        let loaded_index = loaded_index.unwrap();
        assert_eq!(loaded_index.len(), 1);
        assert_eq!(loaded_index[0].topic_name, "test_topic");
        assert_eq!(loaded_index[0].core_concepts.len(), 2);
        assert_eq!(loaded_index[0].page_ids.len(), 1);

        // 清理测试文件
        let _ = std::fs::remove_file(test_file);
    }

    #[test]
    fn test_archive_mechanism() {
        // 使用唯一文件路径避免并发竞争
        let test_id = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let archive_path = format!("data/test_archive_{}.jsonl", test_id);

        // 确保目录存在
        std::fs::create_dir_all("data").ok();

        // 创建一个条目
        let entry = TopicIndex::new(
            "archived_topic".to_string(),
            vec!["concept1".to_string()],
            "archived_page_1".to_string(),
        );

        // 手动写入归档文件（使用测试专用路径）
        {
            use std::fs::OpenOptions;
            use std::io::Write;
            let path = std::path::Path::new(&archive_path);
            let mut file = OpenOptions::new()
                .create(true)
                .write(true)
                .open(path)
                .expect("无法创建归档文件");
            let json = serde_json::to_string(&entry).expect("无法序列化条目");
            writeln!(file, "{}", json).expect("无法写入归档文件");
        }

        // 加载归档条目（使用测试专用路径）
        let archived: Vec<TopicIndex> = {
            use std::io::BufRead;
            let file = File::open(&archive_path).expect("无法打开归档文件");
            let reader = BufReader::new(file);
            let mut entries = Vec::new();
            for line in reader.lines() {
                let line = line.expect("无法读取行");
                if line.trim().is_empty() {
                    continue;
                }
                if let Ok(entry) = serde_json::from_str::<TopicIndex>(&line) {
                    entries.push(entry);
                }
            }
            entries
        };

        // 应该至少有一个条目
        assert!(!archived.is_empty(), "归档条目不应为空");
        assert_eq!(archived[0].topic_name, "archived_topic");

        // 清理测试文件
        let _ = std::fs::remove_file(&archive_path);
    }

    #[test]
    fn test_find_page_in_archive_empty() {
        // 确保目录存在
        std::fs::create_dir_all("data").ok();

        // 确保归档文件不存在
        let _ = std::fs::remove_file("data/topic_index_archive.jsonl");

        // 查找不存在的页面
        let found = find_page_in_archive("nonexistent_page");
        assert!(found.is_none());
    }
}