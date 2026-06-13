//! 创造引擎模块
//!
//! 实现受控的逻辑松弛：通过随机激活远端概念、强制碰撞、然后逻辑收敛来产生新颖组合。
//!
//! # 核心原理
//!
//! 1. **发散**：随机激活遥远的概念，把看似无关的概念强行碰撞
//! 2. **收敛**：用逻辑和审美过滤碰撞的产物，保留有价值的新组合
//!
//! # 安全锁定
//!
//! - 创造引擎是一次性实例，推理结束后完全销毁
//! - 不写入所知层，不修改任何持久化状态
//! - 松弛噪声的种子来自用户指令的哈希值，确保确定性输出
//! - 创意输出不带自我标签（不说"我想象"）

// 部分API待创造引擎强化阶段启用
#![allow(dead_code)]

mod converge;
mod diverge;

use crate::canvas::Canvas;
use crate::expression::ExpressionRenderer;
use crate::probe::parser_generator::FactStore;
use anyhow::Result;

pub use converge::{
    force_collide, prune_and_rank, Constraint,
};
pub use diverge::generate_concept_soup;

/// 创造引擎入口
///
/// # 参数
/// - `knowledge`: 所知层只读引用
/// - `user_input`: 用户完整的创造指令（如"写一首关于星空的诗"）
/// - `renderer`: 表达渲染器，用于最终输出格式化
///
/// # 返回
/// 格式化后的创意输出文本
///
/// # 流程
/// 1. 认知素分解 user_input → 种子概念
/// 2. generate_concept_soup → 概念汤
/// 3. force_collide → 假设边
/// 4. 创建临时推理画布
/// 5. prune_and_rank → 排序后的创意路径
/// 6. 用表达渲染器格式化最优路径
/// 7. 销毁临时推理画布
/// 8. 返回格式化文本
pub async fn create(
    knowledge: &std::sync::Arc<std::sync::RwLock<FactStore>>,
    user_input: &str,
    renderer: &ExpressionRenderer,
) -> Result<String> {
    use crate::cognis::parse_cognis;

    // 步骤1: 认知素分解 user_input → 种子概念
    let seed_concepts = parse_cognis(user_input.as_bytes())?;

    // 如果解析结果为空，返回错误
    if seed_concepts.is_empty() {
        return Err(anyhow::anyhow!("无法从用户指令中提取概念"));
    }

    // 获取读锁用于概念汤生成
    let knowledge_read = knowledge.read().unwrap();

    // 步骤2: generate_concept_soup → 概念汤
    let noise_ratio = 0.3;
    let concepts = generate_concept_soup(&*knowledge_read, &seed_concepts, noise_ratio).await?;

    // 步骤3: force_collide → 假设边
    let edges = force_collide(&concepts);

    // 步骤4: 创建临时推理画布
    // 注意：使用默认推理模式，克隆 Arc<RwLock<FactStore>>
    let mut canvas = Canvas::new(
        std::sync::Arc::clone(knowledge),
        crate::canvas::types::InferenceMode::Linear,
    );

    // 步骤5: 从用户指令中提取约束关键词
    let constraints = extract_constraints_from_input(user_input);

    // 步骤6: prune_and_rank → 排序后的创意路径
    let paths = prune_and_rank(&mut canvas, edges, &constraints, &concepts).await?;

    // 步骤7: 销毁临时推理画布（自动发生，canvas 离开作用域）

    // 步骤8: 用表达渲染器格式化最优路径
    if paths.is_empty() {
        return Ok("未能产生有效的创意组合。".to_string());
    }

    // 格式化输出
    let mut output = String::new();
    for (i, path) in paths.iter().take(3).enumerate() {
        if i > 0 {
            output.push_str("\n\n---\n\n");
        }
        output.push_str(&format!("**创意 {}**\n\n", i + 1));
        output.push_str(&path.render(renderer));
    }

    Ok(output)
}

/// 从用户指令中提取约束关键词
///
/// 如果用户指令未指定约束，默认使用 [Constraint::Logical, Constraint::Novel]
fn extract_constraints_from_input(input: &str) -> Vec<Constraint> {
    let mut constraints = Vec::new();
    let input_lower = input.to_lowercase();

    // 检测诗歌相关
    if input_lower.contains("诗") || input_lower.contains("韵") || input_lower.contains("意象")
    {
        constraints.push(Constraint::Poetic);
    }

    // 检测实用相关
    if input_lower.contains("实用") || input_lower.contains("功能") || input_lower.contains("工具")
    {
        constraints.push(Constraint::Practical);
    }

    // 检测逻辑相关
    if input_lower.contains("逻辑") || input_lower.contains("合理") || input_lower.contains("自洽")
    {
        constraints.push(Constraint::Logical);
    }

    // 检测新颖相关
    if input_lower.contains("新颖") || input_lower.contains("创新") || input_lower.contains("独特")
    {
        constraints.push(Constraint::Novel);
    }

    // 默认约束：如果未检测到任何约束，使用默认值
    if constraints.is_empty() {
        constraints.push(Constraint::Logical);
        constraints.push(Constraint::Novel);
    }

    constraints
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn test_extract_constraints_poetic() {
        let constraints = extract_constraints_from_input("写一首关于星空的诗");
        assert!(constraints.contains(&Constraint::Poetic));
    }

    #[test]
    fn test_extract_constraints_default() {
        // 无特定约束关键词，应使用默认值
        let constraints = extract_constraints_from_input("创造一个新概念");
        assert!(constraints.contains(&Constraint::Logical));
        assert!(constraints.contains(&Constraint::Novel));
    }

    #[tokio::test]
    async fn test_create_empty_input() {
        let knowledge = std::sync::Arc::new(std::sync::RwLock::new(FactStore::default()));
        let renderer = ExpressionRenderer::default_renderer();

        let result = create(&knowledge, "", &renderer).await;
        // 空输入应该返回错误或提示
        assert!(result.is_err() || result.unwrap().contains("未能"));
    }
}
