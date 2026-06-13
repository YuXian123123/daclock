#!/usr/bin/env python3
"""
大时钟视频生成 - Python推理桥接

用途：
1. 快速原型验证
2. 与Rust主程序桥接
3. 测试视频生成能力

目标指标：
- 速度: 720p/16帧 < 30秒
- 质量: FVD < 200
- 一致性: SSIM > 0.95
"""

import os
import sys
import json
import time
import argparse
from pathlib import Path

# 设置环境变量优化
os.environ["TOKENIZERS_PARALLELISM"] = "false"

def check_gpu():
    """检查GPU可用性"""
    try:
        import torch
        if torch.cuda.is_available():
            gpu_name = torch.cuda.get_device_name(0)
            gpu_memory = torch.cuda.get_device_properties(0).total_memory / 1024**3
            print(f"[INFO] GPU检测: {gpu_name}, 显存: {gpu_memory:.1f}GB", file=sys.stderr)
            return True
        else:
            print("[INFO] 未检测到GPU，使用CPU模式", file=sys.stderr)
            return False
    except Exception as e:
        print(f"[WARN] GPU检测失败: {e}", file=sys.stderr)
        return False

def load_pipeline(model_name="THUDM/CogVideoX-2b", use_cpu_offload=None):
    """
    加载视频生成管线

    Args:
        model_name: 模型名称
        use_cpu_offload: 是否使用CPU卸载 (None=自动判断)
    """
    import torch
    from diffusers import CogVideoXPipeline, CogVideoXImageToVideoPipeline
    from diffusers.utils import export_to_video

    print(f"[INFO] 加载模型: {model_name}", file=sys.stderr)

    dtype = torch.float16 if torch.cuda.is_available() else torch.float32

    # 加载管线
    pipeline = CogVideoXPipeline.from_pretrained(
        model_name,
        torch_dtype=dtype,
    )

    # 优化配置
    if torch.cuda.is_available():
        if use_cpu_offload is None:
            # 自动判断
            gpu_memory = torch.cuda.get_device_properties(0).total_memory / 1024**3
            use_cpu_offload = gpu_memory < 16

        if use_cpu_offload:
            # CPU卸载模式
            print("[INFO] 启用CPU卸载模式", file=sys.stderr)
            pipeline.enable_model_cpu_offload()
        else:
            # 全GPU模式（更快）
            print("[INFO] 全GPU模式", file=sys.stderr)
            pipeline.to("cuda")
    else:
        # CPU模式
        print("[INFO] CPU模式（速度较慢）", file=sys.stderr)

    # VAE分块处理（内存优化）
    pipeline.vae.enable_tiling()

    return pipeline

def generate_video(
    pipeline,
    prompt: str,
    output_path: str,
    num_frames: int = 16,
    num_inference_steps: int = 20,
    guidance_scale: float = 7.0,
    fps: int = 8,
    seed: int = None,
):
    """
    生成视频

    Args:
        pipeline: 视频生成管线
        prompt: 文本提示
        output_path: 输出路径
        num_frames: 帧数
        num_inference_steps: 推理步数
        guidance_scale: 引导强度
        fps: 输出帧率
        seed: 随机种子
    """
    import torch
    from diffusers.utils import export_to_video

    # 设置随机种子
    if seed is not None:
        generator = torch.Generator(device="cuda" if torch.cuda.is_available() else "cpu")
        generator.manual_seed(seed)
    else:
        generator = None

    print(f"[INFO] 开始生成: {prompt[:50]}...", file=sys.stderr)
    print(f"[INFO] 参数: {num_frames}帧, {num_inference_steps}步", file=sys.stderr)

    start_time = time.time()

    # 生成视频
    video = pipeline(
        prompt=prompt,
        num_frames=num_frames,
        num_inference_steps=num_inference_steps,
        guidance_scale=guidance_scale,
        generator=generator,
    ).frames[0]

    generation_time = time.time() - start_time

    # 导出视频
    export_to_video(video, output_path, fps=fps)

    # 计算指标
    result = {
        "status": "success",
        "output_path": output_path,
        "num_frames": num_frames,
        "generation_time": round(generation_time, 2),
        "fps_achieved": round(num_frames / generation_time, 2),
    }

    print(f"[INFO] 生成完成: {generation_time:.2f}秒", file=sys.stderr)

    return result

def main():
    parser = argparse.ArgumentParser(description="大时钟视频生成推理")
    parser.add_argument("--prompt", type=str, required=True, help="文本提示")
    parser.add_argument("--output", type=str, default="output.mp4", help="输出路径")
    parser.add_argument("--frames", type=int, default=16, help="帧数")
    parser.add_argument("--steps", type=int, default=20, help="推理步数")
    parser.add_argument("--guidance", type=float, default=7.0, help="引导强度")
    parser.add_argument("--model", type=str, default="THUDM/CogVideoX-2b", help="模型名称")
    parser.add_argument("--seed", type=int, default=None, help="随机种子")
    parser.add_argument("--benchmark", action="store_true", help="基准测试模式")
    parser.add_argument("--no-cpu-offload", action="store_true", help="禁用CPU卸载（全GPU模式）")

    args = parser.parse_args()

    # 检查GPU
    check_gpu()

    # 加载模型
    use_cpu_offload = not args.no_cpu_offload if args.no_cpu_offload else None
    pipeline = load_pipeline(args.model, use_cpu_offload=use_cpu_offload)

    if args.benchmark:
        # 基准测试模式：运行多个测试用例
        test_cases = [
            "A serene mountain lake at sunset, cinematic, 4k",
            "A cat playing with a ball of yarn, slow motion",
            "A bustling city street at night, neon lights, cyberpunk style",
            "A butterfly landing on a flower in a meadow",
            "Ocean waves crashing on a rocky shore, golden hour",
        ]

        results = []
        for i, prompt in enumerate(test_cases):
            output = f"benchmark_{i+1}.mp4"
            result = generate_video(
                pipeline, prompt, output,
                num_frames=args.frames,
                num_inference_steps=args.steps,
                seed=args.seed or 42,
            )
            result["test_case"] = i + 1
            result["prompt"] = prompt
            results.append(result)

        print(json.dumps({"benchmark_results": results}, indent=2))
    else:
        # 单次生成模式
        result = generate_video(
            pipeline,
            args.prompt,
            args.output,
            num_frames=args.frames,
            num_inference_steps=args.steps,
            guidance_scale=args.guidance,
            seed=args.seed,
        )
        print(json.dumps(result, indent=2))

if __name__ == "__main__":
    main()
