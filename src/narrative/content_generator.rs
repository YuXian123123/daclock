//! 小说内容生成器
//!
//! 生成完整的小说内容，包括场景描写、对话、心理活动等

use crate::narrative::million_word_novel::state_tree::StateTree;
use rand::prelude::*;
use std::collections::HashMap;

/// 小说内容生成器
pub struct NovelContentGenerator {
    /// 题材
    genre: String,
    /// 主题列表
    themes: Vec<String>,
    /// 章节计数
    chapter_count: u32,
    /// 随机数生成器
    rng: ThreadRng,
    /// 场景模板库
    scene_templates: Vec<String>,
    /// 对话模板库
    dialogue_templates: Vec<String>,
    /// 心理活动模板库
    monologue_templates: Vec<String>,
    /// 战斗场景模板库
    battle_templates: Vec<String>,
}

impl NovelContentGenerator {
    /// 创建新的内容生成器
    pub fn new(genre: &str) -> Self {
        Self {
            genre: genre.to_string(),
            themes: vec!["成长".to_string(), "冒险".to_string(), "友谊".to_string()],
            chapter_count: 0,
            rng: thread_rng(),
            scene_templates: Self::init_scene_templates(),
            dialogue_templates: Self::init_dialogue_templates(),
            monologue_templates: Self::init_monologue_templates(),
            battle_templates: Self::init_battle_templates(),
        }
    }

    /// 初始化场景模板
    fn init_scene_templates() -> Vec<String> {
        vec![
            "清晨的阳光洒落在{}，{}正{}。".to_string(),
            "夜幕降临，{}笼罩在一片寂静之中，{}独自{}。".to_string(),
            "风雨交加的{}，{}{}地{}。".to_string(),
            "在{}的深处，一道身影{}走来，正是{}。".to_string(),
            "{}的景色美不胜收，{}停下脚步，{}。".to_string(),
        ]
    }

    /// 初始化对话模板
    fn init_dialogue_templates() -> Vec<String> {
        vec![
            "\"{}，你怎么在这里？\"{}惊讶地问道。\n\"{}\"{}淡淡地说。".to_string(),
            "\"{}！\"{}大声喊道。\n\"{}\"对面传来回应。".to_string(),
            "\"{}……\"{}沉默片刻，\"{}\"".to_string(),
            "\"{}？\"{}眼中闪过一丝疑惑。\n\"{}，{}\"{}解释道。".to_string(),
            "\"{}！这不可能！\"{}惊呼。".to_string(),
        ]
    }

    /// 初始化心理活动模板
    fn init_monologue_templates() -> Vec<String> {
        vec![
            "{}心中涌起一阵{}，他明白{}。".to_string(),
            "看着{}，{}心中暗想：{}。".to_string(),
            "{}深深吸了一口气，强迫自己冷静下来。{}的想法在他脑海中盘旋。".to_string(),
            "此刻，{}的内心充满了{}，{}的念头愈发强烈。".to_string(),
        ]
    }

    /// 初始化战斗场景模板
    fn init_battle_templates() -> Vec<String> {
        vec![
            "{}眼中精光一闪，{}之力涌动，向着{}冲去！".to_string(),
            "{}挥动{}，{}的光芒照亮了整个{}。".to_string(),
            "两股力量在{}碰撞，{}感受到了巨大的冲击。".to_string(),
            "就在{}即将{}的瞬间，{}突然{}！".to_string(),
        ]
    }

    /// 生成章节标题
    pub fn generate_chapter_title(&mut self, chapter_num: u32, plot: &str) -> String {
        self.chapter_count = chapter_num;

        let titles = match self.genre.as_str() {
            "玄幻" => vec![
                "初入修途", "风云际会", "危机四伏", "突破", "传承",
                "秘境", "交锋", "觉醒", "天劫", "飞升",
            ],
            "都市" => vec![
                "初识", "风波", "抉择", "逆袭", "转折",
                "交锋", "秘密", "情愫", "危机", "新生",
            ],
            "武侠" => vec![
                "江湖初入", "剑气纵横", "恩怨", "侠义", "决战",
                "秘籍", "血仇", "归隐", "复出", "传奇",
            ],
            _ => vec![
                "开端", "发展", "转折", "高潮", "结局",
            ],
        };

        let idx = self.rng.gen_range(0..titles.len());
        titles[idx].to_string()
    }

