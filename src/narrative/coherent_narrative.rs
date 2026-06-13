//! 连贯叙事生成器
//!
//! 生成情节连贯、人物一致的小说内容

use rand::prelude::*;
use std::collections::HashMap;

/// 故事状态 - 跟踪剧情发展
#[derive(Debug, Clone)]
pub struct StoryState {
    /// 当前章节
    pub current_chapter: u32,
    /// 主角名字
    pub protagonist: String,
    /// 当前位置
    pub current_location: String,
    /// 已遇见的角色
    pub met_characters: Vec<String>,
    /// 当前目标
    pub current_goal: String,
    /// 故事阶段 (0-10)
    pub story_phase: u8,
    /// 冲突等级 (0-10)
    pub conflict_level: u8,
    /// 紧张度
    pub tension: u8,
}

impl Default for StoryState {
    fn default() -> Self {
        Self {
            current_chapter: 0,
            protagonist: "林轩".to_string(),
            current_location: "青云山".to_string(),
            met_characters: vec![],
            current_goal: "探索修仙之道".to_string(),
            story_phase: 0,
            conflict_level: 1,
            tension: 1,
        }
    }
}

/// 连贯叙事生成器
pub struct CoherentNarrativeGenerator {
    /// 题材
    genre: String,
    /// 随机数生成器
    rng: ThreadRng,
    /// 故事状态
    story_state: StoryState,
    /// 世界设定
    world_settings: HashMap<String, Vec<String>>,
    /// 角色设定
    character_profiles: HashMap<String, CharacterProfile>,
}

/// 角色档案
#[derive(Debug, Clone)]
struct CharacterProfile {
    name: String,
    role: CharacterRole,
    personality: String,
    first_appearance: Option<u32>,
}

#[derive(Debug, Clone)]
enum CharacterRole {
    Protagonist,
    Mentor,
    Rival,
    Ally,
    Antagonist,
    Mystery,
}

impl CoherentNarrativeGenerator {
    /// 创建新的生成器
    pub fn new(genre: &str) -> Self {
        let mut generator = Self {
            genre: genre.to_string(),
            rng: thread_rng(),
            story_state: StoryState::default(),
            world_settings: HashMap::new(),
            character_profiles: HashMap::new(),
        };

        generator.init_world_settings();
        generator.init_characters();
        generator
    }

    /// 初始化世界设定
    fn init_world_settings(&mut self) {
        self.world_settings.insert(
            "locations".to_string(),
            vec![
                "青云山".to_string(), "玄天宗".to_string(), "幽冥谷".to_string(),
                "星辰海".to_string(), "古神遗迹".to_string(), "天机阁".to_string(),
                "万剑峰".to_string(), "灵药园".to_string(), "秘境深处".to_string(),
            ],
        );

        self.world_settings.insert(
            "powers".to_string(),
            vec![
                "灵力".to_string(), "真气".to_string(), "剑意".to_string(),
                "玄气".to_string(), "星辰之力".to_string(), "混沌之气".to_string(),
            ],
        );
    }

    /// 初始化角色
    fn init_characters(&mut self) {
        self.character_profiles.insert(
            "林轩".to_string(),
            CharacterProfile {
                name: "林轩".to_string(),
                role: CharacterRole::Protagonist,
                personality: "坚韧不拔，内心善良，追求正义".to_string(),
                first_appearance: Some(1),
            },
        );

        self.character_profiles.insert(
            "苏瑶".to_string(),
            CharacterProfile {
                name: "苏瑶".to_string(),
                role: CharacterRole::Ally,
                personality: "聪慧机敏，外冷内热".to_string(),
                first_appearance: None,
            },
        );

        self.character_profiles.insert(
            "陈长老".to_string(),
            CharacterProfile {
                name: "陈长老".to_string(),
                role: CharacterRole::Mentor,
                personality: "德高望重，深不可测".to_string(),
                first_appearance: None,
            },
        );

        self.character_profiles.insert(
            "黑袍人".to_string(),
            CharacterProfile {
                name: "黑袍人".to_string(),
                role: CharacterRole::Mystery,
                personality: "神秘莫测，目的不明".to_string(),
                first_appearance: None,
            },
        );
    }

