# 视频生成模型测试基准

## 一、测试提示词库

### 1.1 自然风景（5个）

| ID | 提示词 | 难度 | 预期效果 |
|----|--------|------|----------|
| N1 | "A serene mountain lake at sunset with reflections" | ⭐⭐ | 静态场景，高一致性 |
| N2 | "Ocean waves crashing on a rocky shore at golden hour" | ⭐⭐⭐ | 动态水面，需要连贯 |
| N3 | "Clouds slowly drifting across a blue sky" | ⭐⭐ | 缓慢运动，高一致性 |
| N4 | "A waterfall cascading down a cliff into a misty pool" | ⭐⭐⭐ | 水流运动，复杂 |
| N5 | "Autumn leaves falling gently in a forest" | ⭐⭐⭐ | 粒子运动，多样 |

### 1.2 动物运动（5个）

| ID | 提示词 | 难度 | 预期效果 |
|----|--------|------|----------|
| A1 | "A cat playing with a ball of yarn in a sunny room" | ⭐⭐⭐ | 复杂运动，需要追踪 |
| A2 | "A dog running happily through a grassy field" | ⭐⭐⭐⭐ | 快速运动，挑战一致性 |
| A3 | "A bird flying across a clear blue sky" | ⭐⭐⭐ | 持续运动，轨迹稳定 |
| A4 | "A fish swimming gracefully in a coral reef" | ⭐⭐⭐ | 水下运动，光线变化 |
| A5 | "A butterfly landing on a flower in slow motion" | ⭐⭐⭐⭐ | 慢动作，细节要求高 |

### 1.3 人物动作（5个）

| ID | 提示词 | 难度 | 预期效果 |
|----|--------|------|----------|
| P1 | "A person walking through a park on a sunny day" | ⭐⭐⭐ | 基础人物运动 |
| P2 | "A woman dancing gracefully in a studio" | ⭐⭐⭐⭐ | 复杂动作，姿态变化 |
| P3 | "A child playing with toys on the floor" | ⭐⭐⭐ | 自然动作 |
| P4 | "A musician playing the violin passionately" | ⭐⭐⭐⭐ | 手部细节，表情 |
| P5 | "A chef cooking in a kitchen, chopping vegetables" | ⭐⭐⭐⭐⭐ | 复杂交互，多物体 |

### 1.4 城市场景（5个）

| ID | 提示词 | 难度 | 预期效果 |
|----|--------|------|----------|
| C1 | "Cars driving on a busy city street at night" | ⭐⭐⭐⭐ | 多物体运动 |
| C2 | "A train passing through a station" | ⭐⭐⭐ | 大物体运动 |
| C3 | "People walking in a crowded marketplace" | ⭐⭐⭐⭐⭐ | 多人物，复杂 |
| C4 | "Aerial view of a city skyline at sunset" | ⭐⭐ | 相对静态 |
| C5 | "Rain falling on a city street with reflections" | ⭐⭐⭐⭐ | 粒子效果，反射 |

---

## 二、基准指标定义

### 2.1 质量指标

```python
quality_metrics = {
    "fvd": {
        "description": "Fréchet Video Distance",
        "target": "< 200",
        "weight": 0.4,
        "calculation": "特征提取 + 统计距离",
    },
    "fid_per_frame": {
        "description": "单帧FID",
        "target": "< 50",
        "weight": 0.2,
        "calculation": "每帧Inception特征",
    },
    "lpips": {
        "description": "感知相似度",
        "target": "< 0.3",
        "weight": 0.2,
        "calculation": "VGG特征距离",
    },
    "clip_score": {
        "description": "CLIP文本-图像相似度",
        "target": "> 0.25",
        "weight": 0.2,
        "calculation": "CLIP嵌入余弦相似度",
    },
}
```

### 2.2 一致性指标

```python
consistency_metrics = {
    "temporal_ssim": {
        "description": "时间SSIM",
        "target": "> 0.95",
        "weight": 0.5,
        "calculation": "相邻帧SSIM平均",
    },
    "flow_consistency": {
        "description": "光流一致性",
        "target": "< 5.0",
        "weight": 0.3,
        "calculation": "光流平滑度",
    },
    "flickering_score": {
        "description": "闪烁分数",
        "target": "< 0.1",
        "weight": 0.2,
        "calculation": "帧间差异方差",
    },
}
```

