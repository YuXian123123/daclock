//! 深度代码生成模块
//!
//! 当模板匹配失败时，启动深度生成模式：
//! 分析样本 → 归纳语法 → 设计解析算法 → 生成代码 → 编译WASM

// 实验性功能，部分API待完善后启用
#![allow(dead_code)]

use crate::probe::parser_generator::ParserBlueprint;
use crate::probe::ProbeError;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// 解析步骤类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum StepType {
    /// 识别固定模式
    RecognizePattern,
    /// 识别分隔符
    RecognizeDelimiter,
    /// 识别标记
    RecognizeMarker,
    /// 识别嵌套结构
    RecognizeNested,
    /// 转换为认知素
    TransformToCogni,
    /// 组合多个步骤
    Combine,
}

/// 一个解析步骤
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsingStep {
    /// 步骤类型
    pub step_type: StepType,
    /// 步骤描述
    pub description: String,
    /// 对应的nom组合子表达式
    pub nom_combinator: String,
    /// 参数（如分隔符、标记等）
    pub parameters: HashMap<String, String>,
}

/// 代码生成推理画布
pub struct CodegenCanvas {
    /// 所知层引用（使用 RwLock 支持并发读写）
    knowledge: Arc<RwLock<crate::probe::parser_generator::FactStore>>,
    /// 解析器构造公理
    axioms: Vec<String>,
}

impl CodegenCanvas {
    /// 创建新的代码生成画布
    ///
    /// # 参数
    /// - `knowledge`: 所知层事实库
    ///
    /// # 返回
    /// - `Ok(CodegenCanvas)`: 画布实例
    /// - `Err(ProbeError)`: 创建失败
    pub async fn new(
        knowledge: Arc<RwLock<crate::probe::parser_generator::FactStore>>,
    ) -> Result<Self, ProbeError> {
        let mut canvas = Self {
            knowledge,
            axioms: Vec::new(),
        };

        // 注入解析器构造的基本公理
        canvas.inject_parser_axioms()?;

        Ok(canvas)
    }

    /// 注入解析器构造公理
    fn inject_parser_axioms(&mut self) -> Result<(), ProbeError> {
        // 基本公理
        self.axioms
            .push("解析 = 识别模式 + 转换模式为认知素".to_string());
        self.axioms.push("模式可以递归组合".to_string());
        self.axioms
            .push("文本解析 = 在字节流上应用组合子".to_string());
        self.axioms
            .push("分隔符解析 = split(delimiter)".to_string());
        self.axioms
            .push("标记解析 = recognize(marker) + extract(content)".to_string());
        self.axioms
            .push("嵌套解析 = recognize(open) + parse_recursive + recognize(close)".to_string());

        Ok(())
    }

    /// 从样本中归纳解析算法
    ///
    /// # 参数
    /// - `blueprint`: 解析器蓝图
    /// - `sample_data`: 样本数据
    ///
    /// # 返回
    /// - `Ok(Vec<ParsingStep>)`: 解析步骤序列
    /// - `Err(ProbeError)`: 推理失败
    pub async fn infer_parsing_algorithm(
        &self,
        _blueprint: &ParserBlueprint,
        sample_data: &[u8],
    ) -> Result<Vec<ParsingStep>, ProbeError> {
        let mut steps = Vec::new();

        println!("[自噬·深度] 开始深度推理...");

        // 步骤1: 分析样本特征
        let sample_features = self.analyze_sample_features(sample_data);

        // 步骤2: 识别主要模式
        let primary_pattern = self.identify_primary_pattern(&sample_features, sample_data)?;

        // 步骤3: 根据模式生成解析步骤
        match primary_pattern.as_str() {
            "delimiter" => {
                steps = self.generate_delimiter_steps(&sample_features, sample_data)?;
            }
            "markup" => {
                steps = self.generate_markup_steps(&sample_features, sample_data)?;
            }
            "nested" => {
                steps = self.generate_nested_steps(&sample_features, sample_data)?;
            }
            _ => {
                steps = self.generate_generic_steps(&sample_features, sample_data)?;
            }
        }

        println!("[自噬·深度] 推理完成，生成 {} 个解析步骤", steps.len());

        Ok(steps)
    }