    /// 生成完整的章节内容
    pub fn generate_chapter(&mut self, chapter_num: u32, target_words: u32) -> String {
        self.story_state.current_chapter = chapter_num;

        // 更新故事阶段
        self.story_state.story_phase = ((chapter_num - 1) * 2).min(10) as u8;

        // 生成章节标题
        let title = self.generate_chapter_title(chapter_num);

        // 生成章节内容
        let mut content = format!("第{}章 {}\n\n", chapter_num, title);
        content.push_str(&"─".repeat(40));
        content.push_str("\n\n");

        // 章节开头 - 设定场景
        content.push_str(&self.generate_chapter_opening());
        content.push_str("\n\n");

        // 主要内容 - 根据故事阶段生成不同内容
        let paragraphs_needed = (target_words / 150).max(10) as usize;
        for i in 0..paragraphs_needed {
            let paragraph = self.generate_paragraph(i, paragraphs_needed);
            content.push_str(&paragraph);
            content.push_str("\n\n");
        }

        // 章节结尾 - 留悬念
        content.push_str(&self.generate_chapter_ending());

        content
    }

    /// 生成章节标题
    fn generate_chapter_title(&mut self, chapter_num: u32) -> String {
        let titles = match self.story_state.story_phase {
            0..=2 => vec!["初入修途", "青云山下", "入宗考验", "拜师学艺"],
            3..=4 => vec!["风云际会", "危机初现", "秘境开启", "初露锋芒"],
            5..=6 => vec!["逆境成长", "突破瓶颈", "惊天秘密", "生死考验"],
            7..=8 => vec! ["风云变幻", "决战前夕", "真相大白", "破釜沉舟"],
            _ => vec!["终极之战", "飞升之路", "新的开始", "传奇落幕"],
        };

        let idx = self.rng.gen_range(0..titles.len());
        titles[idx].to_string()
    }

    /// 生成章节开头
    fn generate_chapter_opening(&mut self) -> String {
        let location = self.select_location();
        self.story_state.current_location = location.clone();

        let time = self.select_time();
        let weather = self.select_weather();
        let protagonist = self.story_state.protagonist.clone();

        // 先生成所有需要的内容，避免借用冲突
        let scene_desc = self.generate_scene_description();
        let stance = self.generate_stance();
        let action = self.generate_action();
        let inner_state = self.generate_inner_state();
        let movement = self.generate_movement();
        let dest_desc = self.generate_destination_description();
        let intention = self.generate_intention();

        let openings = vec![
            format!(
                "{}{}，{}。\n\n{}站在{}之巅，{}。他{}，心中{}。",
                time, weather, scene_desc,
                protagonist, location,
                stance,
                action, inner_state
            ),
            format!(
                "{}, {}。\n\n{}从{}中走来，{}。前方{}，他{}。",
                weather, time,
                protagonist, location,
                movement,
                dest_desc,
                intention
            ),
        ];

        self.random_select(&openings)
    }

    /// 生成段落
    fn generate_paragraph(&mut self, index: usize, total: usize) -> String {
        let position = index as f32 / total as f32;

        // 根据段落位置决定内容类型
        match position {
            p if p < 0.3 => self.generate_exploration_paragraph(),
            p if p < 0.5 => self.generate_interaction_paragraph(),
            p if p < 0.7 => self.generate_conflict_paragraph(),
            p if p < 0.85 => self.generate_development_paragraph(),
            _ => self.generate_transition_paragraph(),
        }
    }

    /// 生成探索段落
    fn generate_exploration_paragraph(&mut self) -> String {
        let location = self.story_state.current_location.clone();
        let protagonist = self.story_state.protagonist.clone();

        // 先生成所有内容
        let careful_obs = self.generate_careful_observation();
        let env_detail = self.generate_environment_detail();
        let scent_energy = self.generate_scent_or_energy();
        let sensory_detail = self.generate_sensory_detail();
        let atmosphere = self.generate_atmosphere();
        let thought = self.generate_thought();

        let paragraphs = vec![
            format!(
                "{}缓步走进{}，{}。四周{}，空气中{}。",
                protagonist, location,
                careful_obs,
                env_detail,
                scent_energy
            ),
            format!(
                "{}停下脚步，仔细观察四周。{}，{}。他心中暗想：{}。",
                protagonist,
                sensory_detail,
                atmosphere,
                thought
            ),
        ];

        self.random_select(&paragraphs)
    }

