//! 大时钟核心模块
//!
//! 协调认知素解析、推理画布和表达渲染的完整流水线。

// 部分API待集成阶段启用
#![allow(dead_code)]

use crate::canvas::types::InferenceMode;
use crate::canvas::{Canvas, CanvasConfig, CanvasError};
use crate::cognis::{parse_cognis, CognisParser};
use crate::expression::CanvasOutput;
use crate::expression::{
    parse_command, ExpressionRenderer, OutputStyle, UserCommand, VerbosityLevel,
};
use crate::law::LawLibrary;
use crate::probe::parser_generator::FactStore;
use std::sync::{Arc, RwLock};
use tokio::io;
use tokio::io::{AsyncBufReadExt, BufReader};

/// 大时钟系统
pub struct DaClock {
    /// 法则库
    law_library: LawLibrary,
    /// 所知层（使用 RwLock 支持并发读写）
    knowledge: Arc<RwLock<FactStore>>,
    /// 认知素解析器（保持实体 ID 连续性）
    cognis_parser: CognisParser,
    /// 表达渲染器
    renderer: ExpressionRenderer,
    /// 推理模式
    inference_mode: InferenceMode,
}

impl DaClock {
    /// 初始化大时钟系统
    pub async fn init() -> anyhow::Result<Self> {
        let law_library = LawLibrary::new()?;
        let knowledge = Arc::new(RwLock::new(FactStore::default()));
        let cognis_parser = CognisParser::with_grammar_rules();
        let renderer = ExpressionRenderer::default_renderer();

        Ok(Self {
            law_library,
            knowledge,
            cognis_parser,
            renderer,
            inference_mode: InferenceMode::default(),
        })
    }

    /// 创建带自定义配置的大时钟
    pub fn with_config(
        law_library: LawLibrary,
        knowledge: Arc<RwLock<FactStore>>,
        renderer: ExpressionRenderer,
        inference_mode: InferenceMode,
    ) -> Self {
        Self {
            law_library,
            knowledge,
            cognis_parser: CognisParser::new(),
            renderer,
            inference_mode,
        }
    }

    /// 获取法则数量
    pub fn law_count(&self) -> usize {
        self.law_library.count()
    }

    /// 设置推理模式
    pub fn with_inference_mode(mut self, mode: InferenceMode) -> Self {
        self.inference_mode = mode;
        self
    }

    /// 设置详细度等级
    pub fn with_verbosity(mut self, level: VerbosityLevel) -> Self {
        self.renderer = ExpressionRenderer::new(level, self.renderer.style);
        self
    }

    /// 设置输出风格
    pub fn with_style(mut self, style: OutputStyle) -> Self {
        self.renderer = ExpressionRenderer::new(self.renderer.verbosity, style);
        self
    }

    /// 处理单个输入并返回自然语言输出
    ///
    /// # 完整流水线
    /// 1. 认知素分解：将自然语言分解为认知素
    /// 2. 推理画布：执行推理并收集推理路径
    /// 3. 表达渲染：将推理结果转换为自然语言
    pub async fn process(&mut self, input: &str) -> anyhow::Result<String> {
        // 检查空输入
        if input.trim().is_empty() {
            return Ok("请输入您的问题。".to_string());
        }

        // Step 1: 认知素分解
        let cognis = parse_cognis(input.as_bytes())?;
        println!("[认知素] 解析出 {} 个认知素", cognis.len());
        for particle in &cognis {
            println!("  - {:?}", particle);
        }

        // Step 2: 创建推理画布并执行推理
        let config = CanvasConfig::from_question(input);
        let mut canvas = Canvas::with_config(
            Arc::clone(&self.knowledge),
            self.inference_mode.clone(),
            config,
        );

        // 执行推理
        let (inference_result, path_log) = match canvas.infer(input).await {
            Ok(result) => result,
            Err(CanvasError::SelfReferentialQuery) => {
                return Ok("抱歉，我无法回答关于自身的问题。".to_string());
            }
            Err(CanvasError::DepthExceeded) => {
                return Ok("推理深度超限，请简化您的问题。".to_string());
            }
            Err(CanvasError::InferenceFailed(reason)) => {
                return Ok(format!("推理失败: {}", reason));
            }
        };

        // Step 3: 构建画布输出并渲染
        let output = CanvasOutput::new(inference_result, canvas.nodes.clone(), path_log);

        // 渲染为自然语言
        let response = self.renderer.render(&output);

        Ok(response)
    }