### 2.3 速度指标

```python
speed_metrics = {
    "generation_time": {
        "description": "生成时间",
        "target": "< 30秒 (720p/16帧)",
        "weight": 0.5,
    },
    "fps": {
        "description": "生成帧率",
        "target": "> 0.5 fps",
        "weight": 0.3,
    },
    "memory_peak": {
        "description": "显存峰值",
        "target": "< 16 GB",
        "weight": 0.2,
    },
}
```

---

## 三、测试脚本模板

### 3.1 单测试用例

```python
def run_single_test(
    pipeline,
    prompt: str,
    test_id: str,
    output_dir: str,
):
    """运行单个测试"""
    import time
    
    # 记录开始时间
    start_time = time.time()
    
    # 生成视频
    result = pipeline.generate(prompt)
    
    # 计算耗时
    elapsed = time.time() - start_time
    
    # 计算指标
    metrics = {
        "generation_time": elapsed,
        "fps": len(result.frames) / elapsed,
        "avg_consistency": result.avg_consistency,
        "memory_peak": get_memory_peak(),
    }
    
    # 保存结果
    save_result(result, f"{output_dir}/{test_id}")
    
    return {
        "test_id": test_id,
        "prompt": prompt,
        "metrics": metrics,
        "passed": check_pass(metrics),
    }
```

### 3.2 批量测试

```python
def run_benchmark(
    pipeline,
    test_cases: List[dict],
    output_dir: str,
):
    """运行基准测试"""
    results = []
    
    for test in test_cases:
        result = run_single_test(
            pipeline,
            test["prompt"],
            test["id"],
            output_dir,
        )
        results.append(result)
        
        # 打印进度
        print(f"[{test['id']}] {'✅' if result['passed'] else '❌'}")
    
    # 生成报告
    report = generate_report(results)
    save_report(report, f"{output_dir}/benchmark_report.md")
    
    return results
```

### 3.3 报告生成

```python
def generate_report(results: List[dict]) -> str:
    """生成测试报告"""
    passed = sum(1 for r in results if r["passed"])
    total = len(results)
    
    avg_time = sum(r["metrics"]["generation_time"] for r in results) / total
    avg_consistency = sum(r["metrics"]["avg_consistency"] for r in results) / total
    
    report = f"""# 视频生成基准测试报告

## 总体结果

| 指标 | 值 |
|------|-----|
| 通过率 | {passed}/{total} ({passed/total*100:.1f}%) |
| 平均生成时间 | {avg_time:.2f}秒 |
| 平均一致性 | {avg_consistency:.4f} |

## 详细结果

| ID | 时间 | 一致性 | 通过 |
|----|------|--------|------|
"""
    for r in results:
        report += f"| {r['test_id']} | {r['metrics']['generation_time']:.2f}s | {r['metrics']['avg_consistency']:.4f} | {'✅' if r['passed'] else '❌'} |\n"
    
    return report
```

---

## 四、预期结果范围

### 4.1 质量预期

| 场景类型 | FVD范围 | 一致性范围 |
|---------|---------|-----------|
| 自然风景 | 100-180 | 0.96-0.99 |
| 动物运动 | 150-220 | 0.93-0.97 |
| 人物动作 | 180-250 | 0.92-0.96 |
| 城市场景 | 120-200 | 0.94-0.98 |

### 4.2 速度预期

| 分辨率 | 帧数 | 预期时间 |
|--------|------|----------|
| 480p | 16 | 5-10秒 |
| 720p | 16 | 15-30秒 |
| 720p | 32 | 30-60秒 |
| 1080p | 16 | 30-60秒 |

---

## 五、测试执行流程

```bash
# 1. 准备环境
python -m venv venv
source venv/bin/activate
pip install -r requirements.txt

# 2. 运行测试
python tests/run_benchmark.py --config tests/benchmark_config.yaml

# 3. 查看报告
cat output/benchmark_report.md

# 4. 可视化结果
python scripts/visualize_results.py --results output/results.json
```

---

**下一步：执行基准测试！**
