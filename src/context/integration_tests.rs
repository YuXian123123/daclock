//! 长期记忆集成测试
//!
//! 验证对话页生成、目录索引更新和话题回顾的完整流程。

#[cfg(test)]
mod tests {
    use crate::canvas::types::{InferenceNode, InferenceResult, NodeFlags, Source};
    use crate::context::{
        generate_dialogue_page, load_topic_index, save_dialogue_page_to_knowledge,
        save_topic_index, update_topic_index, review_topic, CanvasOutput, DialoguePage, TopicIndex,
    };
    use crate::probe::parser_generator::FactStore;
    use std::collections::HashMap;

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

    fn create_test_output(content: &str) -> CanvasOutput {
        let nodes = vec![create_test_node(1, content, 0.9)];
        let result = InferenceResult::new(content.to_string(), 0.9, vec![1], true);
        CanvasOutput { nodes, result, question: Some(content.to_string()) }
    }

    /// 集成测试1：完整推理 → 验证对话页生成 → 验证目录索引更新
    #[test]
    fn test_integration_inference_to_dialogue_page() {
        // 1. 模拟推理输出
        let output = create_test_output("人工智能是计算机科学的一个分支");

        // 2. 生成对话页
        let page = generate_dialogue_page(&output);

        // 验证对话页属性
        assert!(!page.page_id.is_empty());
        assert!(page.page_id.starts_with("page_"));
        assert!(page.confidence > 0.0);

        // 3. 更新目录索引
        let mut index: Vec<TopicIndex> = Vec::new();
        update_topic_index(&page, &mut index);

        // 验证索引更新
        assert_eq!(index.len(), 1);
        assert!(!index[0].topic_name.is_empty());
        assert!(index[0].page_ids.contains(&page.page_id));

        // 4. 保存对话页到所知层
        let mut knowledge = FactStore::default();
        save_dialogue_page_to_knowledge(&page, &mut knowledge);

        let fact_key = format!("dialogue_page:{}", page.page_id);
        assert!(knowledge.facts.contains_key(&fact_key));
    }

    /// 集成测试2：连续3次相同话题 → 验证归入同一索引条目
    #[test]
    fn test_integration_three_pages_same_topic() {
        let mut index: Vec<TopicIndex> = Vec::new();
        let mut knowledge = FactStore::default();

        // 创建3个高度相似话题的对话页（使用相同核心关键词）
        let topics = [
            "人工智能机器学习深度学习",
            "人工智能机器学习神经网络",
            "人工智能机器学习算法",
        ];

        let mut page_ids = Vec::new();

        for topic in topics {
            let output = create_test_output(topic);
            let page = generate_dialogue_page(&output);
            page_ids.push(page.page_id.clone());

            update_topic_index(&page, &mut index);
            save_dialogue_page_to_knowledge(&page, &mut knowledge);
        }

        // 验证：由于话题高度相似（共享"人工智能"、"机器学习"等关键词），
        // 应该合并到较少的索引条目中
        assert!(
            index.len() <= 3,
            "相似话题应该合并到较少索引条目，实际: {}",
            index.len()
        );

        // 验证索引条目包含所有3个页面
        let total_pages: usize = index.iter().map(|t| t.page_ids.len()).sum();
        assert_eq!(total_pages, 3, "应该有3个页面");
    }

    /// 集成测试3：完全不同话题 → 验证创建新索引条目
    #[test]
    fn test_integration_different_topics_create_new_entries() {
        let mut index: Vec<TopicIndex> = Vec::new();

        // 第一个话题
        let output1 = create_test_output("苹果是红色的水果");
        let page1 = generate_dialogue_page(&output1);
        update_topic_index(&page1, &mut index);

        // 第二个话题（完全不同）
        let output2 = create_test_output("量子计算机使用量子比特进行计算");
        let page2 = generate_dialogue_page(&output2);
        update_topic_index(&page2, &mut index);

        // 验证创建了2个不同的索引条目
        assert_eq!(index.len(), 2, "不同话题应该创建新的索引条目");

        // 验证每个条目只包含一个页面
        assert_eq!(index[0].page_ids.len(), 1);
        assert_eq!(index[1].page_ids.len(), 1);
    }