    /// 生成章节开头
    pub fn generate_chapter_opening(&mut self, location: &str, character: &str) -> String {
        let templates = vec![
            format!(
                "{}。\n\n{}站在{}，望着远方{}。",
                self.generate_time_description(),
                character,
                location,
                self.generate_weather_description()
            ),
            format!(
                "{}, {}。\n\n{}从{}中缓缓走来，{}。",
                self.generate_weather_description(),
                self.generate_time_description(),
                character,
                location,
                self.generate_action_description()
            ),
        ];

        self.random_select(&templates)
    }

    /// 生成场景描写段落
    pub fn generate_scene_paragraph(&mut self, location: &str) -> String {
        let descriptions = vec![
            format!("{}的景色令人心旷神怡。{}", location, self.generate_atmosphere()),
            format!("{}一片{}。{}", location, self.generate_state(), self.generate_detail()),
            format!("踏入{}，一股{}扑面而来。", location, self.generate_sensation()),
        ];

        self.random_select(&descriptions)
    }

    /// 生成对话段落
    pub fn generate_dialogue_paragraph(&mut self, speaker1: &str, speaker2: &str) -> String {
        let dialogues = vec![
            format!(
                "\"{}，你可知道{}的后果？\"{}沉声问道。\n\n{}沉默片刻，缓缓说道：\"我知道，但我必须这么做。\"",
                speaker2,
                self.generate_action(),
                speaker1,
                speaker2
            ),
            format!(
                "\"{}！\"{}惊呼出声。\n\n\"{}\"{}点了点头，\"{}\"",
                self.generate_exclamation(),
                speaker1,
                self.generate_statement(),
                speaker2,
                self.generate_explanation()
            ),
            format!(
                "{}看着{}，眼中闪过一丝复杂的神色：\"{}\"\n\n{}苦笑一声：\"{}\"",
                speaker1,
                speaker2,
                self.generate_question(),
                speaker2,
                self.generate_response()
            ),
        ];

        self.random_select(&dialogues)
    }

    /// 生成心理活动段落
    pub fn generate_monologue_paragraph(&mut self, character: &str) -> String {
        let monologues = vec![
            format!(
                "{}闭上眼睛，{}的情景在脑海中不断回放。他明白，{}。",
                character,
                self.generate_memory(),
                self.generate_realization()
            ),
            format!(
                "这一刻，{}的内心充满了{}。{}的念头愈发强烈。",
                character,
                self.generate_emotion(),
                self.generate_desire()
            ),
            format!(
                "{}深深吸了一口气。{}，他暗暗下定决心：{}。",
                character,
                self.generate_thought(),
                self.generate_resolution()
            ),
        ];

        self.random_select(&monologues)
    }

    /// 生成动作描写段落
    pub fn generate_action_paragraph(&mut self, character: &str, action_type: &str) -> String {
        match action_type {
            "战斗" => self.generate_battle_paragraph(character),
            "修炼" => self.generate_cultivation_paragraph(character),
            "移动" => self.generate_movement_paragraph(character),
            _ => self.generate_general_action_paragraph(character),
        }
    }

    /// 生成战斗段落
    fn generate_battle_paragraph(&mut self, character: &str) -> String {
        let battles = vec![
            format!(
                "{}眼中精光一闪，体内{}涌动，猛然向前冲去！\n\n对手也不示弱，两人瞬间交手数十招，{}。",
                character,
                self.generate_power(),
                self.generate_battle_result()
            ),
            format!(
                "\"{}_术！\"{}低喝一声，{}向对手席卷而去。\n\n{}！",
                self.generate_skill_name(),
                character,
                self.generate_power(),
                self.generate_impact()
            ),
        ];

        self.random_select(&battles)
    }

    /// 生成修炼段落
    fn generate_cultivation_paragraph(&mut self, character: &str) -> String {
        format!(
            "{}盘膝而坐，开始运转{}。{}的气息在他周身流转，{}。\n\n不知过了多久，{}缓缓睁开眼睛，{}。",
            character,
            self.generate_method(),
            self.generate_energy(),
            self.generate_process(),
            character,
            self.generate_breakthrough()
        )
    }

    /// 生成移动段落
    fn generate_movement_paragraph(&mut self, character: &str) -> String {
        format!(
            "{}{}，{}{}。{}。",
            character,
            self.generate_movement_action(),
            self.generate_location(),
            self.generate_movement_detail(),
            self.generate_arrival()
        )
    }

    /// 生成一般动作段落
    fn generate_general_action_paragraph(&mut self, character: &str) -> String {
        format!(
            "{}{}，{}。",
            character,
            self.generate_simple_action(),
            self.generate_simple_result()
        )
    }

