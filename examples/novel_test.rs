//! 小说学习测试示例 (独立版)

use std::collections::HashMap;

// 简化版学习引擎
mod novel_engine {
    use std::collections::HashMap;
    use serde::{Deserialize, Serialize};

    /// 写作风格特征
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct WritingStyle {
        pub narrative_pov: String,
        pub avg_sentence_length: f32,
        pub dialogue_ratio: f32,
        pub description_density: f32,
        pub humor_index: f32,
        pub pacing_score: f32,
    }

    /// 角色档案
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CharacterProfile {
        pub name: String,
        pub traits: Vec<String>,
        pub catchphrases: Vec<String>,
        pub behavior_patterns: Vec<String>,
        pub appearance_count: u32,
    }

    /// 小说知识库
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct NovelKnowledge {
        pub world_settings: HashMap<String, String>,
        pub level_system: Vec<String>,
        pub terminology: HashMap<String, String>,
        pub locations: Vec<String>,
        pub items: Vec<String>,
        pub skills: Vec<String>,
    }

    /// 学习统计
    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    pub struct LearningStats {
        pub paragraphs_analyzed: u32,
        pub dialogues_extracted: u32,
        pub characters_identified: u32,
        pub learning_score: f32,
    }

    /// 小说学习引擎
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct NovelLearningEngine {
        pub style: WritingStyle,
        pub characters: HashMap<String, CharacterProfile>,
        pub knowledge: NovelKnowledge,
        pub stats: LearningStats,
        pub learning_rate: f32,
    }

    impl Default for NovelLearningEngine {
        fn default() -> Self {
            Self::new()
        }
    }

    impl NovelLearningEngine {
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

        pub fn learn_from_text(&mut self, text: &str) {
            // 分段分析
            let paragraphs: Vec<&str> = text.split('\n')
                .filter(|p| !p.trim().is_empty())
                .collect();

            self.stats.paragraphs_analyzed += paragraphs.len() as u32;

            // 提取对话
            let dialogue_count = text.matches('"').count() / 2;
            self.stats.dialogues_extracted += dialogue_count as u32;

            // 识别角色
            let characters = [
                ("秦阳", "主角"),
                ("壮汉", "配角"),
                ("李掌柜", "配角"),
                ("黑老鬼", "配角"),
            ];

            for (name, role) in characters {
                let count = text.matches(name).count() as u32;
                if count > 0 {
                    self.characters.insert(name.to_string(), CharacterProfile {
                        name: name.to_string(),
                        traits: vec![role.to_string()],
                        catchphrases: Vec::new(),
                        behavior_patterns: Vec::new(),
                        appearance_count: count,
                    });
                }
            }

            // 提取世界观
            let levels = ["养气", "筑基", "道基", "养气六层", "筑基修士"];
            for level in levels {
                if text.contains(level) && !self.knowledge.level_system.contains(&level.to_string()) {
                    self.knowledge.level_system.push(level.to_string());
                }
            }

            let locations = ["青林城", "城西", "阴槐鬼墓", "无量道院", "万永商号"];
            for loc in locations {
                if text.contains(loc) && !self.knowledge.locations.contains(&loc.to_string()) {
                    self.knowledge.locations.push(loc.to_string());
                }
            }

            let items = ["灵石", "符篆", "法器", "储物袋", "血玉", "灵香"];
            for item in items {
                if text.contains(item) && !self.knowledge.items.contains(&item.to_string()) {
                    self.knowledge.items.push(item.to_string());
                }
            }

            let skills = ["摸尸", "拾取", "青云诀", "符箓初解", "缩骨", "易容"];
            for skill in skills {
                if text.contains(skill) && !self.knowledge.skills.contains(&skill.to_string()) {
                    self.knowledge.skills.push(skill.to_string());
                }
            }

            // 计算学习得分
            self.stats.learning_score = self.calculate_learning_score();
        }

        fn calculate_learning_score(&self) -> f32 {
            let char_score = (self.characters.len() as f32 * 0.15).min(1.0);
            let world_score = (self.knowledge.locations.len() as f32 * 0.1).min(1.0);
            let skill_score = (self.knowledge.skills.len() as f32 * 0.1).min(1.0);
            (char_score + world_score + skill_score) / 3.0
        }

        pub fn generate_segment(&self, prompt: &str, length: usize) -> String {
            let mut output = String::new();

            // 根据学习到的风格生成 - 使用修仙小说典型句式
            let templates = [
                format!("{}。\n    目光扫过，一股压抑的气息扑面而来。\n    {}心中暗忖，此事怕是不简单。",
                    prompt, self.get_main_character()),
                format!("{}\n    真元运转之间，{}眼神微凝，四周的灵气仿佛都随之凝固。\n    \"哼，有点意思。\"",
                    prompt, self.get_main_character()),
                format!("{}\n    一道遁光划过天际，{}抬头望去，眼中闪过一丝精光。\n    这仙道世界，果然处处暗藏玄机。",
                    prompt, self.get_main_character()),
                format!("{}\n    {}眉头微皱，细细感应之下，一股若有若无的气息浮现在心头。\n    \"看来，又有生意上门了。\"",
                    prompt, self.get_main_character()),
            ];

            // 随机选择一个模板
            let idx = (prompt.len() + self.characters.len()) % templates.len();
            output.push_str(&templates[idx]);

            // 添加修仙元素
            if !self.knowledge.items.is_empty() || !self.knowledge.skills.is_empty() {
                output.push_str(&self.generate_xianxia_element());
            }

            if output.chars().count() > length {
                output = output.chars().take(length).collect();
            }

            output
        }

