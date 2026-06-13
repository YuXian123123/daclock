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
