# CogVideoX-2b 参数优化指南

**目标硬件**: RTX 3060 (12GB)  
**目标指标**: 
- 生成速度 < 30秒 (720p/16帧)
- FVD < 200
- SSIM > 0.95

## 1. 显存优化策略

### 1.1 模型量化
使用 8-bit 或 4-bit 量化可以显著减少显存占用：

```python
# 8-bit 量化
from diffusers import CogVideoXPipeline
import torch

pipeline = CogVideoXPipeline.from_pretrained(
    "THUDM/CogVideoX-2b",
    torch_dtype=torch.float16,
    variant="8bit",  # 启用8-bit量化
)

# 4-bit 量化 (进一步减少显存)
pipeline = CogVideoXPipeline.from_pretrained(
    "THUDM/CogVideoX-2b",
    torch_dtype=torch.float16,
    variant="4bit",  # 启用4-bit量化
)
```

### 1.2 CPU 卸载
当显存不足时，将部分模型组件卸载到 CPU：

```python
# 启用 CPU 卸载
pipeline.enable_model_cpu_offload()

# 启用逐层 CPU 卸载 (更节省显存)
pipeline.enable_sequential_cpu_offload()
```

### 1.3 VAE 分块处理
启用 VAE 分块以减少内存峰值：

```python
# 启用 VAE 分块处理
pipeline.vae.enable_tiling()

# 设置分块大小
pipeline.vae.tile_latent_min_size = 256
pipeline.vae.tile_overlap_factor = 0.25
```

### 1.4 混合精度训练
使用 float16 可以减少显存占用并提高速度：

```python
# 设置混合精度
pipeline.to(torch.float16)
```

## 2. 减少推理步数的技巧

### 2.1 调度器选择
不同调度器可以在更少的步数下保持质量：

```python
from diffusers import (
    CogVideoXDDIMScheduler,
    CogVideoXDPMScheduler,
    LCMScheduler
)

# DDIM 调度器 (推荐用于步数减少)
pipeline.scheduler = CogVideoXDDIMScheduler.from_config(
    pipeline.scheduler.config,
    timestep_spacing="linspace",  # 均匀时间步
    rescale_betas_zero_snr=True,  # 优化SNR
)

# DPM Solver 调度器 (高质量)
pipeline.scheduler = CogVideoXDPMScheduler.from_config(
    pipeline.scheduler.config,
    algorithm_type="dpmsolver++",
    solver_order=2,
)

# LCM 调度器 (极快推理)
pipeline.scheduler = LCMScheduler.from_config(
    pipeline.scheduler.config,
)
```

### 2.2 步数优化策略
根据质量要求选择合适的推理步数：

| 步数 | 速度 | 质量 | 适用场景 |
|------|------|------|----------|
| 8-12 | 极快 | 中等 | 快速原型、草图 |
| 15-20 | 快速 | 良好 | 常规使用 |
| 25-30 | 中等 | 优秀 | 高质量输出 |

### 2.3 提示词工程
优化提示词可以减少对高引导强度的依赖：

```python
# 高质量提示词示例
prompt = "A high-quality, detailed video of [subject], cinematic lighting, 4k resolution, professional color grading"

# 使用负面提示词减少不良效果
negative_prompt = "blurry, low quality, distorted, flickering, inconsistent lighting"
```

## 3. 推荐参数组合

### 3.1 平衡配置 (推荐)
在速度和质量之间取得平衡：

```python
# 平衡配置参数
generate_video(
    pipeline,
    prompt="Your prompt here",
    num_frames=16,           # 帧数
    num_inference_steps=20,  # 推理步数
    guidance_scale=6.0,      # 引导强度 (略低于默认值)
    fps=8,                   # 帧率
)
```

### 3.2 速度优先配置
最大化生成速度：

```python
# 速度优先配置
generate_video(
    pipeline,
    prompt="Your prompt here",
    num_frames=16,
    num_inference_steps=12,  # 减少步数
    guidance_scale=5.0,      # 降低引导强度
    fps=8,
)

# 配合使用 LCM 调度器
pipeline.scheduler = LCMScheduler.from_config(pipeline.scheduler.config)
```

### 3.3 质量优先配置
最大化生成质量：

```python
# 质量优先配置
generate_video(
    pipeline,
    prompt="Your prompt here",
    num_frames=16,
    num_inference_steps=25,  # 增加步数
    guidance_scale=7.5,      # 略高于默认值
    fps=8,
)

# 使用 DPM Solver 调度器
pipeline.scheduler = CogVideoXDPMScheduler.from_config(pipeline.scheduler.config)
```

## 4. RTX 3060 优化配置

### 4.1 显存管理
针对 12GB 显存的优化设置：

```python
def load_optimized_pipeline(model_name="THUDM/CogVideoX-2b"):
    """加载针对 RTX 3060 优化的管线"""
    import torch
    from diffusers import CogVideoXPipeline
    
    # 使用 float16 精度
    pipeline = CogVideoXPipeline.from_pretrained(
        model_name,
        torch_dtype=torch.float16,
    )
    
    # 启用 CPU 卸载
    pipeline.enable_model_cpu_offload()
    
    # 启用 VAE 分块
    pipeline.vae.enable_tiling()
    
    # 启用注意力切片
    pipeline.enable_attention_slicing()
    
    return pipeline
```

### 4.2 推荐参数设置
适用于 RTX 3060 的参数组合：

```python
# RTX 3060 推荐配置
optimized_params = {
    "num_frames": 16,           # 保持默认帧数
    "num_inference_steps": 15,  # 减少步数以适应硬件
    "guidance_scale": 6.0,      # 平衡引导强度
    "fps": 8,                   # 标准帧率
}
```

## 5. 性能监控

### 5.1 生成时间监控
监控生成时间以确保满足 <30 秒目标：

```python
import time

start_time = time.time()
video = pipeline(
    prompt=prompt,
    num_frames=num_frames,
    num_inference_steps=num_inference_steps,
    guidance_scale=guidance_scale,
).frames[0]
generation_time = time.time() - start_time

print(f"生成时间: {generation_time:.2f} 秒")
```

### 5.2 质量评估
使用 FVD 和 SSIM 指标评估质量：

```python
# 伪代码示例
def evaluate_video_quality(generated_video, reference_video):
    # 计算 FVD 分数
    fvd_score = calculate_fvd(generated_video, reference_video)
    
    # 计算 SSIM 分数
    ssim_score = calculate_ssim(generated_video, reference_video)
    
    return {
        "fvd": fvd_score,
        "ssim": ssim_score
    }
```

## 6. 故障排除

### 6.1 显存不足
当遇到 CUDA out of memory 错误时：

1. 启用 CPU 卸载: `pipeline.enable_model_cpu_offload()`
2. 启用 VAE 分块: `pipeline.vae.enable_tiling()`
3. 减少帧数: 从 16 帧减少到 8 帧
4. 使用量化模型: 加载 8-bit 或 4-bit 版本

### 6.2 质量问题
当生成质量不满足要求时：

1. 增加推理步数: 从 15 步增加到 20-25 步
2. 调整引导强度: 在 5.0-8.0 范围内调整
3. 优化提示词: 使用更详细、更具体的描述
4. 更换调度器: 尝试 DPM Solver 或 DDIM 调度器

---

**注意**: 这些参数建议需要根据具体硬件和使用场景进行调整。建议在实际使用中进行 A/B 测试以找到最适合的参数组合。
