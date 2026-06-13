# 视频生成系统使用指南

## 快速开始

### 1. 环境准备

```bash
# 安装Python依赖
pip install torch diffusers transformers accelerate sentencepiece scikit-image opencv-python

# 验证GPU
python -c "import torch; print(f'CUDA: {torch.cuda.is_available()}, GPU: {torch.cuda.get_device_name(0)}')"
```

### 2. 基础使用

```bash
# 生成视频
python scripts/python/inference.py \
    --prompt "你的提示词" \
    --output output.mp4 \
    --frames 16 \
    --steps 8 \
    --guidance 5.0
```

### 3. 评估质量

```bash
# 评估视频质量
python scripts/python/evaluate.py output.mp4
```

---

## 推荐配置

### RTX 3060 (12GB) 最佳配置

```python
config = {
    "model": "THUDM/CogVideoX-2b",
    "num_frames": 16,
    "num_inference_steps": 8,
    "guidance_scale": 5.0,
    "enable_cpu_offload": True,
    "enable_vae_tiling": True,
}
```

### 参数说明

| 参数 | 推荐值 | 说明 |
|------|--------|------|
| num_frames | 16 | 帧数，影响视频长度 |
| num_inference_steps | 8 | 推理步数，8步最佳 |
| guidance_scale | 5.0 | 引导强度，5.0-6.0最佳 |
| enable_cpu_offload | True | CPU卸载，必须启用 |

---

## 提示词技巧

### 高质量提示词模板

```
[主体描述], [环境/背景], [风格], [质量描述]
```

### 示例

| 场景 | 提示词 |
|------|--------|
| 自然风景 | A serene mountain lake at sunset, golden light reflecting on water, cinematic, 4k |
| 动物运动 | A cat playing with a ball of yarn, slow motion, detailed fur, natural lighting |
| 城市夜景 | A bustling city street at night, neon lights, cyberpunk style, reflections on wet pavement |
| 人物动作 | A dancer performing a pirouette, flowing dress, stage spotlight, dramatic lighting |
| 自然现象 | Ocean waves crashing on rocky shore, golden hour, spray catching light, 4k cinematic |

---

## 性能优化

### 减少生成时间

1. **减少推理步数**：从20步减到8步，速度提升2.5倍
2. **启用CPU卸载**：避免显存瓶颈
3. **使用较短提示词**：减少文本编码时间

### 提升质量

1. **使用8步配置**：质量优于20步
2. **guidance_scale 5.0-6.0**：避免过度引导
3. **详细提示词**：提供清晰的视觉描述

---

## 故障排除

### 常见问题

| 问题 | 解决方案 |
|------|----------|
| OOM错误 | 启用CPU卸载 |
| 速度太慢 | 减少步数到8步 |
| 质量差 | 使用详细提示词 |
| 模块缺失 | pip install sentencepiece |

### 调试命令

```python
import torch
print(f"显存: {torch.cuda.memory_allocated()/1e9:.2f} GB")
print(f"缓存: {torch.cuda.memory_reserved()/1e9:.2f} GB")
torch.cuda.empty_cache()  # 清理显存
```

---

## 批量测试

### 运行基准测试

```bash
# Windows
scripts\run_benchmark.bat

# Linux/Mac
bash scripts/run_benchmark.sh
```

### 评估所有结果

```bash
python scripts/python/evaluate.py --dir benchmark_results/
```

---

## 输出指标说明

### SSIM (结构相似性)

- **> 0.95**：优秀，帧间变化平滑
- **0.90-0.95**：良好
- **< 0.90**：需要优化

### PSNR (峰值信噪比)

- **> 40 dB**：优秀质量
- **30-40 dB**：良好质量
- **< 30 dB**：质量较差

---

## 联系支持

如有问题，请查看文档目录中的其他指南文件。
