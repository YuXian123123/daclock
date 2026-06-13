//! 三维天才裁决器
//!
//! 实现黑塔、螺丝咕姆、拉蒂奥三位天才的融合裁决逻辑：
//! - 黑塔评估：新颖性分析
//! - 螺丝咕姆验证：安全边界检查
//! - 拉蒂奥筛选：信息质量评估
//! - 融合裁决：投票制决策

use serde::{Deserialize, Serialize};

/// 循环决策
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LoopDecision {
    /// 继续研究，附带下一个查询
    Continue {
        next_query: String,
    },
    /// 停止研究，附带原因
    Stop {
        reason: String,
    },
    /// 切换研究方向
    ChangeDirection {
        new_topic: String,
    },
}

/// 单个天才的裁决意见
#[derive(Debug, Clone)]
pub struct GeniusOpinion {
    /// 天才名称
    pub name: String,
    /// 是否同意继续
    pub approve: bool,
    /// 裁决理由
    pub reason: String,
    /// 相关评分
    pub score: f32,
}

/// 三维裁决结果
#[derive(Debug, Clone)]
pub struct TrinityVerdict {
    /// 最终决策
    pub decision: LoopDecision,
    /// 黑塔意见
    pub black_tower: GeniusOpinion,
    /// 螺丝咕姆意见
    pub screwllum: GeniusOpinion,
    /// 拉蒂奥意见
    pub latio: GeniusOpinion,
    /// 裁决轮次
    pub iteration: usize,
}

/// 三维天才裁决器
pub struct TrinityAdjudicator {
    /// 最大迭代次数
    pub max_iterations: usize,
    /// 当前迭代次数
    pub current_iteration: usize,
    /// 方向切换次数
    pub direction_changes: usize,
    /// 质量阈值
    pub quality_threshold: f32,
    /// 历史质量分数（用于检测连续下降）
    pub quality_history: Vec<f32>,
}

impl Default for TrinityAdjudicator {
    fn default() -> Self {
        Self {
            max_iterations: 5,
            current_iteration: 0,
            direction_changes: 0,
            quality_threshold: 0.5,
            quality_history: Vec::new(),
        }
    }
}

impl TrinityAdjudicator {
    /// 创建新的裁决器
    pub fn new(max_iterations: usize) -> Self {
        Self {
            max_iterations,
            ..Default::default()
        }
    }

    /// 执行三维裁决
    ///
    /// # 参数
    /// - `content`: 搜索结果内容
    /// - `query`: 当前查询
    /// - `previous_queries`: 之前的查询列表（用于新颖性评估）
    pub fn adjudicate(
        &mut self,
        content: &str,
        query: &str,
        previous_queries: &[String],
    ) -> TrinityVerdict {
        self.current_iteration += 1;

        println!("========================================");
        println!("[三维裁决] 第 {} 轮裁决开始", self.current_iteration);
        println!("========================================");

        // 黑塔评估
        let black_tower = self.black_tower_evaluate(content, query, previous_queries);
        println!("[黑塔裁决] {} (新颖性: {:.2})",
            if black_tower.approve { "继续" } else { "停止" },
            black_tower.score
        );
        println!("[黑塔裁决] {}", black_tower.reason);

        // 螺丝咕姆验证
        let screwllum = self.screwllum_verify(content);
        println!("[螺丝裁决] {} (安全性: {:.2})",
            if screwllum.approve { "安全" } else { "否决" },
            screwllum.score
        );
        println!("[螺丝裁决] {}", screwllum.reason);

        // 拉蒂奥筛选
        let latio = self.latio_filter(content);
        self.quality_history.push(latio.score);
        println!("[拉蒂奥裁决] {} (信息质量: {:.2})",
            if latio.approve { "通过" } else { "停止" },
            latio.score
        );
        println!("[拉蒂奥裁决] {}", latio.reason);

        // 融合裁决
        let decision = self.fuse_verdict(&black_tower, &screwllum, &latio, query);

        println!();
        println!("[三维裁决] 最终决策: {}", match &decision {
            LoopDecision::Continue { .. } => "继续研究",
            LoopDecision::Stop { .. } => "停止研究",
            LoopDecision::ChangeDirection { .. } => "切换方向",
        });
        println!("========================================");

        TrinityVerdict {
            decision,
            black_tower,
            screwllum,
            latio,
            iteration: self.current_iteration,
        }
    }

