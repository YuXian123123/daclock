//! 小说学习器
//!
//! 批量学习小说并建立指纹库

use crate::cognis::narrative_patterns::{
    parse_dialogue_pattern, parse_inner_monologue, parse_scene_description,
    parse_time_progression, parse_plot_turn,
};
use crate::narrative::plagiarism::{SimHashDetector, SourceMetadata};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// 学习结果统计
#[derive(Debug, Default, Clone)]
pub struct LearningStats {
    /// 学习的文件数
    pub files_learned: usize,
    /// 总字符数
    pub total_chars: usize,
    /// 学习时间（毫秒）
    pub learning_time_ms: u64,
    /// 解析统计
    pub parse_stats: ParseStats,
}

/// 解析统计
#[derive(Debug, Default, Clone)]
pub struct ParseStats {
    pub dialogue_count: usize,
    pub inner_monologue_count: usize,
    pub scene_count: usize,
    pub time_progression_count: usize,
    pub plot_turn_count: usize,
}

/// 小说学习器
pub struct NovelLearner {
    /// 抄袭检测器
    detector: SimHashDetector,
    /// 当前ID计数器
    id_counter: u64,
    /// 学习统计
    stats: LearningStats,
}

impl NovelLearner {
    /// 创建新的学习器
    pub fn new() -> Self {
        Self {
            detector: SimHashDetector::new(),
            id_counter: 0,
            stats: LearningStats::default(),
        }
    }

    /// 学习单个小说文件
    pub fn learn_file(&mut self, file_path: &Path) -> Result<LearnResult, anyhow::Error> {
        let start = Instant::now();

        // 读取文件
        let content = fs::read_to_string(file_path)?;
        let char_count = content.chars().count();

        // 解析叙事模式
        let parse_stats = self.parse_novel(&content);

        // 创建元数据
        let id = self.id_counter;
        self.id_counter += 1;

        let title = file_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("未知")
            .to_string();

        let metadata = SourceMetadata::new(id, title, "未知".to_string(), "未知".to_string());

        // 添加到检测器
        self.detector.add_source(&content, metadata);

        // 更新统计
        self.stats.files_learned += 1;
        self.stats.total_chars += char_count;
        self.stats.parse_stats.dialogue_count += parse_stats.dialogue_count;
        self.stats.parse_stats.inner_monologue_count += parse_stats.inner_monologue_count;
        self.stats.parse_stats.scene_count += parse_stats.scene_count;
        self.stats.parse_stats.time_progression_count += parse_stats.time_progression_count;
        self.stats.parse_stats.plot_turn_count += parse_stats.plot_turn_count;

        Ok(LearnResult {
            file_path: file_path.to_string_lossy().to_string(),
            title: file_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("未知")
                .to_string(),
            char_count,
            parse_stats,
            learning_time_ms: start.elapsed().as_millis() as u64,
        })
    }

    /// 批量学习目录
    pub fn learn_directory(
        &mut self,
        dir_path: &Path,
        max_files: Option<usize>,
        progress_callback: Option<&dyn Fn(usize, &str)>,
    ) -> Result<BatchLearnResult, anyhow::Error> {
        let start = Instant::now();
        let mut results = Vec::new();
        let mut errors = Vec::new();

        // 收集所有txt文件
        let txt_files = self.collect_txt_files(dir_path)?;

        let files_to_process = if let Some(max) = max_files {
            txt_files.into_iter().take(max).collect::<Vec<_>>()
        } else {
            txt_files
        };

        let total = files_to_process.len();
        println!("[小说学习器] 发现 {} 个文件待学习", total);

        for (idx, file_path) in files_to_process.iter().enumerate() {
            if let Some(callback) = progress_callback {
                callback(idx + 1, file_path.to_string_lossy().as_ref());
            }

            match self.learn_file(file_path) {
                Ok(result) => {
                    if idx % 10 == 0 {
                        println!(
                            "[小说学习器] 进度: {}/{} - {}",
                            idx + 1,
                            total,
                            result.title
                        );
                    }
                    results.push(result);
                }
                Err(e) => {
                    errors.push((file_path.to_string_lossy().to_string(), e.to_string()));
                }
            }
        }

        // 更新总时间
        self.stats.learning_time_ms = start.elapsed().as_millis() as u64;

        Ok(BatchLearnResult {
            total_files: total,
            success_count: results.len(),
            error_count: errors.len(),
            results,
            errors,
            stats: self.stats.clone(),
        })
    }

