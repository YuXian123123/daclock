//! 叙事句型模式解析模块
//!
//! 提供小说特有句型的解析函数，用于从小说文本中提取结构化信息。
//! 包括对话解析、场景描写、人物心理描写等小说特有模式。

/// 解析对话模式
///
/// # 参数
/// - `input`: 输入字符串
///
/// # 返回
/// - `Some((speaker, action, content))`: 解析成功，返回说话者、动作和对话内容
/// - `None`: 模式不匹配
///
/// # 示例
/// - `"他说：'你好！'"` → `Some(("他", "说", "你好！"))`
/// - `"小明问道：\"你在哪里？\""` → `Some(("小明", "问道", "你在哪里？"))`
/// - `"额娘笑着对她说：珠珠，明日你就要去看望你的姑姑"` → `Some(("额娘", "说", "珠珠，明日你就要去看望你的姑姑"))`
pub fn parse_dialogue_pattern(input: &str) -> Option<(String, String, String)> {
    // 支持的中文引号类型
    let quote_pairs = vec![
        ("“", "”"),
        ("\"", "\""),
        ("'", "'"),
        ("「", "」"),
        ("『", "』"),
    ];

    // 常见对话动作词
    let dialogue_verbs = vec![
        "说", "说道", "问", "问道", "喊道", "叫道", "回答说", "回答道",
        "解释", "解释道", "表示", "表示道", "提醒", "提醒道", "警告", "警告道",
        "笑", "笑着说", "笑道", "哭", "哭着说", "哭道",
        "问", "问道", "答", "答道", "回答", "回答道",
        "想", "心想", "暗道", "默念", "念道",
        "正色道", "轻声道", "低声道", "大声道", "冷声道",
        "叹道", "感叹道", "惊道", "惊讶道",
    ];

    // 首先尝试引号格式
    for (open_quote, close_quote) in quote_pairs.iter() {
        if let Some(start) = input.find(open_quote) {
            if let Some(end) = input[start + open_quote.len()..].find(close_quote) {
                let quote_end = start + open_quote.len() + end + close_quote.len();

                // 提取对话内容
                let content = input[start + open_quote.len()..start + open_quote.len() + end].trim().to_string();

                // 提取引号前的部分，寻找说话者和动作
                let before_quote = &input[..start];

                // 尝试找到对话动词
                for verb in dialogue_verbs.iter() {
                    if let Some(verb_pos) = before_quote.rfind(verb) {
                        // 提取动词及前面的主语
                        let before_verb = before_quote[..verb_pos].trim();

                        // 尝试提取说话者
                        let speaker = if before_verb.is_empty() {
                            // 如果没有明显的说话者，可能是上下文延续
                            "".to_string()
                        } else {
                            // 提取最后一个逗号、句号或冒号后的部分作为说话者
                            let delimiters = ["，", "。", "：", "、", "；"];
                            let mut speaker_start = 0;
                            for delimiter in delimiters.iter() {
                                if let Some(pos) = before_verb.rfind(delimiter) {
                                    if pos > speaker_start {
                                        speaker_start = pos + delimiter.len();
                                    }
                                }
                            }

                            before_verb[speaker_start..].trim().to_string()
                        };

                        if !content.is_empty() {
                            return Some((speaker, verb.to_string(), content));
                        }
                    }
                }
            }
        }
    }

    // 尝试冒号格式（很多网络小说使用这种格式）
    // 例如："额娘笑着对她说：珠珠，明日你就要去看望你的姑姑"
    if let Some(colon_pos) = input.rfind("：") {
        let after_colon = &input[colon_pos + "：".len()..];
        let before_colon = &input[..colon_pos];

        // 检查冒号前是否有对话动词
        for verb in dialogue_verbs.iter() {
            if let Some(verb_pos) = before_colon.rfind(verb) {
                let before_verb = before_colon[..verb_pos].trim();

                // 提取说话者
                let speaker = if before_verb.is_empty() {
                    "".to_string()
                } else {
                    // 提取最后一个逗号、句号后的部分作为说话者
                    let delimiters = ["，", "。", "、", "；"];
                    let mut speaker_start = 0;
                    for delimiter in delimiters.iter() {
                        if let Some(pos) = before_verb.rfind(delimiter) {
                            if pos > speaker_start {
                                speaker_start = pos + delimiter.len();
                            }
                        }
                    }

                    before_verb[speaker_start..].trim().to_string()
                };

                // 提取对话内容（到句号、问号、感叹号为止）
                let content_end_chars = ['。', '！', '？', ';'];
                let content = if let Some(end_pos) = after_colon.find(|c: char| content_end_chars.contains(&c)) {
                    after_colon[..end_pos].trim().to_string()
                } else {
                    after_colon.trim().to_string()
                };

                if !content.is_empty() && content.len() > 3 {  // 对话内容至少要有几个字
                    return Some((speaker, verb.to_string(), content));
                }
            }
        }
    }

    None
}