    /// 生成章节结尾
    pub fn generate_chapter_ending(&mut self, suspense: &str) -> String {
        let endings = vec![
            format!("然而，{}并不知道，{}……", self.random_character(), suspense),
            format!("就在这时，{}！", suspense),
            format!("{}的背后，似乎隐藏着{}……", self.random_character(), suspense),
            format!("这一切，仅仅是个开始。\n\n{}", suspense),
        ];

        self.random_select(&endings)
    }

    // ============ 辅助生成函数 ============

    fn generate_time_description(&mut self) -> String {
        let times = vec!["清晨", "正午", "黄昏", "夜深", "黎明", "午后"];
        self.random_select(&times).to_string()
    }

    fn generate_weather_description(&mut self) -> String {
        let weathers = vec![
            "天色渐明",
            "乌云密布",
            "星光点点",
            "细雨飘洒",
            "晴空万里",
        ];
        self.random_select(&weathers).to_string()
    }

    fn generate_action_description(&mut self) -> String {
        let actions = vec!["神色凝重", "若有所思", "目光坚定", "眉头紧锁"];
        self.random_select(&actions).to_string()
    }

    fn generate_atmosphere(&mut self) -> String {
        let atmospheres = vec![
            "空气中弥漫着淡淡的花香。",
            "远处传来鸟鸣声。",
            "微风吹过，树叶沙沙作响。",
            "一缕阳光穿透云层，洒落下来。",
        ];
        self.random_select(&atmospheres).to_string()
    }

    fn generate_state(&mut self) -> String {
        let states = vec!["寂静", "祥和", "肃穆", "热闹", "荒凉"];
        self.random_select(&states).to_string()
    }

    fn generate_detail(&mut self) -> String {
        let details = vec![
            "角落里，一只蝴蝶翩翩起舞。",
            "石阶上，青苔点点。",
            "墙角处，一株野花悄然绽放。",
            "远处，炊烟袅袅升起。",
        ];
        self.random_select(&details).to_string()
    }

    fn generate_sensation(&mut self) -> String {
        let sensations = vec![
            "清新的空气",
            "淡淡的花香",
            "若有若无的灵气波动",
            "历史的沧桑感",
        ];
        self.random_select(&sensations).to_string()
    }

    fn generate_action(&mut self) -> String {
        let actions = vec!["这样做", "离开", "放弃", "坚持", "出手"];
        self.random_select(&actions).to_string()
    }

    fn generate_exclamation(&mut self) -> String {
        let exclamations = vec![
            "原来如此",
            "终于来了",
            "不可能",
            "竟然是你",
            "真是天意",
        ];
        self.random_select(&exclamations).to_string()
    }

    fn generate_statement(&mut self) -> String {
        let statements = vec![
            "这是唯一的选择",
            "我已等待多时",
            "一切都是值得的",
            "终于到了这一刻",
        ];
        self.random_select(&statements).to_string()
    }

    fn generate_explanation(&mut self) -> String {
        let explanations = vec![
            "有些事，必须有人去做",
            "这就是命运的安排",
            "我们别无选择",
            "时间会证明一切",
        ];
        self.random_select(&explanations).to_string()
    }

    fn generate_question(&mut self) -> String {
        let questions = vec![
            "你真的决定了？",
            "这就是你的选择？",
            "值得吗？",
            "你后悔吗？",
        ];
        self.random_select(&questions).to_string()
    }

    fn generate_response(&mut self) -> String {
        let responses = vec![
            "从不后悔",
            "这是我的道路",
            "有些事，无怨无悔",
            "命运掌握在自己手中",
        ];
        self.random_select(&responses).to_string()
    }

    fn generate_memory(&mut self) -> String {
        let memories = vec![
            "昨日的一切", "过去的种种", "那段往事", "那些经历"];
        self.random_select(&memories).to_string()
    }

    fn generate_realization(&mut self) -> String {
        let realizations = vec![
            "有些路，必须独自走下去",
            "成长从来不会一帆风顺",
            "真正的力量来自内心",
            "责任，是无法逃避的",
        ];
        self.random_select(&realizations).to_string()
    }

    fn generate_emotion(&mut self) -> String {
        let emotions = vec!["坚定", "迷茫", "期待", "忧虑", "决心"];
        self.random_select(&emotions).to_string()
    }

    fn generate_desire(&mut self) -> String {
        let desires = vec![
            "想要变得更强",
            "渴望守护重要的人",
            "追寻真相",
            "突破自我的极限",
        ];
        self.random_select(&desires).to_string()
    }