    /// 分析样本特征
    pub fn analyze_sample_features(&self, sample_data: &[u8]) -> HashMap<String, f64> {
        let mut features = HashMap::new();

        if sample_data.is_empty() {
            return features;
        }

        let text = String::from_utf8_lossy(sample_data);
        let chars: Vec<char> = text.chars().collect();

        // 特征1: 分隔符密度 (包括常见分隔符和特殊标记字符)
        let delimiter_chars = chars
            .iter()
            .filter(|c| matches!(c, ',' | '\t' | ';' | '|' | ':' | '@' | '#' | '~' | '^'))
            .count();
        features.insert(
            "delimiter_density".to_string(),
            delimiter_chars as f64 / chars.len() as f64,
        );

        // 特征2: 标记密度（特殊符号）
        let marker_chars = chars
            .iter()
            .filter(|c| matches!(c, '#' | '*' | '<' | '>' | '(' | ')' | '[' | ']'))
            .count();
        features.insert(
            "marker_density".to_string(),
            marker_chars as f64 / chars.len() as f64,
        );

        // 特征3: 括号平衡度
        let open_braces = chars
            .iter()
            .filter(|c| matches!(c, '{' | '[' | '('))
            .count();
        let close_braces = chars
            .iter()
            .filter(|c| matches!(c, '}' | ']' | ')'))
            .count();
        let brace_balance = if open_braces + close_braces > 0 {
            1.0 - (open_braces as f64 - close_braces as f64).abs()
                / (open_braces + close_braces) as f64
        } else {
            0.0
        };
        features.insert("brace_balance".to_string(), brace_balance);

        // 特征4: 换行频率
        let newline_count = chars.iter().filter(|c| **c == '\n').count();
        features.insert(
            "newline_frequency".to_string(),
            newline_count as f64 / chars.len() as f64,
        );

        // 特征5: 可打印字符比例
        let printable_count = chars
            .iter()
            .filter(|c| c.is_ascii_graphic() || c.is_ascii_whitespace())
            .count();
        features.insert(
            "printable_ratio".to_string(),
            printable_count as f64 / chars.len() as f64,
        );

        features
    }

    /// 识别主要模式
    fn identify_primary_pattern(
        &self,
        features: &HashMap<String, f64>,
        _sample_data: &[u8],
    ) -> Result<String, ProbeError> {
        let delimiter_density = features.get("delimiter_density").unwrap_or(&0.0);
        let marker_density = features.get("marker_density").unwrap_or(&0.0);
        let brace_balance = features.get("brace_balance").unwrap_or(&0.0);

        // 决策逻辑
        if *delimiter_density > 0.05 {
            return Ok("delimiter".to_string());
        }

        if *marker_density > 0.02 {
            return Ok("markup".to_string());
        }

        if *brace_balance > 0.8 {
            return Ok("nested".to_string());
        }

        Ok("generic".to_string())
    }

    /// 生成分隔符解析步骤
    fn generate_delimiter_steps(
        &self,
        _features: &HashMap<String, f64>,
        sample_data: &[u8],
    ) -> Result<Vec<ParsingStep>, ProbeError> {
        let mut steps = Vec::new();

        // 从样本中提取分隔符
        let delimiter = self.extract_delimiter(sample_data)?;

        println!("[自噬·深度] 识别到分隔符: {:?}", delimiter);

        // 步骤1: 识别分隔符
        steps.push(ParsingStep {
            step_type: StepType::RecognizeDelimiter,
            description: format!("识别分隔符 {:?}", delimiter),
            nom_combinator: format!("tag({:?})", delimiter),
            parameters: {
                let mut params = HashMap::new();
                params.insert("delimiter".to_string(), delimiter.clone());
                params
            },
        });

        // 步骤2: 分割字段
        steps.push(ParsingStep {
            step_type: StepType::TransformToCogni,
            description: "按分隔符分割字段".to_string(),
            nom_combinator: "many0(tuple((take_until(delimiter), tag(delimiter))))".to_string(),
            parameters: {
                let mut params = HashMap::new();
                params.insert("delimiter".to_string(), delimiter);
                params
            },
        });

        Ok(steps)
    }