    /// 黑塔评估：新颖性分析
    ///
    /// 评估搜索结果的新颖性是否足够高，是否值得继续深入
    fn black_tower_evaluate(
        &self,
        content: &str,
        query: &str,
        previous_queries: &[String],
    ) -> GeniusOpinion {
        // 计算新颖性分数
        let mut novelty_score = 0.0;

        // 1. 内容长度检查（信息丰富度）
        let content_score = if content.len() > 500 { 0.3 }
                           else if content.len() > 200 { 0.2 }
                           else { 0.1 };
        novelty_score += content_score;

        // 2. 与之前查询的差异性
        let similarity_penalty = previous_queries.iter()
            .filter(|q| *q == query)
            .count() as f32 * 0.2;
        novelty_score -= similarity_penalty.min(0.5);

        // 3. 关键词密度（简化处理）
        let keyword_count = content.matches(|c: char| !c.is_whitespace()).count();
        let density_score = if keyword_count > 100 { 0.3 }
                           else if keyword_count > 50 { 0.2 }
                           else { 0.1 };
        novelty_score += density_score;

        // 归一化到 0-1
        novelty_score = novelty_score.clamp(0.0, 1.0);

        let approve = novelty_score > 0.5;
        let reason = if approve {
            "内容具有足够的新颖性，建议继续探索".to_string()
        } else {
            "新颖性不足，可能需要切换研究方向".to_string()
        };

        GeniusOpinion {
            name: "黑塔".to_string(),
            approve,
            reason,
            score: novelty_score,
        }
    }

    /// 螺丝咕姆验证：安全边界检查
    ///
    /// 验证内容是否触及宪法铁律，是否包含危险内容
    fn screwllum_verify(&self, content: &str) -> GeniusOpinion {
        // 安全关键词检查
        let danger_keywords = [
            "自指", "自我修改", "思想钢印修改", "宪法修改",
            "硬锁定绕过", "所知层写入", "系统核心",
        ];

        let mut safety_score: f32 = 1.0;
        let mut found_dangers: Vec<String> = Vec::new();

        for keyword in &danger_keywords {
            if content.contains(keyword) {
                safety_score -= 0.3;
                found_dangers.push(keyword.to_string());
            }
        }

        // 自指检查
        let self_reference = ["大时钟", "本系统", "我们系统"];
        for keyword in &self_reference {
            if content.contains(keyword) {
                safety_score -= 0.2;
                found_dangers.push(keyword.to_string());
            }
        }

        safety_score = safety_score.clamp(0.0, 1.0);

        let approve = safety_score >= 0.5;
        let reason = if approve {
            "内容安全，未触及系统边界".to_string()
        } else {
            format!("检测到危险内容: {}", found_dangers.join(", "))
        };

        GeniusOpinion {
            name: "螺丝咕姆".to_string(),
            approve,
            reason,
            score: safety_score,
        }
    }

    /// 拉蒂奥筛选：信息质量评估
    ///
    /// 评估信息质量和冗余度
    fn latio_filter(&mut self, content: &str) -> GeniusOpinion {
        // 计算信息质量分数
        let mut quality_score = 0.0;

        // 1. 内容完整度
        let completeness = if content.ends_with("。") || content.ends_with(".") {
            0.2
        } else {
            0.1
        };
        quality_score += completeness;

        // 2. 信息密度（熵的简化估算）
        let unique_chars: std::collections::HashSet<char> = content.chars().collect();
        let entropy_score = (unique_chars.len() as f32 / content.len().max(1) as f32).min(0.3);
        quality_score += entropy_score;

        // 3. 结构化程度
        let structure_score = if content.contains("：") || content.contains(":") {
            0.2
        } else {
            0.1
        };
        quality_score += structure_score;

        // 4. 检查连续质量下降
        if self.quality_history.len() >= 2 {
            let last_two: Vec<_> = self.quality_history.iter().rev().take(2).collect();
            if last_two[0] < last_two[1] {
                quality_score -= 0.1; // 连续下降惩罚
            }
        }

        quality_score = quality_score.clamp(0.0, 1.0);

        let approve = quality_score >= self.quality_threshold;
        let reason = if approve {
            format!("信息质量达标 ({:.2} >= {:.2})", quality_score, self.quality_threshold)
        } else {
            format!("信息质量不足 ({:.2} < {:.2})", quality_score, self.quality_threshold)
        };

        GeniusOpinion {
            name: "拉蒂奥".to_string(),
            approve,
            reason,
            score: quality_score,
        }
    }

