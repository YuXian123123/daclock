# 模型权重获取与集成指南

## 一、开源模型权重

### 1.1 CogVideoX

| 属性 | 值 |
|------|-----|
| 模型名 | THUDM/CogVideoX-5b |
| 大小 | ~10GB |
| 分辨率 | 720p |
| 帧数 | 49帧 |
| 许可证 | Apache 2.0 |

**下载方式**：
```python
from diffusers import CogVideoXPipeline

pipeline = CogVideoXPipeline.from_pretrained(
    "THUDM/CogVideoX-5b",
    torch_dtype=torch.float16,
)
```

**HuggingFace链接**：
https://huggingface.co/THUDM/CogVideoX-5b

---

### 1.2 Stable Video Diffusion (SVD)

| 属性 | 值 |
|------|-----|
| 模型名 | stabilityai/stable-video-diffusion-img2vid-xt |
| 大小 | ~5GB |
| 分辨率 | 576x1024 |
| 帧数 | 25帧 |
| 许可证 | Stability AI License |

**下载方式**：
```python
from diffusers import StableVideoDiffusionPipeline

pipeline = StableVideoDiffusionPipeline.from_pretrained(
    "stabilityai/stable-video-diffusion-img2vid-xt",
    torch_dtype=torch.float16,
)
```

---

### 1.3 AnimateDiff

| 属性 | 值 |
|------|-----|
| 模型名 | guoyww/animatediff-motion-adapter-v1-5-2 |
| 大小 | ~500MB (运动适配器) |
| 基础模型 | SD1.5 |
| 帧数 | 16帧 |
| 许可证 | Apache 2.0 |

**下载方式**：
```python
from diffusers import AnimateDiffPipeline, MotionAdapter

adapter = MotionAdapter.from_pretrained(
    "guoyww/animatediff-motion-adapter-v1-5-2",
    torch_dtype=torch.float16,
)

pipeline = AnimateDiffPipeline.from_pretrained(
    "runwayml/stable-diffusion-v1-5",
    motion_adapter=adapter,
    torch_dtype=torch.float16,
)
```

---

### 1.4 Mochi 1

| 属性 | 值 |
|------|-----|
| 模型名 | genmo/mochi-1-preview |
| 大小 | ~15GB |
| 分辨率 | 480p |
| 帧数 | 85帧 |
| 许可证 | Apache 2.0 |

**下载方式**：
```python
from diffusers import MochiPipeline

pipeline = MochiPipeline.from_pretrained(
    "genmo/mochi-1-preview",
    torch_dtype=torch.bfloat16,
)
```

---

### 1.5 HunyuanVideo

| 属性 | 值 |
|------|-----|
| 模型名 | hunyuanvideo-community/HunyuanVideo |
| 大小 | ~20GB |
| 分辨率 | 720p |
| 帧数 | 61帧 |
| 许可证 | Apache 2.0 |

**下载方式**：
```python
from diffusers import HunyuanVideoPipeline

pipeline = HunyuanVideoPipeline.from_pretrained(
    "hunyuanvideo-community/HunyuanVideo",
    torch_dtype=torch.bfloat16,
)
```

---

## 二、权重集成方案

### 2.1 直接使用Diffusers

```python
from diffusers import CogVideoXPipeline
import torch

# 加载模型
pipeline = CogVideoXPipeline.from_pretrained(
    "THUDM/CogVideoX-5b",
    torch_dtype=torch.float16,
)

# 优化配置
pipeline.enable_model_cpu_offload()
pipeline.vae.enable_tiling()

# 生成视频
video = pipeline(
    prompt="A cat playing",
    num_frames=16,
    num_inference_steps=20,
).frames[0]

# 保存
from diffusers.utils import export_to_video
export_to_video(video, "output.mp4", fps=8)
```

### 2.2 量化加载（节省显存）

