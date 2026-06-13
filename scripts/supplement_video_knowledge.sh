#!/bin/bash
# 视频生成模型知识补充脚本

echo "📚 开始补充视频生成模型所需知识..."
echo "========================================"

KNOWLEDGE_DIR="./data/knowledge_feeding/video_generation"
mkdir -p "$KNOWLEDGE_DIR"

# ============================================
# 第一批：核心论文（必须补充）
# ============================================
echo ""
echo "🔥 第一批：核心论文知识"
echo "--------------------------------------------"

# 创建论文目录
mkdir -p "$KNOWLEDGE_DIR/papers"

# DiT 论文
cat > "$KNOWLEDGE_DIR/papers/01_dit_core.md" << 'EOF'
# Scalable Diffusion Models with Transformers (DiT)

## 核心思想
将扩散模型与Transformer架构结合，实现可扩展的图像/视频生成。

## 关键创新
1. **Patch化处理**：将图像/视频分成patch序列
2. **Transformer架构**：用Transformer替代U-Net
3. **条件注入**：通过adaLN-Zero注入条件信息

## 数学公式

### 扩散过程
```
q(x_t|x_0) = N(x_t; √(ᾱ_t)x_0, (1-ᾱ_t)I)
```

### DiT Block
```
x = x + Attention(LN(x))
x = x + MLP(LN(x), c)
```

## 代码示例
```python
class DiTBlock(nn.Module):
    def __init__(self, dim, num_heads):
        self.norm1 = nn.LayerNorm(dim)
        self.attn = nn.MultiheadAttention(dim, num_heads)
        self.norm2 = nn.LayerNorm(dim)
        self.mlp = MLP(dim, dim * 4)
        self.adaLN = AdaLN(dim)

    def forward(self, x, c):
        # 自注意力
        x = x + self.attn(self.norm1(x))
        # MLP + 条件
        scale, shift = self.adaLN(c)
        x = x + self.mlp(self.norm2(x) * (1 + scale) + shift)
        return x
```

## 视频扩展
将视频视为 3D 体积，在空间和时间维度上应用注意力：
- 空间注意力：帧内
- 时间注意力：帧间
EOF

echo "   ✅ DiT核心论文知识已创建"

# Video Diffusion 论文
cat > "$KNOWLEDGE_DIR/papers/02_video_diffusion.md" << 'EOF'
# Video Diffusion Models

## 核心思想
扩展图像扩散模型到视频领域，处理时间维度。

## 关键技术

### 1. 时间注意力
```python
class TemporalAttention(nn.Module):
    """帧间注意力"""
    def forward(self, x):
        # x: [B, T, C, H, W]
        B, T, C, H, W = x.shape

        # 重塑为时间序列
        x = x.permute(0, 3, 4, 1, 2)  # [B, H, W, T, C]
        x = x.reshape(B * H * W, T, C)

        # 时间注意力
        x = self.attention(x)

        # 恢复形状
        x = x.reshape(B, H, W, T, C)
        x = x.permute(0, 3, 4, 1, 2)  # [B, T, C, H, W]

        return x
```

### 2. 3D卷积
```python
class Conv3DBlock(nn.Module):
    """3D卷积处理时空信息"""
    def __init__(self, in_ch, out_ch, kernel_size=3):
        self.conv = nn.Conv3d(
            in_ch, out_ch,
            kernel_size=(kernel_size, kernel_size, kernel_size),
            padding=(1, 1, 1)
        )

    def forward(self, x):
        # x: [B, C, T, H, W]
        return self.conv(x)
```

### 3. 帧插值
```python
def frame_interpolation(frame1, frame2, num_frames):
    """在两帧之间插值生成中间帧"""
    frames = []
    for i in range(num_frames):
        t = i / (num_frames + 1)
        frame = frame1 * (1 - t) + frame2 * t
        frames.append(frame)
    return frames
```

## 一致性保持策略