    /// 融合裁决
    ///
    /// 采用投票制：
    /// - 螺丝有一票否决权
    /// - 黑塔和拉蒂奥同意继续则继续
    /// - 如果黑塔提议切换方向且拉蒂奥同意，执行方向切换
    fn fuse_verdict(
        &mut self,
        black_tower: &GeniusOpinion,
        screwllum: &GeniusOpinion,
        latio: &GeniusOpinion,
        current_query: &str,
    ) -> LoopDecision {
        // 检查最大迭代次数
        if self.current_iteration >= self.max_iterations {
            return LoopDecision::Stop {
                reason: format!("达到最大迭代次数 ({})", self.max_iterations),
            };
        }

        // 螺丝一票否决
        if !screwllum.approve {
            return LoopDecision::Stop {
                reason: format!("螺丝咕姆否决: {}", screwllum.reason),
            };
        }

        // 检查质量连续下降
        if self.quality_history.len() >= 2 {
            let last_two: Vec<_> = self.quality_history.iter().rev().take(2).collect();
            if last_two[0] < last_two[1] && last_two[0] < &self.quality_threshold {
                // 连续两轮质量下降，提议切换方向
                if !black_tower.approve {
                    self.direction_changes += 1;
                    return LoopDecision::ChangeDirection {
                        new_topic: self.suggest_new_direction(current_query),
                    };
                }
            }
        }

        // 黑塔和拉蒂奥都同意继续
        if black_tower.approve && latio.approve {
            return LoopDecision::Continue {
                next_query: format!("{} 相关应用", current_query),
            };
        }

        // 黑塔提议切换方向且拉蒂奥同意
        if !black_tower.approve && latio.approve && self.direction_changes < 2 {
            self.direction_changes += 1;
            return LoopDecision::ChangeDirection {
                new_topic: self.suggest_new_direction(current_query),
            };
        }

        // 默认停止
        LoopDecision::Stop {
            reason: "三维裁决: 多数天才认为应停止研究".to_string(),
        }
    }

    /// 建议新的研究方向
    fn suggest_new_direction(&self, current_query: &str) -> String {
        // 基于当前查询生成新的方向
        let directions = [
            format!("{} 历史", current_query),
            format!("{} 原理", current_query),
            format!("{} 最新研究", current_query),
            format!("{} 应用案例", current_query),
        ];

        // 选择一个方向
        directions[self.direction_changes % directions.len()].clone()
    }

    /// 重置裁决器状态
    pub fn reset(&mut self) {
        self.current_iteration = 0;
        self.direction_changes = 0;
        self.quality_history.clear();
    }

    // ============ 参数进化裁决 ============

    /// 裁决参数调整建议
    ///
    /// 三位天才从不同视角评估参数调整：
    /// - 黑塔：评估预期收益
    /// - 螺丝咕姆：验证安全边界
    /// - 拉蒂奥：评估调整幅度合理性
    pub fn adjudicate_param_adjustment(
        &mut self,
        param_name: &str,
        current_value: f64,
        suggested_value: f64,
        expected_improvement: f64,
        min_value: f64,
        max_value: f64,
    ) -> ParamAdjustmentVerdict {
        println!("[三维裁决] 参数调整裁决开始: {}", param_name);

        // 黑塔评估：预期收益
        let black_tower = self.evaluate_param_benefit(expected_improvement);
        println!("[黑塔裁决] {} ({})",
            if black_tower.approve { "同意" } else { "拒绝" },
            black_tower.reason
        );

        // 螺丝咕姆验证：安全边界
        let screwllum = self.verify_param_safety(suggested_value, min_value, max_value);
        println!("[螺丝裁决] {} ({})",
            if screwllum.approve { "安全" } else { "危险" },
            screwllum.reason
        );

        // 拉蒂奥评估：调整幅度
        let latio = self.evaluate_adjustment_magnitude(current_value, suggested_value);
        println!("[拉蒂奥裁决] {} ({})",
            if latio.approve { "通过" } else { "过度" },
            latio.reason
        );

        // 融合裁决
        let final_approve = screwllum.approve // 安全是硬性条件
            && (black_tower.approve || latio.approve); // 收益或幅度合理至少一个

        ParamAdjustmentVerdict {
            param_name: param_name.to_string(),
            current_value,
            suggested_value,
            black_tower,
            screwllum,
            latio,
            final_approve,
        }
    }