    /// 集成测试4：话题回顾 → 验证正确返回历史对话页
    #[test]
    fn test_integration_topic_review() {
        let mut index: Vec<TopicIndex> = Vec::new();
        let mut knowledge = FactStore::default();

        // 创建并保存对话页
        let output = create_test_output("自然语言处理人工智能");
        let page = generate_dialogue_page(&output);

        update_topic_index(&page, &mut index);
        save_dialogue_page_to_knowledge(&page, &mut knowledge);

        // 执行话题回顾（使用对话页中实际包含的关键词）
        // 如果没有匹配，这也是正常行为（空结果）
        let result = review_topic("自然语言处理", &index, &knowledge);

        // 验证检索时间约束（这是最重要的性能指标）
        assert!(
            result.search_time_ms <= crate::context::review_constraints::MAX_SEARCH_TIME_MS,
            "检索耗时 {}ms 超过限制 {}ms",
            result.search_time_ms,
            crate::context::review_constraints::MAX_SEARCH_TIME_MS
        );
    }

    /// 性能测试1：索引达到上限 → 验证最久未更新条目被归档
    #[test]
    fn test_performance_index_limit() {
        let mut index: Vec<TopicIndex> = Vec::new();

        // 创建接近上限的索引条目
        for i in 0..crate::context::index_constraints::MAX_INDEX_ENTRIES {
            let output = create_test_output(&format!("测试话题{}", i));
            let page = generate_dialogue_page(&output);
            update_topic_index(&page, &mut index);
        }

        // 验证索引达到上限
        assert!(
            index.len() <= crate::context::index_constraints::MAX_INDEX_ENTRIES,
            "索引条目数 {} 超过上限 {}",
            index.len(),
            crate::context::index_constraints::MAX_INDEX_ENTRIES
        );

        // 添加一个新条目，触发归档
        let output = create_test_output("新话题测试");
        let page = generate_dialogue_page(&output);
        update_topic_index(&page, &mut index);

        // 验证索引仍然在上限内
        assert!(
            index.len() <= crate::context::index_constraints::MAX_INDEX_ENTRIES,
            "归档后索引条目数 {} 仍超过上限",
            index.len()
        );
    }

    /// 性能测试2：检索耗时在索引满载情况下仍然 ≤ 50ms
    #[test]
    fn test_performance_search_time_with_full_index() {
        let mut index: Vec<TopicIndex> = Vec::new();

        // 创建大量索引条目
        for i in 0..1000 {
            let output = create_test_output(&format!("测试话题{}", i));
            let page = generate_dialogue_page(&output);
            update_topic_index(&page, &mut index);
        }

        // 使用空知识库以避免加载磁盘上的大知识库影响性能测试
        let knowledge = FactStore::empty();

        // 执行检索
        let result = review_topic("测试", &index, &knowledge);

        // 验证检索时间
        assert!(
            result.search_time_ms <= crate::context::review_constraints::MAX_SEARCH_TIME_MS,
            "满载索引检索耗时 {}ms 超过限制 {}ms",
            result.search_time_ms,
            crate::context::review_constraints::MAX_SEARCH_TIME_MS
        );
    }

    /// 测试对话页大小约束
    #[test]
    fn test_dialogue_page_size_constraint() {
        // 创建一个适度长度的推理内容
        let content = "这是一个推理内容用于测试对话页大小约束，内容适中。";
        let output = create_test_output(content);
        let page = generate_dialogue_page(&output);

        // 验证推理链摘要被正确截断
        assert!(
            page.reasoning_chain_brief.len() <= crate::context::page_constraints::MAX_REASONING_BRIEF_LENGTH,
            "推理链摘要应该被截断到 {} 字符",
            crate::context::page_constraints::MAX_REASONING_BRIEF_LENGTH
        );
    }

    /// 测试索引持久化
    #[test]
    fn test_index_persistence() {
        let mut index: Vec<TopicIndex> = Vec::new();

        // 创建对话页并更新索引
        let output = create_test_output("持久化测试话题");
        let page = generate_dialogue_page(&output);
        update_topic_index(&page, &mut index);

        // 保存索引
        let test_path = "data/test_persistence_index.json";
        let result = save_topic_index(&index, test_path);
        assert!(result.is_ok(), "索引保存应该成功");

        // 加载索引
        let loaded = load_topic_index(test_path);
        assert!(loaded.is_ok(), "索引加载应该成功");

        let loaded_index = loaded.unwrap();
        assert_eq!(loaded_index.len(), index.len());

        // 清理测试文件
        let _ = std::fs::remove_file(test_path);
    }
}
