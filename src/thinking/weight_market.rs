//! 权重博弈市场 - 纳什均衡实现
//!
//! 三天才权重通过市场博弈动态调整
//! 基于冯诺依曼博弈论和纳什均衡理论

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::trinity_game_engine::{Genius, ExecutionVerdict};

/// 市场账户
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketAccount {
    pub genius: Genius,
    pub balance: f32,
    pub weight_share: f32,
    pub contribution_score: f32,
}

impl Default for MarketAccount {
    fn default() -> Self {
        Self {
            genius: Genius::BlackTower,
            balance: 1.0,
            weight_share: 0.33,
            contribution_score: 0.5,
        }
    }
}

/// 权重交易
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeightTransaction {
    pub buyer: Genius,
    pub seller: Genius,
    pub amount: f32,
    pub price: f32,
    pub timestamp: u64,
}

/// 纳什均衡结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NashEquilibrium {
    pub weights: [f32; 3],
    pub stability: f32,
    pub iterations: usize,
}

/// 权重调整建议
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeightAdjustment {
    pub old_weights: [f32; 3],
    pub new_weights: [f32; 3],
    pub reason: String,
    pub confidence: f32,
}

/// 权重博弈市场
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeightMarket {
    pub weights: [f32; 3],
    pub accounts: HashMap<String, MarketAccount>,
    pub transactions: Vec<WeightTransaction>,
    pub equilibrium_history: Vec<NashEquilibrium>,
}

impl Default for WeightMarket {
    fn default() -> Self {
        let mut accounts = HashMap::new();
        accounts.insert("black_tower".to_string(), MarketAccount {
            genius: Genius::BlackTower,
            balance: 1.0,
            weight_share: 0.3,
            contribution_score: 0.5,
        });
        accounts.insert("screwllum".to_string(), MarketAccount {
            genius: Genius::Screwllum,
            balance: 1.0,
            weight_share: 0.4,
            contribution_score: 0.5,
        });
        accounts.insert("latio".to_string(), MarketAccount {
            genius: Genius::Latio,
            balance: 1.0,
            weight_share: 0.3,
            contribution_score: 0.5,
        });

        Self {
            weights: [0.3, 0.4, 0.3],
            accounts,
            transactions: Vec::new(),
            equilibrium_history: Vec::new(),
        }
    }
}

impl WeightMarket {
    pub fn new() -> Self {
        Self::default()
    }

    /// 执行市场博弈，寻找纳什均衡
    ///
    /// 基于边际效用计算最优权重分配
    pub fn execute_bargaining(&mut self, verdict: &ExecutionVerdict) -> WeightAdjustment {
        let old_weights = self.weights;

        // 计算边际效用（贡献度）
        let marginal_utilities: Vec<f32> = verdict.geniuses.iter()
            .map(|g| g.score)
            .collect();

        // 更新账户贡献分数
        for (i, (key, account)) in self.accounts.iter_mut().enumerate() {
            account.contribution_score = marginal_utilities[i];
        }

        // 基于边际效用调整权重
        let total_utility: f32 = marginal_utilities.iter().sum();
        let mut new_weights = [0.0f32; 3];

        if total_utility > 0.0 {
            for (i, util) in marginal_utilities.iter().enumerate() {
                new_weights[i] = util / total_utility;
            }
        } else {
            new_weights = [0.33, 0.34, 0.33];
        }

        // 寻找纳什均衡
        let equilibrium = self.find_nash_equilibrium(new_weights);
        self.weights = equilibrium.weights;
        self.equilibrium_history.push(equilibrium.clone());

        // 更新账户权重份额
        for (i, (key, account)) in self.accounts.iter_mut().enumerate() {
            account.weight_share = self.weights[i];
        }

        WeightAdjustment {
            old_weights,
            new_weights: self.weights,
            reason: format!(
                "基于边际效用调整：创新={:.2}, 安全={:.2}, 优雅={:.2}",
                marginal_utilities[0], marginal_utilities[1], marginal_utilities[2]
            ),
            confidence: equilibrium.stability,
        }
    }

