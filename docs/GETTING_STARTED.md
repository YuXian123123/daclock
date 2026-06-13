# 大时钟视频生成模型 - 启动与运行指南

## 一、系统要求

### 硬件要求
| 组件 | 最低配置 | 推荐配置 |
|------|----------|----------|
| GPU | RTX 3060 (12GB) | RTX 4070 (16GB) |
| 内存 | 16GB | 32GB |
| 存储 | 50GB SSD | 100GB SSD |
| CPU | 6核 | 8核+ |

### 软件要求
- Rust 1.70+
- CUDA 12.0+
- Python 3.10+ (可选，用于权重转换)

---

## 二、快速开始

### 2.1 编译项目

```bash
# 克隆项目（如果需要）
git clone <repo-url>
cd da_clock

# 编译
cargo build --release

# 运行测试
cargo test
```

### 2.2 下载预训练权重

```python
# 使用 Python 下载
from huggingface_hub import snapshot_download

# 下载 CogVideoX 权重
snapshot_download(
    repo_id="THUDM/CogVideoX-5b",
    local_dir="models/cogvideox",
)
```

### 2.3 运行生成

```bash
# 启动大时钟系统
cargo run --release

# 在另一个终端，访问 Web 界面
# http://localhost:3030
```

---

## 三、使用方式

### 3.1 命令行生成

```bash
# 基础生成
cargo run --release -- generate --prompt "A cat playing"

# 高级选项
cargo run --release -- generate \
    --prompt "A dog running in the park" \
    --frames 32 \
    --resolution 720p \
    --steps 20 \
    --output output.mp4
```

### 3.2 API 调用

```rust
use da_clock::video::VideoPipeline;

fn main() {
    let config = VideoPipelineConfig::default();
    let mut pipeline = VideoPipeline::new(config);
    
    let result = pipeline.generate("A beautiful sunset over the ocean");
    
    println!("生成完成: {} 帧", result.frames.len());
    println!("一致性分数: {:.4}", result.avg_consistency);
    println!("耗时: {:.2}秒", result.generation_time);
}
```

### 3.3 Web 界面

1. 启动服务：`cargo run --release`
2. 访问：`http://localhost:3030`
3. 输入提示词
4. 配置参数
5. 点击生成

---

## 四、配置说明

### 4.1 基础配置

```toml
# config/video.toml

[generation]
resolution = "720p"          # 480p, 720p, 1080p
num_frames = 16              # 4-60
num_inference_steps = 20     # 10-50
guidance_scale = 7.5         # 1.0-15.0

[consistency]
threshold = 0.85             # 0.5-0.95
pheromone_decay = 0.1        # 0.01-0.5
transfer_strength = 0.7      # 0.3-1.0

[performance]
enable_cpu_offload = true
enable_vae_tiling = true
use_fp16 = true
```

### 4.2 预设配置

```toml
# 速度优先
[profile.fast]
num_inference_steps = 15
guidance_scale = 7.0
enable_cpu_offload = true

# 质量优先
[profile.quality]
num_inference_steps = 40
guidance_scale = 8.5
enable_cpu_offload = false

# 平衡模式
[profile.balanced]
num_inference_steps = 20
guidance_scale = 7.5
enable_cpu_offload = true
```

---

## 五、评估工具使用

### 5.1 质量评估

```bash
# 计算 FVD
cargo run --release -- evaluate \
    --video output.mp4 \
    --metric fvd \
    --reference data/reference_videos/

# 计算一致性
cargo run --release -- evaluate \
    --video output.mp4 \
    --metric consistency
```

### 5.2 速度基准

```bash
# 运行基准测试
cargo run --release -- benchmark \
    --config tests/benchmark_config.md \
    --output results/
```

---

## 六、故障排除

### 6.1 常见问题

| 问题 | 原因 | 解决方案 |
|------|------|----------|
| 编译失败 | 依赖缺失 | 运行 `cargo build` 查看错误 |
| 显存不足 | GPU内存不够 | 启用 CPU 卸载 |
| 速度太慢 | 步数太多 | 减少推理步数 |
| 闪烁问题 | 一致性不足 | 提高 consistency_threshold |

### 6.2 日志查看

```bash
# 查看运行日志
tail -f logs/da_clock.log

# 查看错误日志
grep ERROR logs/da_clock.log
```

---

## 七、学习模式

### 7.1 投喂新知识

```bash
# 将知识文件放入知识库
cp new_knowledge.md data/knowledge_feeding/

# 启动学习
cargo run --release -- learn data/knowledge_feeding/
```

### 7.2 查看学习进度

```bash
# 查看已学习的知识
cargo run --release -- status knowledge

# 查看涌现事件
cargo run --release -- status emergence
```

---

## 八、循环任务

### 8.1 启动循环监控

```bash
# 启动持续监控
./scripts/continuous_monitor.sh

# 或使用 Rust 版本
cargo run --release -- monitor --loop
```

### 8.2 查看循环报告

```bash
# 查看最新报告
cat docs/CYCLIC_REPORT.md

# 查看所有报告
ls -la docs/loop_reports/
```

---

## 九、开发指南

### 9.1 添加新功能

1. 在 `src/video/` 创建新模块
2. 在 `mod.rs` 中导出
3. 更新配置文件
4. 编写测试
5. 提交代码

### 9.2 运行测试

```bash
# 运行所有测试
cargo test

# 运行特定测试
cargo test video

# 运行基准测试
cargo test --release -- benchmark
```

---

## 十、资源链接

### 文档
- 架构设计：`docs/VIDEO_MODEL_IMPROVEMENT_PLAN.md`
- 实验设计：`docs/VIDEO_EXPERIMENT_DESIGN.md`
- 行动计划：`docs/ACTION_PLAN.md`

### 知识库
- 核心理论：`data/knowledge_feeding/`
- 视频专项：`data/knowledge_feeding/video_generation/`

### 测试
- 基准配置：`tests/benchmark_config.md`

---

**准备好开始了吗？运行 `cargo run --release` 启动大时钟！**