/// 解析心理描写模式
///
/// # 参数
/// - `input`: 输入字符串
///
/// # 返回
/// - `Some((character, thought_verb, thought_content))`: 解析成功，返回角色、心理动词和心理内容
/// - `None`: 模式不匹配
///
/// # 示例
/// - `"他心想：这下糟了。"` → `Some(("他", "心想", "这下糟了"))`
/// - `"她感到一阵不安。"` → `Some(("她", "感到", "一阵不安"))`
pub fn parse_inner_monologue(input: &str) -> Option<(String, String, String)> {
    // 常见心理动词
    let thought_verbs = vec![
        "心想", "想", "觉得", "感到", "感觉", "认为", "以为", "暗想",
        "思忖", "思考", "琢磨", "寻思", "暗忖", "暗道", "暗念",
    ];

    for verb in thought_verbs.iter() {
        if let Some(pos) = input.find(verb) {
            let after_verb = &input[pos + verb.len()..];

            // 清理标点
            let thought_content = after_verb
                .trim()
                .trim_start_matches(|c: char| c == '：' || c == ':' || c == '，' || c == ',')
                .trim_end_matches(|c: char| "，。、！？".contains(c))
                .to_string();

            if !thought_content.is_empty() {
                // 提取动词前的角色
                let before_verb = &input[..pos];
                let character = before_verb
                    .trim()
                    .rsplit(|c: char| c.is_whitespace() || "，。、：；".contains(c))
                    .next()
                    .unwrap_or("")
                    .to_string();

                return Some((character, verb.to_string(), thought_content));
            }
        }
    }

    None
}

/// 解析场景描写模式
///
/// # 参数
/// - `input`: 输入字符串
///
/// # 返回
/// - `Option<String>`: 如果包含场景描写词汇，返回清理后的文本
///
/// # 示例
/// - `"月光洒在寂静的街道上。"` → `Some("月光洒在寂静的街道上")`
/// - `"房间里弥漫着陈旧的气息。"` → `Some("房间里弥漫着陈旧的气息")`
pub fn parse_scene_description(input: &str) -> Option<String> {
    // 常见场景描写词汇
    let scene_keywords = vec![
        "月光", "阳光", "灯光", "微光", "光芒",
        "街道", "房间", "屋子", "房屋", "建筑", "楼", "房子",
        "弥漫", "充满", "笼罩", "洒在", "照在", "映在",
        "寂静", "安静", "宁静", "喧嚣", "热闹", "繁忙",
        "空气", "气息", "氛围", "气氛", "环境", "景象",
        "秋天", "春天", "夏天", "冬天", "清晨", "夜晚", "黄昏", "午后",
        "山", "水", "树", "花", "草", "雨", "雪", "风", "云",
    ];

    // 检查是否包含场景关键词
    let has_scene_keyword = scene_keywords.iter().any(|keyword| input.contains(keyword));

    if has_scene_keyword {
        // 清理标点
        let cleaned = input
            .trim()
            .trim_end_matches(|c: char| "，。、！？".contains(c))
            .to_string();

        Some(cleaned)
    } else {
        None
    }
}

/// 解析时间推进模式
///
/// # 参数
/// - `input`: 输入字符串
///
/// # 返回
/// - `Some((time_marker, amount, unit))`: 解析成功，返回时间标记、数量和时间单位
///
/// # 示例
/// - `"三天后"` → `Some(("后", "三", "天"))`
/// - `"第二天早晨"` → `Some(("第二天", "", "早晨"))`
pub fn parse_time_progression(input: &str) -> Option<(String, String, String)> {
    // 时间推进模式
    let time_patterns = vec![
        ("后", vec!["天", "年", "月", "日", "小时", "分钟", "秒"]),
        ("后", vec!["天", "年", "月", "日"]),
        ("之后", vec!["天", "年", "月", "日"]),
        ("过后", vec!["天", "年", "月", "日"]),
        ("前", vec!["天", "年", "月", "日"]),
        ("之前", vec!["天", "年", "月", "日"]),
        ("以前", vec!["天", "年", "月", "日"]),
    ];

    // 特殊时间标记
    let special_time_markers = vec![
        "第二天", "第三天", "几天后", "数年后", "多年后",
        "早晨", "中午", "下午", "晚上", "深夜", "午夜",
        "春天", "夏天", "秋天", "冬天",
        "清晨", "黄昏", "傍晚", "黎明",
    ];

    // 检查特殊时间标记
    for marker in special_time_markers.iter() {
        if input.contains(marker) {
            return Some((marker.to_string(), "".to_string(), "".to_string()));
        }
    }

    // 检查时间推进模式
    for (marker, units) in time_patterns.iter() {
        for unit in units.iter() {
            let pattern = format!("{}{}", marker, unit);
            if let Some(pos) = input.find(&pattern) {
                // 尝试提取数量
                if pos > 0 {
                    let before_marker = &input[..pos];
                    // 提取数字部分
                    let mut number_end = before_marker.len();
                    let mut number_start = number_end;

                    // 反向查找数字
                    let chars: Vec<char> = before_marker.chars().collect();
                    for i in (0..chars.len()).rev() {
                        if chars[i].is_numeric() {
                            number_start = i;
                        } else if number_start < number_end {
                            // 找到非数字字符，停止
                            break;
                        }
                    }

                    if number_start < number_end {
                        let amount = before_marker[number_start..number_end].to_string();
                        return Some((marker.to_string(), amount, unit.to_string()));
                    } else {
                        return Some((marker.to_string(), "".to_string(), unit.to_string()));
                    }
                }
            }
        }
    }

    None
}

