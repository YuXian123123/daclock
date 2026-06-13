# 编译修复方案

## 一、问题诊断

### 1.1 缺失依赖

| 依赖 | 状态 | 用途 |
|------|------|------|
| `tch` | ❌ 缺失 | PyTorch绑定，DiT核心张量操作 |
| `safetensors` | ❌ 缺失 | 权重加载 |
| `tokenizers` | ❌ 缺失 | 文本编码 |

### 1.2 模块集成

| 问题 | 影响 | 解决方案 |
|------|------|----------|
| video模块未导出 | 编译不包含 | 添加到src/main.rs或lib.rs |
| tch tensor操作 | 需要LibTorch | 安装LibTorch或使用纯Rust替代 |

### 1.3 代码问题

1. `dit_core.rs` 使用 `tch::{nn, Tensor}` 但无该依赖
2. 某些方法返回值简化（待完善）
3. 硬编码路径待配置化

---

## 二、修复策略

### 策略A：添加tch依赖（推荐用于GPU）

**优点**：
- 完整的PyTorch功能
- GPU加速支持
- 可直接加载PyTorch权重

**缺点**：
- 需要安装LibTorch（~2GB）
- 编译时间长
- 跨平台配置复杂

**步骤**：
```toml
# Cargo.toml 添加
[dependencies]
tch = "0.13"
safetensors = "0.4"
```

```bash
# 安装LibTorch
# Windows: 下载 libtorch-win-shared-with-deps-*.zip
# 设置环境变量 LIBTORCH=/path/to/libtorch
```

### 策略B：使用burn-rs（推荐用于纯Rust）

**优点**：
- 纯Rust实现
- 无外部依赖
- 支持多后端（wgpu、ndarray）

**缺点**：
- 需要重写部分代码
- 权重转换复杂

**步骤**：
```toml
[dependencies]
burn = { version = "0.12", features = ["wgpu", "ndarray"] }
```

### 策略C：Python桥接（推荐用于快速验证）

**优点**：
- 直接使用diffusers库
- 快速原型验证
- 无需重新实现

**缺点**：
- 跨语言调用复杂
- 性能有开销

**步骤**：
1. 创建Python推理脚本
2. Rust通过FFI或进程调用
3. 结果通过文件/管道传递

---

## 三、推荐方案：混合架构

### 3.1 第一阶段：Python原型（快速验证）

```python
# scripts/python_inference.py
from diffusers import CogVideoXPipeline
import torch
import sys
import json

def generate_video(prompt, output_path, num_frames=16):
    pipeline = CogVideoXPipeline.from_pretrained(
        "THUDM/CogVideoX-2b",  # 使用较小模型
        torch_dtype=torch.float16,
    )
    pipeline.enable_model_cpu_offload()
    pipeline.vae.enable_tiling()

    video = pipeline(
        prompt=prompt,
        num_frames=num_frames,
        num_inference_steps=20,
    ).frames[0]

    from diffusers.utils import export_to_video
    export_to_video(video, output_path, fps=8)

    return {"status": "success", "path": output_path}

if __name__ == "__main__":
    prompt = sys.argv[1]
    output = sys.argv[2]
    result = generate_video(prompt, output)
    print(json.dumps(result))
```

### 3.2 第二阶段：Rust实现（性能优化）

保留当前代码结构，待LibTorch配置完成后启用。

### 3.3 第三阶段：融合大时钟特性

```rust
// 最终目标架构
pub struct EnhancedVideoPipeline {
    // 基础管线
    base_pipeline: VideoPipeline,
    // 液态神经网络时间建模
    liquid_temporal: LiquidNetwork,
    // 信息素一致性控制
    pheromone_controller: PheromoneField,
    // 三层博弈质量优化
    quality_game: TrinityGameEngine,
}
```

---

## 四、立即行动项

### 4.1 创建Python推理脚本（优先级P0）

```bash
# 创建Python推理环境
mkdir -p scripts/python
touch scripts/python/inference.py
touch scripts/python/requirements.txt
```

### 4.2 添加视频模块到主项目

```rust
// src/main.rs 或 lib.rs
pub mod video;
```

### 4.3 创建桥接接口

```rust
// src/video/bridge.rs
use std::process::Command;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct InferenceRequest {
    pub prompt: String,
    pub output_path: String,
    pub num_frames: usize,
}

#[derive(Deserialize)]
pub struct InferenceResult {
    pub status: String,
    pub path: String,
}

pub fn python_inference(request: InferenceRequest) -> Result<InferenceResult, String> {
    let output = Command::new("python")
        .arg("scripts/python/inference.py")
        .arg(&request.prompt)
        .arg(&request.output_path)
        .output()
        .map_err(|e| e.to_string())?;

    let result: InferenceResult = serde_json::from_slice(&output.stdout)
        .map_err(|e| e.to_string())?;

    Ok(result)
}
```

---

## 五、下一步

1. [ ] 创建Python推理脚本
2. [ ] 测试Python推理流程
3. [ ] 创建Rust桥接模块
4. [ ] 集成到VideoPipeline
5. [ ] 配置LibTorch（可选）

---

**这是第10轮循环任务的核心文档！**