    /// 生成互动段落
    fn generate_interaction_paragraph(&mut self) -> String {
        let protagonist = self.story_state.protagonist.clone();
        let other = self.select_other_character();

        // 记录角色出场
        if !self.story_state.met_characters.contains(&other) {
            self.story_state.met_characters.push(other.clone());
        }

        // 先生成所有内容
        let direction = self.generate_direction();
        let greeting = self.generate_greeting();
        let reaction = self.generate_reaction();
        let response = self.generate_response_dialogue();
        let call = self.generate_call();
        let approach = self.generate_approach();
        let statement = self.generate_statement();

        let paragraphs = vec![
            format!(
                "忽然，一道身影从{}走出，正是{}。\n\n\"{}\"{}沉声说道。\n\n{}停下脚步，{}：\"{}\"",
                direction, other,
                greeting, other,
                protagonist, reaction,
                response
            ),
            format!(
                "\"{}\"一个熟悉的声音传来。\n\n{}转身，看到{}正{}走来。\n\n\"{}\"{}。",
                call, protagonist, other,
                approach,
                statement, protagonist
            ),
        ];

        self.random_select(&paragraphs)
    }

    /// 生成冲突段落
    fn generate_conflict_paragraph(&mut self) -> String {
        let protagonist = self.story_state.protagonist.clone();

        // 增加紧张度
        self.story_state.tension = (self.story_state.tension + 1).min(10);

        // 先生成所有内容
        let sudden_event = self.generate_sudden_event();
        let defensive_action = self.generate_defensive_action();
        let power_desc = self.generate_power_description();
        let combat_action = self.generate_combat_action();
        let warning = self.generate_warning();
        let sound_desc = self.generate_sound_description();
        let threat_desc = self.generate_threat_description();
        let quick_thought = self.generate_quick_thought();

        let paragraphs = vec![
            format!(
                "就在这时，{}！{}眼神一凝，{}。\n\n{}他{}。",
                sudden_event,
                protagonist,
                defensive_action,
                power_desc,
                combat_action
            ),
            format!(
                "\"{}！\"一声{}响起。\n\n{}猛然转身，只见{}。\n\n他心中一凛：{}",
                warning,
                sound_desc,
                protagonist,
                threat_desc,
                quick_thought
            ),
        ];

        self.random_select(&paragraphs)
    }

    /// 生成发展段落
    fn generate_development_paragraph(&mut self) -> String {
        let protagonist = self.story_state.protagonist.clone();

        // 先生成所有内容
        let meditation_state = self.generate_meditation_state();
        let truth_type = self.generate_truth_type();
        let realization = self.generate_realization();
        let breakthrough_feeling = self.generate_breakthrough_feeling();
        let energy_type = self.generate_energy_type();
        let transformation = self.generate_transformation();
        let achievement = self.generate_achievement();

        let paragraphs = vec![
            format!(
                "{}闭上眼睛，{}。{}的领悟在他心中逐渐清晰。\n\n原来{}。",
                protagonist,
                meditation_state,
                truth_type,
                realization
            ),
            format!(
                "这一刻，{}感受到了{}。{}的气息在他体内流转，{}。\n\n终于{}！",
                protagonist,
                breakthrough_feeling,
                energy_type,
                transformation,
                achievement
            ),
        ];

        self.random_select(&paragraphs)
    }

    /// 生成过渡段落
    fn generate_transition_paragraph(&mut self) -> String {
        let protagonist = self.story_state.protagonist.clone();

        // 先生成所有内容
        let composure = self.generate_composure_action();
        let mood = self.generate_mood_description();
        let next_step = self.generate_next_step();
        let time_passage = self.generate_time_passage();
        let determination = self.generate_determination();
        let new_direction = self.generate_new_direction();

        let paragraphs = vec![
            format!(
                "{}深吸一口气，{}。{}，他知道{}。",
                protagonist,
                composure,
                mood,
                next_step
            ),
            format!(
                "时间流逝，{}。\n\n{}站起身来，{}，向着{}走去。",
                time_passage,
                protagonist,
                determination,
                new_direction
            ),
        ];

        self.random_select(&paragraphs)
    }

    /// 生成章节结尾
    fn generate_chapter_ending(&mut self) -> String {
        let protagonist = self.story_state.protagonist.clone();
        let next_event = self.generate_suspense();

        // 先生成所有内容
        let ominous_sign = self.generate_ominous_sign();
        let sudden_revelation = self.generate_sudden_revelation();
        let direction = self.generate_direction();
        let complex_emotion = self.generate_complex_emotion();

        let endings = vec![
            format!(
                "然而，{}并不知道，{}。{}，正悄然酝酿。",
                protagonist, next_event,
                ominous_sign
            ),
            format!(
                "就在{}以为一切结束之时，{}！\n\n{}！",
                protagonist, next_event,
                sudden_revelation
            ),
            format!(
                "{}望着{}，眼中闪过一丝{}。\n\n这一切，仅仅是个开始……",
                protagonist,
                direction,
                complex_emotion
            ),
        ];

        self.random_select(&endings)
    }