    /// 生成标记解析步骤
    fn generate_markup_steps(
        &self,
        _features: &HashMap<String, f64>,
        sample_data: &[u8],
    ) -> Result<Vec<ParsingStep>, ProbeError> {
        let mut steps = Vec::new();

        // 从样本中提取标记
        let markers = self.extract_markers(sample_data)?;

        println!("[自噬·深度] 识别到标记: {:?}", markers);

        // 为每个标记生成解析步骤
        for (marker_type, marker) in &markers {
            steps.push(ParsingStep {
                step_type: StepType::RecognizeMarker,
                description: format!("识别{}标记: {:?}", marker_type, marker),
                nom_combinator: format!("tag({:?})", marker),
                parameters: {
                    let mut params = HashMap::new();
                    params.insert("marker_type".to_string(), marker_type.clone());
                    params.insert("marker".to_string(), marker.clone());
                    params
                },
            });
        }

        Ok(steps)
    }

    /// 生成嵌套解析步骤
    fn generate_nested_steps(
        &self,
        _features: &HashMap<String, f64>,
        sample_data: &[u8],
    ) -> Result<Vec<ParsingStep>, ProbeError> {
        let mut steps = Vec::new();

        // 从样本中提取括号对
        let brackets = self.extract_brackets(sample_data)?;

        println!("[自噬·深度] 识别到括号对: {:?}", brackets);

        // 步骤1: 识别开放括号
        steps.push(ParsingStep {
            step_type: StepType::RecognizeNested,
            description: "识别嵌套结构开始".to_string(),
            nom_combinator: "tag(open_bracket)".to_string(),
            parameters: {
                let mut params = HashMap::new();
                params.insert("open".to_string(), brackets.0.clone());
                params
            },
        });

        // 步骤2: 递归解析内容
        steps.push(ParsingStep {
            step_type: StepType::Combine,
            description: "递归解析嵌套内容".to_string(),
            nom_combinator: "recursive_parser".to_string(),
            parameters: HashMap::new(),
        });

        // 步骤3: 识别关闭括号
        steps.push(ParsingStep {
            step_type: StepType::RecognizeNested,
            description: "识别嵌套结构结束".to_string(),
            nom_combinator: "tag(close_bracket)".to_string(),
            parameters: {
                let mut params = HashMap::new();
                params.insert("close".to_string(), brackets.1.clone());
                params
            },
        });

        Ok(steps)
    }

    /// 生成通用解析步骤
    fn generate_generic_steps(
        &self,
        _features: &HashMap<String, f64>,
        _sample_data: &[u8],
    ) -> Result<Vec<ParsingStep>, ProbeError> {
        let mut steps = Vec::new();

        // 步骤1: 按行分割
        steps.push(ParsingStep {
            step_type: StepType::RecognizePattern,
            description: "按行分割文本".to_string(),
            nom_combinator: "lines()".to_string(),
            parameters: HashMap::new(),
        });

        // 步骤2: 提取每行内容
        steps.push(ParsingStep {
            step_type: StepType::TransformToCogni,
            description: "提取每行内容".to_string(),
            nom_combinator: "take_until(\"\\n\")".to_string(),
            parameters: HashMap::new(),
        });

        Ok(steps)
    }

    /// 从样本中提取分隔符
    ///
    /// 改进版：支持每行一致性验证和多字符分隔符检测
    pub fn extract_delimiter(&self, sample_data: &[u8]) -> Result<String, ProbeError> {
        let text = String::from_utf8_lossy(sample_data);

        // 步骤1: 尝试多字符分隔符检测
        if let Some(delim) = self.detect_multi_char_delimiter(&text) {
            println!("[自噬·分隔符] 检测到多字符分隔符: {:?}", delim);
            return Ok(delim);
        }

        // 步骤2: 单字符分隔符检测（带每行一致性验证）
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();

        if lines.is_empty() {
            return Err(ProbeError::Parse("样本为空".to_string()));
        }

        // 候选分隔符列表
        let candidate_chars = [',', '\t', ';', '|', ':', ' '];

        // 对每个候选分隔符，验证是否在每行都出现
        let mut valid_delimiters: Vec<(char, usize)> = Vec::new();

        for &candidate in &candidate_chars {
            let mut all_lines_have_it = true;
            let mut total_count = 0;

            for line in &lines {
                let count = line.chars().filter(|&c| c == candidate).count();
                if count == 0 {
                    all_lines_have_it = false;
                    break;
                }
                total_count += count;
            }

            if all_lines_have_it {
                valid_delimiters.push((candidate, total_count));
            }
        }

        // 如果有有效的分隔符（每行都出现），选择出现次数最多的
        if !valid_delimiters.is_empty() {
            let (best, _) = valid_delimiters
                .into_iter()
                .max_by_key(|(_, count)| *count)
                .unwrap();
            println!("[自噬·分隔符] 检测到每行一致的分隔符: {:?}", best);
            return Ok(best.to_string());
        }

        // 步骤3: 没有找到每行一致的分隔符，回退到全局频率
        println!("[自噬·分隔符] 警告：没有找到每行一致的分隔符，使用全局频率分析");

        let mut delimiter_counts: HashMap<char, usize> = HashMap::new();

        for c in text.chars() {
            if matches!(c, ',' | '\t' | ';' | '|' | ':' | ' ') {
                *delimiter_counts.entry(c).or_insert(0) += 1;
            }
        }

        // 选择出现次数最多的分隔符
        delimiter_counts
            .into_iter()
            .max_by_key(|(_, count)| *count)
            .map(|(c, _)| {
                println!(
                    "[自噬·分隔符] 使用全局最高频率分隔符: {:?}（注意：并非每行一致）",
                    c
                );
                c.to_string()
            })
            .ok_or_else(|| ProbeError::Parse("无法识别分隔符".to_string()))
    }

