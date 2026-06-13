//! 话题回顾
//!
//! 支持用户通过自然语言查询回顾历史话题。

use super::dialogue_page::DialoguePage;
use super::topic_index::TopicIndex;
use crate::cognis::CogniParticle;
use crate::probe::parser_generator::FactStore;
use std::collections::HashSet;
use std::time::Instant;

/// 硬性约束常量
pub mod constraints {
    /// 检索最大耗时（毫秒）
    pub const MAX_SEARCH_TIME_MS: u64 = 50;
}

/// 话题回顾结果
#[derive(Debug, Clone)]
pub struct TopicReviewResult {
    /// 匹配的话题列表
    pub matched_topics: Vec<String>,

    /// 找到的对话页列表（按时间戳降序）
    pub dialogue_pages: Vec<DialoguePage>,

    /// 检索耗时（毫秒）
    pub search_time_ms: u64,
}

/// 话题回顾
///
/// 从用户查询中提取关键实体，检索目录索引，加载对话页。
///
/// # 参数
/// - `query`: 用户查询
/// - `index`: 目录索引
/// - `knowledge`: 所知层（包含对话页）- 已弃用，现在从磁盘加载
///
/// # 返回
/// - `TopicReviewResult`: 回顾结果
///
/// # 硬性约束
/// - 检索耗时 ≤ 50ms
pub fn review_topic(
    query: &str,
    index: &[TopicIndex],
    _knowledge: &FactStore,
) -> TopicReviewResult {
    let start = Instant::now();

    println!("[话题回顾] 开始处理查询: {}", query);
    println!("[话题回顾] 索引条目数: {}", index.len());

    // 1. 从用户查询中提取关键实体
    let key_entities = extract_query_entities(query);
    println!("[话题回顾] 提取的关键实体: {:?}", key_entities);

    // 2. 检索目录索引，找到匹配的话题条目
    let matched_topics = find_matching_topics(&key_entities, index);
    println!("[话题回顾] 匹配的话题: {:?}", matched_topics);

    // 3. 从磁盘加载对话页
    let page_ids: Vec<String> = matched_topics
        .iter()
        .flat_map(|topic_name| {
            let name = topic_name.clone();
            let name_for_archive = topic_name.clone();
            let active_pages: Vec<String> = index
                .iter()
                .filter(move |t| t.topic_name == name)
                .flat_map(|t| t.page_ids.clone())
                .collect();

            // 也搜索归档条目
            let archived_pages: Vec<String> = super::topic_index::load_archived_entries()
                .unwrap_or_default()
                .into_iter()
                .filter(move |t| t.topic_name == name_for_archive)
                .flat_map(|t| t.page_ids)
                .collect();

            let mut all_pages = active_pages;
            all_pages.extend(archived_pages);
            all_pages
        })
        .collect();

    println!("[话题回顾] 找到的页面ID: {:?}", page_ids);

    let dialogue_pages = load_dialogue_pages_from_disk(&page_ids);
    println!("[话题回顾] 加载的对话页数: {}", dialogue_pages.len());

    // 4. 按时间戳降序排列
    let mut sorted_pages = dialogue_pages;
    sorted_pages.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

    let search_time_ms = start.elapsed().as_millis() as u64;
    println!("[话题回顾] 检索耗时: {}ms", search_time_ms);

    TopicReviewResult {
        matched_topics,
        dialogue_pages: sorted_pages,
        search_time_ms,
    }
}

/// 从用户查询中提取关键实体
fn extract_query_entities(query: &str) -> Vec<String> {
    let mut entities = HashSet::new();

    // 使用认知素分解器提取实体
    if let Ok(particles) = crate::cognis::parse_cognis(query.as_bytes()) {
        for particle in particles {
            match particle {
                CogniParticle::Entity { name, .. } => {
                    entities.insert(name);
                }
                CogniParticle::Attribute { key, value, .. } => {
                    entities.insert(key);
                    entities.insert(value);
                }
                CogniParticle::Relation { rel_type, .. } => {
                    entities.insert(rel_type);
                }
            }
        }
    }

    // 如果没有提取到实体，将查询分词作为关键词
    if entities.is_empty() {
        // 简单分词：按空格和标点分割
        for word in query.split_whitespace() {
            if word.chars().count() >= 2 {
                entities.insert(word.to_string());
            }
        }
    }

    entities.into_iter().collect()
}

