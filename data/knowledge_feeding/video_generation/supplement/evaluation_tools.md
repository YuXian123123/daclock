# 视频生成模型评估工具实现

## 一、质量评估工具

### 1.1 FVD (Fréchet Video Distance)

```python
import numpy as np
import torch
from scipy import linalg
from typing import List

class FVDCalculator:
    """FVD计算器"""
    
    def __init__(self, feature_extractor: str = "i3d"):
        """
        Args:
            feature_extractor: 特征提取器 ("i3d", "s3d", "r3d")
        """
        self.feature_extractor = self.load_feature_extractor(feature_extractor)
    
    def load_feature_extractor(self, name: str):
        """加载特征提取器"""
        if name == "i3d":
            # 使用I3D模型提取视频特征
            from pytorchvideo.models.hub import i3d_r50
            model = i3d_r50(pretrained=True)
        elif name == "s3d":
            # 使用S3D模型
            from pytorchvideo.models.hub import s3d
            model = s3d(pretrained=True)
        else:
            raise ValueError(f"Unknown feature extractor: {name}")
        
        model.eval()
        return model
    
    def extract_features(self, videos: torch.Tensor) -> np.ndarray:
        """提取视频特征
        
        Args:
            videos: [N, T, C, H, W] 视频张量
        
        Returns:
            features: [N, D] 特征向量
        """
        with torch.no_grad():
            features = self.feature_extractor(videos)
        return features.cpu().numpy()
    
    def calculate_fvd(
        self,
        real_videos: torch.Tensor,
        generated_videos: torch.Tensor,
    ) -> float:
        """计算FVD
        
        Args:
            real_videos: 真实视频 [N, T, C, H, W]
            generated_videos: 生成视频 [M, T, C, H, W]
        
        Returns:
            fvd: FVD分数（越低越好）
        """
        # 提取特征
        real_features = self.extract_features(real_videos)
        gen_features = self.extract_features(generated_videos)
        
        # 计算均值和协方差
        mu_real = np.mean(real_features, axis=0)
        mu_gen = np.mean(gen_features, axis=0)
        
        sigma_real = np.cov(real_features, rowvar=False)
        sigma_gen = np.cov(gen_features, rowvar=False)
        
        # 计算FVD
        diff = mu_real - mu_gen
        
        # 计算协方差矩阵的平方根
        covmean = linalg.sqrtm(sigma_real @ sigma_gen)
        
        # 处理数值问题
        if np.iscomplexobj(covmean):
            covmean = covmean.real
        
        fvd = diff @ diff + np.trace(sigma_real + sigma_gen - 2 * covmean)
        
        return float(fvd)


def calculate_fvd_simple(
    real_features: np.ndarray,
    gen_features: np.ndarray,
) -> float:
    """简化版FVD计算（已提取特征）
    
    Args:
        real_features: 真实视频特征 [N, D]
        gen_features: 生成视频特征 [M, D]
    """
    mu1 = np.mean(real_features, axis=0)
    mu2 = np.mean(gen_features, axis=0)
    
    sigma1 = np.cov(real_features, rowvar=False)
    sigma2 = np.cov(gen_features, rowvar=False)
    
    diff = mu1 - mu2
    covmean = linalg.sqrtm(sigma1 @ sigma2)
    
    if np.iscomplexobj(covmean):
        covmean = covmean.real
    
    return float(diff @ diff + np.trace(sigma1 + sigma2 - 2 * covmean))
```

### 1.2 SSIM (Structural Similarity Index)