/// 解析转折标记
///
/// # 参数
/// - `input`: 输入字符串
///
/// # 返回
/// - `Some(turn_type)`: 解析成功，返回转折类型
///
/// # 示例
/// - `"然而"` → `Some("然而")`
/// - `"但是"` → `Some("但是")`
/// - `"就在这时"` → `Some("就在这时")`
pub fn parse_plot_turn(input: &str) -> Option<String> {
    let turn_markers = vec![
        "然而", "但是", "可是", "不过", "却", "反而", "反倒",
        "突然", "忽然", "猛地", "骤然",
        "就在这时", "此刻", "这时", "那时", "此刻",
        "没想到", "岂料", "不料", "谁知",
        "于是", "因此", "所以", "故而",
        "尽管", "虽然", "纵使", "即使",
        "如果", "假如", "倘若", "要是",
        "因为", "由于",
        "结果", "最终", "最后", "终于",
    ];

    for marker in turn_markers.iter() {
        if input.starts_with(marker) || input.contains(&format!(" {}", marker)) {
            return Some(marker.to_string());
        }
    }

    None
}

/// 测试函数 - 验证解析器的准确性
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dialogue_parsing() {
        // 测试中文对话
        let test_cases = vec![
            ("他说：'你好！'", Some(("他".to_string(), "说".to_string(), "你好！".to_string()))),
            ("小明问道：\"你在哪里？\"", Some(("小明".to_string(), "问道".to_string(), "你在哪里？".to_string()))),
            ("她哭着说：'不要离开我。'", Some(("她".to_string(), "哭着说".to_string(), "不要离开我。".to_string()))),
            ("'这是一个测试。'", None), // 缺少说话者和动词
        ];

        for (input, expected) in test_cases {
            let result = parse_dialogue_pattern(input);
            assert_eq!(result, expected, "测试失败: {}", input);
        }
    }

    #[test]
    fn test_inner_monologue() {
        let test_cases = vec![
            ("他心想：这下糟了。", Some(("他".to_string(), "心想".to_string(), "这下糟了".to_string()))),
            ("她感到一阵不安。", Some(("她".to_string(), "感到".to_string(), "一阵不安".to_string()))),
            ("我暗想：这是怎么回事？", Some(("我".to_string(), "暗想".to_string(), "这是怎么回事？".to_string()))),
            ("这是一个普通的句子。", None),
        ];

        for (input, expected) in test_cases {
            let result = parse_inner_monologue(input);
            assert_eq!(result, expected, "测试失败: {}", input);
        }
    }

    #[test]
    fn test_scene_description() {
        let test_cases = vec![
            ("月光洒在寂静的街道上。", Some("月光洒在寂静的街道上".to_string())),
            ("房间里弥漫着陈旧的气息。", Some("房间里弥漫着陈旧的气息".to_string())),
            ("这是一个简单的陈述。", None),
            ("阳光明媚的春天。", Some("阳光明媚的春天".to_string())),
        ];

        for (input, expected) in test_cases {
            let result = parse_scene_description(input);
            assert_eq!(result, expected, "测试失败: {}", input);
        }
    }

    #[test]
    fn test_time_progression() {
        let test_cases = vec![
            ("三天后", Some(("后".to_string(), "三".to_string(), "天".to_string()))),
            ("第二天早晨", Some(("第二天".to_string(), "".to_string(), "".to_string()))),
            ("数年后", Some(("数年后".to_string(), "".to_string(), "".to_string()))),
            ("普通的句子", None),
        ];

        for (input, expected) in test_cases {
            let result = parse_time_progression(input);
            assert_eq!(result, expected, "测试失败: {}", input);
        }
    }

    #[test]
    fn test_plot_turn() {
        let test_cases = vec![
            ("然而事情并不简单", Some("然而".to_string())),
            ("就在这时，门开了", Some("就在这时".to_string())),
            ("因为下雨，所以他没来", Some("因为".to_string())),
            ("普通的句子开头", None),
        ];

        for (input, expected) in test_cases {
            let result = parse_plot_turn(input);
            assert_eq!(result, expected, "测试失败: {}", input);
        }
    }
}