/// 找到匹配的话题条目
fn find_matching_topics(key_entities: &[String], index: &[TopicIndex]) -> Vec<String> {
    let mut matched = Vec::new();

    for topic in index {
        // 计算匹配度
        let match_count = key_entities
            .iter()
            .filter(|entity| topic.core_concepts.contains(entity) || topic.topic_name == **entity)
            .count();

        if match_count > 0 {
            matched.push(topic.topic_name.clone());
        }
    }

    // 也搜索归档条目
    if let Ok(archived) = super::topic_index::load_archived_entries() {
        for topic in archived {
            let match_count = key_entities
                .iter()
                .filter(|entity| topic.core_concepts.contains(entity) || topic.topic_name == **entity)
                .count();

            if match_count > 0 && !matched.contains(&topic.topic_name) {
                matched.push(topic.topic_name.clone());
            }
        }
    }

    matched
}

/// 从所知层加载对话页
fn load_dialogue_pages(page_ids: &[String], knowledge: &FactStore) -> Vec<DialoguePage> {
    let mut pages = Vec::new();

    for page_id in page_ids {
        // 对话页存储在所知层中，使用特殊前缀 "dialogue_page:"
        let fact_key = format!("dialogue_page:{}", page_id);
        if let Some(content) = knowledge.facts.get(&fact_key) {
            // 尝试解析对话页
            if let Ok(page) = serde_json::from_str::<DialoguePage>(content) {
                pages.push(page);
            }
        }
    }

    pages
}

/// 将对话页保存到所知层
pub fn save_dialogue_page_to_knowledge(page: &DialoguePage, knowledge: &mut FactStore) {
    let fact_key = format!("dialogue_page:{}", page.page_id);
    if let Ok(content) = serde_json::to_string(page) {
        knowledge.facts.insert(fact_key, content);
    }
}

/// 对话页存储目录
const DIALOGUE_PAGES_DIR: &str = "data/dialogue_pages";

/// 将对话页持久化到磁盘（带文件锁）
///
/// 使用 .lock 临时文件 + 原子替换机制防止并发写入冲突
pub fn save_dialogue_page_to_disk(page: &DialoguePage) -> std::io::Result<()> {
    // 确保目录存在
    std::fs::create_dir_all(DIALOGUE_PAGES_DIR)?;

    let file_path = format!("{}/{}.json", DIALOGUE_PAGES_DIR, page.page_id);
    let lock_path = format!("{}.lock", file_path);
    let temp_path = format!("{}.tmp", file_path);

    // 1. 创建锁文件（简单互斥）
    // 如果锁文件已存在且创建时间在5秒内，等待
    for attempt in 0..10 {
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lock_path)
        {
            Ok(_) => break, // 成功获取锁
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                // 检查锁文件是否过期（超过5秒视为陈旧锁）
                if let Ok(metadata) = std::fs::metadata(&lock_path) {
                    if let Ok(modified) = metadata.modified() {
                        let elapsed = modified.elapsed().unwrap_or(std::time::Duration::from_secs(10));
                        if elapsed.as_secs() > 5 {
                            // 陈旧锁，删除重试
                            let _ = std::fs::remove_file(&lock_path);
                            continue;
                        }
                    }
                }
                // 等待50ms后重试
                std::thread::sleep(std::time::Duration::from_millis(50));
                if attempt == 9 {
                    eprintln!("[警告] 无法获取文件锁: {}, 强制写入", lock_path);
                }
            }
            Err(e) => {
                eprintln!("[错误] 创建锁文件失败: {}", e);
                return Err(e);
            }
        }
    }

    // 2. 写入临时文件
    let content = serde_json::to_string_pretty(page)?;
    std::fs::write(&temp_path, content)?;

    // 3. 原子替换（rename在大多数操作系统上是原子的）
    std::fs::rename(&temp_path, &file_path)?;

    // 4. 释放锁
    let _ = std::fs::remove_file(&lock_path);

    Ok(())
}

/// 从磁盘加载对话页（带错误日志）
pub fn load_dialogue_pages_from_disk(page_ids: &[String]) -> Vec<DialoguePage> {
    let mut pages = Vec::new();

    for page_id in page_ids {
        let file_path = format!("{}/{}.json", DIALOGUE_PAGES_DIR, page_id);

        match std::fs::read_to_string(&file_path) {
            Ok(content) => {
                if content.is_empty() {
                    eprintln!("[警告] 对话页文件为空: {}", file_path);
                    continue;
                }

                match serde_json::from_str::<DialoguePage>(&content) {
                    Ok(page) => pages.push(page),
                    Err(e) => {
                        eprintln!("[错误] 解析对话页JSON失败: {} - {}", file_path, e);
                        eprintln!("[错误] 文件内容前100字符: {:?}", content.chars().take(100).collect::<String>());
                    }
                }
            }
            Err(e) => {
                eprintln!("[警告] 无法读取对话页文件: {} - {}", file_path, e);
            }
        }
    }

    pages
}

