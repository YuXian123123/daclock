//! 命令系统模块
//!
//! 提供统一的命令注册、智能调度和意图解析功能。
//!
//! # 核心组件
//!
//! - [`registry::CommandRegistry`] - 命令注册表，管理所有命令定义
//! - [`scheduler::CommandScheduler`] - 智能调度器，根据用户输入规划命令序列
//!
//! # 使用示例
//!
//! ```
//! use command::{CommandRegistry, CommandScheduler};
//!
//! // 创建调度器（自动发现所有命令）
//! let scheduler = CommandScheduler::new();
//!
//! // 从自然语言输入生成命令计划
//! let plan = scheduler.plan_from_input("学习一下D盘的训练数据然后分析架构");
//!
//! // 查看规划结果
//! println!("{}", plan.format());
//! ```

pub mod registry;
pub mod scheduler;

pub use registry::{CommandCategory, CommandDefinition, CommandRegistry, IntentTrigger, ParamDef, ParamType};
pub use scheduler::{CommandExecution, CommandPlan, CommandResult, CommandScheduler, CommandStep};
