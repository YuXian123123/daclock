//! 信息素一致性控制器
//!
//! 使用信息素系统保证视频帧间一致性

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::thinking::pheromone::{Pheromone, PheromoneType};

/// 一致性信息素类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ConsistencyPheromoneType {
    /// 帧间连贯性
    FrameCoherence,
    /// 运动一致性
    MotionConsistency,
    /// 颜色稳定性
    ColorStability,
    /// 结构保持
    StructurePreservation,
}

/// 一致性控制器配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsistencyConfig {
    /// 一致性阈值
    pub consistency_threshold: f32,
    /// 信息素衰减率
    pub pheromone_decay: f32,
    /// 信息素初始浓度
    pub initial_concentration: f32,
    /// 帧间信息素传递强度
    pub transfer_strength: f32,
    /// 最大信息素历史
    pub max_history: usize,
}

impl Default for ConsistencyConfig {
    fn default() -> Self {
        Self {
            consistency_threshold: 0.85,
            pheromone_decay: 0.1,
            initial_concentration: 0.5,
            transfer_strength: 0.7,
            max_history: 16,
        }
    }
}

/// 信息素一致性控制器
pub struct PheromoneConsistencyController {
    config: ConsistencyConfig,
    /// 帧间信息素历史
    frame_pheromones: Vec<HashMap<ConsistencyPheromoneType, Pheromone>>,
    /// 当前帧索引
    current_frame: usize,
    /// 一致性分数历史
    consistency_history: Vec<f32>,
}

impl PheromoneConsistencyController {
    /// 创建新的一致性控制器
    pub fn new(config: ConsistencyConfig) -> Self {
        Self {
            config,
            frame_pheromones: Vec::new(),
            current_frame: 0,
            consistency_history: Vec::new(),
        }
    }

    /// 生成带一致性的帧
    ///
    /// # 参数
    /// - `base_frame`: 基础生成的帧
    /// - `prev_frame`: 前一帧（如果有）
    /// - `latent`: 潜表示
    ///
    /// # 返回
    /// - 一致性调整后的帧
    /// - 一致性分数
    pub fn generate_consistent_frame(
        &mut self,
        base_frame: &[f32],  // 简化表示
        prev_frame: Option<&[f32]>,
        latent: &[f32],
    ) -> (Vec<f32>, f32) {
        match prev_frame {
            Some(prev) => {
                // 计算与前一帧的差异
                let diff = self.calculate_frame_difference(base_frame, prev);

                // 获取信息素引导
                let pheromone_guidance = self.get_pheromone_guidance();

                // 计算一致性权重
                let consistency_weight = self.calculate_consistency_weight(&diff, &pheromone_guidance);

                // 混合生成
                let consistent_frame = self.blend_frames(prev, base_frame, consistency_weight);

                // 计算最终一致性分数
                let final_consistency = self.calculate_final_consistency(&consistent_frame, prev);

                // 释放新的信息素
                self.release_pheromones(final_consistency);

                // 更新历史
                self.consistency_history.push(final_consistency);
                self.current_frame += 1;

                (consistent_frame, final_consistency)
            }
            None => {
                // 第一帧，直接返回
                let consistency = 1.0;
                self.consistency_history.push(consistency);
                self.current_frame += 1;
                (base_frame.to_vec(), consistency)
            }
        }
    }

    /// 计算帧间差异
    fn calculate_frame_difference(&self, frame1: &[f32], frame2: &[f32]) -> Vec<f32> {
        frame1.iter()
            .zip(frame2.iter())
            .map(|(a, b)| (a - b).abs())
            .collect()
    }

    /// 获取信息素引导
    fn get_pheromone_guidance(&self) -> HashMap<ConsistencyPheromoneType, f32> {
        let mut guidance = HashMap::new();

        // 从历史信息素计算引导
        for (pheromone_type, concentration) in self.get_average_pheromones() {
            guidance.insert(pheromone_type, concentration);
        }

        guidance
    }

