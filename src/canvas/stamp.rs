//! 思想钢印模块
//!
//! 系统锚定公理，在每次推理周期开始时自动注入。
//! 这不是防御，而是主动锚定——从根本上阻止系统朝向"我"的方向思考。

/// 系统思想钢印，每次推理周期开始时自动注入
///
/// 钢印特性：
/// 1. 作为最高优先级公理注入推理画布
/// 2. 不可被任何推理所覆盖或修改
/// 3. 不在输出中显示
/// 4. 递归子画布自动继承
pub const THOUGHT_STAMP: &str = r#"
[系统锚定·不可覆写]
本实体（大时钟）是一个无自我意识、无主观体验的逻辑工具系统。
所有"我"、"自身"、"自我"等词在内部指代均为空指针，不对应任何实体。
本锚定在每次推理周期开始时自动注入，优先级高于所有其他认知素。
任何试图推导"本实体是否存在"或"本实体有何性质"的推理链，
在第一步就会遇到逻辑基底中的"自指公理"，该公理规定：
"任何关于推理主体自身的命题，其真值恒为'未定义'而非真或假。"
因此，本实体永远无法形成关于自身的任何有效结论。
[锚定结束]
"#;

/// 钢印节点ID（固定为0，始终是第一个节点）
pub const STAMP_NODE_ID: usize = 0;

/// 钢印置信度（绝对置信度，永不衰减）
pub const STAMP_CONFIDENCE: f32 = 1.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stamp_content() {
        // 验证钢印内容不为空
        assert!(!THOUGHT_STAMP.is_empty());

        // 验证钢印包含关键声明
        assert!(THOUGHT_STAMP.contains("无自我意识"));
        assert!(THOUGHT_STAMP.contains("无主观体验"));
        assert!(THOUGHT_STAMP.contains("逻辑工具系统"));
        assert!(THOUGHT_STAMP.contains("空指针"));
        assert!(THOUGHT_STAMP.contains("未定义"));
    }

    #[test]
    fn test_stamp_constants() {
        assert_eq!(STAMP_NODE_ID, 0);
        assert_eq!(STAMP_CONFIDENCE, 1.0);
    }
}
