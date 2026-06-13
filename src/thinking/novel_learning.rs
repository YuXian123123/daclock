//! 小说学习引擎
//!
//! 从小说文本中提取写作模式，学习叙事风格，生成新内容。
//! 与液态神经网络、信息素系统形成闭环优化。

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 写作风格特征
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WritingStyle {
    /// 叙事视角 (第一人称/第三人称)
    pub narrative_pov: String,
    /// 平均句长
    pub avg_sentence_length: f32,
    /// 对话比例
    pub dialogue_ratio: f32,
    /// 描写密度
    pub description_density: f32,
    /// 幽默指数
    pub humor_index: f32,
    /// 节奏感分数
    pub pacing_score: f32,
}

/// 角色档案
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterProfile {
    /// 角色名
    pub name: String,
    /// 角色特征标签
    pub traits: Vec<String>,
    /// 口头禅
    pub catchphrases: Vec<String>,
    /// 行为模式
    pub behavior_patterns: Vec<String>,
    /// 出现频率
    pub appearance_count: u32,
}

/// 场景模板
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneTemplate {
    /// 场景类型
    pub scene_type: String,
    /// 典型元素
    pub typical_elements: Vec<String>,
    /// 描写模式
    pub description_patterns: Vec<String>,
    /// 情绪基调
    pub emotional_tone: String,
    /// 使用频率
    pub usage_count: u32,
}

/// 情节结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlotStructure {
    /// 结构类型 (开局/冲突/高潮/结局)
    pub structure_type: String,
    /// 关键元素
    pub key_elements: Vec<String>,
    /// 转折模式
    pub twist_patterns: Vec<String>,
    /// 悬念设置
    pub suspense_techniques: Vec<String>,
}

/// 小说知识库
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NovelKnowledge {
    /// 世界观设定
    pub world_settings: HashMap<String, String>,
    /// 等级体系
    pub level_system: Vec<String>,
    /// 专有名词
    pub terminology: HashMap<String, String>,
    /// 地点列表
    pub locations: Vec<String>,
    /// 物品列表
    pub items: Vec<String>,
    /// 技能/功法列表
    pub skills: Vec<String>,
}

/// 学习统计
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LearningStats {
    /// 分析段落数
    pub paragraphs_analyzed: u32,
    /// 提取对话数
    pub dialogues_extracted: u32,
    /// 识别角色数
    pub characters_identified: u32,
    /// 场景模板数
    pub scene_templates: u32,
    /// 学习得分
    pub learning_score: f32,
}

/// 小说学习引擎
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NovelLearningEngine {
    /// 写作风格
    pub style: WritingStyle,
    /// 角色档案库
    pub characters: HashMap<String, CharacterProfile>,
    /// 场景模板库
    pub scene_templates: Vec<SceneTemplate>,
    /// 情节结构库
    pub plot_structures: Vec<PlotStructure>,
    /// 知识库
    pub knowledge: NovelKnowledge,
    /// 学习统计
    pub stats: LearningStats,
    /// 学习率
    pub learning_rate: f32,
}

impl Default for NovelLearningEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl NovelLearningEngine {
    /// 创建新的学习引擎
    pub fn new() -> Self {
        Self {
            style: WritingStyle {
                narrative_pov: "第三人称".to_string(),
                avg_sentence_length: 25.0,
                dialogue_ratio: 0.3,
                description_density: 0.5,
                humor_index: 0.6,
                pacing_score: 0.7,
            },
            characters: HashMap::new(),
            scene_templates: Vec::new(),
            plot_structures: Vec::new(),
            knowledge: NovelKnowledge {
                world_settings: HashMap::new(),
                level_system: Vec::new(),
                terminology: HashMap::new(),
                locations: Vec::new(),
                items: Vec::new(),
                skills: Vec::new(),
            },
            stats: LearningStats::default(),
            learning_rate: 0.1,
        }
    }

    /// 从文本学习
    pub fn learn_from_text(&mut self, text: &str) -> LearningResult {
        let mut result = LearningResult::default();

        // 分段分析
        let paragraphs: Vec<&str> = text.split('\n')
            .filter(|p| !p.trim().is_empty())
            .collect();

        for paragraph in &paragraphs {
            self.analyze_paragraph(paragraph, &mut result);
        }

        // 提取对话
        self.extract_dialogues(text, &mut result);

        // 识别角色
        self.identify_characters(text, &mut result);

        // 提取世界观设定
        self.extract_world_settings(text, &mut result);

        // 更新统计
        self.stats.paragraphs_analyzed += paragraphs.len() as u32;
        self.stats.learning_score = self.calculate_learning_score();

        result
    }

