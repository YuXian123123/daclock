//! 示例：使用常驻内存模型服务进行视频生成
//!
//! 展示如何使用ModelServiceBridge与Python常驻服务通信

use da_clock::video::{ModelServiceBridge, InferenceRequest};

fn main() -> Result<(), String> {
    // 创建模型服务桥接器
    let mut bridge = ModelServiceBridge::new()
        .with_script_path("scripts/python/model_server.py");

    // 启动服务并预加载模型
    println!("启动模型服务并预加载模型...");
    bridge.start(true, Some("THUDM/CogVideoX-2b"), None)?;

    // 查询服务状态
    println!("查询服务状态...");
    let status = bridge.status()?;
    println!("服务状态: {:?}", status);

    // 执行推理
    println!("执行视频生成推理...");
    let request = InferenceRequest {
        prompt: "A beautiful sunset over the ocean".to_string(),
        output_path: "sunset_output.mp4".to_string(),
        num_frames: 8,
        num_inference_steps: 10,
        guidance_scale: 7.0,
        model: "THUDM/CogVideoX-2b".to_string(),
        seed: Some(42),
    };

    let result = bridge.inference(&request)?;
    println!("生成结果: {:?}", result);

    // 再次查询服务状态
    println!("再次查询服务状态...");
    let status = bridge.status()?;
    println!("服务状态: {:?}", status);

    // 停止服务
    println!("停止模型服务...");
    bridge.stop()?;

    println!("完成!");
    Ok(())
}