### 光流引导
```python
def flow_guided_generation(frames, flows):
    """使用光流引导生成，保持一致性"""
    result = [frames[0]]
    for i in range(1, len(frames)):
        # 使用光流warp前一帧
        warped = warp(frames[i-1], flows[i-1])
        # 融合生成帧和warped帧
        frame = 0.5 * frames[i] + 0.5 * warped
        result.append(frame)
    return result
```
EOF

echo "   ✅ Video Diffusion知识已创建"

# 3D VAE 论文
cat > "$KNOWLEDGE_DIR/papers/03_3d_vae.md" << 'EOF'
# 3D VAE for Video Generation

## 核心思想
将视频压缩到潜空间，减少计算量。

## 架构设计

### 编码器
```python
class VideoEncoder(nn.Module):
    def __init__(self):
        # 空间下采样
        self.spatial_conv = nn.Sequential(
            nn.Conv3d(3, 64, kernel_size=3, padding=1),
            nn.ReLU(),
            nn.Conv3d(64, 128, kernel_size=3, stride=2, padding=1),
            nn.ReLU(),
            nn.Conv3d(128, 256, kernel_size=3, stride=2, padding=1),
        )

        # 时间下采样
        self.temporal_conv = nn.Conv3d(
            256, 256,
            kernel_size=(3, 1, 1),
            stride=(2, 1, 1)
        )

    def forward(self, x):
        # x: [B, T, C, H, W]
        x = x.permute(0, 2, 1, 3, 4)  # [B, C, T, H, W]
        x = self.spatial_conv(x)
        x = self.temporal_conv(x)
        return x
```

### 解码器
```python
class VideoDecoder(nn.Module):
    def __init__(self):
        # 时间上采样
        self.temporal_deconv = nn.ConvTranspose3d(
            256, 256,
            kernel_size=(4, 1, 1),
            stride=(2, 1, 1)
        )

        # 空间上采样
        self.spatial_deconv = nn.Sequential(
            nn.ConvTranspose3d(256, 128, kernel_size=4, stride=2, padding=1),
            nn.ReLU(),
            nn.ConvTranspose3d(128, 64, kernel_size=4, stride=2, padding=1),
            nn.ReLU(),
            nn.Conv3d(64, 3, kernel_size=3, padding=1),
        )

    def forward(self, x):
        x = self.temporal_deconv(x)
        x = self.spatial_deconv(x)
        x = x.permute(0, 2, 1, 3, 4)  # [B, T, C, H, W]
        return x
```

## 潜空间表示
- 空间压缩：8x
- 时间压缩：4x
- 总压缩比：32x
EOF

echo "   ✅ 3D VAE知识已创建"

# ============================================
# 第二批：优化技术
# ============================================
echo ""
echo "⚡ 第二批：优化技术知识"
echo "--------------------------------------------"

mkdir -p "$KNOWLEDGE_DIR/optimization"

# 量化技术
cat > "$KNOWLEDGE_DIR/optimization/01_quantization.md" << 'EOF'
# 模型量化技术

## 量化类型

### 1. 动态量化
```python
from torch.quantization import quantize_dynamic

model = quantize_dynamic(
    model,
    {nn.Linear, nn.Conv2d},
    dtype=torch.qint8
)
```

### 2. 静态量化
```python
from torch.quantization import quantize_static

# 校准
model.eval()
model.qconfig = torch.quantization.get_default_qconfig('fbgemm')
torch.quantization.prepare(model, inplace=True)

# 运行校准数据
for data in calibration_data:
    model(data)

# 转换
torch.quantization.convert(model, inplace=True)
```

### 3. 4-bit量化 (bitsandbytes)
```python
from diffusers import BitsAndBytesConfig

quantization_config = BitsAndBytesConfig(
    load_in_4bit=True,
    bnb_4bit_quant_type="nf4",
    bnb_4bit_compute_dtype=torch.float16,
)

pipeline = VideoPipeline.from_pretrained(
    "model_id",
    quantization_config=quantization_config,
)
```