    fn generate_thought(&mut self) -> String {
        let thoughts = vec![
            "往事如烟",
            "岁月如梭",
            "时光荏苒",
            "沧海桑田",
        ];
        self.random_select(&thoughts).to_string()
    }

    fn generate_resolution(&mut self) -> String {
        let resolutions = vec![
            "无论前方有多少艰险，我都不会退缩",
            "这一战，我必胜",
            "为了守护一切，我愿意付出一切",
            "这就是我的选择",
        ];
        self.random_select(&resolutions).to_string()
    }

    fn generate_power(&mut self) -> String {
        let powers = vec![
            "灵力", "真气", "内力", "剑意", "气势", "光芒"];
        self.random_select(&powers).to_string()
    }

    fn generate_skill_name(&mut self) -> String {
        let skills = vec![
            "破天", "碎星", "惊雷", "流星", "幻影", "玄天"];
        self.random_select(&skills).to_string()
    }

    fn generate_battle_result(&mut self) -> String {
        let results = vec![
            "双方势均力敌",
            "难分胜负",
            "各有损伤",
            "战斗进入了白热化",
        ];
        self.random_select(&results).to_string()
    }

    fn generate_impact(&mut self) -> String {
        let impacts = vec![
            "轰然巨响",
            "光华四溅",
            "气势惊人",
            "震动四方",
        ];
        self.random_select(&impacts).to_string()
    }

    fn generate_method(&mut self) -> String {
        let methods = vec![
            "心法", "功法", "法门", "秘术"];
        self.random_select(&methods).to_string()
    }

    fn generate_energy(&mut self) -> String {
        let energies = vec![
            "温热的", "清凉的", "灼热的", "温和的"];
        self.random_select(&energies).to_string()
    }

    fn generate_process(&mut self) -> String {
        let processes = vec![
            "周天运转不息",
            "渐渐融入体内",
            "充盈全身经脉",
            "滋养着丹田",
        ];
        self.random_select(&processes).to_string()
    }

    fn generate_breakthrough(&mut self) -> String {
        let breakthroughs = vec![
            "眼中闪过一丝精光",
            "气息变得更加深厚",
            "感觉到了明显的变化",
            "似乎触碰到了新的境界",
        ];
        self.random_select(&breakthroughs).to_string()
    }

    fn generate_movement_action(&mut self) -> String {
        let actions = vec!["快步前行", "飞身而起", "缓步走过", "悄然离开"];
        self.random_select(&actions).to_string()
    }

    fn generate_location(&mut self) -> String {
        let locations = vec![
            "穿过长廊", "绕过假山", "踏过石桥", "跃上屋脊"];
        self.random_select(&locations).to_string()
    }

    fn generate_movement_detail(&mut self) -> String {
        let details = vec![
            "脚步轻盈", "行动敏捷", "身影如风", "姿态从容"];
        self.random_select(&details).to_string()
    }

    fn generate_arrival(&mut self) -> String {
        let arrivals = vec![
            "终于来到了目的地",
            "远远望去，目标在望",
            "目的地近在眼前",
            "终于到达了",
        ];
        self.random_select(&arrivals).to_string()
    }

    fn generate_simple_action(&mut self) -> String {
        let actions = vec!["抬头望向天空", "深深吸了口气", "握紧了拳头", "闭上眼睛"];
        self.random_select(&actions).to_string()
    }

    fn generate_simple_result(&mut self) -> String {
        let results = vec![
            "心中已有了决定", "仿佛卸下了重担", "眼神变得更加坚定", "一切尽在不言中"];
        self.random_select(&results).to_string()
    }

    fn random_character(&mut self) -> String {
        let characters = vec!["他", "她", "主角", "对方"];
        self.random_select(&characters).to_string()
    }

    fn random_select<T: Clone>(&mut self, items: &[T]) -> T {
        if items.is_empty() {
            panic!("Cannot select from empty slice");
        }
        let idx = self.rng.gen_range(0..items.len());
        items[idx].clone()
    }
}

impl Default for NovelContentGenerator {
    fn default() -> Self {
        Self::new("玄幻")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generator_creation() {
        let generator = NovelContentGenerator::new("玄幻");
        assert_eq!(generator.genre, "玄幻");
    }

    #[test]
    fn test_chapter_title_generation() {
        let mut generator = NovelContentGenerator::new("玄幻");
        let title = generator.generate_chapter_title(1, "test");
        assert!(!title.is_empty());
    }

    #[test]
    fn test_scene_generation() {
        let mut generator = NovelContentGenerator::new("玄幻");
        let scene = generator.generate_scene_paragraph("山谷");
        assert!(!scene.is_empty());
    }
}
