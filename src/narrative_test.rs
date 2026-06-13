//! 小说文本解析测试程序
//!
//! 用于测试叙事模式解析器在实际小说文本中的表现

use std::fs;
use std::path::Path;

use crate::cognis::narrative_patterns::{
    parse_dialogue_pattern, parse_inner_monologue, parse_scene_description,
    parse_time_progression, parse_plot_turn,
};

/// 测试指定小说的解析能力
pub fn test_novel_parsing(file_path: &Path) -> Result<TestResults, anyhow::Error> {
    // 读取文件内容
    let content = fs::read_to_string(file_path)?;

    // 分割为句子（简化版：按句号、问号、感叹号分割）
    let sentences: Vec<&str> = content
        .split(|c| c == '。' || c == '！' || c == '？' || c == ';')
        .filter(|s| !s.trim().is_empty())
        .take(100)  // 只测试前100句以避免过载
        .collect();

    let mut results = TestResults::default();

    for sentence in sentences {
        // 清理空白字符
        let sentence = sentence.trim();
        if sentence.is_empty() {
            continue;
        }

        // 测试各种解析器
        if parse_dialogue_pattern(sentence).is_some() {
            results.dialogue_count += 1;
        }

        if parse_inner_monologue(sentence).is_some() {
            results.inner_monologue_count += 1;
        }

        if parse_scene_description(sentence).is_some() {
            results.scene_description_count += 1;
        }

        if parse_time_progression(sentence).is_some() {
            results.time_progression_count += 1;
        }

        if parse_plot_turn(sentence).is_some() {
            results.plot_turn_count += 1;
        }

        results.total_sentences += 1;
    }

    Ok(results)
}

/// 测试结果
#[derive(Debug, Default)]
pub struct TestResults {
    pub total_sentences: usize,
    pub dialogue_count: usize,
    pub inner_monologue_count: usize,
    pub scene_description_count: usize,
    pub time_progression_count: usize,
    pub plot_turn_count: usize,
}

impl TestResults {
    /// 计算各种模式的检测比例
    pub fn percentages(&self) -> Percentages {
        let total = self.total_sentences as f32;
        Percentages {
            dialogue: if total > 0.0 { (self.dialogue_count as f32 / total) * 100.0 } else { 0.0 },
            inner_monologue: if total > 0.0 { (self.inner_monologue_count as f32 / total) * 100.0 } else { 0.0 },
            scene_description: if total > 0.0 { (self.scene_description_count as f32 / total) * 100.0 } else { 0.0 },
            time_progression: if total > 0.0 { (self.time_progression_count as f32 / total) * 100.0 } else { 0.0 },
            plot_turn: if total > 0.0 { (self.plot_turn_count as f32 / total) * 100.0 } else { 0.0 },
        }
    }

    /// 输出测试报告
    pub fn print_report(&self, filename: &str) {
        println!("=== 小说解析测试报告: {} ===", filename);
        println!("总句子数: {}", self.total_sentences);
        println!("对话句子: {} ({:.2}%)", self.dialogue_count, self.percentages().dialogue);
        println!("心理描写: {} ({:.2}%)", self.inner_monologue_count, self.percentages().inner_monologue);
        println!("场景描写: {} ({:.2}%)", self.scene_description_count, self.percentages().scene_description);
        println!("时间推进: {} ({:.2}%)", self.time_progression_count, self.percentages().time_progression);
        println!("情节转折: {} ({:.2}%)", self.plot_turn_count, self.percentages().plot_turn);
        println!("=== 报告结束 ===\n");
    }
}

/// 百分比
#[derive(Debug)]
pub struct Percentages {
    pub dialogue: f32,
    pub inner_monologue: f32,
    pub scene_description: f32,
    pub time_progression: f32,
    pub plot_turn: f32,
}

/// 示例函数，展示如何使用解析器
pub fn example_usage() {
    println!("=== 叙事解析器示例 ===");

    // 测试对话解析
    let dialogue1 = "他说：'你好！'";
    if let Some((speaker, action, content)) = parse_dialogue_pattern(dialogue1) {
        println!("对话解析成功: 说话者='{}', 动作='{}', 内容='{}'", speaker, action, content);
    }

    // 测试心理描写
    let monologue1 = "他心想：这下糟了。";
    if let Some((character, verb, thought)) = parse_inner_monologue(monologue1) {
        println!("心理描写解析成功: 角色='{}', 动词='{}', 想法='{}'", character, verb, thought);
    }

    // 测试场景描写
    let scene1 = "月光洒在寂静的街道上。";
    if let Some(description) = parse_scene_description(scene1) {
        println!("场景描写解析成功: '{}'", description);
    }

    // 测试时间推进
    let time1 = "三天后";
    if let Some((marker, amount, unit)) = parse_time_progression(time1) {
        println!("时间推进解析成功: 标记='{}', 数量='{}', 单位='{}'", marker, amount, unit);
    }

    // 测试情节转折
    let turn1 = "然而事情并不简单";
    if let Some(turn_type) = parse_plot_turn(turn1) {
        println!("情节转折解析成功: '{}'", turn_type);
    }

    println!("=== 示例结束 ===\n");
}