    // ============ 辅助生成函数 ============

    fn select_location(&mut self) -> String {
        let locations = self.world_settings.get("locations").unwrap().clone();
        self.random_select(&locations).clone()
    }

    fn select_time(&mut self) -> String {
        let times = vec!["清晨", "正午时分", "黄昏", "夜幕降临", "黎明"];
        self.random_select(&times).to_string()
    }

    fn select_weather(&mut self) -> String {
        let weathers = vec![
            "阳光明媚", "乌云密布", "细雨纷纷", "星光璀璨", "薄雾笼罩",
        ];
        self.random_select(&weathers).to_string()
    }

    fn select_other_character(&mut self) -> String {
        let characters = vec!["苏瑶", "陈长老", "神秘老者", "白衣少女", "黑袍人"];
        self.random_select(&characters).to_string()
    }

    fn generate_scene_description(&mut self) -> String {
        let descriptions = vec![
            "灵气充沛", "山风习习", "云雾缭绕", "景色宜人",
        ];
        self.random_select(&descriptions).to_string()
    }

    fn generate_stance(&mut self) -> String {
        let stances = vec![
            "负手而立", "盘膝而坐", "凝视远方", "沉思不语",
        ];
        self.random_select(&stances).to_string()
    }

    fn generate_action(&mut self) -> String {
        let actions = vec![
            "缓缓睁开双眼", "轻轻握紧拳头", "深吸一口气", "眉头微皱",
        ];
        self.random_select(&actions).to_string()
    }

    fn generate_inner_state(&mut self) -> String {
        let states = vec![
            "涌起一阵期待", "充满坚定", "有些迷茫", "隐隐感到不安",
        ];
        self.random_select(&states).to_string()
    }

    fn generate_movement(&mut self) -> String {
        let movements = vec![
            "步伐稳健", "身影飘忽", "脚踩云雾", "行动从容",
        ];
        self.random_select(&movements).to_string()
    }

    fn generate_destination_description(&mut self) -> String {
        let descriptions = vec![
            "隐约可见一座古老建筑", "是一片开阔的平台", "有一道神秘的光芒", "仿佛有什么在等待",
        ];
        self.random_select(&descriptions).to_string()
    }

    fn generate_intention(&mut self) -> String {
        let intentions = vec![
            "要去一探究竟", "心中升起一股探索的冲动", "决定继续前进", "隐隐感到这正是他要找的地方",
        ];
        self.random_select(&intentions).to_string()
    }

    fn generate_careful_observation(&mut self) -> String {
        let observations = vec![
            "仔细观察着四周的动静", "感受着这里独特的气息", "心中暗自警惕", "眼中闪过一丝好奇",
        ];
        self.random_select(&observations).to_string()
    }

    fn generate_environment_detail(&mut self) -> String {
        let details = vec![
            "古木参天，灵草遍地", "石壁上刻满了神秘的符文", "有淡淡的荧光流转", "寂静得只能听到自己的心跳",
        ];
        self.random_select(&details).to_string()
    }

    fn generate_scent_or_energy(&mut self) -> String {
        let descriptions = vec![
            "弥漫着淡淡的灵气", "有一股清新的草木香", "流转着若有若无的能量波动", "飘散着古老的气息",
        ];
        self.random_select(&descriptions).to_string()
    }

    fn generate_sensory_detail(&mut self) -> String {
        let details = vec![
            "耳边传来细微的风声", "脚下的石阶有些湿润", "眼前浮现出一道淡淡的光影", "空气中似乎有什么在流动",
        ];
        self.random_select(&details).to_string()
    }

    fn generate_atmosphere(&mut self) -> String {
        let atmospheres = vec![
            "一股莫名的压力笼罩着他", "仿佛有什么在暗中窥视", "这里的一切都透着古怪", "却又意外地平静",
        ];
        self.random_select(&atmospheres).to_string()
    }

