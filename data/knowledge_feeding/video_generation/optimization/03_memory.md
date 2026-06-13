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
