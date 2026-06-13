//! 视频生成模块
//!
//! 基于DiT + 液态神经网络的视频生成架构
//! 融合大时钟现有模块：液态神经网络、信息素系统、三层博弈
//!
//! ## 模块结构
//!
//! - `dit_core`: DiT核心实现（需要tch依赖）
//! - `consistency`: 信息素一致性控制器
//! - `vae`: 视频VAE编解码器
//! - `pipeline`: 完整生成管线
//! - `bridge`: Python推理桥接（快速原型）
//! - `model_service`: 常驻内存模型服务桥接
//!
//! ## 编译特性
//!
//! - 默认：仅编译 bridge、consistency、vae、pipeline（无tch依赖）
//! - `dit_full`：编译完整dit_core（需要安装LibTorch）

#[cfg(feature = "dit_full")]
pub mod dit_core;

pub mod consistency;
pub mod vae;
pub mod pipeline;
pub mod bridge;
pub mod model_service;

#[cfg(feature = "dit_full")]
pub use dit_core::VideoDiT;

pub use pipeline::VideoPipeline;
pub use consistency::PheromoneConsistencyController;
pub use vae::VideoVAE;
pub use bridge::{PythonBridge, InferenceRequest, InferenceResult, quick_generate};
pub use model_service::{ModelServiceBridge, ModelServiceRequest, ModelServiceResponse};
