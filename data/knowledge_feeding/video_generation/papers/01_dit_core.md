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
