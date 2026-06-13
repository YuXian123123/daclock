# 大时钟 (Da Clock) - 视频生成项目

大时钟是一个基于 CogVideoX 模型的视频生成项目，专注于优化推理速度和质量。

## 项目结构

```
├── scripts/
│   └── python/
│       ├── inference.py          # 基础推理脚本
│       ├── model_server.py       # 常驻内存模型服务
│       ├── test_model_server.py  # 模型服务测试脚本
│       └── ...
├── src/                          # Rust源代码
├── docs/                         # 文档
└── ...
```

## 常驻内存服务模式

为了显著提升视频生成的响应速度，我们实现了常驻内存服务模式，避免每次推理都重新加载模型。

### 特性

- **模型预加载**: 模型在服务启动时加载到内存中
- **零延迟推理**: 后续推理请求几乎为0秒加载时间
- **IPC通信**: 通过标准输入/输出与服务进程通信
- **多请求复用**: 多个推理请求可复用同一模型实例

### 启动服务

```bash
cd scripts/python
python model_server.py --preload-model
```

### 使用服务

服务启动后，通过标准输入发送 JSON 命令：

1. 加载模型:
   ```json
   {"action": "load_model", "model_name": "THUDM/CogVideoX-2b"}
   ```

2. 生成视频:
   ```json
   {
     "action": "generate",
     "request": {
       "prompt": "A beautiful sunset over the ocean",
       "output_path": "output.mp4",
       "num_frames": 16,
       "num_inference_steps": 20
     }
   }
   ```

3. 查询状态:
   ```json
   {"action": "status"}
   ```

4. 退出服务:
   ```json
   {"action": "quit"}
   ```

### 性能指标

- **首次加载**: 20-25秒（与之前相同）
- **后续推理**: 几乎0秒加载（减少99%以上）

## 传统模式

也可以使用传统的单次推理模式：

```bash
python inference.py --prompt "A beautiful sunset" --output sunset.mp4
```

## 依赖安装

```bash
pip install -r scripts/python/requirements.txt
```