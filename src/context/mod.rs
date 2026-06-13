//! 上下文管理模块
//!
//! 提供对话页生成、目录索引和话题回顾功能，实现长期记忆。

// 部分API待上下文强化阶段启用
#![allow(dead_code)]

pub mod dialogue_page;
pub mod topic_index;
pub mod topic_review;

#[cfg(test)]
mod integration_tests;

// 重导出公共 API
pub use dialogue_page::{
    CanvasOutput, DialoguePage, generate_dialogue_page, constraints as page_constraints,
};
pub use topic_index::{
    TopicIndex, load_topic_index, save_topic_index, update_topic_index,
    load_archived_entries, find_page_in_archive,
    constraints as index_constraints,
};
pub use topic_review::{
    TopicReviewResult, format_review_result, review_topic, save_dialogue_page_to_knowledge,
    save_dialogue_page_to_disk, load_dialogue_pages_from_disk,
    constraints as review_constraints,
};