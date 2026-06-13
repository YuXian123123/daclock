# 模型加载时间优化方案

## 问题分析

当前项目中模型加载时间约为20-25秒，每次推理都需要重新加载模型，严重影响了总体生成体验。通过分析代码发现：

1. 在`scripts/python/inference.py`中，每次调用都会重新加载模型
2. 模型加载过程包括权重加载、模型初始化等耗时操作
3. 缺乏模型缓存机制

## 优化方案

### 1. 模型缓存策略

**方案描述**：将加载的模型缓存在内存中，避免重复加载。

**实现方式**：
```python
# 全局模型缓存
_model_cache = {}

def get_cached_pipeline(model_name="THUDM/CogVideoX-2b", use_cpu_offload=None):
    """获取缓存的模型管线"""
    cache_key = f"{model_name}_{use_cpu_offload}"
    
    if cache_key not in _model_cache:
        print(f"[INFO] 加载模型到缓存: {model_name}", file=sys.stderr)
        _model_cache[cache_key] = load_pipeline(model_name, use_cpu_offload)
    else:
        print(f"[INFO] 使用缓存模型: {model_name}", file=sys.stderr)
    
    return _model_cache[cache_key]
```

**预期效果**：首次加载仍需20-25秒，但后续调用可减少到几乎为0。

### 2. 常驻内存模式

**方案描述**：启动一个常驻的Python服务进程，预加载模型并保持在内存中。

**实现方式**：
```python
# server.py - 常驻服务
import json
import sys
from inference import load_pipeline, generate_video

class ModelServer:
    def __init__(self):
        self.pipeline = None
        self.model_loaded = False
    
    def load_model(self, model_name, use_cpu_offload):
        """预加载模型"""
        if not self.model_loaded:
            self.pipeline = load_pipeline(model_name, use_cpu_offload)
            self.model_loaded = True
            return {"status": "model_loaded"}
        return {"status": "model_already_loaded"}
    
    def generate(self, request_data):
        """执行推理"""
        if not self.model_loaded:
            return {"status": "error", "message": "模型未加载"}
        
        # 解析请求参数
        prompt = request_data.get("prompt", "")
        output_path = request_data.get("output_path", "output.mp4")
        # ... 其他参数
        
        # 执行推理
        result = generate_video(self.pipeline, prompt, output_path, ...)
        return result

if __name__ == "__main__":
    server = ModelServer()
    
    # 从stdin读取命令
    for line in sys.stdin:
        try:
            command = json.loads(line.strip())
            if command["action"] == "load_model":
                result = server.load_model(command["model_name"], command["use_cpu_offload"])
            elif command["action"] == "generate":
                result = server.generate(command["request"])
            else:
                result = {"status": "error", "message": "未知命令"}
            
            # 输出结果到stdout
            print(json.dumps(result), flush=True)
        except Exception as e:
            print(json.dumps({"status": "error", "message": str(e)}), flush=True)
```

**预期效果**：模型只需加载一次，后续所有推理请求都可快速响应。

### 3. 预加载脚本

**方案描述**：在系统启动时预加载模型，减少首次推理的等待时间。

**实现方式**：
```bash
#!/bin/bash
# preload_model.sh

echo "预加载模型..."
python -c "
from scripts.python.inference import load_pipeline
import sys
print('开始预加载模型...', file=sys.stderr)
pipeline = load_pipeline('THUDM/CogVideoX-2b')
print('模型预加载完成', file=sys.stderr)
"
echo "模型预加载完成"
```

**预期效果**：将模型加载时间从用户等待阶段转移到系统启动阶段。

### 4. 权重共享

**方案描述**：通过共享内存或文件系统缓存模型权重，减少重复加载的开销。

**实现方式**：
```python
# 在load_pipeline函数中添加缓存机制
def load_pipeline(model_name="THUDM/CogVideoX-2b", use_cpu_offload=None):
    import torch
    from diffusers import CogVideoXPipeline
    from diffusers.utils import export_to_video
    
    # 检查是否有缓存的权重文件
    cache_dir = os.path.expanduser("~/.cache/cogvideo_weights")
    model_cache_path = os.path.join(cache_dir, model_name.replace("/", "_"))
    
    print(f"[INFO] 检查模型缓存: {model_cache_path}", file=sys.stderr)
    
    dtype = torch.float16 if torch.cuda.is_available() else torch.float32
    
    # 加载管线（使用缓存）
    pipeline = CogVideoXPipeline.from_pretrained(
        model_name,
        torch_dtype=dtype,
        cache_dir=cache_dir,  # 启用缓存
    )
    
    # ... 后续处理
    
    return pipeline
```

**预期效果**：减少从网络下载权重的时间，但首次加载仍然需要较长时间。

## 推荐方案

综合考虑实现复杂度和优化效果，推荐采用**常驻内存模式**结合**模型缓存策略**：

1. 实现一个简单的模型服务，预加载模型并保持在内存中
2. 修改Rust代码通过IPC与Python服务通信
3. 首次启动时加载模型，后续所有推理请求都通过服务处理

## 实施步骤

1. 开发模型服务端程序（Python）
2. 修改Rust代码中的PythonBridge，使其与模型服务通信
3. 实现模型预加载脚本
4. 测试和优化

## 已实现的解决方案

我们已经实现了常驻内存服务模式，具体实现在 `scripts/python/model_server.py` 中。

### 特性

- **模型预加载**: 模型在服务启动时加载到内存中
- **零延迟推理**: 后续推理请求几乎为0秒加载时间
- **IPC通信**: 通过标准输入/输出与服务进程通信
- **多请求复用**: 多个推理请求可复用同一模型实例

### 使用方法

1. 启动服务:
   ```bash
   cd scripts/python
   python model_server.py --preload-model
   ```

2. 通过标准输入发送 JSON 命令与服务交互:
   - 加载模型: `{"action": "load_model", "model_name": "THUDM/CogVideoX-2b"}`
   - 生成视频: `{"action": "generate", "request": {...}}`
   - 查询状态: `{"action": "status"}`
   - 退出服务: `{"action": "quit"}`

### 性能指标

通过实施上述方案，可以将模型加载时间从每次20-25秒优化到：
- 首次加载：20-25秒（不变）
- 后续推理：几乎为0秒（减少99%以上）

这将显著提升用户体验，特别是需要多次推理的场景。