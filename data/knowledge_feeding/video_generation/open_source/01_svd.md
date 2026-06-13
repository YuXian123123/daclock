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
