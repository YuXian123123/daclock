# 视频生成模型实验设计

## 一、实验目标

验证视频生成模型是否满足以下指标：
1. **速度快**：生成720p/16帧视频 < 30秒
2. **质量好**：FVD分数 < 200
3. **一致性高**：帧间SSIM > 0.95

---

## 二、实验环境

### 硬件配置
| 项目 | 规格 |
|------|------|
| GPU | RTX 4070/5070 (12-16GB显存) |
| CPU | Intel i7/i9 或 AMD Ryzen 7/9 |
| 内存 | 32GB+ |
| 存储 | 100GB+ SSD |

### 软件环境
| 项目 | 版本 |
|------|------|
| Python | 3.10+ |
| PyTorch | 2.0+ |
| CUDA | 12.0+ |
| Diffusers | 0.30+ |

---

## 三、基准模型

### 3.1 对比模型

| 模型 | 分辨率 | 帧数 | 速度 | 开源 |
|------|--------|------|------|------|
| Stable Video Diffusion | 576x1024 | 25帧 | ~60秒 | ✅ |
| AnimateDiff | 512x512 | 16帧 | ~30秒 | ✅ |
| CogVideoX | 720p | 49帧 | ~120秒 | ✅ |
| Mochi 1 | 480p | 85帧 | ~180秒 | ✅ |
| **我们的模型** | **720p** | **16-60帧** | **<30秒** | ✅ |

---

## 四、评估指标

### 4.1 质量指标

#### FVD (Fréchet Video Distance)
```python
def calculate_fvd(real_videos, generated_videos):
    """
    计算视频质量分数
    分数越低越好，通常 < 200 为优秀
    """
    from pytorch_fid import calculate_frechet_distance
    
    # 使用 I3D 提取视频特征
    real_features = i3d_model.extract_features(real_videos)
    gen_features = i3d_model.extract_features(generated_videos)
    
    # 计算 FVD
    fvd = calculate_frechet_distance(
        real_features.mean, real_features.cov,
        gen_features.mean, gen_features.cov
    )
    return fvd
```

#### FID (Fréchet Inception Distance) - 单帧
```python
def calculate_fid_per_frame(frames):
    """计算每一帧的 FID"""
    fid_scores = []
    for frame in frames:
        fid = inception_score(frame)
        fid_scores.append(fid)
    return mean(fid_scores)
```

### 4.2 时间一致性指标

#### SSIM (Structural Similarity Index)
```python
def calculate_temporal_consistency(frames):
    """
    计算相邻帧的结构相似度
    分数越高越好，目标 > 0.95
    """
    from skimage.metrics import structural_similarity as ssim
    
    consistency_scores = []
    for i in range(1, len(frames)):
        score = ssim(
            frames[i-1], 
            frames[i],
            multichannel=True
        )
        consistency_scores.append(score)
    
    return {
        "mean": np.mean(consistency_scores),
        "min": np.min(consistency_scores),
        "std": np.std(consistency_scores)
    }
```

#### 光流一致性
```python
def calculate_flow_consistency(frames):
    """
    计算光流一致性
    评估运动的连贯性
    """
    import cv2
    
    flow_scores = []
    for i in range(1, len(frames)):
        # 计算光流
        prev_gray = cv2.cvtColor(frames[i-1], cv2.COLOR_RGB2GRAY)
        curr_gray = cv2.cvtColor(frames[i], cv2.COLOR_RGB2GRAY)
        
        flow = cv2.calcOpticalFlowFarneback(
            prev_gray, curr_gray,
            None, 0.5, 3, 15, 3, 5, 1.2, 0
        )
        
        # 计算光流平滑度
        smoothness = np.std(flow)
        flow_scores.append(smoothness)
    
    return np.mean(flow_scores)
```

### 4.3 速度指标

```python
def benchmark_generation(pipeline, config):
    """
    速度基准测试
    """
    import time
    
    results = []
    
    for resolution in config.resolutions:
        for num_frames in config.num_frames_list:
            # 清理GPU内存
            torch.cuda.empty_cache()
            torch.cuda.reset_peak_memory_stats()
            
            # 计时开始
            start_time = time.time()
            
            # 生成视频
            video = pipeline.generate(
                prompt=config.prompt,
                resolution=resolution,
                num_frames=num_frames,
            )
            
            # 计时结束
            elapsed = time.time() - start_time
            memory_peak = torch.cuda.max_memory_allocated() / 1e9  # GB
            
            results.append({
                "resolution": resolution,
                "num_frames": num_frames,
                "elapsed_time": elapsed,
                "fps": num_frames / elapsed,
                "memory_peak": memory_peak,
            })
    
    return results
```

---

## 五、实验设计

### 5.1 实验一：基础生成能力

**目的**：验证模型能否生成高质量视频

**方法**：
1. 使用标准测试提示词
2. 生成 720p/16帧 视频
3. 计算 FVD、FID、SSIM

