//! 变换规则模块
//!
//! 定义用于网格变换的规则类型。

use super::Grid;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 逐点算术运算类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArithmeticOp {
    /// 异或运算
    Xor,
    /// 与运算
    And,
    /// 或运算
    Or,
}

impl ArithmeticOp {
    /// 获取运算名称
    pub fn name(&self) -> &'static str {
        match self {
            Self::Xor => "XOR",
            Self::And => "AND",
            Self::Or => "OR",
        }
    }

    /// 执行运算
    pub fn apply(&self, a: u8, b: u8) -> u8 {
        match self {
            Self::Xor => a ^ b,
            Self::And => a & b,
            Self::Or => a | b,
        }
    }
}

/// 复制方向
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReplicateDirection {
    /// 水平复制
    Horizontal,
    /// 垂直复制
    Vertical,
    /// 水平和垂直都复制
    Both,
}

impl ReplicateDirection {
    /// 获取方向名称
    pub fn name(&self) -> &'static str {
        match self {
            Self::Horizontal => "水平",
            Self::Vertical => "垂直",
            Self::Both => "双向",
        }
    }
}

/// 连通性类型（四连通或八连通）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Connectivity {
    /// 四连通（上下左右）
    FourWay,
    /// 八连通（包括对角线）
    EightWay,
}

impl Connectivity {
    /// 获取名称
    pub fn name(&self) -> &'static str {
        match self {
            Self::FourWay => "四连通",
            Self::EightWay => "八连通",
        }
    }
}

/// 连通区域操作类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegionOperation {
    /// 用原始颜色填充整个区域
    FillRegion,
    /// 用指定颜色填充区域
    FillWithColor(u8),
    /// 仅保留最大区域
    KeepLargest,
    /// 仅保留最小区域
    KeepSmallest,
}

impl RegionOperation {
    /// 获取名称
    pub fn name(&self) -> String {
        match self {
            Self::FillRegion => "区域填充".to_string(),
            Self::FillWithColor(c) => format!("区域填充颜色{}", c),
            Self::KeepLargest => "保留最大区域".to_string(),
            Self::KeepSmallest => "保留最小区域".to_string(),
        }
    }
}

/// 邻域模式
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NeighborhoodPattern {
    /// 邻域状态（上、下、左、右、左上、右上、左下、右下）
    /// 使用 Option<u8> 表示：None 表示边界或"不关心"
    pub neighbors: [Option<u8>; 8],
    /// 输出值
    pub output: u8,
}

impl NeighborhoodPattern {
    /// 创建新的邻域模式
    pub fn new(neighbors: [Option<u8>; 8], output: u8) -> Self {
        Self { neighbors, output }
    }

    /// 检查给定位置是否匹配此模式
    pub fn matches(&self, grid: &Grid, row: usize, col: usize) -> bool {
        let (rows, cols) = grid.size();

        // 八个方向的偏移量：上、下、左、右、左上、右上、左下、右下
        let offsets: [(i32, i32); 8] = [
            (-1, 0), (1, 0), (0, -1), (0, 1),
            (-1, -1), (-1, 1), (1, -1), (1, 1),
        ];

        for (i, &(dr, dc)) in offsets.iter().enumerate() {
            let nr = row as i32 + dr;
            let nc = col as i32 + dc;

            if let Some(expected) = self.neighbors[i] {
                // 需要检查这个邻居
                if nr < 0 || nr >= rows as i32 || nc < 0 || nc >= cols as i32 {
                    // 超出边界，视为不匹配
                    return false;
                }
                let actual = grid.get(nr as usize, nc as usize).unwrap_or(0);
                if actual != expected {
                    return false;
                }
            }
            // 如果 neighbors[i] 是 None，表示"不关心"，跳过检查
        }

        true
    }
}

