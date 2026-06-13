//! 模型服务桥接器
//!
//! 与常驻内存的Python模型服务通信，避免每次推理都重新加载模型
//! 实现零延迟推理，显著提升响应速度

use serde::{Deserialize, Serialize};
use std::process::{Command, Stdio};
use std::io::{BufRead, BufReader, Write};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// 模型服务请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelServiceRequest {
    /// 动作类型
    pub action: String,
    /// 模型名称（load_model时使用）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_name: Option<String>,
    /// 是否使用CPU卸载（load_model时使用）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_cpu_offload: Option<bool>,
    /// 推理请求（generate时使用）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<super::bridge::InferenceRequest>,
}

/// 模型服务响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelServiceResponse {
    /// 状态
    pub status: String,
    /// 消息
    #[serde(default)]
    pub message: String,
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
    #[serde(default)]
    pub fps_achieved: f32,
    /// 模型是否已加载
    #[serde(default)]
    pub model_loaded: bool,
    /// 缓存大小
    #[serde(default)]
    pub cache_size: usize,
}

/// 模型服务桥接器
pub struct ModelServiceBridge {
    /// 服务进程
    process: Arc<Mutex<Option<std::process::Child>>>,
    /// Python脚本路径
    script_path: String,
    /// Python可执行文件
    python_exec: String,
    /// 是否已启动
    started: bool,
}

impl Default for ModelServiceBridge {
    fn default() -> Self {
        Self {
            process: Arc::new(Mutex::new(None)),
            script_path: "scripts/python/model_server.py".to_string(),
            python_exec: "python".to_string(),
            started: false,
        }
    }
}

impl ModelServiceBridge {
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

    /// 启动模型服务
    pub fn start(&mut self, preload_model: bool, model_name: Option<&str>, use_cpu_offload: Option<bool>) -> Result<(), String> {
        if self.started {
            return Ok(());
        }

        // 构建命令
        let mut cmd = Command::new(&self.python_exec);
        cmd.arg(&self.script_path);

        if preload_model {
            cmd.arg("--preload-model");
        }

        if let Some(model) = model_name {
            cmd.arg("--model").arg(model);
        }

        if let Some(false) = use_cpu_offload {
            cmd.arg("--no-cpu-offload");
        }

        // 设置标准输入/输出
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        // 启动进程
        let mut process = cmd.spawn()
            .map_err(|e| format!("启动模型服务失败: {}", e))?;

        // 等待服务启动
        thread::sleep(Duration::from_secs(2));

        // 检查进程是否仍在运行
        if let Some(status) = process.try_wait().map_err(|e| format!("检查进程状态失败: {}", e))? {
            if !status.success() {
                return Err("模型服务启动失败".to_string());
            }
        }

        // 保存进程句柄
        let mut process_guard = self.process.lock().unwrap();
        *process_guard = Some(process);
        self.started = true;

        Ok(())
    }

    /// 发送请求到模型服务
    fn send_request(&self, request: &ModelServiceRequest) -> Result<ModelServiceResponse, String> {
        let process_guard = self.process.lock().unwrap();
        let process = process_guard.as_ref().ok_or("模型服务未启动")?;

        let stdin = process.stdin.as_ref().ok_or("无法获取stdin")?;
        let mut stdout_reader = BufReader::new(process.stdout.as_ref().ok_or("无法获取stdout")?);

        // 序列化请求
        let request_json = serde_json::to_string(request)
            .map_err(|e| format!("序列化请求失败: {}", e))?;

        // 发送请求
        writeln!(stdin, "{}", request_json)
            .map_err(|e| format!("发送请求失败: {}", e))?;

        // 读取响应
        let mut response_line = String::new();
        let _ = stdout_reader.read_line(&mut response_line)
            .map_err(|e| format!("读取响应失败: {}", e))?;

        // 反序列化响应
        let response: ModelServiceResponse = serde_json::from_str(&response_line.trim())
            .map_err(|e| format!("反序列化响应失败: {} - 响应: {}", e, response_line))?;

        Ok(response)
    }

    /// 加载模型
    pub fn load_model(&self, model_name: &str, use_cpu_offload: Option<bool>) -> Result<ModelServiceResponse, String> {
        let request = ModelServiceRequest {
            action: "load_model".to_string(),
            model_name: Some(model_name.to_string()),
            use_cpu_offload,
            request: None,
        };
        self.send_request(&request)
    }

    /// 执行推理
    pub fn inference(&self, request: &super::bridge::InferenceRequest) -> Result<super::bridge::InferenceResult, String> {
        let service_request = ModelServiceRequest {
            action: "generate".to_string(),
            model_name: None,
            use_cpu_offload: None,
            request: Some(request.clone()),
        };

        let response = self.send_request(&service_request)?;

        // 转换为InferenceResult
        let result = super::bridge::InferenceResult {
            status: response.status,
            output_path: response.output_path,
            num_frames: response.num_frames,
            generation_time: response.generation_time,
            fps_achieved: response.fps_achieved,
        };

        Ok(result)
    }

    /// 查询服务状态
    pub fn status(&self) -> Result<ModelServiceResponse, String> {
        let request = ModelServiceRequest {
            action: "status".to_string(),
            model_name: None,
            use_cpu_offload: None,
            request: None,
        };
        self.send_request(&request)
    }

    /// 停止模型服务
    pub fn stop(&mut self) -> Result<(), String> {
        if !self.started {
            return Ok(());
        }

        // 发送退出命令
        let request = ModelServiceRequest {
            action: "quit".to_string(),
            model_name: None,
            use_cpu_offload: None,
            request: None,
        };

        let _ = self.send_request(&request);

        // 等待进程结束
        let mut process_guard = self.process.lock().unwrap();
        if let Some(mut process) = process_guard.take() {
            let _ = process.wait();
        }

        self.started = false;
        Ok(())
    }
}

impl Drop for ModelServiceBridge {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bridge_creation() {
        let bridge = ModelServiceBridge::new();
        assert!(bridge.script_path.contains("model_server.py"));
    }
}