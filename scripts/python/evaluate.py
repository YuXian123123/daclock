#!/usr/bin/env python3
"""
视频评估工具脚本
用于计算视频的帧间SSIM和PSNR值
"""

import cv2
import numpy as np
from skimage.metrics import structural_similarity as ssim
from skimage.metrics import peak_signal_noise_ratio as psnr
import argparse
import json
import os
from typing import Dict, List, Tuple, Any


def calculate_ssim(video_path: str) -> List[float]:
    """
    计算视频帧间的SSIM值

    Args:
        video_path (str): 视频文件路径

    Returns:
        List[float]: 每对相邻帧之间的SSIM值列表
    """
    cap = cv2.VideoCapture(video_path)

    if not cap.isOpened():
        raise ValueError(f"无法打开视频文件: {video_path}")

    ssim_values = []
    prev_frame = None

    while True:
        ret, frame = cap.read()
        if not ret:
            break

        # 转换为灰度图以计算SSIM
        gray_frame = cv2.cvtColor(frame, cv2.COLOR_BGR2GRAY)

        if prev_frame is not None:
            # 计算SSIM值
            ssim_val = ssim(prev_frame, gray_frame)
            ssim_values.append(ssim_val)

        prev_frame = gray_frame

    cap.release()
    return ssim_values


def calculate_psnr(video_path: str) -> List[float]:
    """
    计算视频帧间的PSNR值

    Args:
        video_path (str): 视频文件路径

    Returns:
        List[float]: 每对相邻帧之间的PSNR值列表
    """
    cap = cv2.VideoCapture(video_path)

    if not cap.isOpened():
        raise ValueError(f"无法打开视频文件: {video_path}")

    psnr_values = []
    prev_frame = None

    while True:
        ret, frame = cap.read()
        if not ret:
            break

        # 转换为灰度图以计算PSNR
        gray_frame = cv2.cvtColor(frame, cv2.COLOR_BGR2GRAY)

        if prev_frame is not None:
            # 计算PSNR值
            psnr_val = psnr(prev_frame, gray_frame)
            psnr_values.append(psnr_val)

        prev_frame = gray_frame

    cap.release()
    return psnr_values


def analyze_video(video_path: str) -> Dict[str, Any]:
    """
    综合分析视频质量

    Args:
        video_path (str): 视频文件路径

    Returns:
        Dict[str, Any]: 包含分析结果的字典
    """
    if not os.path.exists(video_path):
        raise FileNotFoundError(f"视频文件不存在: {video_path}")

    # 计算SSIM和PSNR值
    ssim_values = calculate_ssim(video_path)
    psnr_values = calculate_psnr(video_path)

    # 获取视频基本信息
    cap = cv2.VideoCapture(video_path)
    fps = cap.get(cv2.CAP_PROP_FPS)
    frame_count = int(cap.get(cv2.CAP_PROP_FRAME_COUNT))
    width = int(cap.get(cv2.CAP_PROP_FRAME_WIDTH))
    height = int(cap.get(cv2.CAP_PROP_FRAME_HEIGHT))
    cap.release()

    # 计算统计信息
    results = {
        'video_path': video_path,
        'video_info': {
            'fps': fps,
            'frame_count': frame_count,
            'width': width,
            'height': height
        },
        'ssim': {
            'values': ssim_values,
            'mean': float(np.mean(ssim_values)) if ssim_values else 0.0,
            'std': float(np.std(ssim_values)) if ssim_values else 0.0,
            'min': float(np.min(ssim_values)) if ssim_values else 0.0,
            'max': float(np.max(ssim_values)) if ssim_values else 0.0
        },
        'psnr': {
            'values': psnr_values,
            'mean': float(np.mean(psnr_values)) if psnr_values else 0.0,
            'std': float(np.std(psnr_values)) if psnr_values else 0.0,
            'min': float(np.min(psnr_values)) if psnr_values else 0.0,
            'max': float(np.max(psnr_values)) if psnr_values else 0.0
        }
    }

    return results