    fn generate_thought(&mut self) -> String {
        let thoughts = vec![
            "这里究竟隐藏着什么秘密", "必须小心行事", "也许答案就在前方", "这条路，我一定要走到底",
        ];
        self.random_select(&thoughts).to_string()
    }

    fn generate_direction(&mut self) -> String {
        let directions = vec!["前方", "右侧", "阴影中", "远处"];
        self.random_select(&directions).to_string()
    }

    fn generate_greeting(&mut self) -> String {
        let greetings = vec![
            "你来了", "没想到会在这里遇到你", "等你很久了", "真是巧啊",
        ];
        self.random_select(&greetings).to_string()
    }

    fn generate_reaction(&mut self) -> String {
        let reactions = vec![
            "微微一愣", "神色不变", "眼中闪过一丝惊讶", "眉头微皱",
        ];
        self.random_select(&reactions).to_string()
    }

    fn generate_response_dialogue(&mut self) -> String {
        let responses = vec![
            "你怎么会在这里", "有什么事吗", "看来我们是一样的目的", "这地方，你也知道",
        ];
        self.random_select(&responses).to_string()
    }

    fn generate_call(&mut self) -> String {
        let calls = vec!["等等", "小心", "有人", "停一下"];
        self.random_select(&calls).to_string()
    }

    fn generate_approach(&mut self) -> String {
        let approaches = vec![
            "缓步", "快步", "从阴影中", "带着神秘的微笑",
        ];
        self.random_select(&approaches).to_string()
    }

    fn generate_statement(&mut self) -> String {
        let statements = vec![
            "这里不是你该来的地方", "跟我来", "我有话要对你说", "时间不多了",
        ];
        self.random_select(&statements).to_string()
    }

    fn generate_sudden_event(&mut self) -> String {
        let events = vec![
            "一道凌厉的气息破空而来", "脚下的地面突然震动起来", "周围的空间开始扭曲", "一股强大的威压从天而降",
        ];
        self.random_select(&events).to_string()
    }

    fn generate_defensive_action(&mut self) -> String {
        let actions = vec![
            "身形一闪，躲到了一旁", "立刻运转灵力护体", "快速后退数步", "凝神戒备",
        ];
        self.random_select(&actions).to_string()
    }

    fn generate_power_description(&mut self) -> String {
        let descriptions = vec![
            "璀璨的光芒", "滚滚灵力", "剑意纵横", "狂暴的能量",
        ];
        self.random_select(&descriptions).to_string()
    }

    fn generate_combat_action(&mut self) -> String {
        let actions = vec![
            "挥出一掌，迎向那股力量", "祭出法器，准备迎战", "目光坚定，绝不退缩", "寻找着对方的破绽",
        ];
        self.random_select(&actions).to_string()
    }

    fn generate_warning(&mut self) -> String {
        let warnings = vec!["小心", "快躲开", "有埋伏", "不对劲"];
        self.random_select(&warnings).to_string()
    }

    fn generate_sound_description(&mut self) -> String {
        let descriptions = vec![
            "清脆的警告", "低沉的呼唤", "急促的喊叫", "冷冽的笑声",
        ];
        self.random_select(&descriptions).to_string()
    }

    fn generate_threat_description(&mut self) -> String {
        let descriptions = vec![
            "数道身影从暗处跃出", "一股强大的气息正在逼近", "虚空中浮现出一个模糊的身影", "地面上浮现出诡异的阵纹",
        ];
        self.random_select(&descriptions).to_string()
    }

    fn generate_quick_thought(&mut self) -> String {
        let thoughts = vec![
            "这些人是什么来头", "果然有埋伏", "看来要有一场恶战了", "必须先稳住局势",
        ];
        self.random_select(&thoughts).to_string()
    }

    fn generate_meditation_state(&mut self) -> String {
        let states = vec![
            "进入了一种玄妙的状态", "感受着体内灵力的流动", "沉浸在一片空灵之中", "心神渐渐沉淀下来",
        ];
        self.random_select(&states).to_string()
    }

    fn generate_truth_type(&mut self) -> String {
        let types = vec![
            "某种玄妙的道理", "对力量的新理解", "修炼的真谛", "关于自身的重要真相",
        ];
        self.random_select(&types).to_string()
    }

    fn generate_realization(&mut self) -> String {
        let realizations = vec![
            "修仙之路，本就是逆天而行", "真正的力量源于内心的坚定", "每一次突破，都是对自我的超越", "这就是师父所说的顿悟",
        ];
        self.random_select(&realizations).to_string()
    }