```python
import torch
import torch.nn.functional as F

def ssim(
    img1: torch.Tensor,
    img2: torch.Tensor,
    window_size: int = 11,
    channel: int = 3,
) -> torch.Tensor:
    """计算SSIM
    
    Args:
        img1: 图像1 [B, C, H, W]
        img2: 图像2 [B, C, H, W]
        window_size: 窗口大小
        channel: 通道数
    
    Returns:
        ssim: SSIM分数
    """
    # 高斯窗口
    sigma = 1.5
    gauss = torch.Tensor([
        np.exp(-(x - window_size // 2) ** 2 / float(2 * sigma ** 2))
        for x in range(window_size)
    ])
    gauss = gauss / gauss.sum()
    
    # 2D高斯核
    window = gauss.unsqueeze(1) * gauss.unsqueeze(0)
    window = window.unsqueeze(0).unsqueeze(0)
    window = window.expand(channel, 1, window_size, window_size).contiguous()
    window = window.to(img1.device).type_as(img1)
    
    # 常数
    C1 = 0.01 ** 2
    C2 = 0.03 ** 2
    
    mu1 = F.conv2d(img1, window, padding=window_size // 2, groups=channel)
    mu2 = F.conv2d(img2, window, padding=window_size // 2, groups=channel)
    
    mu1_sq = mu1.pow(2)
    mu2_sq = mu2.pow(2)
    mu1_mu2 = mu1 * mu2
    
    sigma1_sq = F.conv2d(img1 * img1, window, padding=window_size // 2, groups=channel) - mu1_sq
    sigma2_sq = F.conv2d(img2 * img2, window, padding=window_size // 2, groups=channel) - mu2_sq
    sigma12 = F.conv2d(img1 * img2, window, padding=window_size // 2, groups=channel) - mu1_mu2
    
    ssim_map = ((2 * mu1_mu2 + C1) * (2 * sigma12 + C2)) / \
               ((mu1_sq + mu2_sq + C1) * (sigma1_sq + sigma2_sq + C2))
    
    return ssim_map.mean()


def temporal_consistency_ssim(frames: torch.Tensor) -> dict:
    """计算视频的时间一致性（基于SSIM）
    
    Args:
        frames: 视频帧 [T, C, H, W]
    
    Returns:
        dict: 包含mean, min, max, std
    """
    ssim_scores = []
    
    for i in range(1, len(frames)):
        score = ssim(
            frames[i-1].unsqueeze(0),
            frames[i].unsqueeze(0),
        )
        ssim_scores.append(score.item())
    
    return {
        "mean": np.mean(ssim_scores),
        "min": np.min(ssim_scores),
        "max": np.max(ssim_scores),
        "std": np.std(ssim_scores),
        "scores": ssim_scores,
    }
```

---

## 二、速度评估工具

```python
import time
import torch
from dataclasses import dataclass
from typing import Callable

@dataclass
class SpeedBenchmark:
    """速度基准测试结果"""
    total_time: float
    fps: float
    frames_generated: int
    resolution: tuple
    memory_peak: float
    memory_avg: float


class SpeedEvaluator:
    """速度评估器"""
    
    def __init__(self, device: str = "cuda"):
        self.device = device
    
    def benchmark_generation(
        self,
        generate_fn: Callable,
        prompt: str,
        resolution: tuple,
        num_frames: int,
        num_runs: int = 3,
    ) -> SpeedBenchmark:
        """基准测试生成速度
        
        Args:
            generate_fn: 生成函数
            prompt: 提示词
            resolution: 分辨率 (H, W)
            num_frames: 帧数
            num_runs: 运行次数
        
        Returns:
            benchmark: 基准测试结果
        """
        times = []
        memory_peaks = []
        
        for _ in range(num_runs):
            # 清理GPU
            torch.cuda.empty_cache()
            torch.cuda.reset_peak_memory_stats()
            
            # 计时
            start = time.time()
            video = generate_fn(
                prompt=prompt,
                resolution=resolution,
                num_frames=num_frames,
            )
            elapsed = time.time() - start
            
            times.append(elapsed)
            memory_peaks.append(torch.cuda.max_memory_allocated() / 1e9)  # GB
        
        avg_time = np.mean(times)
        avg_memory_peak = np.mean(memory_peaks)
        
        return SpeedBenchmark(
            total_time=avg_time,
            fps=num_frames / avg_time,
            frames_generated=num_frames,
            resolution=resolution,
            memory_peak=avg_memory_peak,
            memory_avg=avg_memory_peak * 0.7,  # 估计
        )
    
    def compare_configs(
        self,
        generate_fn: Callable,
        configs: List[dict],
    ) -> List[dict]:
        """比较不同配置的速度
        
        Args:
            generate_fn: 生成函数
            configs: 配置列表
        
        Returns:
            results: 各配置的测试结果
        """
        results = []
        
        for config in configs:
            benchmark = self.benchmark_generation(
                generate_fn,
                **config,
            )
            results.append({
                "config": config,
                "benchmark": benchmark,
            })
        
        return results
```

---

## 三、可视化工具