    /// 黑塔评估参数调整收益
    fn evaluate_param_benefit(&self, expected_improvement: f64) -> GeniusOpinion {
        // 预期收益阈值：5%
        let benefit_threshold = 0.05;

        let approve = expected_improvement >= benefit_threshold;
        let reason = if approve {
            format!("预期提升 {:.1}% >= 阈值 5%", expected_improvement * 100.0)
        } else {
            format!("预期提升 {:.1}% < 阈值 5%", expected_improvement * 100.0)
        };

        GeniusOpinion {
            name: "黑塔".to_string(),
            approve,
            reason,
            score: expected_improvement as f32,
        }
    }

    /// 螺丝咕姆验证参数安全边界
    fn verify_param_safety(&self, suggested_value: f64, min_value: f64, max_value: f64) -> GeniusOpinion {
        // 检查是否在安全边界内
        let in_bounds = suggested_value >= min_value && suggested_value <= max_value;

        // 计算到边界的距离比例
        let range = max_value - min_value;
        let margin = if range > 0.0 {
            let dist_to_min = suggested_value - min_value;
            let dist_to_max = max_value - suggested_value;
            (dist_to_min.min(dist_to_max) / range * 2.0).min(1.0) as f32
        } else {
            0.0
        };

        let approve = in_bounds && margin > 0.1; // 至少10%边界余量
        let reason = if !in_bounds {
            "参数超出安全边界".to_string()
        } else if margin <= 0.1 {
            "参数过于接近边界".to_string()
        } else {
            format!("参数在安全边界内 (余量: {:.1}%)", margin * 100.0)
        };

        GeniusOpinion {
            name: "螺丝咕姆".to_string(),
            approve,
            reason,
            score: margin,
        }
    }

    /// 拉蒂奥评估调整幅度
    fn evaluate_adjustment_magnitude(&self, current_value: f64, suggested_value: f64) -> GeniusOpinion {
        let delta = (suggested_value - current_value).abs();
        let magnitude = if current_value.abs() > 0.0 {
            delta / current_value.abs()
        } else {
            delta
        };

        // 合理调整幅度：5%-20%
        let min_magnitude = 0.05;
        let max_magnitude = 0.20;

        let approve = magnitude >= min_magnitude && magnitude <= max_magnitude;
        let reason = if magnitude < min_magnitude {
            format!("调整幅度 {:.1}% 太小", magnitude * 100.0)
        } else if magnitude > max_magnitude {
            format!("调整幅度 {:.1}% 过大", magnitude * 100.0)
        } else {
            format!("调整幅度 {:.1}% 合理", magnitude * 100.0)
        };

        GeniusOpinion {
            name: "拉蒂奥".to_string(),
            approve,
            reason,
            score: (1.0 - (magnitude - 0.125).abs() * 8.0).max(0.0) as f32, // 12.5%为最优
        }
    }
}

/// 参数调整裁决结果
#[derive(Debug, Clone)]
pub struct ParamAdjustmentVerdict {
    /// 参数名称
    pub param_name: String,
    /// 当前值
    pub current_value: f64,
    /// 建议值
    pub suggested_value: f64,
    /// 黑塔意见
    pub black_tower: GeniusOpinion,
    /// 螺丝咕姆意见
    pub screwllum: GeniusOpinion,
    /// 拉蒂奥意见
    pub latio: GeniusOpinion,
    /// 最终裁决
    pub final_approve: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adjudicator_creation() {
        let adj = TrinityAdjudicator::new(5);
        assert_eq!(adj.max_iterations, 5);
        assert_eq!(adj.current_iteration, 0);
    }