def generate_report(results: Dict[str, Any], output_path: str = None) -> str:
    """
    生成评估报告

    Args:
        results (Dict[str, Any]): analyze_video函数返回的分析结果
        output_path (str, optional): 输出报告的文件路径

    Returns:
        str: 生成的报告内容
    """
    report = []
    report.append("=" * 50)
    report.append("视频质量评估报告")
    report.append("=" * 50)
    report.append("")

    # 视频基本信息
    report.append("1. 视频基本信息")
    report.append("-" * 30)
    video_info = results['video_info']
    report.append(f"文件路径: {results['video_path']}")
    report.append(f"分辨率: {video_info['width']} x {video_info['height']}")
    report.append(f"帧率: {video_info['fps']} FPS")
    report.append(f"总帧数: {video_info['frame_count']}")
    report.append("")

    # SSIM结果
    report.append("2. SSIM (结构相似性) 分析")
    report.append("-" * 30)
    ssim_data = results['ssim']
    report.append(f"平均值: {ssim_data['mean']:.4f}")
    report.append(f"标准差: {ssim_data['std']:.4f}")
    report.append(f"最小值: {ssim_data['min']:.4f}")
    report.append(f"最大值: {ssim_data['max']:.4f}")
    report.append(f"有效帧对数: {len(ssim_data['values'])}")
    report.append("")

    # PSNR结果
    report.append("3. PSNR (峰值信噪比) 分析")
    report.append("-" * 30)
    psnr_data = results['psnr']
    report.append(f"平均值: {psnr_data['mean']:.2f} dB")
    report.append(f"标准差: {psnr_data['std']:.2f} dB")
    report.append(f"最小值: {psnr_data['min']:.2f} dB")
    report.append(f"最大值: {psnr_data['max']:.2f} dB")
    report.append(f"有效帧对数: {len(psnr_data['values'])}")
    report.append("")

    # 质量评估
    report.append("4. 质量评估")
    report.append("-" * 30)

    # SSIM质量评估
    avg_ssim = ssim_data['mean']
    if avg_ssim >= 0.95:
        ssim_quality = "优秀"
    elif avg_ssim >= 0.85:
        ssim_quality = "良好"
    elif avg_ssim >= 0.75:
        ssim_quality = "一般"
    else:
        ssim_quality = "较差"

    # PSNR质量评估
    avg_psnr = psnr_data['mean']
    if avg_psnr >= 40:
        psnr_quality = "优秀"
    elif avg_psnr >= 30:
        psnr_quality = "良好"
    elif avg_psnr >= 20:
        psnr_quality = "一般"
    else:
        psnr_quality = "较差"

    report.append(f"SSIM质量等级: {ssim_quality} ({avg_ssim:.4f})")
    report.append(f"PSNR质量等级: {psnr_quality} ({avg_psnr:.2f} dB)")
    report.append("")

    # 总结
    report.append("5. 总结")
    report.append("-" * 30)
    if ssim_quality == "优秀" and psnr_quality == "优秀":
        summary = "视频质量优秀，帧间变化平滑，适合高质量播放。"
    elif ssim_quality in ["优秀", "良好"] and psnr_quality in ["优秀", "良好"]:
        summary = "视频质量良好，帧间变化较为平滑，适合一般播放需求。"
    elif ssim_quality == "较差" or psnr_quality == "较差":
        summary = "视频质量较差，可能存在明显的帧间跳跃或失真。"
    else:
        summary = "视频质量一般，可能存在轻微的帧间变化问题。"

    report.append(summary)
    report.append("")
    report.append("=" * 50)
    report.append("报告生成完成")
    report.append("=" * 50)

    report_content = "\n".join(report)

    # 如果指定了输出路径，则写入文件
    if output_path:
        with open(output_path, 'w', encoding='utf-8') as f:
            f.write(report_content)
        print(f"报告已保存至: {output_path}")

    return report_content


def main():
    """
    主函数，用于命令行调用
    """
    parser = argparse.ArgumentParser(description='视频质量评估工具')
    parser.add_argument('video_path', help='视频文件路径')
    parser.add_argument('-o', '--output', help='输出报告文件路径')
    parser.add_argument('--json', action='store_true', help='以JSON格式输出结果')

    args = parser.parse_args()

    try:
        # 分析视频
        results = analyze_video(args.video_path)

        if args.json:
            # 以JSON格式输出
            print(json.dumps(results, indent=2, ensure_ascii=False))
        else:
            # 生成并显示报告
            report = generate_report(results, args.output)
            print(report)

    except Exception as e:
        print(f"错误: {e}")
        return 1

    return 0


if __name__ == "__main__":
    exit(main())