    fn generate_breakthrough_feeling(&mut self) -> String {
        let feelings = vec![
            "体内某种枷锁的松动", "境界的壁垒正在瓦解", "一股前所未有的力量觉醒", "灵力在经脉中奔涌",
        ];
        self.random_select(&feelings).to_string()
    }

    fn generate_energy_type(&mut self) -> String {
        let energies = vec![
            "温热的灵力", "清澈的真气", "磅礴的玄气", "神秘的星辰之力",
        ];
        self.random_select(&energies).to_string()
    }

    fn generate_transformation(&mut self) -> String {
        let transformations = vec![
            "滋养着他的经脉", "冲击着一个又一个瓶颈", "融入他的丹田", "改变着他的体质",
        ];
        self.random_select(&transformations).to_string()
    }

    fn generate_achievement(&mut self) -> String {
        let achievements = vec![
            "突破了", "踏入了一个新的境界", "修为更进一步", "找到了属于自己的道路",
        ];
        self.random_select(&achievements).to_string()
    }

    fn generate_composure_action(&mut self) -> String {
        let actions = vec![
            "平复着内心的波动", "让灵力在体内流转一周", "恢复了平静", "收敛起自身的气息",
        ];
        self.random_select(&actions).to_string()
    }

    fn generate_mood_description(&mut self) -> String {
        let descriptions = vec![
            "天色渐暗，远处有雷声隐隐传来", "周围的一切仿佛都静止了", "空气中弥漫着紧张的气氛", "无论前方有多少困难",
        ];
        self.random_select(&descriptions).to_string()
    }

    fn generate_next_step(&mut self) -> String {
        let steps = vec![
            "接下来要更加小心", "目的地应该不远了", "必须尽快完成使命", "还有很长的路要走",
        ];
        self.random_select(&steps).to_string()
    }

    fn generate_time_passage(&mut self) -> String {
        let passages = vec![
            "数个时辰后", "夕阳西下", "夜幕渐渐降临", "黎明到来",
        ];
        self.random_select(&passages).to_string()
    }

    fn generate_determination(&mut self) -> String {
        let determinations = vec![
            "眼中闪过坚定的光芒", "心中有了决断", "握紧了拳头", "深吸一口气",
        ];
        self.random_select(&determinations).to_string()
    }

    fn generate_new_direction(&mut self) -> String {
        let directions = vec![
            "下一个目的地", "更深处", "光芒所指的方向", "命运召唤的地方",
        ];
        self.random_select(&directions).to_string()
    }

    fn generate_suspense(&mut self) -> String {
        let suspenses = vec![
            "在遥远的某处，一场针对他的阴谋正在展开", "真正的考验才刚刚开始", "更大的危机正在逼近", "某个沉寂已久的势力开始蠢蠢欲动",
        ];
        self.random_select(&suspenses).to_string()
    }

    fn generate_ominous_sign(&mut self) -> String {
        let signs = vec![
            "天边浮现出一抹血色", "一阵莫名的寒意笼罩大地", "古老的预言开始应验", "命运的齿轮缓缓转动",
        ];
        self.random_select(&signs).to_string()
    }

    fn generate_sudden_revelation(&mut self) -> String {
        let revelations = vec![
            "一个惊天的秘密浮出水面", "真相远比想象的更加复杂", "最信任的人竟然是", "原来一切都是一场局",
        ];
        self.random_select(&revelations).to_string()
    }

    fn generate_complex_emotion(&mut self) -> String {
        let emotions = vec![
            "复杂的神色", "难以言说的情绪", "若有所思", "坚定与迷茫交织",
        ];
        self.random_select(&emotions).to_string()
    }

    fn random_select<T: Clone>(&mut self, items: &[T]) -> T {
        if items.is_empty() {
            panic!("Cannot select from empty slice");
        }
        let idx = self.rng.gen_range(0..items.len());
        items[idx].clone()
    }
}

impl Default for CoherentNarrativeGenerator {
    fn default() -> Self {
        Self::new("玄幻")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generator_creation() {
        let generator = CoherentNarrativeGenerator::new("玄幻");
        assert_eq!(generator.genre, "玄幻");
    }

    #[test]
    fn test_chapter_generation() {
        let mut generator = CoherentNarrativeGenerator::new("玄幻");
        let chapter = generator.generate_chapter(1, 500);
        assert!(chapter.contains("第1章"));
        assert!(chapter.len() > 100);
    }
}