    /// 检测多字符分隔符
    ///
    /// 使用滑动窗口检测 "@#@"、"|#|" 等模式
    fn detect_multi_char_delimiter(&self, text: &str) -> Option<String> {
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();

        if lines.len() < 2 {
            return None;
        }

        // 常见多字符分隔符模式
        let patterns = ["@#@", "|#|", "~#~", "||", "::", ";;", "@@", "##", "**"];

        // 尝试每个模式
        for pattern in patterns {
            let mut all_lines_have_it = true;

            for line in &lines {
                if !line.contains(pattern) {
                    all_lines_have_it = false;
                    break;
                }
            }

            if all_lines_have_it {
                return Some(pattern.to_string());
            }
        }

        // 使用滑动窗口自动检测（检测重复出现的特殊字符序列）
        if let Some(first_line) = lines.first() {
            // 寻找第一个非字母数字的非空白字符序列
            let chars: Vec<char> = first_line.chars().collect();
            let mut candidate_start = 0;
            let mut in_candidate = false;
            let mut candidate = String::new();

            for (i, &c) in chars.iter().enumerate() {
                if !c.is_alphanumeric() && !c.is_whitespace() {
                    if !in_candidate {
                        candidate_start = i;
                        in_candidate = true;
                    }
                    candidate.push(c);
                } else if in_candidate && candidate.len() > 1 {
                    // 检查这个候选是否在其他行也出现
                    let mut count_in_all_lines = 0;
                    for line in &lines {
                        if line.contains(&candidate) {
                            count_in_all_lines += 1;
                        }
                    }

                    if count_in_all_lines == lines.len() {
                        return Some(candidate.clone());
                    }

                    // 重置
                    candidate.clear();
                    in_candidate = false;
                }
            }

            // 最后检查
            if candidate.len() > 1 {
                let mut count_in_all_lines = 0;
                for line in &lines {
                    if line.contains(&candidate) {
                        count_in_all_lines += 1;
                    }
                }

                if count_in_all_lines == lines.len() {
                    return Some(candidate);
                }
            }
        }

        None
    }

    /// 从样本中提取标记
    fn extract_markers(&self, sample_data: &[u8]) -> Result<HashMap<String, String>, ProbeError> {
        let text = String::from_utf8_lossy(sample_data);
        let mut markers = HashMap::new();

        // 检测标题标记
        if text.contains('#') {
            markers.insert("heading".to_string(), "#".to_string());
        }

        // 检测粗体标记
        if text.contains("**") {
            markers.insert("bold".to_string(), "**".to_string());
        } else if text.contains("((") {
            markers.insert("bold".to_string(), "((".to_string());
        }

        // 检测斜体标记
        if text.contains('*') && !text.contains("**") {
            markers.insert("italic".to_string(), "*".to_string());
        }

        // 检测其他标记
        if text.contains("<<") {
            markers.insert("custom_heading".to_string(), "<<".to_string());
        }

        if markers.is_empty() {
            markers.insert("text".to_string(), "".to_string());
        }

        Ok(markers)
    }

    /// 从样本中提取括号对
    fn extract_brackets(&self, sample_data: &[u8]) -> Result<(String, String), ProbeError> {
        let text = String::from_utf8_lossy(sample_data);

        // 检测各种括号对
        if text.contains('{') && text.contains('}') {
            return Ok(("{".to_string(), "}".to_string()));
        }
        if text.contains('[') && text.contains(']') {
            return Ok(("[".to_string(), "]".to_string()));
        }
        if text.contains('(') && text.contains(')') {
            return Ok(("(".to_string(), ")".to_string()));
        }

        Err(ProbeError::Parse("无法识别括号对".to_string()))
    }

