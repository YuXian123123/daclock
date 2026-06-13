# 视频生成常见问题解决方案

## 一、一致性问题

### 问题1：帧间闪烁

**表现**：
- 帧之间出现明显跳变
- 颜色、亮度不一致
- 物体形态突变

**原因**：
1. 时间注意力不足
2. 一致性损失未正确应用
3. 信息素传递中断

**解决方案**：

```python
# 方案1：提高一致性权重
consistency_threshold = 0.90
transfer_strength = 0.8

# 方案2：增加时间注意力层
num_temporal_layers = 4  # 从2增加到4

# 方案3：使用光流引导
def flow_guided_generation(frames):
    for i in range(1, len(frames)):
        flow = estimate_optical_flow(frames[i-1], frames[i])
        frames[i] = blend_with_flow(frames[i], frames[i-1], flow)
    return frames
```

### 问题2：物体消失/出现

**表现**：
- 物体突然消失
- 新物体突然出现
- 背景元素变化

**解决方案**：

```python
# 使用对象追踪
def object_tracking_consistency(frames, detections):
    tracked_objects = track_objects(detections)
    for i, frame in enumerate(frames):
        # 确保追踪的物体在每一帧都存在
        frame = ensure_object_presence(frame, tracked_objects[i])
    return frames
```

---

## 二、质量问题

### 问题3：模糊/细节丢失

**表现**：
- 画面整体模糊
- 细节不清晰
- 边缘锯齿

**解决方案**：

```python
# 方案1：增加推理步数
num_inference_steps = 35  # 从20增加

# 方案2：使用高分辨率微调
resolution = "1080p"
use_sr_model = True  # 超分辨率模型

# 方案3：调整引导强度
guidance_scale = 8.5  # 适度提高
```

### 问题4：颜色失真

**表现**：
- 颜色偏移
- 饱和度异常
- 色彩不自然

**解决方案**：

```python
# 颜色校正后处理
def color_correction(frames, reference_frame):
    corrected = []
    for frame in frames:
        # 匹配参考帧的颜色分布
        corrected_frame = match_histograms(frame, reference_frame)
        corrected.append(corrected_frame)
    return corrected

# 或使用颜色一致性损失
def color_consistency_loss(frames):
    loss = 0
    for i in range(1, len(frames)):
        loss += color_difference(frames[i], frames[i-1])
    return loss
```

---

## 三、速度问题

### 问题5：生成速度太慢

**表现**：
- 生成时间超过30秒
- GPU利用率低
- 内存带宽瓶颈

**解决方案**：

```python
# 方案1：减少步数 + 更好的采样器
num_inference_steps = 15
scheduler = "dpm_solver++"

# 方案2：模型量化
pipeline.quantize(bits=4)  # 4-bit量化

# 方案3：torch.compile
pipeline.transformer = torch.compile(
    pipeline.transformer,
    mode="max-autotune"
)

# 方案4：批量生成
def batch_generate(prompts, batch_size=4):
    for i in range(0, len(prompts), batch_size):
        batch = prompts[i:i+batch_size]
        results = pipeline.generate_batch(batch)
        yield results
```

### 问题6：显存溢出

**表现**：
- CUDA out of memory
- 生成中断
- 系统崩溃

**解决方案**：

```python
# 方案1：CPU卸载
pipeline.enable_model_cpu_offload()

# 方案2：VAE分块
pipeline.vae.enable_tiling()

# 方案3：注意力切片
pipeline.enable_attention_slicing()

# 方案4：梯度检查点（训练时）
model.gradient_checkpointing_enable()

# 方案5：减少批量
batch_size = 1
```

---

## 四、运动问题

### 问题7：运动不自然

**表现**：
- 运动僵硬
- 缺乏流畅性
- 物理规律违反

**解决方案**：

```python
# 方案1：使用光流约束
def motion_smoothing(frames):
    smoothed = [frames[0]]
    for i in range(1, len(frames)):
        flow = estimate_flow(frames[i-1], frames[i])
        # 平滑光流
        smoothed_flow = smooth_flow(flow)
        # 应用平滑光流
        frame = warp(frames[i-1], smoothed_flow)
        smoothed.append(frame)
    return smoothed

# 方案2：液态神经网络调整
liquid_config = {
    "decay_rate": 0.005,     # 降低衰减
    "learning_rate": 0.05,   # 调整学习率
}
```

### 问题8：运动方向错误

**表现**：
- 物体运动方向与提示不符
- 运动轨迹异常

**解决方案**：

```python
# 使用运动引导
def motion_guided_generation(prompt, motion_direction):
    # 编码运动方向
    motion_embedding = encode_motion(motion_direction)
    
    # 注入到生成过程
    result = pipeline.generate(
        prompt,
        motion_guidance=motion_embedding,
        motion_strength=0.7,
    )
    return result
```

---

## 五、技术问题

### 问题9：模型加载失败

**表现**：
- 权重加载错误
- 形状不匹配
- CUDA错误

**解决方案**：

```python
# 方案1：检查权重文件
import hashlib

def verify_weights(path, expected_hash):
    with open(path, "rb") as f:
        file_hash = hashlib.md5(f.read()).hexdigest()
    return file_hash == expected_hash

# 方案2：设备映射
device_map = {
    "encoder": "cpu",
    "dit": "cuda:0",
    "decoder": "cuda:0",
}
model = load_model_with_device_map(path, device_map)

# 方案3：半精度加载
model = torch.load(path, map_location="cuda")
model = model.half()
```

### 问题10：推理结果随机

**表现**：
- 相同输入不同输出
- 结果不可复现

**解决方案**：

```python
# 设置随机种子
import random
import numpy as np
import torch

def set_seed(seed=42):
    random.seed(seed)
    np.random.seed(seed)
    torch.manual_seed(seed)
    torch.cuda.manual_seed_all(seed)
    torch.backends.cudnn.deterministic = True

# 使用确定性采样
result = pipeline.generate(
    prompt,
    generator=torch.Generator().manual_seed(42),
    deterministic=True,
)
```

---

## 六、调试技巧

### 6.1 可视化中间结果

```python
def debug_visualization(pipeline, prompt):
    # 保存中间步骤
    intermediate_frames = []
    
    def save_intermediate(step, latents):
        frame = pipeline.vae.decode(latents)
        intermediate_frames.append(frame)
    
    result = pipeline.generate(
        prompt,
        callback=save_intermediate,
    )
    
    # 保存为视频
    save_debug_video(intermediate_frames, "debug_steps.mp4")
```

### 6.2 性能分析

```python
import torch.profiler as profiler

def profile_generation(pipeline, prompt):
    with profiler.profile(
        activities=[
            profiler.ProfilerActivity.CPU,
            profiler.ProfilerActivity.CUDA,
        ],
        record_shapes=True,
        with_stack=True,
    ) as prof:
        result = pipeline.generate(prompt)
    
    print(prof.key_averages().table(sort_by="cuda_time_total"))
```

---

## 七、最佳实践

1. **开始简单**：先用小分辨率、少帧数测试
2. **逐步优化**：一次只改一个参数
3. **记录结果**：保存每次实验的配置和结果
4. **使用基准**：建立对比基准，客观评估改进
5. **监控资源**：持续监控GPU、内存使用

---

**下一步：遇到问题时查阅本指南！**