```python
import matplotlib.pyplot as plt
from pathlib import Path

def visualize_video_frames(
    frames: torch.Tensor,
    output_path: str = None,
    num_display: int = 8,
):
    """可视化视频帧
    
    Args:
        frames: [T, C, H, W]
        output_path: 保存路径
        num_display: 显示帧数
    """
    T = len(frames)
    indices = np.linspace(0, T - 1, num_display, dtype=int)
    
    fig, axes = plt.subplots(1, num_display, figsize=(num_display * 2, 2))
    
    for i, idx in enumerate(indices):
        frame = frames[idx].permute(1, 2, 0).cpu().numpy()
        frame = (frame + 1) / 2  # [-1, 1] -> [0, 1]
        frame = np.clip(frame, 0, 1)
        
        axes[i].imshow(frame)
        axes[i].axis("off")
        axes[i].set_title(f"Frame {idx}")
    
    plt.tight_layout()
    
    if output_path:
        plt.savefig(output_path, dpi=150)
    else:
        plt.show()
    
    plt.close()


def plot_consistency_scores(
    scores: List[float],
    output_path: str = None,
):
    """绘制一致性分数曲线
    
    Args:
        scores: SSIM分数列表
        output_path: 保存路径
    """
    plt.figure(figsize=(10, 4))
    
    plt.plot(scores, label="SSIM Score")
    plt.axhline(y=0.95, color="r", linestyle="--", label="Target (0.95)")
    
    plt.xlabel("Frame Index")
    plt.ylabel("SSIM Score")
    plt.title("Temporal Consistency")
    plt.legend()
    plt.grid(True, alpha=0.3)
    
    if output_path:
        plt.savefig(output_path, dpi=150)
    else:
        plt.show()
    
    plt.close()


def generate_evaluation_report(
    fvd_score: float,
    consistency: dict,
    speed_benchmark: SpeedBenchmark,
    output_path: str,
):
    """生成评估报告
    
    Args:
        fvd_score: FVD分数
        consistency: 一致性指标
        speed_benchmark: 速度基准
        output_path: 保存路径
    """
    report = f"""# 视频生成评估报告

## 质量指标

| 指标 | 值 | 目标 | 达标 |
|------|-----|------|------|
| FVD | {fvd_score:.2f} | < 200 | {"✅" if fvd_score < 200 else "❌"} |
| SSIM (mean) | {consistency["mean"]:.4f} | > 0.95 | {"✅" if consistency["mean"] > 0.95 else "❌"} |
| SSIM (min) | {consistency["min"]:.4f} | > 0.90 | {"✅" if consistency["min"] > 0.90 else "❌"} |

## 速度指标

| 指标 | 值 | 目标 | 达标 |
|------|-----|------|------|
| 生成时间 | {speed_benchmark.total_time:.2f}s | < 30s | {"✅" if speed_benchmark.total_time < 30 else "❌"} |
| FPS | {speed_benchmark.fps:.2f} | - | - |
| 显存峰值 | {speed_benchmark.memory_peak:.2f}GB | < 16GB | {"✅" if speed_benchmark.memory_peak < 16 else "❌"} |

## 配置信息

- 分辨率: {speed_benchmark.resolution}
- 帧数: {speed_benchmark.frames_generated}

---
生成时间: {datetime.now().isoformat()}
"""
    
    with open(output_path, "w") as f:
        f.write(report)
```

---

## 四、完整评估流程

```python
def full_evaluation(
    pipeline,
    test_prompts: List[str],
    output_dir: str,
):
    """完整评估流程"""
    output_dir = Path(output_dir)
    output_dir.mkdir(parents=True, exist_ok=True)
    
    # 初始化评估器
    fvd_calc = FVDCalculator()
    speed_eval = SpeedEvaluator()
    
    all_results = []
    
    for i, prompt in enumerate(test_prompts):
        print(f"评估 {i+1}/{len(test_prompts)}: {prompt}")
        
        # 生成视频
        video = pipeline(prompt, num_frames=16)
        
        # 计算一致性
        consistency = temporal_consistency_ssim(video)
        
        # 速度测试
        speed = speed_eval.benchmark_generation(
            pipeline,
            prompt,
            resolution=(720, 1280),
            num_frames=16,
        )
        
        # 可视化
        visualize_video_frames(
            video,
            output_dir / f"video_{i}.png",
        )
        plot_consistency_scores(
            consistency["scores"],
            output_dir / f"consistency_{i}.png",
        )
        
        all_results.append({
            "prompt": prompt,
            "consistency": consistency,
            "speed": speed,
        })
    
    # 生成总结报告
    # ...
    
    return all_results
```

---

**下一步：使用这些工具进行实际评估！**