    /// 将解析步骤编译为Rust源代码
    ///
    /// # 参数
    /// - `steps`: 解析步骤序列
    /// - `blueprint`: 解析器蓝图
    ///
    /// # 返回
    /// - `Ok(String)`: 生成的Rust源代码
    /// - `Err(ProbeError)`: 编译失败
    pub fn compile_steps_to_code(
        &self,
        steps: &[ParsingStep],
        blueprint: &ParserBlueprint,
    ) -> Result<String, ProbeError> {
        let format_name = &blueprint.format_name;

        // 生成解析函数
        let mut parser_functions = String::new();
        let mut main_parser_body = String::new();

        let default_delimiter = ",".to_string();
        let default_marker = "".to_string();
        let default_marker_type = "unknown".to_string();

        for (i, step) in steps.iter().enumerate() {
            match step.step_type {
                StepType::RecognizeDelimiter => {
                    let delimiter = step
                        .parameters
                        .get("delimiter")
                        .unwrap_or(&default_delimiter);
                    parser_functions.push_str(&format!(
                        r#"
fn parse_field_{}(input: &[u8]) -> IResult<&[u8], &[u8]> {{
    take_while(|c: u8| c != {:?} as u8 && c != b'\n')(input)
}}
"#,
                        i, delimiter
                    ));
                    main_parser_body.push_str(&format!(
                        "    let fields: Vec<&str> = text.split({:?}).collect();\n",
                        delimiter
                    ));
                }
                StepType::RecognizeMarker => {
                    let marker = step.parameters.get("marker").unwrap_or(&default_marker);
                    let marker_type = step
                        .parameters
                        .get("marker_type")
                        .unwrap_or(&default_marker_type);

                    parser_functions.push_str(&format!(
                        r#"
fn parse_{}(input: &[u8]) -> IResult<&[u8], (&[u8], &[u8])> {{
    let (input, marker) = tag({:?})(input)?;
    let (input, content) = take_while(|c: u8| c != {:?} as u8)(input)?;
    let (input, _) = tag({:?})(input)?;
    Ok((input, (marker, content)))
}}
"#,
                        marker_type,
                        marker,
                        marker.chars().next().unwrap_or(' '),
                        marker
                    ));
                }
                StepType::RecognizeNested => {
                    // 嵌套结构解析
                    parser_functions.push_str(r#"
fn parse_nested(input: &[u8]) -> IResult<&[u8], Vec<u8>> {
    let (input, _) = tag(b"{")(input)?;
    let (input, content) = take_until("}")(input)?;
    let (input, _) = tag(b"}")(input)?;
    Ok((input, content.to_vec()))
}
"#);
                }
                _ => {}
            }
        }

        // 生成完整代码
        let code = format!(
            r#"//! 自动生成的解析器: {format_name}
//!
//! 由大时钟深度代码生成器自动生成
//! 基于样本归纳的解析算法

use nom::{{IResult, bytes::complete::{{tag, take_while, take_until}}, multi::many0}};
use std::collections::HashMap;
{parser_functions}

/// 解析文本并提取结构化信息
#[no_mangle]
pub extern "C" fn parse(input: &[u8]) -> Vec<u8> {{
    // 将输入转换为文本
    let text = match std::str::from_utf8(input) {{
        Ok(t) => t,
        Err(_) => return Vec::new(),
    }};

    let mut result = HashMap::new();

{main_parser_body}

    // 将结果序列化为JSON格式
    match serde_json::to_string(&result) {{
        Ok(json) => json.into_bytes(),
        Err(_) => Vec::new(),
    }}
}}

/// 获取解析器信息
#[no_mangle]
pub extern "C" fn parser_info() -> Vec<u8> {{
    format!("{{\"name\": \"{format_name}\", \"type\": \"deep_generated\"}}").into_bytes()
}}
"#,
            format_name = format_name,
            parser_functions = parser_functions,
            main_parser_body = main_parser_body
        );

        Ok(code)
    }
}

/// 深度代码生成器
pub struct DeepCodeGenerator {
    /// 代码生成画布
    canvas: CodegenCanvas,
    /// 最大迭代次数
    max_iterations: usize,
}

impl DeepCodeGenerator {
    /// 创建新的深度代码生成器
    pub async fn new(
        knowledge: Arc<RwLock<crate::probe::parser_generator::FactStore>>,
    ) -> Result<Self, ProbeError> {
        let canvas = CodegenCanvas::new(knowledge).await?;

        Ok(Self {
            canvas,
            max_iterations: 10,
        })
    }