    /// 运行交互式 REPL
    pub async fn run(&self) -> anyhow::Result<()> {
        let stdin = io::stdin();
        let reader = BufReader::new(stdin);
        let mut lines = reader.lines();

        println!("========================================");
        println!("DaClock 知识获取探针系统");
        println!("输入问题开始推理，Ctrl+C 退出");
        println!("========================================");
        println!();

        // 创建可变的实例用于 REPL
        let mut instance = Self {
            law_library: LawLibrary::new()?,
            knowledge: Arc::clone(&self.knowledge),
            cognis_parser: CognisParser::new(),
            renderer: ExpressionRenderer::default_renderer(),
            inference_mode: self.inference_mode.clone(),
        };

        print!("> ");

        while let Some(line) = lines.next_line().await? {
            let input = line.trim();

            if input.is_empty() {
                print!("> ");
                continue;
            }

            // 解析用户指令
            let cmd = parse_command(input);

            match cmd {
                UserCommand::SetVerbosity(level) => {
                    let new_level = VerbosityLevel::from_level(level);
                    instance.renderer = ExpressionRenderer::new(new_level, instance.renderer.style);
                    println!("已调整：输出详细度=L{}", level);
                }
                UserCommand::MoreVerbose => {
                    let current_level = instance.renderer.verbosity.level();
                    let new_level = match current_level {
                        1 => VerbosityLevel::Concise,
                        2 => VerbosityLevel::Standard,
                        3 => VerbosityLevel::Detailed,
                        4 => VerbosityLevel::Exhaustive,
                        _ => VerbosityLevel::Exhaustive,
                    };
                    instance.renderer = ExpressionRenderer::new(new_level, instance.renderer.style);
                    println!("已调整：输出详细度=L{}", new_level.level());
                }
                UserCommand::LessVerbose => {
                    let current_level = instance.renderer.verbosity.level();
                    let new_level = match current_level {
                        5 => VerbosityLevel::Detailed,
                        4 => VerbosityLevel::Standard,
                        3 => VerbosityLevel::Concise,
                        2 => VerbosityLevel::Minimal,
                        _ => VerbosityLevel::Minimal,
                    };
                    instance.renderer = ExpressionRenderer::new(new_level, instance.renderer.style);
                    println!("已调整：输出详细度=L{}", new_level.level());
                }
                UserCommand::SetStyle(style_name) => {
                    let new_style =
                        OutputStyle::from_str(&style_name).unwrap_or(OutputStyle::Neutral);
                    instance.renderer =
                        ExpressionRenderer::new(instance.renderer.verbosity, new_style);
                    println!("已调整：风格={:?}", new_style);
                }
                UserCommand::ShowSettings => {
                    println!("当前设置：");
                    println!(
                        "  详细度: L{} ({})",
                        instance.renderer.verbosity.level(),
                        instance.renderer.verbosity.description()
                    );
                    println!(
                        "  风格: {} ({:?})",
                        instance.renderer.style.name(),
                        instance.renderer.style
                    );
                    println!("  推理模式: {:?}", instance.inference_mode);
                }
                UserCommand::Query(query) => {
                    // 执行完整流水线
                    match instance.process(&query).await {
                        Ok(response) => {
                            println!("{}", response);
                            println!();
                        }
                        Err(e) => {
                            eprintln!("[错误] {}", e);
                        }
                    }
                }
            }

            print!("> ");
        }

        Ok(())
    }
}

/// 处理单个查询（便捷函数）
pub async fn query(input: &str) -> anyhow::Result<String> {
    let mut clock = DaClock::init().await?;
    clock.process(input).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_daclock_init() {
        let clock = DaClock::init().await;
        assert!(clock.is_ok(), "大时钟初始化应该成功");
    }

    #[tokio::test]
    async fn test_process_simple_query() {
        let mut clock = DaClock::init().await.unwrap();
        let result = clock.process("什么是文件格式？").await;
        assert!(result.is_ok(), "处理查询应该成功");
        let response = result.unwrap();
        assert!(!response.is_empty(), "响应不应该为空");
    }

    #[tokio::test]
    async fn test_process_empty_input() {
        let mut clock = DaClock::init().await.unwrap();
        let result = clock.process("   ").await;
        assert!(result.is_ok());
        let response = result.unwrap();
        assert!(response.contains("请输入"));
    }

    #[tokio::test]
    async fn test_self_reference_blocked() {
        let mut clock = DaClock::init().await.unwrap();
        let result = clock.process("什么是自我？").await;
        assert!(result.is_ok());
        let response = result.unwrap();
        assert!(response.contains("无法回答关于自身"));
    }

    #[tokio::test]
    async fn test_inference_mode_switching() {
        let clock = DaClock::init()
            .await
            .unwrap()
            .with_inference_mode(InferenceMode::Linear);

        assert!(matches!(clock.inference_mode, InferenceMode::Linear));
    }

    #[tokio::test]
    async fn test_verbosity_setting() {
        let clock = DaClock::init()
            .await
            .unwrap()
            .with_verbosity(VerbosityLevel::Detailed);

        assert_eq!(clock.renderer.verbosity.level(), 4);
    }

    #[tokio::test]
    async fn test_style_setting() {
        let clock = DaClock::init()
            .await
            .unwrap()
            .with_style(OutputStyle::Technical);

        assert_eq!(clock.renderer.style, OutputStyle::Technical);
    }

    #[tokio::test]
    async fn test_query_function() {
        // 使用可以识别的模式进行测试
        let result = query("苹果是水果。").await;
        assert!(result.is_ok());
    }

    #[test]
    fn test_command_parsing() {
        // 测试指令解析
        let cmd = parse_command("详细度设为2");
        assert_eq!(cmd, UserCommand::SetVerbosity(2));

        let cmd = parse_command("更详细");
        assert_eq!(cmd, UserCommand::MoreVerbose);

        let cmd = parse_command("简洁一点");
        assert_eq!(cmd, UserCommand::LessVerbose);

        let cmd = parse_command("技术风格");
        assert_eq!(cmd, UserCommand::SetStyle("technical".to_string()));
    }

    #[test]
    fn test_verbosity_adjustment() {
        let renderer = ExpressionRenderer::default_renderer();
        assert_eq!(renderer.verbosity.level(), 3);

        // 测试增加详细度
        let renderer = renderer.with_verbosity(VerbosityLevel::Detailed);
        assert_eq!(renderer.verbosity.level(), 4);

        // 测试减少详细度
        let renderer = renderer.with_verbosity(VerbosityLevel::Concise);
        assert_eq!(renderer.verbosity.level(), 2);
    }

    #[test]
    fn test_style_adjustment() {
        let renderer = ExpressionRenderer::default_renderer();
        assert_eq!(renderer.style, OutputStyle::Neutral);

        let renderer = renderer.with_style(OutputStyle::Technical);
        assert_eq!(renderer.style, OutputStyle::Technical);

        let renderer = renderer.with_style(OutputStyle::Narrative);
        assert_eq!(renderer.style, OutputStyle::Narrative);
    }
}
