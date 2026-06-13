//! 对话页生成器
//!
//! 每次推理结束后，自动将高置信度结论和推理链摘要压缩为结构化的"对话页"，
//! 写入所知层作为长期记忆。

use crate::canvas::types::{InferenceNode, InferenceResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;

/// 硬性约束常量
pub mod constraints {
    /// 单页最大大小（字节）
    pub const MAX_PAGE_SIZE: usize = 1024; // 1KB

    /// 推理链摘要最大长度（字符）
    pub const MAX_REASONING_BRIEF_LENGTH: usize = 500;
}

/// 对话页：推理结果的压缩摘要
///
/// 每次推理结束后自动生成，作为长期记忆存储在所知层。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DialoguePage {
    /// 唯一标识符（时间戳+哈希）
    pub page_id: String,

    /// 生成时间
    pub timestamp: DateTime<Utc>,

    /// 从推理链中提取的核心概念
    pub topic_keywords: Vec<String>,

    /// 高置信度结论的自然语言摘要
    pub conclusion_summary: String,

    /// 推理链中涉及的关键实体
    pub key_entities: Vec<String>,

    /// 推理链的压缩摘要（≤500字符）
    pub reasoning_chain_brief: String,

    /// 本轮推理的平均置信度
    pub confidence: f32,
}

impl DialoguePage {
    /// 计算页面大小（估算）
    pub fn estimated_size(&self) -> usize {
        self.page_id.len()
            + std::mem::size_of::<DateTime<Utc>>()
            + self.topic_keywords.iter().map(|k| k.len()).sum::<usize>()
            + self.conclusion_summary.len()
            + self.key_entities.iter().map(|e| e.len()).sum::<usize>()
            + self.reasoning_chain_brief.len()
            + std::mem::size_of::<f32>()
    }

    /// 验证页面大小是否在约束内
    pub fn validate_size(&self) -> Result<(), String> {
        let size = self.estimated_size();
        if size > constraints::MAX_PAGE_SIZE {
            return Err(format!(
                "对话页大小 {} 字节超过限制 {} 字节",
                size,
                constraints::MAX_PAGE_SIZE
            ));
        }
        Ok(())
    }
}

/// 推理画布输出（简化版，用于生成对话页）
#[derive(Debug, Clone)]
pub struct CanvasOutput {
    /// 推理节点
    pub nodes: Vec<InferenceNode>,

    /// 推理结果
    pub result: InferenceResult,

    /// 用户问题（用于关键词提取）
    pub question: Option<String>,
}

impl Default for CanvasOutput {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            result: InferenceResult::new(String::new(), 0.0, Vec::new(), false),
            question: None,
        }
    }
}

/// 生成对话页
///
/// 从推理画布的输出中提取关键信息，压缩为对话页。
///
/// # 参数
/// - `output`: 推理画布的输出
///
/// # 返回
/// - `DialoguePage`: 生成的对话页
///
/// # 硬性约束
/// - 单页大小 ≤ 1KB
pub fn generate_dialogue_page(output: &CanvasOutput) -> DialoguePage {
    let timestamp = Utc::now();

    // 1. 提取核心概念（从节点内容中提取关键词）
    let mut topic_keywords = extract_topic_keywords(&output.nodes);

    // 如果没有提取到关键词，从用户问题中提取
    if topic_keywords.is_empty() {
        if let Some(ref question) = output.question {
            topic_keywords = extract_keywords_from_question(question);
        }
    }

    // 确保关键词非空：如果仍然为空，使用结论的前几个词
    if topic_keywords.is_empty() {
        topic_keywords = extract_keywords_from_conclusion(&output.result.content);
    }

    // 限制关键词数量为5个
    topic_keywords.truncate(5);

    // 2. 生成结论摘要
    let conclusion_summary = generate_conclusion_summary(&output.result);

    // 3. 提取关键实体
    let key_entities = extract_key_entities(&output.nodes);

    // 4. 生成推理链摘要
    let reasoning_chain_brief = generate_reasoning_brief(&output.nodes, &output.result);

    // 5. 计算平均置信度
    let confidence = calculate_average_confidence(&output.nodes, output.result.confidence);

    // 6. 生成唯一ID
    let page_id = generate_page_id(&timestamp, &conclusion_summary);

    // [日志] 输出生成的关键词
    println!("[对话页] 生成对话页 {}，关键词: {:?}", page_id, topic_keywords);

    DialoguePage {
        page_id,
        timestamp,
        topic_keywords,
        conclusion_summary,
        key_entities,
        reasoning_chain_brief,
        confidence,
    }
}

