# 视频生成模型超参数调优指南

## 一、核心超参数

### 1.1 扩散相关

| 参数 | 默认值 | 范围 | 影响 |
|------|--------|------|------|
| `num_inference_steps` | 20-50 | 10-100 | 速度vs质量 |
| `guidance_scale` | 7.5 | 1.0-15.0 | 条件跟随程度 |
| `eta` | 0.0 | 0.0-1.0 | DDIM随机性 |
| `scheduler` | DPM++ | - | 采样器类型 |

### 1.2 一致性相关

| 参数 | 默认值 | 范围 | 影响 |
|------|--------|------|------|
| `consistency_threshold` | 0.85 | 0.5-0.95 | 一致性强度 |
| `pheromone_decay` | 0.1 | 0.01-0.5 | 信息素衰减 |
| `transfer_strength` | 0.7 | 0.3-1.0 | 帧间传递 |

### 1.3 速度相关

| 参数 | 默认值 | 范围 | 影响 |
|------|--------|------|------|
| `num_frames` | 16 | 4-60 | 视频长度 |
| `resolution` | 720p | 480p-1080p | 分辨率 |
| `batch_size` | 1 | 1-4 | 批处理 |

---

## 二、调优策略

### 2.1 速度优先

```python
speed_config = {
    "num_inference_steps": 15,      # 减少步数
    "guidance_scale": 7.0,          # 适中的引导
    "scheduler": "dpm_solver++",    # 高效采样器
    "enable_cpu_offload": True,     # CPU卸载
    "enable_vae_tiling": True,      # VAE分块
    "use_4bit_quantization": True,  # 4位量化
}

# 预期：720p/16帧 < 15秒
```

### 2.2 质量优先

```python
quality_config = {
    "num_inference_steps": 40,      # 更多步数
    "guidance_scale": 8.5,          # 更强引导
    "scheduler": "ddim",            # DDIM采样器
    "enable_cpu_offload": False,    # 不卸载
    "use_fp16": True,               # FP16精度
}

# 预期：最高质量，时间较长
```

### 2.3 一致性优先

```python
consistency_config = {
    "consistency_threshold": 0.90,  # 更高阈值
    "pheromone_decay": 0.05,        # 慢衰减
    "transfer_strength": 0.8,       # 强传递
    "num_inference_steps": 30,      # 适中步数
}

# 预期：SSIM > 0.97
```

### 2.4 平衡配置（推荐）

```python
balanced_config = {
    "num_inference_steps": 20,
    "guidance_scale": 7.5,
    "scheduler": "dpm_solver++",
    "consistency_threshold": 0.85,
    "enable_cpu_offload": True,
    "enable_vae_tiling": True,
}

# 预期：速度 < 30秒，质量好，一致性高
```

---

## 三、参数影响分析

### 3.1 推理步数影响

```
步数    时间    质量(FVD)    一致性
10      5秒     250         0.92
15      8秒     210         0.93
20      10秒    180         0.94
30      15秒    160         0.95
50      25秒    150         0.96
```

### 3.2 引导强度影响

```
guidance_scale    条件跟随    创造性
3.0               弱          高
5.0               中等        中
7.5               强          低
10.0              很强        很低
15.0              极强        极低
```

### 3.3 一致性阈值影响

```
threshold    一致性    多样性    闪烁
0.5          0.90      高        有
0.7          0.93      中        微
0.85         0.95      低        无
0.95         0.98      很低      无
```

---

## 四、场景化配置

### 4.1 自然场景

```python
nature_config = {
    "prompt_type": "natural",
    "num_inference_steps": 20,
    "guidance_scale": 7.0,
    "consistency_threshold": 0.85,
    # 自然场景允许更多变化
}
```

### 4.2 人物动作

```python
human_config = {
    "prompt_type": "human",
    "num_inference_steps": 25,
    "guidance_scale": 8.0,
    "consistency_threshold": 0.90,
    # 人物需要更高一致性
}
```

### 4.3 快速运动

```python
fast_motion_config = {
    "prompt_type": "fast_motion",
    "consistency_threshold": 0.80,
    "pheromone_decay": 0.15,
    # 快速运动允许更多变化
}
```

### 4.4 慢速运动

```python
slow_motion_config = {
    "prompt_type": "slow_motion",
    "consistency_threshold": 0.90,
    "pheromone_decay": 0.05,
    # 慢速运动需要高一致性
}
```

---

## 五、自动调优

### 5.1 贝叶斯优化

```python
from skopt import gp_minimize

def objective(params):
    steps, guidance, threshold = params
    # 运行生成
    result = pipeline.generate(
        num_inference_steps=int(steps),
        guidance_scale=guidance,
        consistency_threshold=threshold,
    )
    # 计算综合分数
    score = (
        -result.generation_time / 30.0 +  # 速度
        (200 - result.fvd) / 200.0 +       # 质量
        (result.ssim - 0.95) * 10          # 一致性
    )
    return -score  # 最小化负分数

# 搜索空间
space = [
    (10, 50),      # steps
    (5.0, 10.0),   # guidance
    (0.7, 0.95),   # threshold
]

# 运行优化
result = gp_minimize(objective, space, n_calls=30)
print(f"最优参数: {result.x}")
```

### 5.2 网格搜索

```python
def grid_search():
    best_score = -float('inf')
    best_params = None
    
    for steps in [15, 20, 30]:
        for guidance in [6.0, 7.5, 9.0]:
            for threshold in [0.80, 0.85, 0.90]:
                score = evaluate_config(steps, guidance, threshold)
                if score > best_score:
                    best_score = score
                    best_params = (steps, guidance, threshold)
    
    return best_params
```

---

## 六、常见问题解决

### 6.1 闪烁问题

**症状**：帧间出现闪烁

**解决方案**：
```python
# 提高一致性阈值
consistency_threshold = 0.90

# 降低信息素衰减
pheromone_decay = 0.05

# 增加推理步数
num_inference_steps = 25
```

### 6.2 速度太慢

**症状**：生成时间超过目标

**解决方案**：
```python
# 减少步数
num_inference_steps = 15

# 使用DPM++
scheduler = "dpm_solver++"

# 启用量化
use_4bit_quantization = True

# 启用CPU卸载
enable_cpu_offload = True
```

### 6.3 质量不够

**症状**：FVD分数高于目标

**解决方案**：
```python
# 增加步数
num_inference_steps = 30

# 增加引导强度
guidance_scale = 8.5

# 使用更好的调度器
scheduler = "ddim"
```

---

## 七、调优检查清单

- [ ] 确定优先级（速度/质量/一致性）
- [ ] 选择基础配置模板
- [ ] 在小数据集上测试
- [ ] 记录基准指标
- [ ] 调整单个参数观察影响
- [ ] 使用自动调优寻找最优组合
- [ ] 验证最终配置

---

**下一步：应用调优配置进行实验！**
