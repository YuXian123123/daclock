# 视频生成训练数据集指南

## 一、公开视频数据集

### 1.1 大规模数据集

| 数据集 | 规模 | 分辨率 | 用途 | 下载 |
|--------|------|--------|------|------|
| **WebVid-2M** | 2M视频 | 336p | 文本-视频对 | [HuggingFace](https://huggingface.co/datasets/webvid) |
| **Panda-70M** | 70M视频 | 720p | 高质量视频 | [官网](https://snap-research.github.io/Panda-70M/) |
| **InternVid** | 234M视频 | 多种 | 大规模预训练 | [HuggingFace](https://huggingface.co/datasets/OpenGVLab/InternVid) |
| **Ego4D** | 3.7K小时 | 1080p | 第一人称 | [官网](https://ego4d-data.org/) |
| **Kinetics-700** | 650K视频 | 720p | 动作识别 | [官网](https://www.deepmind.com/open-source/kinetics) |

### 1.2 高质量数据集

| 数据集 | 规模 | 特点 | 用途 |
|--------|------|------|------|
| **MCG-10M** | 10M | 电影级质量 | 高质量生成 |
| **HD-VG-130M** | 130M | 高清视频 | 高清生成 |
| **LAION-5B** (图像) | 5B | 图像-文本对 | 预训练 |

### 1.3 垂直领域数据集

| 数据集 | 领域 | 规模 |
|--------|------|------|
| **UCF-101** | 动作识别 | 13K视频 |
| **HMDB-51** | 人类动作 | 7K视频 |
| **Something-Something-V2** | 人类动作 | 220K视频 |
| **DAVIS** | 视频分割 | 高质量 |

---

## 二、数据预处理

### 2.1 视频预处理流程

```python
import cv2
import numpy as np
from pathlib import Path

def preprocess_video(
    video_path: str,
    output_dir: str,
    target_fps: int = 8,
    target_resolution: tuple = (720, 1280),
    max_frames: int = 64,
):
    """视频预处理"""
    cap = cv2.VideoCapture(video_path)
    
    # 获取原始信息
    original_fps = cap.get(cv2.CAP_PROP_FPS)
    total_frames = int(cap.get(cv2.CAP_PROP_FRAME_COUNT))
    
    # 计算采样间隔
    sample_interval = max(1, int(original_fps / target_fps))
    
    frames = []
    frame_count = 0
    
    while len(frames) < max_frames:
        ret, frame = cap.read()
        if not ret:
            break
        
        # 按间隔采样
        if frame_count % sample_interval == 0:
            # 调整分辨率
            frame = cv2.resize(frame, target_resolution)
            # 归一化到[-1, 1]
            frame = (frame.astype(np.float32) / 127.5) - 1.0
            frames.append(frame)
        
        frame_count += 1
    
    cap.release()
    
    # 保存为numpy
    video_tensor = np.stack(frames)
    output_path = Path(output_dir) / f"{Path(video_path).stem}.npy"
    np.save(output_path, video_tensor)
    
    return video_tensor
```

### 2.2 批量处理

```python
from concurrent.futures import ProcessPoolExecutor
from tqdm import tqdm

def batch_preprocess(
    video_dir: str,
    output_dir: str,
    num_workers: int = 8,
):
    """批量预处理"""
    video_paths = list(Path(video_dir).glob("*.mp4"))
    
    with ProcessPoolExecutor(num_workers) as executor:
        list(tqdm(
            executor.map(
                lambda p: preprocess_video(p, output_dir),
                video_paths
            ),
            total=len(video_paths)
        ))
```

### 2.3 数据增强

```python
import albumentations as A

def video_augmentation(frames: np.ndarray):
    """视频数据增强"""
    transform = A.Compose([
        A.RandomCrop(640, 1152, p=0.5),
        A.HorizontalFlip(p=0.5),
        A.ColorJitter(brightness=0.1, contrast=0.1, p=0.3),
        A.GaussianBlur(blur_limit=3, p=0.1),
    ])
    
    augmented = []
    for frame in frames:
        aug_frame = transform(image=frame)["image"]
        augmented.append(aug_frame)
    
    return np.stack(augmented)
```

---

## 三、数据集构建

### 3.1 自建数据集流程

```python
class VideoDatasetBuilder:
    """视频数据集构建器"""
    
    def __init__(self, output_dir: str):
        self.output_dir = Path(output_dir)
        self.output_dir.mkdir(parents=True, exist_ok=True)
        
    def collect_videos(
        self,
        sources: list,
        min_duration: float = 2.0,
        max_duration: float = 10.0,
    ):
        """收集视频"""
        valid_videos = []
        
        for source in sources:
            videos = self.scan_source(source)
            for video in videos:
                duration = self.get_duration(video)
                if min_duration <= duration <= max_duration:
                    valid_videos.append(video)
        
        return valid_videos
    
    def annotate_videos(self, videos: list, caption_model):
        """自动标注视频"""
        annotations = []
        
        for video in videos:
            # 提取关键帧
            key_frames = self.extract_key_frames(video, num_frames=4)
            
            # 使用模型生成描述
            captions = []
            for frame in key_frames:
                caption = caption_model.generate_caption(frame)
                captions.append(caption)
            
            # 合并描述
            final_caption = self.merge_captions(captions)
            
            annotations.append({
                "video_path": str(video),
                "caption": final_caption,
            })
        
        return annotations
    
    def save_dataset(self, annotations: list, name: str):
        """保存数据集"""
        import json
        
        # 保存元数据
        metadata = {
            "name": name,
            "num_videos": len(annotations),
            "created_at": datetime.now().isoformat(),
        }
        
        with open(self.output_dir / "metadata.json", "w") as f:
            json.dump(metadata, f, indent=2)
        
        # 保存标注
        with open(self.output_dir / f"{name}_annotations.json", "w") as f:
            json.dump(annotations, f, indent=2)
```

---

## 四、数据集下载脚本

### 4.1 WebVid-2M下载

```bash
#!/bin/bash
# 下载 WebVid-2M 数据集

echo "开始下载 WebVid-2M..."

# 使用 huggingface-cli
pip install huggingface_hub[cli]

# 下载数据集
huggingface-cli download \
    --repo-type dataset \
    --local-dir ./data/webvid-2m \
    mhraproject/webvid

echo "下载完成！"
```

### 4.2 Kinetics-700下载

```python
# 下载 Kinetics-700

import pandas as pd
import requests
from pathlib import Path

def download_kinetics700(output_dir: str):
    """下载Kinetics-700数据集"""
    
    # 下载标注文件
    train_csv = "https://s3.amazonaws.com/kinetics/700/train.csv"
    val_csv = "https://s3.amazonaws.com/kinetics/700/validate.csv"
    
    train_df = pd.read_csv(train_csv)
    val_df = pd.read_csv(val_csv)
    
    # 下载视频
    for _, row in train_df.iterrows():
        youtube_id = row['youtube_id']
        start_time = row['time_start']
        end_time = row['time_end']
        
        # 使用 youtube-dl 下载
        url = f"https://www.youtube.com/watch?v={youtube_id}"
        
        # ... 下载逻辑
```

---

## 五、数据集统计

### 5.1 推荐配置

| 训练阶段 | 数据集 | 规模 | 训练时间 |
|---------|--------|------|----------|
| 预训练 | WebVid-2M | 2M | ~1周 |
| 微调 | Panda-70M (子集) | 10M | ~2周 |
| 精调 | 自建高质量 | 100K | ~3天 |

### 5.2 存储需求

| 数据集 | 原始大小 | 压缩后 | 下载时间 |
|--------|----------|--------|----------|
| WebVid-2M | ~500GB | ~200GB | ~2天 |
| Kinetics-700 | ~100GB | ~50GB | ~1天 |
| 自建10M | ~1TB | ~400GB | - |

---

## 六、本地数据集管理

```bash
# 数据集目录结构
data/
├── datasets/
│   ├── webvid-2m/
│   │   ├── videos/
│   │   ├── annotations.json
│   │   └── metadata.json
│   ├── kinetics-700/
│   └── custom/
├── preprocessed/
│   ├── train/
│   └── val/
└── cache/
```

---

**下一步：开始下载和准备数据集！**