    /// 深度生成解析器代码
    ///
    /// # 参数
    /// - `blueprint`: 解析器蓝图
    /// - `sample_data`: 样本数据
    ///
    /// # 返回
    /// - `Ok(String)`: 生成的Rust源代码
    /// - `Err(ProbeError)`: 生成失败
    pub async fn generate(
        &self,
        blueprint: &ParserBlueprint,
        sample_data: &[u8],
    ) -> Result<String, ProbeError> {
        println!("[自噬深度] 启动深度代码生成模式");
        println!("[自噬深度] 格式: {}", blueprint.format_name);

        // 步骤1: 推理解析算法
        let steps = self
            .canvas
            .infer_parsing_algorithm(blueprint, sample_data)
            .await?;

        // 步骤2: 编译为代码
        let code = self.canvas.compile_steps_to_code(&steps, blueprint)?;

        println!("[自噬深度] 生成完成，代码行数: {}", code.lines().count());

        Ok(code)
    }

    /// 迭代验证和修正生成的代码
    ///
    /// # 参数
    /// - `initial_code`: 初始生成的代码
    /// - `test_samples`: 测试样本
    ///
    /// # 返回
    /// - `Ok(String)`: 验证通过的代码
    /// - `Err(ProbeError)`: 迭代失败
    #[allow(dead_code)]
    async fn iterative_refinement(
        &self,
        initial_code: &str,
        test_samples: &[&[u8]],
    ) -> Result<String, ProbeError> {
        let code = initial_code.to_string();

        for iteration in 1..=self.max_iterations {
            println!("[自噬深度] 第{}次迭代验证...", iteration);

            // 这里应该编译并测试代码
            // 由于环境限制，我们简化验证逻辑
            let success = self.validate_code(&code, test_samples).await?;

            if success {
                println!("[自噬深度] 第{}次迭代: 成功!", iteration);
                return Ok(code);
            }

            // 修正代码（这里简化处理）
            println!("[自噬深度] 第{}次迭代: 需要修正", iteration);
            // 实际应该根据测试结果修正代码
        }

        Err(ProbeError::Parse(format!(
            "达到最大迭代次数({}), 未能生成正确的解析器",
            self.max_iterations
        )))
    }

