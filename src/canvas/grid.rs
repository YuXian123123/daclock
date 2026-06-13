//! 网格数据结构
//!
//! 定义 Grid 结构体及其基础方法，用于表示二维数值矩阵。

use serde::{Deserialize, Serialize};

/// 网格 - 二维数值矩阵
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Grid {
    /// 网格数据（行优先）
    pub data: Vec<Vec<u8>>,
}

impl Grid {
    /// 创建新网格
    pub fn new(data: Vec<Vec<u8>>) -> Self {
        Self { data }
    }

    /// 从字符串解析网格
    ///
    /// 支持格式：
    /// - "[[0,1],[1,0]]" - JSON 风格
    /// - "0,1;1,0" - 分号分隔行
    pub fn parse(s: &str) -> Option<Self> {
        // 尝试 JSON 风格解析
        if s.starts_with('[') {
            return Self::parse_json_style(s);
        }

        // 尝试分号分隔格式
        if s.contains(';') {
            return Self::parse_semicolon_style(s);
        }

        None
    }

    fn parse_json_style(s: &str) -> Option<Self> {
        let s = s.trim();

        // 检查是否以 [[ 开头（二维数组）
        if !s.starts_with("[[") || !s.ends_with("]]") {
            return None;
        }

        // 移除最外层的 [ ]
        let inner = &s[1..s.len() - 1];

        let mut rows = Vec::new();
        let mut current_row = Vec::new();
        let mut current_num = String::new();
        let mut depth = 0;

        for c in inner.chars() {
            match c {
                '[' => {
                    depth += 1;
                    current_row = Vec::new();
                }
                ']' => {
                    if !current_num.is_empty() {
                        if let Ok(n) = current_num.trim().parse::<u8>() {
                            current_row.push(n);
                        }
                        current_num.clear();
                    }
                    if depth > 0 && !current_row.is_empty() {
                        rows.push(current_row.clone());
                    }
                    depth -= 1;
                }
                ','
                    if depth > 0
                        && !current_num.is_empty() => {
                            if let Ok(n) = current_num.trim().parse::<u8>() {
                                current_row.push(n);
                            }
                            current_num.clear();
                        }
                c if c.is_ascii_digit() => {
                    current_num.push(c);
                }
                _ => {}
            }
        }

        if rows.is_empty() {
            return None;
        }

        // 验证所有行长度一致
        let width = rows[0].len();
        if rows.iter().all(|r| r.len() == width) {
            Some(Self { data: rows })
        } else {
            None
        }
    }

    fn parse_semicolon_style(s: &str) -> Option<Self> {
        let rows: Vec<Vec<u8>> = s
            .split(';')
            .filter_map(|row| {
                let nums: Vec<u8> = row
                    .split(',')
                    .filter_map(|n| n.trim().parse::<u8>().ok())
                    .collect();
                if nums.is_empty() {
                    None
                } else {
                    Some(nums)
                }
            })
            .collect();

        if rows.is_empty() {
            return None;
        }

        let width = rows[0].len();
        if rows.iter().all(|r| r.len() == width) {
            Some(Self { data: rows })
        } else {
            None
        }
    }

    /// 获取网格尺寸 (行数, 列数)
    pub fn size(&self) -> (usize, usize) {
        (self.data.len(), self.data.first().map_or(0, |r| r.len()))
    }

    /// 获取特定位置的值
    pub fn get(&self, row: usize, col: usize) -> Option<u8> {
        self.data.get(row).and_then(|r| r.get(col)).copied()
    }

    /// 检查是否全为同一值
    pub fn is_uniform(&self) -> Option<u8> {
        if self.data.is_empty() || self.data[0].is_empty() {
            return None;
        }
        let first = self.data[0][0];
        if self.data.iter().all(|row| row.iter().all(|&v| v == first)) {
            Some(first)
        } else {
            None
        }
    }

    /// 计算非零元素数量
    pub fn count_nonzero(&self) -> usize {
        self.data
            .iter()
            .flat_map(|row| row.iter())
            .filter(|&&v| v != 0)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grid_creation() {
        let grid = Grid::new(vec![vec![0, 1], vec![1, 0]]);
        assert_eq!(grid.size(), (2, 2));
        assert_eq!(grid.get(0, 0), Some(0));
        assert_eq!(grid.get(0, 1), Some(1));
        assert_eq!(grid.get(1, 0), Some(1));
        assert_eq!(grid.get(1, 1), Some(0));
    }

    #[test]
    fn test_grid_parse_json() {
        let grid = Grid::parse("[[0,1],[1,0]]").unwrap();
        assert_eq!(grid.size(), (2, 2));
        assert_eq!(grid.data, vec![vec![0, 1], vec![1, 0]]);
    }

    #[test]
    fn test_grid_parse_semicolon() {
        let grid = Grid::parse("0,1;1,0").unwrap();
        assert_eq!(grid.size(), (2, 2));
        assert_eq!(grid.data, vec![vec![0, 1], vec![1, 0]]);
    }

    #[test]
    fn test_grid_is_uniform() {
        let uniform = Grid::new(vec![vec![1, 1], vec![1, 1]]);
        assert_eq!(uniform.is_uniform(), Some(1));

        let non_uniform = Grid::new(vec![vec![0, 1], vec![1, 0]]);
        assert_eq!(non_uniform.is_uniform(), None);
    }
}
