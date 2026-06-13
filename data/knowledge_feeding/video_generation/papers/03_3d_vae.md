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