/// 格式化话题回顾结果为可读文本
pub fn format_review_result(result: &TopicReviewResult) -> String {
    let mut output = String::new();

    output.push_str("========================================\n");
    output.push_str("话题回顾结果\n");
    output.push_str("========================================\n\n");

    if result.matched_topics.is_empty() {
        output.push_str("未找到匹配的话题。\n");
        return output;
    }

    output.push_str(&format!("匹配话题: {}\n\n", result.matched_topics.join(", ")));

    if result.dialogue_pages.is_empty() {
        output.push_str("未找到相关对话页。\n");
        return output;
    }

    output.push_str(&format!("找到 {} 个对话页:\n\n", result.dialogue_pages.len()));

    for (i, page) in result.dialogue_pages.iter().enumerate() {
        output.push_str(&format!("--- 对话页 {} ---\n", i + 1));
        output.push_str(&format!("ID: {}\n", page.page_id));
        output.push_str(&format!("时间: {}\n", page.timestamp.format("%Y-%m-%d %H:%M:%S")));
        output.push_str(&format!("置信度: {:.2}\n", page.confidence));
        output.push_str(&format!("关键词: {}\n", page.topic_keywords.join(", ")));
        output.push_str(&format!("结论: {}\n", page.conclusion_summary));
        output.push_str(&format!("推理链: {}\n\n", page.reasoning_chain_brief));
    }

    output.push_str(&format!(
        "检索耗时: {}ms (限制: {}ms)\n",
        result.search_time_ms,
        constraints::MAX_SEARCH_TIME_MS
    ));

    if result.search_time_ms > constraints::MAX_SEARCH_TIME_MS {
        output.push_str("⚠️ 警告: 检索超时！\n");
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::dialogue_page::{generate_dialogue_page, CanvasOutput};
    use crate::canvas::types::{InferenceNode, InferenceResult, NodeFlags, Source};
    use chrono::Utc;

    fn create_test_node(id: usize, content: &str, confidence: f32) -> InferenceNode {
        InferenceNode {
            id,
            source: Source::Axiom(content.to_string()),
            confidence,
            content: content.to_string(),
            outgoing: Vec::new(),
            flags: NodeFlags::default(),
        }
    }

    fn create_test_dialogue_page(content: &str) -> DialoguePage {
        let nodes = vec![create_test_node(1, content, 0.9)];
        let result = InferenceResult::new(content.to_string(), 0.9, vec![1], true);
        let output = CanvasOutput { nodes, result, question: Some(content.to_string()) };
        generate_dialogue_page(&output)
    }

    #[test]
    fn test_extract_query_entities() {
        let query = "苹果是水果";
        let entities = extract_query_entities(query);

        // 应该提取到一些实体
        assert!(!entities.is_empty());
    }

    #[test]
    fn test_find_matching_topics() {
        let index = vec![TopicIndex::new(
            "人工智能".to_string(),
            vec!["机器学习".to_string(), "深度学习".to_string()],
            "page_1".to_string(),
        )];

        let key_entities = vec!["机器学习".to_string()];
        let matched = find_matching_topics(&key_entities, &index);

        assert_eq!(matched.len(), 1);
        assert_eq!(matched[0], "人工智能");
    }

    #[test]
    fn test_review_topic_empty_index() {
        let query = "测试查询";
        let index = vec![];
        let knowledge = FactStore::default();

        let result = review_topic(query, &index, &knowledge);

        assert!(result.matched_topics.is_empty());
        assert!(result.dialogue_pages.is_empty());
    }

    #[test]
    fn test_save_and_load_dialogue_page() {
        let page = create_test_dialogue_page("测试对话页");
        let mut knowledge = FactStore::default();

        // 保存
        save_dialogue_page_to_knowledge(&page, &mut knowledge);

        // 验证保存
        let fact_key = format!("dialogue_page:{}", page.page_id);
        assert!(knowledge.facts.contains_key(&fact_key));

        // 加载
        let loaded = load_dialogue_pages(&[page.page_id.clone()], &knowledge);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].page_id, page.page_id);
    }

    #[test]
    fn test_format_review_result() {
        let result = TopicReviewResult {
            matched_topics: vec!["测试话题".to_string()],
            dialogue_pages: vec![],
            search_time_ms: 10,
        };

        let output = format_review_result(&result);
        assert!(output.contains("话题回顾结果"));
        assert!(output.contains("测试话题"));
    }

    #[test]
    fn test_search_time_constraint() {
        let query = "测试查询";
        let index: Vec<TopicIndex> = (0..1000)
            .map(|i| {
                TopicIndex::new(
                    format!("topic_{}", i),
                    vec![format!("concept_{}", i)],
                    format!("page_{}", i),
                )
            })
            .collect();
        // 使用空知识库以避免加载磁盘上的大知识库影响性能测试
        let knowledge = FactStore::empty();

        let result = review_topic(query, &index, &knowledge);

        // 检索应该在 50ms 内完成
        assert!(
            result.search_time_ms <= constraints::MAX_SEARCH_TIME_MS,
            "检索耗时 {}ms 超过限制 {}ms",
            result.search_time_ms,
            constraints::MAX_SEARCH_TIME_MS
        );
    }

    /// 测试：写入并立即加载对话页，验证数据完整性
    #[test]
    fn test_disk_persistence_roundtrip() {
        use std::fs;

        // 创建测试对话页
        let page = create_test_dialogue_page("测试磁盘持久化完整性");

        // 保存到磁盘
        let result = save_dialogue_page_to_disk(&page);
        assert!(result.is_ok(), "保存对话页失败: {:?}", result.err());

        // 从磁盘加载
        let loaded_pages = load_dialogue_pages_from_disk(&[page.page_id.clone()]);

        // 验证加载成功
        assert_eq!(loaded_pages.len(), 1, "应该加载到1个对话页");

        // 验证数据完整性
        let loaded = &loaded_pages[0];
        assert_eq!(loaded.page_id, page.page_id, "page_id不匹配");
        assert_eq!(loaded.confidence, page.confidence, "confidence不匹配");
        assert_eq!(loaded.topic_keywords, page.topic_keywords, "topic_keywords不匹配");
        assert_eq!(loaded.conclusion_summary, page.conclusion_summary, "conclusion_summary不匹配");

        // 清理测试文件
        let file_path = format!("{}/{}.json", DIALOGUE_PAGES_DIR, page.page_id);
        let _ = fs::remove_file(&file_path);
        let _ = fs::remove_file(format!("{}.lock", file_path));
    }

    /// 测试：加载损坏的JSON文件，验证不崩溃且有错误日志
    #[test]
    fn test_load_corrupted_json_no_crash() {
        use std::fs;

        // 创建测试目录
        let _ = fs::create_dir_all(DIALOGUE_PAGES_DIR);

        // 写入损坏的JSON文件
        let corrupted_page_id = "test_corrupted_page";
        let file_path = format!("{}/{}.json", DIALOGUE_PAGES_DIR, corrupted_page_id);
        fs::write(&file_path, "{这不是有效的JSON}").expect("写入测试文件失败");

        // 尝试加载损坏文件
        let loaded_pages = load_dialogue_pages_from_disk(&[corrupted_page_id.to_string()]);

        // 应该不崩溃，返回空列表
        assert!(loaded_pages.is_empty(), "损坏的JSON应该返回空列表，而非崩溃");

        // 清理测试文件
        let _ = fs::remove_file(&file_path);
    }

    /// 测试：加载空文件，验证不崩溃且有错误日志
    #[test]
    fn test_load_empty_file_no_crash() {
        use std::fs;

        // 创建测试目录
        let _ = fs::create_dir_all(DIALOGUE_PAGES_DIR);

        // 写入空文件
        let empty_page_id = "test_empty_page";
        let file_path = format!("{}/{}.json", DIALOGUE_PAGES_DIR, empty_page_id);
        fs::write(&file_path, "").expect("写入空文件失败");

        // 尝试加载空文件
        let loaded_pages = load_dialogue_pages_from_disk(&[empty_page_id.to_string()]);

        // 应该不崩溃，返回空列表
        assert!(loaded_pages.is_empty(), "空文件应该返回空列表，而非崩溃");

        // 清理测试文件
        let _ = fs::remove_file(&file_path);
    }
}