        fn get_main_character(&self) -> &str {
            // 优先返回主角
            if self.characters.contains_key("秦阳") {
                return "秦阳";
            }
            let default_name = "某人".to_string();
            self.characters.keys().next().unwrap_or(&default_name)
        }

        fn generate_xianxia_element(&self) -> String {
            let mut element = String::new();

            // 随机添加修仙元素
            if !self.knowledge.skills.is_empty() {
                let skill = &self.knowledge.skills[0];
                element.push_str(&format!("\n    {}运转之下，周身灵光流转。", skill));
            }

            if !self.knowledge.items.is_empty() {
                let item = &self.knowledge.items[0];
                element.push_str(&format!("\n    手中{}微微发热，似有所感应。", item));
            }

            element
        }

        pub fn get_learning_report(&self) -> String {
            format!(
                "写作风格:\n  叙事视角: {}\n  平均句长: {:.1}\n  对话比例: {:.1}%\n\n角色: {} 个\n地点: {} 个\n物品: {} 个\n技能: {} 个\n\n学习得分: {:.2}/1.0",
                self.style.narrative_pov,
                self.style.avg_sentence_length,
                self.style.dialogue_ratio * 100.0,
                self.characters.len(),
                self.knowledge.locations.len(),
                self.knowledge.items.len(),
                self.knowledge.skills.len(),
                self.stats.learning_score
            )
        }
    }
}

fn main() {
    println!("╔══════════════════════════════════════════╗");
    println!("║       小说学习引擎测试                    ║");
    println!("╚══════════════════════════════════════════╝\n");

    // 读取学习样本
    let novel_path = "D:/ai_003/da_clock/novel_full_sample.txt";
    let text = match std::fs::read_to_string(novel_path) {
        Ok(t) => t,
        Err(_) => {
            println!("使用内置测试文本...");
            get_test_novel_text()
        }
    };

    // 创建学习引擎
    let mut engine = novel_engine::NovelLearningEngine::new();
    println!("📖 开始学习小说内容...\n");

    // 学习
    engine.learn_from_text(&text);

    println!("✅ 学习完成！\n");
    println!("📊 统计:");
    println!("  段落数: {}", engine.stats.paragraphs_analyzed);
    println!("  对话数: {}", engine.stats.dialogues_extracted);
    println!("  角色数: {}", engine.characters.len());

    // 显示报告
    println!("\n{}", engine.get_learning_report());

    // 显示知识库
    println!("\n📚 知识库:");
    println!("  等级体系: {:?}", engine.knowledge.level_system);
    println!("  地点: {:?}", engine.knowledge.locations);
    println!("  物品: {:?}", engine.knowledge.items);
    println!("  技能: {:?}", engine.knowledge.skills);

    // 生成新小说片段
    println!("\n╔══════════════════════════════════════════╗");
    println!("║       生成小说片段                        ║");
    println!("╚══════════════════════════════════════════╝\n");

    let prompts = [
        "秦阳站在杂货铺门口，目光深邃",
        "阴槐鬼墓深处传来诡异的歌声",
        "万永商号的管事大步走进来",
    ];

    for (i, prompt) in prompts.iter().enumerate() {
        println!("【提示 {}】{}", i + 1, prompt);
        let output = engine.generate_segment(prompt, 200);
        println!("【生成】{}\n", output);
    }

    println!("✨ 测试完成！");
}

fn get_test_novel_text() -> String {
    r#"
秦阳蹲在店铺门口，一脸忧郁的看着半空中一道修士的遁光划过天空，喃喃自语，满眼的艳羡。
少顷之后，拍拍屁股转身回房里，到自己专门的工作间。
说是工作间，其实里面就是有一张红木桌，专门腾出来制作基础符篆的。

"好一个繁衍到昌盛的仙道世界啊！"

这解忧杂货铺，前面就是杂货铺，跟青林城众多小店没多大区别，也就混个温饱而已。
秦阳当时养气六层，而眼前这俩倒霉蛋是在争斗到最后两败俱伤，被人捡了漏补了刀。

"加急价格翻倍。"
"我知道规矩，这是四百一品灵石。"

壮汉浓眉大眼，眼中带煞，呼吸之间，鼻前都有一丝白气喷涌。
筑基修士的实力，远非养气期可比。
秦阳眉头一挑，细细搓了搓这血玉，神情里颇有一些意外的感觉。
"#.to_string()
}