/// 变换规则
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Rule {
    /// 恒等变换（无变化）
    Identity,

    /// 顺时针旋转 90 度
    Rotate90,

    /// 顺时针旋转 180 度
    Rotate180,

    /// 顺时针旋转 270 度
    Rotate270,

    /// 水平翻转（左右镜像）
    FlipHorizontal,

    /// 垂直翻转（上下镜像）
    FlipVertical,

    /// 主对角线翻转（转置）
    FlipDiagonal,

    /// 反对角线翻转
    FlipAntiDiagonal,

    /// 颜色翻转：0↔1
    ColorFlip01,

    /// 颜色翻转：所有非零变零，零变一
    ColorInvert,

    /// 常量填充：所有格子填入指定值
    Fill(u8),

    /// 非零填充：非零格子填入指定值
    FillNonZero(u8),

    /// 零填充：零格子填入指定值
    FillZero(u8),

    /// 值传播：找到非零值并用频率最高的颜色填充整个网格
    ValuePropagation,

    /// 逐点算术运算：对每个格子执行指定运算
    PointwiseArithmetic(ArithmeticOp),

    /// 块复制：将输入网格在指定方向复制
    BlockReplicate(ReplicateDirection),

    /// 中心填充：将网格中心格子填充为指定值
    CenterFill(u8),

    /// 连通区域填充：识别连通区域并执行操作
    ConnectedRegionFill {
        /// 连通性类型
        connectivity: Connectivity,
        /// 区域操作
        operation: RegionOperation,
    },

    /// 邻域规则：基于邻域状态决定输出
    NeighborhoodRule {
        /// 邻域模式列表
        patterns: Vec<NeighborhoodPattern>,
        /// 默认输出值（不匹配任何模式时）
        default_output: u8,
    },

    /// 复合规则：先应用第一个，再应用第二个
    Composite(Box<Rule>, Box<Rule>),

    /// 未知规则（无法归纳）
    Unknown,
}

impl Rule {
    /// 获取规则名称
    pub fn name(&self) -> String {
        match self {
            Rule::Identity => "恒等变换".to_string(),
            Rule::Rotate90 => "顺时针旋转90°".to_string(),
            Rule::Rotate180 => "旋转180°".to_string(),
            Rule::Rotate270 => "顺时针旋转270°".to_string(),
            Rule::FlipHorizontal => "水平翻转".to_string(),
            Rule::FlipVertical => "垂直翻转".to_string(),
            Rule::FlipDiagonal => "对角线翻转".to_string(),
            Rule::FlipAntiDiagonal => "反对角线翻转".to_string(),
            Rule::ColorFlip01 => "颜色翻转(0↔1)".to_string(),
            Rule::ColorInvert => "颜色反转".to_string(),
            Rule::Fill(v) => format!("填充{}", v),
            Rule::FillNonZero(v) => format!("非零填充{}", v),
            Rule::FillZero(v) => format!("零填充{}", v),
            Rule::ValuePropagation => "值传播".to_string(),
            Rule::PointwiseArithmetic(op) => format!("逐点{}", op.name()),
            Rule::BlockReplicate(dir) => format!("{}块复制", dir.name()),
            Rule::CenterFill(v) => format!("中心填充{}", v),
            Rule::ConnectedRegionFill { connectivity, operation } => {
                format!("连通区域填充({}{})", connectivity.name(), operation.name())
            }
            Rule::NeighborhoodRule { patterns, .. } => {
                format!("邻域规则({}模式)", patterns.len())
            }
            Rule::Composite(a, b) => format!("{}→{}", a.name(), b.name()),
            Rule::Unknown => "未知规则".to_string(),
        }
    }