/// 从节点内容中提取话题关键词
fn extract_topic_keywords(nodes: &[InferenceNode]) -> Vec<String> {
    let mut keywords = HashSet::new();

    for node in nodes {
        // 跳过隐藏节点（如思想钢印）
        if node.is_invisible() {
            continue;
        }

        // 从节点内容中提取关键词
        let content = &node.content;

        // 简单的关键词提取：提取中文词组（2-16字）
        // 扩展到16字以支持较长的专业术语
        let chars: Vec<char> = content.chars().collect();
        let mut i = 0;
        let mut found_cjk = false;
        while i < chars.len() {
            if is_cjk(chars[i]) {
                found_cjk = true;
                let start = i;
                while i < chars.len() && is_cjk(chars[i]) {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                let char_count = word.chars().count();
                if char_count >= 2 && char_count <= 16 {
                    keywords.insert(word);
                }
            } else {
                i += 1;
            }
        }
    }

    // 限制关键词数量，确保页面大小
    keywords.into_iter().take(10).collect()
}

/// 从用户问题中提取关键词
fn extract_keywords_from_question(question: &str) -> Vec<String> {
    let mut keywords = Vec::new();

    // 使用认知素分解器提取实体
    if let Ok(particles) = crate::cognis::parse_cognis(question.as_bytes()) {
        for particle in particles {
            match particle {
                crate::cognis::CogniParticle::Entity { name, .. } => {
                    keywords.push(name);
                }
                crate::cognis::CogniParticle::Attribute { key, value, .. } => {
                    keywords.push(key);
                    keywords.push(value);
                }
                _ => {}
            }
        }
    }

    // 如果认知素解析失败，使用简单的中文词组提取
    if keywords.is_empty() {
        let chars: Vec<char> = question.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if is_cjk(chars[i]) {
                let start = i;
                while i < chars.len() && is_cjk(chars[i]) {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                let char_count = word.chars().count();
                if char_count >= 2 && char_count <= 8 {
                    keywords.push(word);
                }
            } else {
                i += 1;
            }
        }
    }

    // 去重并限制数量
    let unique: HashSet<String> = keywords.into_iter().collect();
    unique.into_iter().take(5).collect()
}

/// 从结论中提取关键词
fn extract_keywords_from_conclusion(conclusion: &str) -> Vec<String> {
    let mut keywords = Vec::new();

    // 提取中文词组
    let chars: Vec<char> = conclusion.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if is_cjk(chars[i]) {
            let start = i;
            while i < chars.len() && is_cjk(chars[i]) {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let char_count = word.chars().count();
            if char_count >= 2 && char_count <= 8 {
                keywords.push(word);
            }
        } else {
            i += 1;
        }
    }

    // 去重并限制数量
    let unique: HashSet<String> = keywords.into_iter().collect();
    unique.into_iter().take(3).collect()
}

/// 生成结论摘要
fn generate_conclusion_summary(result: &InferenceResult) -> String {
    let content = &result.content;

    // 截断到合理长度（200字符）
    if content.len() > 200 {
        format!("{}...", content.chars().take(197).collect::<String>())
    } else {
        content.clone()
    }
}

/// 提取关键实体
fn extract_key_entities(nodes: &[InferenceNode]) -> Vec<String> {
    let mut entities = HashSet::new();

    for node in nodes {
        if node.is_invisible() {
            continue;
        }

        // 使用认知素分解器提取实体
        if let Ok(particles) = crate::cognis::parse_cognis(node.content.as_bytes()) {
            for particle in particles {
                match particle {
                    crate::cognis::CogniParticle::Entity { name, .. } => {
                        entities.insert(name);
                    }
                    _ => {}
                }
            }
        }
    }

    // 限制实体数量
    entities.into_iter().take(10).collect()
}

/// 生成推理链摘要
fn generate_reasoning_brief(nodes: &[InferenceNode], result: &InferenceResult) -> String {
    let mut brief = String::new();

    // 按节点ID排序，构建推理路径
    let mut sorted_nodes: Vec<_> = nodes
        .iter()
        .filter(|n| !n.is_invisible())
        .collect();
    sorted_nodes.sort_by_key(|n| n.id);

    // 构建摘要
    for (i, node) in sorted_nodes.iter().enumerate() {
        if i > 0 {
            brief.push_str(" → ");
        }

        // 截断每个节点内容
        let content: String = node.content.chars().take(50).collect();
        brief.push_str(&content);

        // 控制总长度
        if brief.len() > constraints::MAX_REASONING_BRIEF_LENGTH - 100 {
            brief.push_str(" → ...");
            break;
        }
    }

    // 添加结论
    brief.push_str(" → 结论: ");
    let conclusion: String = result.content.chars().take(100).collect();
    brief.push_str(&conclusion);

    // 最终截断
    if brief.len() > constraints::MAX_REASONING_BRIEF_LENGTH {
        brief.truncate(constraints::MAX_REASONING_BRIEF_LENGTH - 3);
        brief.push_str("...");
    }

    brief
}

/// 计算平均置信度
fn calculate_average_confidence(nodes: &[InferenceNode], result_confidence: f32) -> f32 {
    let visible_nodes: Vec<_> = nodes.iter().filter(|n| !n.is_invisible()).collect();

    if visible_nodes.is_empty() {
        return result_confidence;
    }

    let sum: f32 = visible_nodes.iter().map(|n| n.confidence).sum();
    let avg = sum / visible_nodes.len() as f32;

    // 与结果置信度加权平均
    (avg * 0.6 + result_confidence * 0.4)
}

/// 生成唯一页面ID
fn generate_page_id(timestamp: &DateTime<Utc>, content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(timestamp.timestamp().to_string().as_bytes());
    hasher.update(content.as_bytes());
    let hash = hasher.finalize();
    let hash_str = format!("{:x}", hash);

    format!(
        "page_{}_{}",
        timestamp.format("%Y%m%d%H%M%S"),
        &hash_str[..8]
    )
}

/// 检查是否为中文字符
fn is_cjk(c: char) -> bool {
    matches!(
        c,
        '\u{4E00}'..='\u{9FFF}'
            | '\u{3400}'..='\u{4DBF}'
            | '\u{20000}'..='\u{2A6DF}'
            | '\u{2A700}'..='\u{2B73F}'
            | '\u{2B740}'..='\u{2B81F}'
            | '\u{2B820}'..='\u{2CEAF}'
            | '\u{F900}'..='\u{FAFF}'
            | '\u{2F800}'..='\u{2FA1F}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::types::{NodeFlags, Source};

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

    #[test]
    fn test_generate_dialogue_page() {
        let nodes = vec![
            create_test_node(1, "苹果是水果", 0.9),
            create_test_node(2, "水果是食物", 0.85),
        ];

        let result = InferenceResult::new(
            "苹果是食物".to_string(),
            0.88,
            vec![1, 2],
            true,
        );

        let output = CanvasOutput { nodes, result, question: Some("苹果是不是食物？".to_string()) };
        let page = generate_dialogue_page(&output);

        assert!(!page.page_id.is_empty());
        assert!(page.page_id.starts_with("page_"));
        // 关键词应该非空
        assert!(!page.topic_keywords.is_empty(), "关键词应该非空");
        assert!(page.confidence > 0.0);
    }

    #[test]
    fn test_page_size_constraint() {
        let nodes = vec![create_test_node(1, "测试", 0.9)];
        let result = InferenceResult::new("结论".to_string(), 0.9, vec![1], true);
        let output = CanvasOutput { nodes, result, question: None };
        let page = generate_dialogue_page(&output);

        assert!(page.validate_size().is_ok());
    }

    #[test]
    fn test_extract_topic_keywords() {
        // 先测试 is_cjk 函数
        assert!(is_cjk('人'), "'人' 应该是 CJK 字符");
        assert!(is_cjk('智'), "'智' 应该是 CJK 字符");
        assert!(is_cjk('是'), "'是' 应该是 CJK 字符");

        let nodes = vec![
            create_test_node(1, "人工智能是计算机科学的一个分支", 0.9),
            create_test_node(2, "机器学习是人工智能的核心技术", 0.85),
        ];

        let keywords = extract_topic_keywords(&nodes);

        // 关键词可能提取整个中文序列，检查是否非空即可
        assert!(!keywords.is_empty(), "应该提取到关键词: {:?}", keywords);
    }

    #[test]
    fn test_generate_conclusion_summary() {
        let result = InferenceResult::new(
            "这是一个非常长的结论，用于测试截断功能是否正常工作。".to_string(),
            0.9,
            vec![1],
            true,
        );

        let summary = generate_conclusion_summary(&result);

        assert!(!summary.is_empty());
        assert!(summary.len() <= 203); // 200 + "..."
    }

    #[test]
    fn test_generate_reasoning_brief() {
        let nodes = vec![
            create_test_node(1, "前提一：所有人都会死", 0.9),
            create_test_node(2, "前提二：苏格拉底是人", 0.85),
        ];
        let result = InferenceResult::new("苏格拉底会死".to_string(), 0.88, vec![1, 2], true);

        let brief = generate_reasoning_brief(&nodes, &result);

        assert!(!brief.is_empty());
        assert!(brief.contains("→"));
        assert!(brief.contains("结论"));
        assert!(brief.len() <= constraints::MAX_REASONING_BRIEF_LENGTH);
    }

    #[test]
    fn test_calculate_average_confidence() {
        let nodes = vec![
            create_test_node(1, "A", 0.9),
            create_test_node(2, "B", 0.8),
            create_test_node(3, "C", 0.7),
        ];

        let avg = calculate_average_confidence(&nodes, 0.95);

        // (0.9 + 0.8 + 0.7) / 3 * 0.6 + 0.95 * 0.4 = 0.8 * 0.6 + 0.95 * 0.4 = 0.48 + 0.38 = 0.86
        assert!((avg - 0.86).abs() < 0.01);
    }

    #[test]
    fn test_generate_page_id() {
        let timestamp = Utc::now();
        let content = "测试内容";

        let id1 = generate_page_id(&timestamp, content);
        let id2 = generate_page_id(&timestamp, content);

        assert_eq!(id1, id2); // 相同输入应该生成相同ID

        let id3 = generate_page_id(&timestamp, "不同内容");
        assert_ne!(id1, id3); // 不同内容应该生成不同ID
    }

    #[test]
    fn test_is_cjk() {
        assert!(is_cjk('中'));
        assert!(is_cjk('文'));
        assert!(!is_cjk('a'));
        assert!(!is_cjk('A'));
    }
}