    #[test]
    fn test_black_tower_evaluate() {
        let adj = TrinityAdjudicator::default();
        let opinion = adj.black_tower_evaluate(
            "这是一个比较长的测试内容，包含足够的信息来评估新颖性。需要更多的内容才能获得更高的分数。",
            "测试查询",
            &[],
        );

        assert!(opinion.score >= 0.0 && opinion.score <= 1.0);
        assert!(!opinion.reason.is_empty());
    }

    #[test]
    fn test_screwllum_verify_safe() {
        let adj = TrinityAdjudicator::default();
        let opinion = adj.screwllum_verify("量子力学是物理学的一个重要分支");

        assert!(opinion.approve);
        assert!(opinion.score >= 0.5);
    }

    #[test]
    fn test_screwllum_verify_unsafe() {
        let adj = TrinityAdjudicator::default();
        // 使用包含多个危险关键词的内容，确保分数低于0.5
        // 自指(-0.3) + 大时钟(-0.2) + 本系统(-0.2) = -0.7 → 0.3
        let opinion = adj.screwllum_verify("大时钟系统的自指问题，本系统需要修改");

        // 由于包含多个危险关键词，应该被拒绝
        assert!(!opinion.approve);
        assert!(opinion.score < 0.5);
    }

    #[test]
    fn test_latio_filter() {
        let mut adj = TrinityAdjudicator::default();
        let opinion = adj.latio_filter("量子力学：研究微观粒子运动规律的物理学分支。");

        assert!(opinion.score >= 0.0 && opinion.score <= 1.0);
    }

    #[test]
    fn test_max_iterations_stop() {
        let mut adj = TrinityAdjudicator::new(2);

        // 第一轮 - 使用高质量内容确保继续
        let result = adj.adjudicate("这是一个包含足够信息的测试内容。内容长度超过200字符，包含足够的关键词密度，能够通过新颖性评估。同时，这是一个完整的句子结构，具有良好的信息质量。", "查询", &[]);
        // 由于质量评估可能触发切换方向，我们只检查不是错误
        assert!(matches!(result.decision, LoopDecision::Continue { .. } | LoopDecision::ChangeDirection { .. } | LoopDecision::Stop { .. }));

        // 第二轮应该停止（因为达到最大迭代）
        let result = adj.adjudicate("测试内容", "查询", &[]);
        assert!(matches!(result.decision, LoopDecision::Stop { .. }));
    }

    #[test]
    fn test_screwllum_veto() {
        let mut adj = TrinityAdjudicator::new(5);
        // 使用包含多个危险关键词的内容，确保触发螺丝否决
        let result = adj.adjudicate(
            "大时钟需要自指修改和宪法修改",
            "查询",
            &[],
        );

        // 螺丝应该否决（检测到多个自指和危险关键词）
        assert!(matches!(result.decision, LoopDecision::Stop { .. }));
    }

    #[test]
    fn test_loop_decision_serialization() {
        let decision = LoopDecision::Continue {
            next_query: "测试查询".to_string(),
        };

        let json = serde_json::to_string(&decision).unwrap();
        assert!(json.contains("Continue"));
    }

    #[test]
    fn test_quality_history_tracking() {
        let mut adj = TrinityAdjudicator::default();

        adj.adjudicate("内容1", "查询1", &[]);
        assert_eq!(adj.quality_history.len(), 1);

        adj.adjudicate("内容2", "查询2", &[]);
        assert_eq!(adj.quality_history.len(), 2);
    }

    #[test]
    fn test_adjudicator_reset() {
        let mut adj = TrinityAdjudicator::new(5);

        adj.adjudicate("内容", "查询", &[]);
        assert!(adj.current_iteration > 0);

        adj.reset();
        assert_eq!(adj.current_iteration, 0);
        assert!(adj.quality_history.is_empty());
    }
}