## 显存节省
| 精度 | 显存占用 | 质量损失 |
|------|----------|----------|
| FP32 | 100% | 0% |
| FP16 | 50% | ~0% |
| INT8 | 25% | ~1% |
| INT4 | 12.5% | ~2-5% |
EOF

echo "   ✅ 量化技术知识已创建"

# 蒸馏技术
cat > "$KNOWLEDGE_DIR/optimization/02_distillation.md" << 'EOF'
# 知识蒸馏技术

## 渐进式蒸馏
减少推理步数的同时保持质量。

```python
class DistillationTrainer:
    def __init__(self, teacher, student):
        self.teacher = teacher
        self.student = student

    def train_step(self, x_0):
        # 教师多步
        teacher_trajectory = self.teacher.sample(x_0, steps=50)

        # 学生少步
        student_trajectory = self.student.sample(x_0, steps=20)

        # 对齐损失
        loss = self.alignment_loss(
            teacher_trajectory,
            student_trajectory
        )
        return loss

    def alignment_loss(self, teacher_traj, student_traj):
        # 时间步对齐
        teacher_steps = len(teacher_traj)
        student_steps = len(student_traj)

        # 插值对齐
        aligned_teacher = self.interpolate(
            teacher_traj,
            student_steps
        )

        # MSE损失
        return F.mse_loss(student_traj, aligned_teacher)
```

## 一致性模型
```python
class ConsistencyModel(nn.Module):
    """单步生成模型"""
    def forward(self, x_t, t):
        # 直接预测x_0
        return self.net(x_t, t)

    def sample(self, x_T):
        # 只需要一步
        return self.forward(x_T, T)
```
EOF

echo "   ✅ 蒸馏技术知识已创建"

# 内存优化
cat > "$KNOWLEDGE_DIR/optimization/03_memory.md" << 'EOF'
# 内存优化技术

## 1. CPU卸载
```python
# 模型CPU卸载
pipeline.enable_model_cpu_offload()

# 仅在需要时将组件移到GPU
def forward(self, x):
    # 组件1
    self.component1.to("cuda")
    x = self.component1(x)
    self.component1.to("cpu")

    # 组件2
    self.component2.to("cuda")
    x = self.component2(x)
    self.component2.to("cpu")

    return x
```

## 2. 注意力切片
```python
def attention_slicing(q, k, v, slice_size=1024):
    """将注意力计算分块"""
    output = []
    for i in range(0, q.shape[0], slice_size):
        q_slice = q[i:i+slice_size]
        attn = q_slice @ k.T / sqrt(d)
        attn = softmax(attn)
        out = attn @ v
        output.append(out)
    return torch.cat(output)
```

## 3. VAE切片
```python
def vae_slicing(vae, frames, slice_size=1):
    """逐帧编码/解码"""
    encoded = []
    for i in range(0, len(frames), slice_size):
        frame_slice = frames[i:i+slice_size]
        enc = vae.encode(frame_slice)
        encoded.append(enc)
    return torch.cat(encoded)
```

## 4. xFormers
```python
# 使用xFormers优化注意力
from xformers.ops import memory_efficient_attention

def forward(self, q, k, v):
    return memory_efficient_attention(q, k, v)
```

## 5. Flash Attention
```python
# PyTorch 2.0+
with torch.backends.cuda.sdp_kernel(
    enable_flash=True,
    enable_math=False,
    enable_mem_efficient=False
):
    output = F.scaled_dot_product_attention(q, k, v)
```
EOF

echo "   ✅ 内存优化知识已创建"

# ============================================
# 第三批：开源模型分析
# ============================================
echo ""
echo "🔍 第三批：开源模型分析"
echo "--------------------------------------------"

mkdir -p "$KNOWLEDGE_DIR/open_source"

# Stable Video Diffusion
cat > "$KNOWLEDGE_DIR/open_source/01_svd.md" << 'EOF'
# Stable Video Diffusion (SVD)