    /// 应用规则到网格
    pub fn apply(&self, input: &Grid) -> Grid {
        match self {
            Rule::Identity => input.clone(),

            Rule::Rotate90 => {
                let (rows, cols) = input.size();
                let mut output = vec![vec![0u8; rows]; cols];
                for r in 0..rows {
                    for c in 0..cols {
                        if let Some(v) = input.get(r, c) {
                            output[c][rows - 1 - r] = v;
                        }
                    }
                }
                Grid::new(output)
            }

            Rule::Rotate180 => {
                let (rows, cols) = input.size();
                let mut output = vec![vec![0u8; cols]; rows];
                for r in 0..rows {
                    for c in 0..cols {
                        if let Some(v) = input.get(r, c) {
                            output[rows - 1 - r][cols - 1 - c] = v;
                        }
                    }
                }
                Grid::new(output)
            }

            Rule::Rotate270 => {
                let (rows, cols) = input.size();
                let mut output = vec![vec![0u8; rows]; cols];
                for r in 0..rows {
                    for c in 0..cols {
                        if let Some(v) = input.get(r, c) {
                            output[cols - 1 - c][r] = v;
                        }
                    }
                }
                Grid::new(output)
            }

            Rule::FlipHorizontal => {
                let (rows, cols) = input.size();
                let mut output = vec![vec![0u8; cols]; rows];
                for r in 0..rows {
                    for c in 0..cols {
                        if let Some(v) = input.get(r, c) {
                            output[r][cols - 1 - c] = v;
                        }
                    }
                }
                Grid::new(output)
            }

            Rule::FlipVertical => {
                let (rows, cols) = input.size();
                let mut output = vec![vec![0u8; cols]; rows];
                for r in 0..rows {
                    for c in 0..cols {
                        if let Some(v) = input.get(r, c) {
                            output[rows - 1 - r][c] = v;
                        }
                    }
                }
                Grid::new(output)
            }

            Rule::FlipDiagonal => {
                let (rows, cols) = input.size();
                let mut output = vec![vec![0u8; rows]; cols];
                for r in 0..rows {
                    for c in 0..cols {
                        if let Some(v) = input.get(r, c) {
                            output[c][r] = v;
                        }
                    }
                }
                Grid::new(output)
            }

            Rule::FlipAntiDiagonal => {
                let (rows, cols) = input.size();
                let mut output = vec![vec![0u8; rows]; cols];
                for r in 0..rows {
                    for c in 0..cols {
                        if let Some(v) = input.get(r, c) {
                            output[cols - 1 - c][rows - 1 - r] = v;
                        }
                    }
                }
                Grid::new(output)
            }

            Rule::ColorFlip01 => {
                let output: Vec<Vec<u8>> = input
                    .data
                    .iter()
                    .map(|row| {
                        row.iter()
                            .map(|&v| {
                                if v == 0 {
                                    1
                                } else if v == 1 {
                                    0
                                } else {
                                    v
                                }
                            })
                            .collect()
                    })
                    .collect();
                Grid::new(output)
            }

            Rule::ColorInvert => {
                let output: Vec<Vec<u8>> = input
                    .data
                    .iter()
                    .map(|row| row.iter().map(|&v| if v == 0 { 1 } else { 0 }).collect())
                    .collect();
                Grid::new(output)
            }

            Rule::Fill(v) => {
                let (rows, cols) = input.size();
                Grid::new(vec![vec![*v; cols]; rows])
            }

            Rule::FillNonZero(v) => {
                let output: Vec<Vec<u8>> = input
                    .data
                    .iter()
                    .map(|row| row.iter().map(|&x| if x != 0 { *v } else { x }).collect())
                    .collect();
                Grid::new(output)
            }

            Rule::FillZero(v) => {
                let output: Vec<Vec<u8>> = input
                    .data
                    .iter()
                    .map(|row| row.iter().map(|&x| if x == 0 { *v } else { x }).collect())
                    .collect();
                Grid::new(output)
            }

            Rule::ValuePropagation => {
                // 收集所有非零值及其频率
                let mut value_counts: HashMap<u8, usize> = HashMap::new();
                for &v in input.data.iter().flat_map(|row| row.iter()) {
                    if v != 0 {
                        *value_counts.entry(v).or_insert(0) += 1;
                    }
                }

                // 找到频率最高的非零值
                let fill_value = value_counts
                    .iter()
                    .max_by_key(|&(_, count)| count)
                    .map(|(&v, _)| v)
                    .unwrap_or(0);

                // 用该值填充整个网格
                let (rows, cols) = input.size();
                Grid::new(vec![vec![fill_value; cols]; rows])
            }

            Rule::PointwiseArithmetic(op) => {
                // XOR with 1: 翻转每个格子的最低位
                // AND/OR 需要操作数，这里默认与 1 运算
                let output: Vec<Vec<u8>> = input
                    .data
                    .iter()
                    .map(|row| row.iter().map(|&v| op.apply(v, 1)).collect())
                    .collect();
                Grid::new(output)
            }

            Rule::BlockReplicate(direction) => {
                let (rows, cols) = input.size();
                match direction {
                    ReplicateDirection::Horizontal => {
                        // 水平复制：宽度翻倍
                        let mut output = vec![vec![0u8; cols * 2]; rows];
                        for r in 0..rows {
                            for c in 0..cols {
                                output[r][c] = input.data[r][c];
                                output[r][c + cols] = input.data[r][c];
                            }
                        }
                        Grid::new(output)
                    }
                    ReplicateDirection::Vertical => {
                        // 垂直复制：高度翻倍
                        let mut output = vec![vec![0u8; cols]; rows * 2];
                        for r in 0..rows {
                            for c in 0..cols {
                                output[r][c] = input.data[r][c];
                                output[r + rows][c] = input.data[r][c];
                            }
                        }
                        Grid::new(output)
                    }
                    ReplicateDirection::Both => {
                        // 双向复制：宽度和高度都翻倍
                        let mut output = vec![vec![0u8; cols * 2]; rows * 2];
                        for r in 0..rows {
                            for c in 0..cols {
                                let v = input.data[r][c];
                                output[r][c] = v;
                                output[r][c + cols] = v;
                                output[r + rows][c] = v;
                                output[r + rows][c + cols] = v;
                            }
                        }
                        Grid::new(output)
                    }
                }
            }

            Rule::CenterFill(v) => {
                // 将网格中心格子填充为指定值
                // 仅对奇数尺寸网格有效（有明确单一中心格子）
                // 偶数尺寸网格保持不变（没有单一中心）
                let (rows, cols) = input.size();

                // 只有奇数×奇数尺寸才有单一中心格子
                if rows % 2 == 1 && cols % 2 == 1 {
                    let mut output = input.data.clone();
                    let center_row = rows / 2;
                    let center_col = cols / 2;
                    output[center_row][center_col] = *v;
                    Grid::new(output)
                } else {
                    // 偶数尺寸网格：没有单一中心格子，保持不变
                    input.clone()
                }
            }

            Rule::ConnectedRegionFill { connectivity, operation } => {
                // 使用洪水填充算法识别连通区域并执行操作
                let (rows, cols) = input.size();
                let mut output = input.data.clone();
                let mut visited = vec![vec![false; cols]; rows];

                // 存储所有连通区域
                let mut regions: Vec<Vec<(usize, usize, u8)>> = Vec::new();

                // 遍历所有格子，寻找未访问的非零格子作为种子
                for r in 0..rows {
                    for c in 0..cols {
                        if !visited[r][c] && input.data[r][c] != 0 {
                            // 执行洪水填充找到连通区域
                            let region = Self::flood_fill_region(
                                &input.data,
                                r, c,
                                &mut visited,
                                *connectivity,
                            );
                            regions.push(region);
                        }
                    }
                }

                // 根据操作类型处理区域
                match operation {
                    RegionOperation::FillRegion => {
                        // 用每个区域的颜色填充其边界矩形
                        for region in &regions {
                            if !region.is_empty() {
                                let color = region[0].2;
                                // 找到边界
                                let min_r = region.iter().map(|(r, _, _)| *r).min().unwrap();
                                let max_r = region.iter().map(|(r, _, _)| *r).max().unwrap();
                                let min_c = region.iter().map(|(_, c, _)| *c).min().unwrap();
                                let max_c = region.iter().map(|(_, c, _)| *c).max().unwrap();
                                // 填充边界矩形
                                for r in min_r..=max_r {
                                    for c in min_c..=max_c {
                                        output[r][c] = color;
                                    }
                                }
                            }
                        }
                    }
                    RegionOperation::FillWithColor(fill_color) => {
                        // 用指定颜色填充每个区域
                        for region in &regions {
                            for &(r, c, _) in region {
                                output[r][c] = *fill_color;
                            }
                        }
                    }
                    RegionOperation::KeepLargest => {
                        // 保留最大区域，清除其他
                        if let Some(largest) = regions.iter().max_by_key(|r| r.len()) {
                            let largest_set: std::collections::HashSet<(usize, usize)> =
                                largest.iter().map(|&(r, c, _)| (r, c)).collect();
                            for r in 0..rows {
                                for c in 0..cols {
                                    if !largest_set.contains(&(r, c)) {
                                        output[r][c] = 0;
                                    }
                                }
                            }
                        }
                    }
                    RegionOperation::KeepSmallest => {
                        // 保留最小区域，清除其他
                        if let Some(smallest) = regions.iter().min_by_key(|r| r.len()) {
                            let smallest_set: std::collections::HashSet<(usize, usize)> =
                                smallest.iter().map(|&(r, c, _)| (r, c)).collect();
                            for r in 0..rows {
                                for c in 0..cols {
                                    if !smallest_set.contains(&(r, c)) {
                                        output[r][c] = 0;
                                    }
                                }
                            }
                        }
                    }
                }

                Grid::new(output)
            }

            Rule::NeighborhoodRule { patterns, default_output } => {
                // 基于邻域状态决定每个格子的输出
                let (rows, cols) = input.size();
                let mut output = vec![vec![*default_output; cols]; rows];

                for r in 0..rows {
                    for c in 0..cols {
                        // 尝试匹配每个模式
                        for pattern in patterns {
                            if pattern.matches(input, r, c) {
                                output[r][c] = pattern.output;
                                break;
                            }
                        }
                    }
                }

                Grid::new(output)
            }

            Rule::Composite(first, second) => {
                let intermediate = first.apply(input);
                second.apply(&intermediate)
            }

            Rule::Unknown => input.clone(),
        }
    }