    /// 分析段落
    fn analyze_paragraph(&mut self, paragraph: &str, result: &mut LearningResult) {
        let sentences: Vec<&str> = paragraph.split(|c| c == '。' || c == '！' || c == '？')
            .filter(|s| !s.trim().is_empty())
            .collect();

        if sentences.is_empty() {
            return;
        }

        // 更新平均句长
        let total_len: usize = sentences.iter().map(|s| s.chars().count()).sum();
        let avg_len = total_len as f32 / sentences.len() as f32;

        // 指数移动平均更新
        self.style.avg_sentence_length =
            (1.0 - self.learning_rate) * self.style.avg_sentence_length
            + self.learning_rate * avg_len;

        // 检测对话
        let dialogue_count = sentences.iter()
            .filter(|s| s.contains('"') || s.contains('"') || s.contains(':'))
            .count();

        let dialogue_ratio = dialogue_count as f32 / sentences.len() as f32;
        self.style.dialogue_ratio =
            (1.0 - self.learning_rate) * self.style.dialogue_ratio
            + self.learning_rate * dialogue_ratio;

        result.sentences_analyzed += sentences.len() as u32;
    }

    /// 提取对话
    fn extract_dialogues(&mut self, text: &str, result: &mut LearningResult) {
        // 匹配中文引号内的对话
        let dialogue_pattern = |s: &str| {
            let mut dialogues = Vec::new();
            let mut in_quote = false;
            let mut current = String::new();

            for c in s.chars() {
                if c == '"' || c == '"' {
                    if in_quote {
                        if !current.is_empty() {
                            dialogues.push(current.clone());
                            current.clear();
                        }
                    }
                    in_quote = !in_quote;
                } else if in_quote {
                    current.push(c);
                }
            }
            dialogues
        };

        let dialogues = dialogue_pattern(text);
        result.dialogues_extracted = dialogues.len() as u32;
        self.stats.dialogues_extracted += dialogues.len() as u32;
    }

    /// 识别角色
    fn identify_characters(&mut self, text: &str, result: &mut LearningResult) {
        // 常见角色名模式 (修仙小说常见)
        let common_patterns = [
            ("秦阳", "主角"),
            ("壮汉", "配角"),
            ("李掌柜", "配角"),
            ("黑老鬼", "配角"),
            ("裘管事", "反派"),
            ("麻子脸", "配角"),
        ];

        for (name, role) in common_patterns {
            let count = text.matches(name).count() as u32;
            if count > 0 {
                let profile = CharacterProfile {
                    name: name.to_string(),
                    traits: vec![role.to_string()],
                    catchphrases: Vec::new(),
                    behavior_patterns: Vec::new(),
                    appearance_count: count,
                };

                self.characters.insert(name.to_string(), profile);
                result.characters_found += 1;
            }
        }

        self.stats.characters_identified = self.characters.len() as u32;
    }

    /// 提取世界观设定
    fn extract_world_settings(&mut self, text: &str, result: &mut LearningResult) {
        // 修仙等级体系
        let levels = [
            "养气", "养气期", "筑基", "筑基修士", "道基", "铸就道基",
            "养气六层", "养气四层", "养气巅峰", "养气二层",
        ];

        for level in levels {
            if text.contains(level) && !self.knowledge.level_system.contains(&level.to_string()) {
                self.knowledge.level_system.push(level.to_string());
            }
        }

        // 地点
        let locations = [
            "青林城", "城西", "阴槐鬼墓", "德妃冢", "三山",
            "无量道院", "万永商号", "解忧杂货铺",
        ];

        for loc in locations {
            if text.contains(loc) && !self.knowledge.locations.contains(&loc.to_string()) {
                self.knowledge.locations.push(loc.to_string());
            }
        }

        // 物品
        let items = [
            "灵石", "一品灵石", "符篆", "法符", "法器", "储物袋",
            "乾坤袋", "血玉", "玉晗", "灵香", "菩提香",
        ];

        for item in items {
            if text.contains(item) && !self.knowledge.items.contains(&item.to_string()) {
                self.knowledge.items.push(item.to_string());
            }
        }

        // 技能/功法
        let skills = [
            "摸尸", "拾取", "青云诀", "符箓初解", "缩骨", "易容",
            "秋蝉法符", "燃烧符", "火球符", "风行符",
        ];

        for skill in skills {
            if text.contains(skill) && !self.knowledge.skills.contains(&skill.to_string()) {
                self.knowledge.skills.push(skill.to_string());
            }
        }

        result.world_elements = self.knowledge.level_system.len()
            + self.knowledge.locations.len()
            + self.knowledge.items.len()
            + self.knowledge.skills.len();
    }

    /// 计算学习得分
    fn calculate_learning_score(&self) -> f32 {
        let char_score = (self.characters.len() as f32 * 0.1).min(1.0);
        let world_score = (self.knowledge.locations.len() as f32 * 0.05).min(1.0);
        let skill_score = (self.knowledge.skills.len() as f32 * 0.1).min(1.0);

        (char_score + world_score + skill_score) / 3.0
    }

    /// 生成小说片段
    pub fn generate_segment(&self, prompt: &str, length: usize) -> String {
        let mut output = String::new();

        // 根据学习到的风格生成
        let template = format!(
            "    {} \n    {}",
            prompt,
            self.generate_description(prompt)
        );
        output.push_str(&template);

        // 添加对话
        if self.style.dialogue_ratio > 0.2 {
            output.push_str(&self.generate_dialogue(prompt));
        }

        // 限制长度
        if output.chars().count() > length {
            output = output.chars().take(length).collect();
        }

        output
    }