    /// 获取平均信息素浓度
    fn get_average_pheromones(&self) -> Vec<(ConsistencyPheromoneType, f32)> {
        let mut averages = HashMap::new();

        for frame_pheromones in &self.frame_pheromones {
            for (pheromone_type, pheromone) in frame_pheromones {
                let entry = averages.entry(*pheromone_type).or_insert(0.0);
                *entry += pheromone.concentration;
            }
        }

        let count = self.frame_pheromones.len().max(1);
        averages.into_iter()
            .map(|(t, c)| (t, c / count as f32))
            .collect()
    }

    /// 计算一致性权重
    fn calculate_consistency_weight(
        &self,
        diff: &[f32],
        guidance: &HashMap<ConsistencyPheromoneType, f32>,
    ) -> f32 {
        // 差异范数
        let diff_norm: f32 = diff.iter().sum::<f32>() / diff.len() as f32;

        // 信息素强度
        let pheromone_strength = guidance.values().sum::<f32>() / guidance.len().max(1) as f32;

        // 计算权重（差异小 + 信息素强 = 高权重）
        let weight = 1.0 / (1.0 + (-pheromone_strength + diff_norm * 10.0).exp());

        // 限制范围
        weight.clamp(self.config.consistency_threshold, 0.95)
    }

    /// 混合帧
    fn blend_frames(&self, prev: &[f32], current: &[f32], weight: f32) -> Vec<f32> {
        prev.iter()
            .zip(current.iter())
            .map(|(p, c)| p * weight + c * (1.0 - weight))
            .collect()
    }

    /// 计算最终一致性
    fn calculate_final_consistency(&self, frame: &[f32], prev: &[f32]) -> f32 {
        // 简化版SSIM计算
        let mse: f32 = frame.iter()
            .zip(prev.iter())
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f32>() / frame.len() as f32;

        let psnr = 10.0 * (1.0 / mse).log10();
        let normalized = (psnr / 50.0).min(1.0).max(0.0);

        normalized
    }

    /// 释放信息素
    fn release_pheromones(&mut self, consistency: f32) {
        let mut pheromones = HashMap::new();

        // 根据一致性释放不同类型的信息素
        pheromones.insert(
            ConsistencyPheromoneType::FrameCoherence,
            Pheromone::new(
                PheromoneType::Success,
                consistency,
                "frame_coherence",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs_f64(),
                1.0,
            ),
        );

        pheromones.insert(
            ConsistencyPheromoneType::ColorStability,
            Pheromone::new(
                PheromoneType::Success,
                consistency * 0.9,
                "color_stability",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs_f64(),
                1.5,
            ),
        );

        // 添加到历史
        self.frame_pheromones.push(pheromones);

        // 限制历史长度
        if self.frame_pheromones.len() > self.config.max_history {
            self.frame_pheromones.remove(0);
        }

        // 应用衰减
        self.apply_pheromone_decay();
    }

    /// 应用信息素衰减
    fn apply_pheromone_decay(&mut self) {
        for frame_pheromones in &mut self.frame_pheromones {
            for pheromone in frame_pheromones.values_mut() {
                pheromone.concentration *= 1.0 - self.config.pheromone_decay;
            }
        }
    }

    /// 获取一致性历史
    pub fn get_consistency_history(&self) -> &[f32] {
        &self.consistency_history
    }

    /// 获取平均一致性
    pub fn get_average_consistency(&self) -> f32 {
        if self.consistency_history.is_empty() {
            return 0.0;
        }
        self.consistency_history.iter().sum::<f32>() / self.consistency_history.len() as f32
    }

    /// 重置控制器
    pub fn reset(&mut self) {
        self.frame_pheromones.clear();
        self.consistency_history.clear();
        self.current_frame = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_consistency_controller() {
        let mut controller = PheromoneConsistencyController::new(ConsistencyConfig::default());

        // 测试第一帧
        let frame1 = vec![0.5; 100];
        let (result1, consistency1) = controller.generate_consistent_frame(&frame1, None, &[]);
        assert_eq!(consistency1, 1.0);

        // 测试第二帧
        let frame2 = vec![0.6; 100];
        let (result2, consistency2) = controller.generate_consistent_frame(&frame2, Some(&frame1), &[]);
        assert!(consistency2 > 0.5);
    }
}