    /// 洪水填充算法：找到指定位置的连通区域
    fn flood_fill_region(
        grid: &[Vec<u8>],
        start_r: usize,
        start_c: usize,
        visited: &mut [Vec<bool>],
        connectivity: Connectivity,
    ) -> Vec<(usize, usize, u8)> {
        let rows = grid.len();
        if rows == 0 {
            return Vec::new();
        }
        let cols = grid[0].len();
        let target_color = grid[start_r][start_c];
        let mut region = Vec::new();
        let mut stack = vec![(start_r, start_c)];

        // 根据连通性定义邻居方向
        let directions: Vec<(i32, i32)> = match connectivity {
            Connectivity::FourWay => vec![(-1, 0), (1, 0), (0, -1), (0, 1)],
            Connectivity::EightWay => vec![
                (-1, 0), (1, 0), (0, -1), (0, 1),
                (-1, -1), (-1, 1), (1, -1), (1, 1),
            ],
        };

        while let Some((r, c)) = stack.pop() {
            if r >= rows || c >= cols {
                continue;
            }
            if visited[r][c] {
                continue;
            }
            if grid[r][c] != target_color {
                continue;
            }

            visited[r][c] = true;
            region.push((r, c, target_color));

            // 添加邻居到栈
            for &(dr, dc) in &directions {
                let nr = r as i32 + dr;
                let nc = c as i32 + dc;
                if nr >= 0 && nr < rows as i32 && nc >= 0 && nc < cols as i32 {
                    stack.push((nr as usize, nc as usize));
                }
            }
        }

        region
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_arithmetic_op_xor() {
        assert_eq!(ArithmeticOp::Xor.apply(0, 1), 1);
        assert_eq!(ArithmeticOp::Xor.apply(1, 1), 0);
        assert_eq!(ArithmeticOp::Xor.apply(2, 1), 3);
    }

    #[test]
    fn test_arithmetic_op_and() {
        assert_eq!(ArithmeticOp::And.apply(0, 1), 0);
        assert_eq!(ArithmeticOp::And.apply(1, 1), 1);
        assert_eq!(ArithmeticOp::And.apply(3, 1), 1);
    }

    #[test]
    fn test_arithmetic_op_or() {
        assert_eq!(ArithmeticOp::Or.apply(0, 1), 1);
        assert_eq!(ArithmeticOp::Or.apply(1, 1), 1);
        assert_eq!(ArithmeticOp::Or.apply(2, 1), 3);
    }

    #[test]
    fn test_rule_rotate90() {
        let input = Grid::new(vec![vec![1, 2], vec![3, 4]]);
        let output = Rule::Rotate90.apply(&input);
        // [[1,2],[3,4]] 顺时针旋转90° -> [[3,1],[4,2]]
        assert_eq!(output.data, vec![vec![3, 1], vec![4, 2]]);
    }

    #[test]
    fn test_rule_rotate180() {
        let input = Grid::new(vec![vec![1, 2], vec![3, 4]]);
        let output = Rule::Rotate180.apply(&input);
        // [[1,2],[3,4]] 旋转180° -> [[4,3],[2,1]]
        assert_eq!(output.data, vec![vec![4, 3], vec![2, 1]]);
    }

    #[test]
    fn test_rule_flip_horizontal() {
        let input = Grid::new(vec![vec![1, 2], vec![3, 4]]);
        let output = Rule::FlipHorizontal.apply(&input);
        // [[1,2],[3,4]] 水平翻转 -> [[2,1],[4,3]]
        assert_eq!(output.data, vec![vec![2, 1], vec![4, 3]]);
    }

    #[test]
    fn test_rule_flip_vertical() {
        let input = Grid::new(vec![vec![1, 2], vec![3, 4]]);
        let output = Rule::FlipVertical.apply(&input);
        // [[1,2],[3,4]] 垂直翻转 -> [[3,4],[1,2]]
        assert_eq!(output.data, vec![vec![3, 4], vec![1, 2]]);
    }

    #[test]
    fn test_rule_color_flip01() {
        let input = Grid::new(vec![vec![0, 1], vec![1, 0]]);
        let output = Rule::ColorFlip01.apply(&input);
        assert_eq!(output.data, vec![vec![1, 0], vec![0, 1]]);
    }

    #[test]
    fn test_rule_color_invert() {
        let input = Grid::new(vec![vec![0, 1], vec![2, 0]]);
        let output = Rule::ColorInvert.apply(&input);
        // 0->1, 非0->0
        assert_eq!(output.data, vec![vec![1, 0], vec![0, 1]]);
    }

    #[test]
    fn test_rule_fill() {
        let input = Grid::new(vec![vec![0, 1], vec![2, 3]]);
        let output = Rule::Fill(5).apply(&input);
        assert_eq!(output.data, vec![vec![5, 5], vec![5, 5]]);
    }

    #[test]
    fn test_rule_composite() {
        let input = Grid::new(vec![vec![0, 1], vec![1, 0]]);
        // 先颜色翻转，再旋转90°
        let rule = Rule::Composite(Box::new(Rule::ColorFlip01), Box::new(Rule::Rotate90));
        let output = rule.apply(&input);
        // 颜色翻转: [[1,0],[0,1]]
        // 旋转90°: [[0,1],[1,0]]
        assert_eq!(output.data, vec![vec![0, 1], vec![1, 0]]);
    }

    // ==================== 值传播规则测试 ====================

    #[test]
    fn test_value_propagation_single_nonzero() {
        // 输入只有一个非零值
        let input = Grid::new(vec![vec![0, 0], vec![0, 3]]);
        let output = Rule::ValuePropagation.apply(&input);
        // 期望：整个网格填充为3
        assert_eq!(output.data, vec![vec![3, 3], vec![3, 3]]);
    }

    #[test]
    fn test_value_propagation_multiple_same_value() {
        // 输入有多个相同的非零值
        let input = Grid::new(vec![vec![4, 0], vec![0, 4]]);
        let output = Rule::ValuePropagation.apply(&input);
        // 期望：整个网格填充为4
        assert_eq!(output.data, vec![vec![4, 4], vec![4, 4]]);
    }

    #[test]
    fn test_value_propagation_most_frequent() {
        // 输入有多个不同非零值，选择频率最高的
        let input = Grid::new(vec![vec![5, 5, 0], vec![7, 0, 5]]);
        let output = Rule::ValuePropagation.apply(&input);
        // 5 出现3次，7 出现1次，选择5
        assert_eq!(output.data, vec![vec![5, 5, 5], vec![5, 5, 5]]);
    }

    #[test]
    fn test_value_propagation_all_zeros() {
        // 输入全为零
        let input = Grid::new(vec![vec![0, 0], vec![0, 0]]);
        let output = Rule::ValuePropagation.apply(&input);
        // 期望：填充为0
        assert_eq!(output.data, vec![vec![0, 0], vec![0, 0]]);
    }

    #[test]
    fn test_pointwise_xor_rule() {
        // XOR with 1: 翻转最低位
        let input = Grid::new(vec![vec![0, 1], vec![1, 0]]);
        let output = Rule::PointwiseArithmetic(ArithmeticOp::Xor).apply(&input);
        assert_eq!(output.data, vec![vec![1, 0], vec![0, 1]]);
    }

    #[test]
    fn test_pointwise_and_rule() {
        // AND with 1: 保留最低位
        let input = Grid::new(vec![vec![0, 1], vec![2, 3]]);
        let output = Rule::PointwiseArithmetic(ArithmeticOp::And).apply(&input);
        assert_eq!(output.data, vec![vec![0, 1], vec![0, 1]]);
    }

    #[test]
    fn test_pointwise_or_rule() {
        // OR with 1: 设置最低位
        let input = Grid::new(vec![vec![0, 2], vec![4, 6]]);
        let output = Rule::PointwiseArithmetic(ArithmeticOp::Or).apply(&input);
        assert_eq!(output.data, vec![vec![1, 3], vec![5, 7]]);
    }

    // ==================== 块复制规则测试 ====================

    #[test]
    fn test_block_replicate_horizontal_apply() {
        // 2x2 网格水平复制 -> 2x4
        let input = Grid::new(vec![vec![7, 8], vec![1, 2]]);
        let output = Rule::BlockReplicate(ReplicateDirection::Horizontal).apply(&input);

        assert_eq!(output.data, vec![vec![7, 8, 7, 8], vec![1, 2, 1, 2]]);
    }

    #[test]
    fn test_block_replicate_vertical_apply() {
        // 2x2 网格垂直复制 -> 4x2
        let input = Grid::new(vec![vec![7, 8], vec![1, 2]]);
        let output = Rule::BlockReplicate(ReplicateDirection::Vertical).apply(&input);

        assert_eq!(
            output.data,
            vec![vec![7, 8], vec![1, 2], vec![7, 8], vec![1, 2]]
        );
    }

    #[test]
    fn test_block_replicate_both_apply() {
        // 2x2 网格双向复制 -> 4x4
        let input = Grid::new(vec![vec![7, 8], vec![1, 2]]);
        let output = Rule::BlockReplicate(ReplicateDirection::Both).apply(&input);

        assert_eq!(
            output.data,
            vec![
                vec![7, 8, 7, 8],
                vec![1, 2, 1, 2],
                vec![7, 8, 7, 8],
                vec![1, 2, 1, 2],
            ]
        );
    }

    // ==================== 中心填充规则测试 ====================

    #[test]
    fn test_center_fill_odd_size() {
        // 3x3 奇数尺寸网格，填充中心格子
        let input = Grid::new(vec![vec![0, 1, 0], vec![1, 0, 1], vec![0, 1, 0]]);
        let output = Rule::CenterFill(2).apply(&input);

        assert_eq!(
            output.data,
            vec![vec![0, 1, 0], vec![1, 2, 1], vec![0, 1, 0]]
        );
    }

    #[test]
    fn test_center_fill_even_size() {
        // 2x2 偶数尺寸网格，没有单一中心格子，保持不变
        let input = Grid::new(vec![vec![0, 1], vec![2, 3]]);
        let output = Rule::CenterFill(5).apply(&input);

        // 偶数尺寸时，没有单一中心，输出与输入相同
        assert_eq!(output.data, vec![vec![0, 1], vec![2, 3]]);
    }

    // ==================== 连通区域填充规则测试 ====================

    #[test]
    fn test_connected_region_fill_simple() {
        // 简单连通区域：两个分离的区域
        let input = Grid::new(vec![
            vec![1, 1, 0, 0],
            vec![1, 0, 0, 2],
            vec![0, 0, 2, 2],
            vec![0, 0, 2, 0],
        ]);
        let rule = Rule::ConnectedRegionFill {
            connectivity: Connectivity::FourWay,
            operation: RegionOperation::FillRegion,
        };
        let output = rule.apply(&input);

        // 区域1（值1）：边界矩形是 [0,0] 到 [1,1]
        // 区域2（值2）：边界矩形是 [1,3] 到 [3,3]
        // 注意：(1,1) 在区域2的边界矩形内，但因为区域1处理在前，所以保持区域1的值
        assert_eq!(output.data, vec![
            vec![1, 1, 0, 0],
            vec![1, 1, 2, 2],
            vec![0, 0, 2, 2],
            vec![0, 0, 2, 2],
        ]);
    }

    #[test]
    fn test_connected_region_fill_cross_pattern() {
        // 十字形连通区域
        let input = Grid::new(vec![
            vec![0, 1, 0],
            vec![1, 1, 1],
            vec![0, 1, 0],
        ]);
        let rule = Rule::ConnectedRegionFill {
            connectivity: Connectivity::FourWay,
            operation: RegionOperation::FillRegion,
        };
        let output = rule.apply(&input);

        // 十字形应该填充为 3x3 矩形
        assert_eq!(output.data, vec![
            vec![1, 1, 1],
            vec![1, 1, 1],
            vec![1, 1, 1],
        ]);
    }

    #[test]
    fn test_connected_region_fill_keep_largest() {
        // 两个区域，保留最大的
        let input = Grid::new(vec![
            vec![1, 0, 0, 2],
            vec![0, 0, 0, 2],
            vec![0, 0, 0, 0],
            vec![0, 3, 3, 3],
        ]);
        let rule = Rule::ConnectedRegionFill {
            connectivity: Connectivity::FourWay,
            operation: RegionOperation::KeepLargest,
        };
        let output = rule.apply(&input);

        // 区域1大小1，区域2大小2，区域3大小3 -> 保留区域3
        assert_eq!(output.data, vec![
            vec![0, 0, 0, 0],
            vec![0, 0, 0, 0],
            vec![0, 0, 0, 0],
            vec![0, 3, 3, 3],
        ]);
    }

    #[test]
    fn test_connected_region_eight_way() {
        // 八连通测试：对角线连接也算连通
        let input = Grid::new(vec![
            vec![1, 0, 1],
            vec![0, 1, 0],
            vec![1, 0, 1],
        ]);
        let rule = Rule::ConnectedRegionFill {
            connectivity: Connectivity::EightWay,
            operation: RegionOperation::FillRegion,
        };
        let output = rule.apply(&input);

        // 八连通下，所有1都是连通的，填充整个网格
        assert_eq!(output.data, vec![
            vec![1, 1, 1],
            vec![1, 1, 1],
            vec![1, 1, 1],
        ]);
    }

    // ==================== 邻域规则测试 ====================

    #[test]
    fn test_neighborhood_rule_simple() {
        // 简单邻域规则：中心为1，周围全0时，输出1；否则输出0
        let pattern = NeighborhoodPattern::new(
            [Some(0), Some(0), Some(0), Some(0), None, None, None, None],
            1,
        );
        let rule = Rule::NeighborhoodRule {
            patterns: vec![pattern],
            default_output: 0,
        };

        let input = Grid::new(vec![
            vec![0, 0, 0],
            vec![0, 1, 0],
            vec![0, 0, 0],
        ]);
        let output = rule.apply(&input);

        // 中心格子周围全是0，输出1
        assert_eq!(output.data[1][1], 1);
    }

    #[test]
    fn test_neighborhood_rule_edge_expansion() {
        // 边缘扩展规则：有邻居为1时，自身变为1
        let patterns = vec![
            // 上邻居为1
            NeighborhoodPattern::new(
                [Some(1), None, None, None, None, None, None, None],
                1,
            ),
            // 下邻居为1
            NeighborhoodPattern::new(
                [None, Some(1), None, None, None, None, None, None],
                1,
            ),
            // 左邻居为1
            NeighborhoodPattern::new(
                [None, None, Some(1), None, None, None, None, None],
                1,
            ),
            // 右邻居为1
            NeighborhoodPattern::new(
                [None, None, None, Some(1), None, None, None, None],
                1,
            ),
        ];
        let rule = Rule::NeighborhoodRule {
            patterns,
            default_output: 0,
        };

        let input = Grid::new(vec![
            vec![0, 0, 0],
            vec![0, 1, 0],
            vec![0, 0, 0],
        ]);
        let output = rule.apply(&input);

        // 中心格子的邻居都检查中心格子是否为1
        // 但由于是并行应用，中心格子的值取决于它自己的邻居
        // 中心格子(1,1)周围都是0，不匹配任何模式，所以输出default_output=0
        // 上邻居(0,1)检查下邻居(1,1)=1，匹配"下邻居为1"模式，输出1
        // 其他类似
        assert_eq!(output.data, vec![
            vec![0, 1, 0],
            vec![1, 0, 1],
            vec![0, 1, 0],
        ]);
    }

    #[test]
    fn test_neighborhood_pattern_matching() {
        let grid = Grid::new(vec![
            vec![0, 1, 0],
            vec![1, 0, 1],
            vec![0, 1, 0],
        ]);

        // 匹配中心格子（周围四个方向都是1）
        let pattern = NeighborhoodPattern::new(
            [Some(1), Some(1), Some(1), Some(1), None, None, None, None],
            0,
        );
        assert!(pattern.matches(&grid, 1, 1));

        // 不匹配角格子
        assert!(!pattern.matches(&grid, 0, 0));
    }
}