    /// 验证生成的代码
    async fn validate_code(&self, code: &str, _test_samples: &[&[u8]]) -> Result<bool, ProbeError> {
        // 简单的语法检查
        // 实际应该编译并运行测试

        // 检查是否包含必要的函数
        if !code.contains("#[no_mangle]") || !code.contains("pub extern \"C\" fn parse") {
            return Ok(false);
        }

        // 检查是否包含nom组合子
        if !code.contains("IResult") {
            return Ok(false);
        }

        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::parser_generator::{FactStore, SampleStats};
    use chrono::Utc;

    async fn create_test_canvas() -> CodegenCanvas {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        CodegenCanvas::new(knowledge).await.unwrap()
    }

    fn create_test_blueprint() -> ParserBlueprint {
        ParserBlueprint {
            magic: "text/custom".to_string(),
            format_name: "CustomFormat".to_string(),
            structure_hint: "Custom delimited format".to_string(),
            source_facts: vec![],
            generated_at: Utc::now(),
            sample_stats: SampleStats::from_sample(b"test"),
        }
    }

    #[tokio::test]
    async fn test_canvas_creation() {
        let canvas = create_test_canvas().await;
        assert!(!canvas.axioms.is_empty());
    }

    #[tokio::test]
    async fn test_analyze_sample_features() {
        let canvas = create_test_canvas().await;
        let sample = b"a,b,c\nd,e,f\n";

        let features = canvas.analyze_sample_features(sample);

        assert!(features.contains_key("delimiter_density"));
        assert!(*features.get("delimiter_density").unwrap() > 0.0);
    }

    #[tokio::test]
    async fn test_extract_delimiter() {
        let canvas = create_test_canvas().await;

        let sample1 = b"a,b,c";
        let delimiter1 = canvas.extract_delimiter(sample1).unwrap();
        assert_eq!(delimiter1, ",");

        let sample2 = b"a\tb\tc";
        let delimiter2 = canvas.extract_delimiter(sample2).unwrap();
        assert_eq!(delimiter2, "\t");
    }

    #[tokio::test]
    async fn test_infer_parsing_algorithm() {
        let canvas = create_test_canvas().await;
        let blueprint = create_test_blueprint();
        let sample = b"a|#|b|#|c\n";

        let steps = canvas
            .infer_parsing_algorithm(&blueprint, sample)
            .await
            .unwrap();

        assert!(!steps.is_empty());
        assert!(steps
            .iter()
            .any(|s| s.step_type == StepType::RecognizeDelimiter));
    }

    #[tokio::test]
    async fn test_compile_steps_to_code() {
        let canvas = create_test_canvas().await;
        let blueprint = create_test_blueprint();
        let sample = b"a,b,c\n";

        let steps = canvas
            .infer_parsing_algorithm(&blueprint, sample)
            .await
            .unwrap();
        let code = canvas.compile_steps_to_code(&steps, &blueprint).unwrap();

        assert!(code.contains("自动生成的解析器"));
        assert!(code.contains("#[no_mangle]"));
        assert!(code.contains("parse"));
    }

    #[tokio::test]
    async fn test_deep_code_generator() {
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let generator = DeepCodeGenerator::new(knowledge).await.unwrap();

        let blueprint = create_test_blueprint();
        let sample = b"a,b,c\n";

        let code = generator.generate(&blueprint, sample).await.unwrap();

        assert!(!code.is_empty());
        assert!(code.contains("CustomFormat"));
    }

    // ==================== 多字符分隔符检测测试 ====================

    #[tokio::test]
    async fn test_multi_char_delimiter_detection() {
        let canvas = create_test_canvas().await;

        // 测试 @#@ 分隔符
        let sample1 = b"name@#@price@#@stock\nscrewdriver@#@12.5@#@300\nhammer@#@8.0@#@150\n";
        let delimiter1 = canvas.extract_delimiter(sample1).unwrap();
        assert_eq!(delimiter1, "@#@", "应该检测到 @#@ 分隔符");

        // 测试 |#| 分隔符
        let sample2 = b"a|#|b|#|c\nd|#|e|#|f\n";
        let delimiter2 = canvas.extract_delimiter(sample2).unwrap();
        assert_eq!(delimiter2, "|#|", "应该检测到 |#| 分隔符");
    }

    #[tokio::test]
    async fn test_per_line_consistency() {
        let canvas = create_test_canvas().await;

        // 测试每行一致的逗号分隔符
        let sample1 = b"a,b,c\nd,e,f\ng,h,i\n";
        let delimiter1 = canvas.extract_delimiter(sample1).unwrap();
        assert_eq!(delimiter1, ",", "应该检测到每行一致的逗号");

        // 测试每行一致的制表符
        let sample2 = b"a\tb\tc\nd\te\tf\n";
        let delimiter2 = canvas.extract_delimiter(sample2).unwrap();
        assert_eq!(delimiter2, "\t", "应该检测到每行一致的制表符");
    }

    #[tokio::test]
    async fn test_inconsistent_delimiter_warning() {
        let canvas = create_test_canvas().await;

        // 分隔符不一致的样本：第一行用逗号，第二行用分号
        let sample = b"a,b,c\nd;e;f\n";

        // 应该仍然返回一个分隔符（回退到全局频率），但会输出警告
        let result = canvas.extract_delimiter(sample);
        assert!(result.is_ok(), "即使不一致也应该返回一个分隔符");

        // 结果应该是逗号或分号（取决于哪个出现更多）
        let delimiter = result.unwrap();
        assert!(delimiter == "," || delimiter == ";");
    }

    #[tokio::test]
    async fn test_sliding_window_delimiter() {
        let canvas = create_test_canvas().await;

        // 测试滑动窗口自动检测非常见多字符分隔符
        let sample = b"name~~price~~stock\nitem1~~100~~5\nitem2~~200~~10\n";
        let delimiter = canvas.extract_delimiter(sample).unwrap();
        // 应该检测到 ~~ 作为分隔符
        assert_eq!(delimiter, "~~", "应该通过滑动窗口检测到 ~~ 分隔符");
    }
}