## 模型架构
- 基于 Stable Diffusion 扩展
- 添加时间维度处理
- 25帧，576x1024分辨率

## 关键技术

### 时间模块
```python
class TemporalLayer(nn.Module):
    def __init__(self, dim):
        self.temporal_attn = Attention(dim)
        self.temporal_norm = nn.LayerNorm(dim)

    def forward(self, x):
        # x: [B, T, C, H, W]
        res = x
        x = self.temporal_norm(x)
        x = self.temporal_attn(x)
        return x + res
```

### 训练策略
- 图像预训练 → 视频微调
- 帧率：6fps
- 训练数据：WebVid-2M

## 性能
| 指标 | 值 |
|------|-----|
| 生成时间 | ~60秒 |
| 显存需求 | ~10GB |
| 质量 | 中等 |
EOF

echo "   ✅ SVD分析已创建"

# AnimateDiff
cat > "$KNOWLEDGE_DIR/open_source/02_animatediff.md" << 'EOF'
# AnimateDiff

## 核心思想
为预训练的图像模型添加运动模块，实现视频生成。

## 架构
```python
class MotionModule(nn.Module):
    def __init__(self, dim):
        # 运动注意力
        self.motion_attn = TemporalAttention(dim)
        # 运动MLP
        self.motion_mlp = MLP(dim)

    def forward(self, x):
        # x: [B, T, C, H, W]
        x = self.motion_attn(x)
        x = self.motion_mlp(x)
        return x
```

## 优势
- 可以使用任何SD1.5模型
- 训练成本低
- 生成速度快

## 性能
| 指标 | 值 |
|------|-----|
| 生成时间 | ~30秒 |
| 显存需求 | ~8GB |
| 帧数 | 16帧 |
| 分辨率 | 512x512 |
EOF

echo "   ✅ AnimateDiff分析已创建"

# CogVideoX
cat > "$KNOWLEDGE_DIR/open_source/03_cogvideox.md" << 'EOF'
# CogVideoX

## 核心架构
基于3D Causal VAE + DiT的视频生成模型。

## 关键技术

### 3D Causal VAE
```python
class CausalVAE3D(nn.Module):
    """因果3D VAE，只看到当前和过去帧"""
    def encode(self, x):
        # x: [B, T, C, H, W]
        for i in range(T):
            # 只使用前i帧
            frame = x[:, :i+1]
            encoded[:, i] = self.encoder(frame)
        return encoded
```

### DiT架构
```python
class CogVideoXDiT(nn.Module):
    def __init__(self):
        # 空间注意力
        self.spatial_attn = SpatialAttention()
        # 时间注意力（因果）
        self.temporal_attn = CausalTemporalAttention()

    def forward(self, x):
        x = self.spatial_attn(x)
        x = self.temporal_attn(x)
        return x
```

## 性能
| 指标 | 值 |
|------|-----|
| 分辨率 | 720p |
| 帧数 | 49帧 |
| 生成时间 | ~120秒 |
| 显存需求 | ~20GB（可优化） |
EOF

echo "   ✅ CogVideoX分析已创建"

# ============================================
# 统计
# ============================================
echo ""
echo "📊 知识补充统计"
echo "================================"
echo "论文知识: $(find "$KNOWLEDGE_DIR/papers" -name "*.md" | wc -l) 个文件"
echo "优化技术: $(find "$KNOWLEDGE_DIR/optimization" -name "*.md" | wc -l) 个文件"
echo "开源分析: $(find "$KNOWLEDGE_DIR/open_source" -name "*.md" | wc -l) 个文件"
echo "总大小: $(du -sh "$KNOWLEDGE_DIR" | cut -f1)"

echo ""
echo "🎉 视频生成模型知识补充完成！"
echo ""
echo "📖 下一步："
echo "1. 将这些知识投喂给大时钟系统"
echo "2. 启动学习流程"
echo "3. 观察智能涌现"