```python
from diffusers import BitsAndBytesConfig

# 4-bit量化配置
quantization_config = BitsAndBytesConfig(
    load_in_4bit=True,
    bnb_4bit_quant_type="nf4",
    bnb_4bit_compute_dtype=torch.float16,
)

pipeline = CogVideoXPipeline.from_pretrained(
    "THUDM/CogVideoX-5b",
    quantization_config=quantization_config,
    torch_dtype=torch.float16,
)
```

### 2.3 多GPU分布式

```python
from diffusers import MochiPipeline, MochiTransformer3DModel

# 分布式加载transformer
transformer = MochiTransformer3DModel.from_pretrained(
    "genmo/mochi-1-preview",
    subfolder="transformer",
    device_map="auto",
    max_memory={0: "24GB", 1: "24GB"}
)

pipeline = MochiPipeline.from_pretrained(
    "genmo/mochi-1-preview",
    transformer=transformer,
)
```

---

## 三、自定义权重集成

### 3.1 与大时钟架构集成

```rust
// 加载预训练权重到DiT
impl VideoDiT {
    pub fn load_pretrained(&mut self, weights_path: &str) -> Result<(), Error> {
        // 加载权重文件
        let weights = load_safetensors(weights_path)?;
        
        // 映射到各层
        self.load_attention_weights(&weights)?;
        self.load_mlp_weights(&weights)?;
        self.load_norm_weights(&weights)?;
        
        Ok(())
    }
}
```

### 3.2 权重格式转换

```python
def convert_diffusers_to_custom(diffusers_model, output_path):
    """将Diffusers格式转换为自定义格式"""
    
    # 提取权重
    dit_weights = {}
    vae_weights = {}
    
    # DiT权重
    for name, param in diffusers_model.transformer.named_parameters():
        dit_weights[name] = param.cpu().numpy()
    
    # VAE权重
    for name, param in diffusers_model.vae.named_parameters():
        vae_weights[name] = param.cpu().numpy()
    
    # 保存
    save_safetensors(dit_weights, f"{output_path}/dit.safetensors")
    save_safetensors(vae_weights, f"{output_path}/vae.safetensors")
```

---

## 四、推荐使用方案

### 4.1 快速开始（推荐新手）

```python
# 使用AnimateDiff + SD1.5
# 优点：显存需求低，速度快

from diffusers import AnimateDiffPipeline, MotionAdapter

adapter = MotionAdapter.from_pretrained(
    "guoyww/animatediff-motion-adapter-v1-5-2",
    torch_dtype=torch.float16,
)

pipeline = AnimateDiffPipeline.from_pretrained(
    "runwayml/stable-diffusion-v1-5",
    motion_adapter=adapter,
    torch_dtype=torch.float16,
)

pipeline.enable_model_cpu_offload()
```

### 4.2 质量优先（推荐高级用户）

```python
# 使用CogVideoX-5b
# 优点：质量高，开源

from diffusers import CogVideoXPipeline

pipeline = CogVideoXPipeline.from_pretrained(
    "THUDM/CogVideoX-5b",
    torch_dtype=torch.float16,
)

pipeline.enable_model_cpu_offload()
pipeline.vae.enable_tiling()
```

### 4.3 自定义开发（推荐开发者）

```python
# 使用我们的架构 + 预训练权重
# 优点：可控性高，可融合大时钟模块

from video.pipeline import VideoPipeline

pipeline = VideoPipeline.new(VideoPipelineConfig {
    load_pretrained: true,
    weights_path: "models/cogvideox",
    use_liquid_temporal: true,
    use_pheromone_consistency: true,
})
```

---

## 五、显存需求对比

| 模型 | 原始显存 | 优化后显存 |
|------|----------|-----------|
| CogVideoX-5b | 20GB | 12GB |
| SVD-XT | 12GB | 8GB |
| AnimateDiff | 8GB | 6GB |
| Mochi 1 | 30GB | 16GB |
| HunyuanVideo | 25GB | 14GB |

---

**下一步：下载权重并集成测试！**