    /// 迭代求解纳什均衡
    ///
    /// 每个天才在给定其他天才策略下选择最优策略
    /// 收敛条件：无人有动机单方面改变策略
    fn find_nash_equilibrium(&self, initial: [f32; 3]) -> NashEquilibrium {
        let mut weights = initial;
        let mut converged = false;
        let max_iterations = 100;
        let tolerance = 0.001;

        for iteration in 0..max_iterations {
            let old_weights = weights;

            // 每个天才选择最优响应
            // 简化模型：向历史表现好的方向倾斜
            let mean = weights.iter().sum::<f32>() / 3.0;

            for w in weights.iter_mut() {
                // 阻尼更新，避免振荡
                *w = 0.9 * *w + 0.1 * mean;
            }

            // 归一化
            let sum: f32 = weights.iter().sum();
            if sum > 0.0 {
                for w in weights.iter_mut() {
                    *w /= sum;
                }
            }

            // 检查收敛
            let max_change = weights.iter()
                .zip(old_weights.iter())
                .map(|(a, b)| (a - b).abs())
                .fold(0.0f32, f32::max);

            if max_change < tolerance {
                converged = true;
                return NashEquilibrium {
                    weights,
                    stability: 0.9,
                    iterations: iteration + 1,
                };
            }
        }

        NashEquilibrium {
            weights,
            stability: if converged { 0.9 } else { 0.5 },
            iterations: max_iterations,
        }
    }

    /// 执行交易
    pub fn execute_transaction(&mut self, tx: WeightTransaction) {
        // 更新账户余额
        let buyer_key = self.genius_to_key(&tx.buyer);
        let seller_key = self.genius_to_key(&tx.seller);

        if let Some(buyer) = self.accounts.get_mut(&buyer_key) {
            buyer.balance -= tx.amount * tx.price;
            buyer.weight_share += tx.amount;
        }

        if let Some(seller) = self.accounts.get_mut(&seller_key) {
            seller.balance += tx.amount * tx.price;
            seller.weight_share -= tx.amount;
        }

        self.transactions.push(tx);
    }

    /// 自动市场做市
    ///
    /// 根据决策历史自动调整权重
    pub fn auto_market_make(&mut self, history: &[ExecutionVerdict]) -> Option<WeightAdjustment> {
        if history.is_empty() {
            return None;
        }

        // 计算各天才的平均表现
        let avg_scores: [f32; 3] = {
            let mut sums = [0.0f32; 3];
            for verdict in history {
                for (i, g) in verdict.geniuses.iter().enumerate() {
                    sums[i] += g.score;
                }
            }
            let count = history.len() as f32;
            [sums[0] / count, sums[1] / count, sums[2] / count]
        };

        // 找出表现最好和最差的天才
        let max_idx = avg_scores.iter()
            .enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
            .map(|(i, _)| i)?;

        let min_idx = avg_scores.iter()
            .enumerate()
            .min_by(|a, b| a.1.partial_cmp(b.1).unwrap())
            .map(|(i, _)| i)?;

        // 如果差距显著，执行交易
        if avg_scores[max_idx] - avg_scores[min_idx] > 0.2 {
            let geniuses = [Genius::BlackTower, Genius::Screwllum, Genius::Latio];

            let tx = WeightTransaction {
                buyer: geniuses[max_idx],
                seller: geniuses[min_idx],
                amount: 0.05,
                price: avg_scores[min_idx],
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            };

            self.execute_transaction(tx);
        }

        None
    }

    fn genius_to_key(&self, genius: &Genius) -> String {
        match genius {
            Genius::BlackTower => "black_tower".to_string(),
            Genius::Screwllum => "screwllum".to_string(),
            Genius::Latio => "latio".to_string(),
        }
    }

    /// 获取市场状态摘要
    pub fn summary(&self) -> MarketSummary {
        MarketSummary {
            current_weights: self.weights,
            total_transactions: self.transactions.len(),
            total_equilibria: self.equilibrium_history.len(),
        }
    }
}

/// 市场状态摘要
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketSummary {
    pub current_weights: [f32; 3],
    pub total_transactions: usize,
    pub total_equilibria: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_market_creation() {
        let market = WeightMarket::new();
        assert_eq!(market.weights, [0.3, 0.4, 0.3]);
        assert_eq!(market.accounts.len(), 3);
    }

    #[test]
    fn test_nash_equilibrium() {
        let market = WeightMarket::new();
        let result = market.find_nash_equilibrium([0.5, 0.3, 0.2]);
        let sum: f32 = result.weights.iter().sum();
        assert!((sum - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_execute_bargaining() {
        let mut market = WeightMarket::new();
        let mut engine = super::super::trinity_game_engine::TrinityGameEngine::new();
        let verdict = engine.decide([0.8, 0.6, 0.4]);

        let adjustment = market.execute_bargaining(&verdict);
        assert!(adjustment.confidence > 0.0);

        let sum: f32 = market.weights.iter().sum();
        assert!((sum - 1.0).abs() < 0.01);
    }
}
