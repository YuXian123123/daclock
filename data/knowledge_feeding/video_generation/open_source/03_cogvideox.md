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
