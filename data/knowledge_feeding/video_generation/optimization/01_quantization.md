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