**测试提示词**：
```python
test_prompts = [
    "A cat playing with a ball of yarn in a sunny room",
    "Ocean waves crashing on a sandy beach at sunset",
    "A person walking through a dense forest with sunlight filtering through trees",
    "A car driving through a rainy city street at night",
    "A butterfly landing on a flower in slow motion",
]
```

**成功标准**：
- FVD < 200
- 单帧 FID < 50
- SSIM > 0.95

---

### 5.2 实验二：时间一致性

**目的**：验证帧间连贯性

**方法**：
1. 生成包含运动的视频
2. 分析光流一致性
3. 检测闪烁和跳帧

**测试场景**：
```python
motion_scenarios = [
    # 快速运动
    {"prompt": "A cheetah running across the savanna", "expected_motion": "fast"},
    # 缓慢运动
    {"prompt": "Clouds slowly drifting across the sky", "expected_motion": "slow"},
    # 复杂运动
    {"prompt": "A dancer performing a pirouette", "expected_motion": "complex"},
]
```

**评估指标**：
- 光流平滑度 < 阈值
- 帧间 SSIM > 0.95
- 无明显闪烁

---

### 5.3 实验三：速度优化

**目的**：验证生成速度是否达标

**方法**：
1. 测试不同分辨率和帧数
2. 记录生成时间和内存占用
3. 对比优化前后

**测试矩阵**：
| 分辨率 | 帧数 | 目标时间 |
|--------|------|----------|
| 480p | 16 | < 10秒 |
| 720p | 16 | < 30秒 |
| 720p | 32 | < 60秒 |
| 1080p | 16 | < 60秒 |

---

### 5.4 实验四：显存优化

**目的**：验证在12-16GB显存下的可行性

**方法**：
1. 开启所有优化选项
2. 监控显存峰值
3. 测试最大支持配置

**优化策略**：
```python
# 1. 模型CPU卸载
pipeline.enable_model_cpu_offload()

# 2. VAE分块
pipeline.vae.enable_tiling()

# 3. 混合精度
pipeline.to(torch.float16)

# 4. 量化
pipeline.quantize(bits=4)

# 5. 注意力切片
pipeline.enable_attention_slicing()
```

---

## 六、数据收集

### 6.1 测试数据集

| 数据集 | 用途 | 样本数 |
|--------|------|--------|
| UCF-101 | 动作识别基准 | 13,320视频 |
| Kinetics-700 | 高质量视频基准 | 650,000视频 |
| WebVid-2M | 文本-视频对 | 2,000,000视频 |
| 自建测试集 | 特定场景测试 | 100视频 |

### 6.2 评估数据集

```python
evaluation_prompts = [
    # 自然场景
    "A majestic mountain range with snow-capped peaks",
    "A tranquil lake reflecting the autumn foliage",
    
    # 动物
    "A flock of birds flying in formation across the sky",
    "A school of colorful fish swimming in a coral reef",
    
    # 人物
    "A woman applying makeup in front of a mirror",
    "A musician playing a violin on a street corner",
    
    # 城市
    "Time-lapse of a busy intersection at rush hour",
    "Aerial view of a city skyline at night",
    
    # 抽象
    "Colorful ink spreading in water in slow motion",
    "Geometric shapes morphing and transforming",
]
```

---

## 七、结果记录

### 7.1 实验报告模板

```markdown
# 实验报告：[实验名称]

## 实验日期
YYYY-MM-DD

## 实验配置
- 模型版本: v1.0
- GPU: RTX 4070 (12GB)
- 分辨率: 720p
- 帧数: 16

## 结果

| 指标 | 目标 | 实测 | 达标 |
|------|------|------|------|
| FVD | < 200 | XXX | ✅/❌ |
| SSIM | > 0.95 | XXX | ✅/❌ |
| 生成时间 | < 30s | XXX | ✅/❌ |
| 显存峰值 | < 16GB | XXX | ✅/❌ |

## 样例输出
[生成视频截图]

## 分析
...

## 改进建议
...
```

---

## 八、持续监控

### 8.1 自动化测试脚本

```bash
#!/bin/bash
# 每日自动测试脚本

echo "开始自动化测试..."

# 1. 运行基准测试
python scripts/benchmark.py --config configs/benchmark.yaml

# 2. 生成报告
python scripts/generate_report.py --output reports/$(date +%Y%m%d).md

# 3. 对比历史结果
python scripts/compare_results.py --baseline reports/baseline.json --current reports/$(date +%Y%m%d).json

echo "测试完成！"
```

### 8.2 监控指标

```python
# 持续监控的关键指标
MONITORING_METRICS = {
    "quality": ["fvd", "fid", "ssim"],
    "speed": ["generation_time", "fps"],
    "memory": ["peak_memory", "average_memory"],
    "consistency": ["temporal_consistency", "flow_smoothness"],
}
```

---

**下一步：实施实验并收集结果！**
