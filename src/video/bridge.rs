//! Python推理桥接
//!
//! 提供与Python diffusers库的桥接能力
//! 用于快速原型验证和测试

use serde::{Deserialize, Serialize};
use std::process::Command;
use std::path::Path;

/// 推理请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceRequest {
    /// 文本提示
    pub prompt: String,
    /// 输出路径
    pub output_path: String,
    /// 帧数
    #[serde(default = "default_frames")]
    pub num_frames: usize,
    /// 推理步数
    #[serde(default = "default_steps")]
    pub num_inference_steps: usize,
    /// 引导强度
    #[serde(default = "default_guidance")]
    pub guidance_scale: f32,
    /// 模型名称
    #[serde(default = "default_model")]
    pub model: String,
    /// 随机种子
    pub seed: Option<u64>,
}

fn default_frames() -> usize { 16 }
fn default_steps() -> usize { 20 }
fn default_guidance() -> f32 { 7.0 }
fn default_model() -> String { "THUDM/CogVideoX-2b".to_string() }

impl Default for InferenceRequest {
    fn default() -> Self {
        Self {
            prompt: String::new(),
            output_path: "output.mp4".to_string(),
            num_frames: 16,
            num_inference_steps: 20,
            guidance_scale: 7.0,
            model: default_model(),
            seed: None,
        }
    }
}

/// 推理结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceResult {
    /// 状态
    pub status: String,
    /// 输出路径
    #[serde(default)]
    pub output_path: String,
    /// 帧数
    #[serde(default)]
    pub num_frames: usize,
    /// 生成时间（秒）
    #[serde(default)]
    pub generation_time: f32,
    /// 实际FPS
    #[serde(rename = "fps_achieved", default)]
    pub fps_achieved: f32,
}

/// 基准测试结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkResult {
    /// 测试用例编号
    pub test_case: usize,
    /// 提示词
    pub prompt: String,
    /// 推理结果
    #[serde(flatten)]
    pub result: InferenceResult,
}

/// Python桥接器
pub struct PythonBridge {
    /// Python脚本路径
    script_path: String,
    /// Python可执行文件
    python_exec: String,
}

impl Default for PythonBridge {
    fn default() -> Self {
        Self {
            script_path: "scripts/python/inference.py".to_string(),
            python_exec: "python".to_string(),
        }
    }
}

impl PythonBridge {
    /// 创建新的桥接器
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置脚本路径
    pub fn with_script_path(mut self, path: &str) -> Self {
        self.script_path = path.to_string();
        self
    }

    /// 设置Python可执行文件
    pub fn with_python(mut self, python: &str) -> Self {
        self.python_exec = python.to_string();
        self
    }

    /// 检查Python环境
    pub fn check_environment(&self) -> Result<bool, String> {
        let output = Command::new(&self.python_exec)
            .arg("--version")
            .output()
            .map_err(|e| format!("Python检查失败: {}", e))?;

        if output.status.success() {
            let version = String::from_utf8_lossy(&output.stdout);
            println!("[INFO] Python版本: {}", version.trim());
            Ok(true)
        } else {
            Err("Python未安装或不可用".to_string())
        }
    }

    /// 检查脚本是否存在
    pub fn check_script(&self) -> Result<bool, String> {
        if Path::new(&self.script_path).exists() {
            Ok(true)
        } else {
            Err(format!("脚本不存在: {}", self.script_path))
        }
    }

    /// 执行推理
    pub fn inference(&self, request: &InferenceRequest) -> Result<InferenceResult, String> {
        // 构建命令
        let mut cmd = Command::new(&self.python_exec);
        cmd.arg(&self.script_path)
            .arg("--prompt").arg(&request.prompt)
            .arg("--output").arg(&request.output_path)
            .arg("--frames").arg(request.num_frames.to_string())
            .arg("--steps").arg(request.num_inference_steps.to_string())
            .arg("--guidance").arg(request.guidance_scale.to_string())
            .arg("--model").arg(&request.model);

        if let Some(seed) = request.seed {
            cmd.arg("--seed").arg(seed.to_string());
        }

        // 执行
        let output = cmd.output()
            .map_err(|e| format!("执行失败: {}", e))?;

        // 检查状态
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("推理失败: {}", stderr));
        }

        // 解析结果
        let stdout = String::from_utf8_lossy(&output.stdout);
        let result: InferenceResult = serde_json::from_str(&stdout)
            .map_err(|e| format!("结果解析失败: {} - 输出: {}", e, stdout))?;

        Ok(result)
    }

    /// 运行基准测试
    pub fn benchmark(&self, model: &str, num_frames: usize, steps: usize) -> Result<Vec<BenchmarkResult>, String> {
        let output = Command::new(&self.python_exec)
            .arg(&self.script_path)
            .arg("--model").arg(model)
            .arg("--frames").arg(num_frames.to_string())
            .arg("--steps").arg(steps.to_string())
            .arg("--benchmark")
            .output()
            .map_err(|e| format!("基准测试失败: {}", e))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("基准测试失败: {}", stderr));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let results: serde_json::Value = serde_json::from_str(&stdout)
            .map_err(|e| format!("结果解析失败: {}", e))?;

        let benchmark_results = results["benchmark_results"]
            .as_array()
            .ok_or("无效的基准测试结果")?
            .iter()
            .map(|v| serde_json::from_value(v.clone()).unwrap())
            .collect();

        Ok(benchmark_results)
    }
}

/// 快速生成函数
pub fn quick_generate(prompt: &str, output_path: &str) -> Result<InferenceResult, String> {
    let bridge = PythonBridge::new();
    let request = InferenceRequest {
        prompt: prompt.to_string(),
        output_path: output_path.to_string(),
        ..Default::default()
    };
    bridge.inference(&request)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bridge_creation() {
        let bridge = PythonBridge::new();
        assert!(bridge.script_path.contains("inference.py"));
    }

    #[test]
    fn test_request_default() {
        let request = InferenceRequest::default();
        assert_eq!(request.num_frames, 16);
        assert_eq!(request.num_inference_steps, 20);
    }
}