    /// 收集目录下所有txt文件
    fn collect_txt_files(&self, dir_path: &Path) -> Result<Vec<PathBuf>, anyhow::Error> {
        let mut files = Vec::new();

        if dir_path.is_dir() {
            for entry in fs::read_dir(dir_path)? {
                let entry = entry?;
                let path = entry.path();

                if path.is_dir() {
                    // 递归处理子目录
                    files.extend(self.collect_txt_files(&path)?);
                } else if let Some(ext) = path.extension() {
                    if ext == "txt" {
                        files.push(path);
                    }
                }
            }
        }

        Ok(files)
    }

    /// 解析小说内容
    fn parse_novel(&self, content: &str) -> ParseStats {
        let mut stats = ParseStats::default();

        // 分句
        let sentences: Vec<&str> = content
            .split(|c| c == '。' || c == '！' || c == '？' || c == ';')
            .filter(|s| !s.trim().is_empty())
            .take(500) // 限制解析数量以提高速度
            .collect();

        for sentence in sentences {
            let sentence = sentence.trim();

            if parse_dialogue_pattern(sentence).is_some() {
                stats.dialogue_count += 1;
            }

            if parse_inner_monologue(sentence).is_some() {
                stats.inner_monologue_count += 1;
            }

            if parse_scene_description(sentence).is_some() {
                stats.scene_count += 1;
            }

            if parse_time_progression(sentence).is_some() {
                stats.time_progression_count += 1;
            }

            if parse_plot_turn(sentence).is_some() {
                stats.plot_turn_count += 1;
            }
        }

        stats
    }

    /// 获取检测器
    pub fn detector(&self) -> &SimHashDetector {
        &self.detector
    }

    /// 获取可变检测器
    pub fn detector_mut(&mut self) -> &mut SimHashDetector {
        &mut self.detector
    }

    /// 获取统计信息
    pub fn stats(&self) -> &LearningStats {
        &self.stats
    }
}

impl Default for NovelLearner {
    fn default() -> Self {
        Self::new()
    }
}

/// 单个文件学习结果
#[derive(Debug)]
pub struct LearnResult {
    pub file_path: String,
    pub title: String,
    pub char_count: usize,
    pub parse_stats: ParseStats,
    pub learning_time_ms: u64,
}

/// 批量学习结果
#[derive(Debug)]
pub struct BatchLearnResult {
    pub total_files: usize,
    pub success_count: usize,
    pub error_count: usize,
    pub results: Vec<LearnResult>,
    pub errors: Vec<(String, String)>,
    pub stats: LearningStats,
}

impl BatchLearnResult {
    /// 打印报告
    pub fn print_report(&self) {
        println!("\n╔══════════════════════════════════════════════════════════╗");
        println!("║              小说批量学习报告                              ║");
        println!("╠══════════════════════════════════════════════════════════╣");
        println!("║ 总文件数: {:>6}                                          ║", self.total_files);
        println!("║ 成功学习: {:>6}                                          ║", self.success_count);
        println!("║ 失败数量: {:>6}                                          ║", self.error_count);
        println!("╠══════════════════════════════════════════════════════════╣");
        println!("║ 解析统计:                                                 ║");
        println!("║   对话解析: {:>6} 次                                     ║", self.stats.parse_stats.dialogue_count);
        println!("║   心理解析: {:>6} 次                                     ║", self.stats.parse_stats.inner_monologue_count);
        println!("║   场景解析: {:>6} 次                                     ║", self.stats.parse_stats.scene_count);
        println!("║   时间推进: {:>6} 次                                     ║", self.stats.parse_stats.time_progression_count);
        println!("║   情节转折: {:>6} 次                                     ║", self.stats.parse_stats.plot_turn_count);
        println!("╠══════════════════════════════════════════════════════════╣");
        println!("║ 总字符数: {:>12}                                        ║", self.stats.total_chars);
        println!("║ 学习耗时: {:>12} 毫秒                                   ║", self.stats.learning_time_ms);
        println!("╚══════════════════════════════════════════════════════════╝");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_learner_creation() {
        let learner = NovelLearner::new();
        assert_eq!(learner.stats().files_learned, 0);
    }
}