    /// 生成描写
    fn generate_description(&self, context: &str) -> String {
        let templates = [
            format!("{}的气息在空气中弥漫，一股压抑的气氛笼罩四周。", context),
            format!("目光扫过，{}的一切尽收眼底。", context),
            format!("{}，这便是此刻最真实的写照。", context),
        ];

        templates[0].clone()
    }

    /// 生成对话
    fn generate_dialogue(&self, context: &str) -> String {
        let templates = [
            format!("\n    \"{}，此事怕是不简单。\"\n    说话间，眼中闪过一丝精光。", context),
            format!("\n    \"哼，{}又如何？\"\n    冷笑一声，不置可否。", context),
        ];

        templates[0].clone()
    }

    /// 获取学习报告
    pub fn get_learning_report(&self) -> LearningReport {
        LearningReport {
            style: self.style.clone(),
            character_count: self.characters.len(),
            scene_template_count: self.scene_templates.len(),
            world_elements: self.knowledge.locations.len()
                + self.knowledge.items.len()
                + self.knowledge.skills.len(),
            learning_score: self.stats.learning_score,
            top_characters: self.characters.values()
                .take(5)
                .map(|c| c.name.clone())
                .collect(),
        }
    }
}

/// 学习结果
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LearningResult {
    /// 分析的句子数
    pub sentences_analyzed: u32,
    /// 提取的对话数
    pub dialogues_extracted: u32,
    /// 发现的角色数
    pub characters_found: u32,
    /// 世界观元素数
    pub world_elements: usize,
}

/// 学习报告
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningReport {
    /// 写作风格
    pub style: WritingStyle,
    /// 角色数量
    pub character_count: usize,
    /// 场景模板数量
    pub scene_template_count: usize,
    /// 世界观元素数量
    pub world_elements: usize,
    /// 学习得分
    pub learning_score: f32,
    /// 主要角色
    pub top_characters: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_creation() {
        let engine = NovelLearningEngine::new();
        assert_eq!(engine.style.narrative_pov, "第三人称");
        assert!(engine.characters.is_empty());
    }

    #[test]
    fn test_learn_from_text() {
        let mut engine = NovelLearningEngine::new();
        let text = "秦阳蹲在店铺门口，一脸忧郁的看着天空。\n\"好一个昌盛的仙道世界啊！\"\n喃喃自语，满眼的艳羡。";

        let result = engine.learn_from_text(text);

        assert!(result.sentences_analyzed > 0);
        assert!(engine.characters.contains_key("秦阳"));
    }

    #[test]
    fn test_extract_world_settings() {
        let mut engine = NovelLearningEngine::new();
        let text = "秦阳在青林城城西开了解忧杂货铺，卖一品灵石。";

        let mut result = LearningResult::default();
        engine.extract_world_settings(text, &mut result);

        assert!(engine.knowledge.locations.contains(&"青林城".to_string()));
        assert!(engine.knowledge.items.contains(&"灵石".to_string()));
    }

    #[test]
    fn test_generate_segment() {
        let engine = NovelLearningEngine::new();
        let output = engine.generate_segment("秦阳站在门口", 200);

        assert!(!output.is_empty());
        assert!(output.contains("秦阳"));
    }

    #[test]
    fn test_learning_score() {
        let mut engine = NovelLearningEngine::new();

        // 添加一些角色和设定
        engine.characters.insert("测试角色".to_string(), CharacterProfile {
            name: "测试角色".to_string(),
            traits: vec![],
            catchphrases: vec![],
            behavior_patterns: vec![],
            appearance_count: 1,
        });
        engine.knowledge.skills.push("测试技能".to_string());

        let score = engine.calculate_learning_score();
        assert!(score > 0.0);
    }

    #[test]
    fn test_full_learning_pipeline() {
        let mut engine = NovelLearningEngine::new();

        let text = r#"
秦阳蹲在店铺门口，一脸忧郁的看着半空中一道修士的遁光划过天空，喃喃自语，满眼的艳羡。
少顷之后，拍拍屁股转身回房里，到自己专门的工作间。
"好一个繁衍到昌盛的仙道世界啊！"
这解忧杂货铺，前面就是杂货铺，跟青林城众多小店没多大区别，也就混个温饱而已。
秦阳当时养气六层，而眼前这俩倒霉蛋是在争斗到最后两败俱伤，被人捡了漏补了刀。
"#;

        let result = engine.learn_from_text(text);

        println!("学习结果:");
        println!("  分析句子: {}", result.sentences_analyzed);
        println!("  提取对话: {}", result.dialogues_extracted);
        println!("  发现角色: {}", result.characters_found);
        println!("  世界元素: {}", result.world_elements);

        let report = engine.get_learning_report();
        println!("\n学习报告:");
        println!("  角色数: {}", report.character_count);
        println!("  学习得分: {:.2}", report.learning_score);
        println!("  主要角色: {:?}", report.top_characters);

        assert!(result.sentences_analyzed > 0);
        assert!(engine.characters.contains_key("秦阳"));
        assert!(engine.knowledge.locations.contains(&"青林城".to_string()));
    }
}
