//! 计算泡模块
//!
//! 实现隔离的计算环境，用于执行确定性演化。
//! 计算泡是临时的、可抛弃的计算单元。

// 部分API待计算泡强化阶段启用
#![allow(dead_code)]

pub struct ComputeBubble {
    seed: Vec<u8>,    // 世界线种子的序列化形式
    laws: Vec<usize>, // 该宇宙适用的法则索引
}

impl ComputeBubble {
    pub fn new(seed: Vec<u8>, laws: Vec<usize>) -> Self {
        Self { seed, laws }
    }

    pub async fn evolve(self) -> anyhow::Result<Vec<u8>> {
        // 在当前版本，是一个占位函数。
        // 之后，这里会是自适应步长演化器的核心：
        // 1. 加
        // 现在返回一个占位结果
        Ok(self.seed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_bubble_new() {
        let seed = vec![1, 2, 3, 4, 5];
        let laws = vec![0, 1, 2];

        let bubble = ComputeBubble::new(seed.clone(), laws.clone());

        assert_eq!(bubble.seed, seed, "种子应被正确保存");
        assert_eq!(bubble.laws, laws, "法则索引应被正确保存");
    }

    #[test]
    fn test_compute_bubble_new_empty() {
        let bubble = ComputeBubble::new(vec![], vec![]);

        assert!(bubble.seed.is_empty(), "空种子应该被接受");
        assert!(bubble.laws.is_empty(), "空法则列表应该被接受");
    }

    #[tokio::test]
    async fn test_compute_bubble_evolve_convergence() {
        let seed = vec![42; 100];
        let laws = vec![0, 1];

        let bubble = ComputeBubble::new(seed.clone(), laws);
        let result = bubble.evolve().await;

        assert!(result.is_ok(), "演化应该成功完成");
        let evolved_seed = result.unwrap();

        // 当前实现返回原始种子（占位行为）
        assert_eq!(evolved_seed, seed, "演化结果应与种子一致（占位实现）");
    }

    #[tokio::test]
    async fn test_compute_bubble_seed_preservation() {
        let original_seed = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        let bubble = ComputeBubble::new(original_seed.clone(), vec![]);

        let result = bubble.evolve().await.unwrap();

        // 验证种子数据在演化过程中被保留
        assert_eq!(result.len(), original_seed.len(), "演化后长度应保持一致");
        assert_eq!(result, original_seed, "演化后内容应保持一致（占位实现）");
    }
}
