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
