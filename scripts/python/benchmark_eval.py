#!/usr/bin/env python3
"""
基准数据收集与质量评估工具
用于运行基准测试并收集质量指标
"""

import json
import os
import sys
import time
import argparse
from pathlib import Path
from typing import List, Dict, Any

# 添加项目路径
project_root = Path(__file__).parent.parent.parent
sys.path.insert(0, str(project_root / "scripts" / "python"))

from evaluate import analyze_video, generate_report


def collect_benchmark_data(result_dir: str, output_file: str = None) -> Dict[str, Any]:
    """
    收集基准测试数据并计算质量指标

    Args:
        result_dir (str): 基准测试结果目录
        output_file (str, optional): 输出文件路径

    Returns:
        Dict[str, Any]: 包含所有测试结果和质量指标的字典
    """
    if not os.path.exists(result_dir):
        raise FileNotFoundError(f"结果目录不存在: {result_dir}")

    # 查找所有生成的视频文件
    video_files = list(Path(result_dir).glob("*.mp4")) + list(Path(result_dir).glob("*.avi")) + \
                  list(Path(result_dir).glob("*.mov")) + list(Path(result_dir).glob("*.mkv"))

    results = {
        "timestamp": time.strftime("%Y-%m-%d %H:%M:%S"),
        "result_dir": result_dir,
        "total_videos": len(video_files),
        "video_analysis": []
    }

    print(f"找到 {len(video_files)} 个视频文件，开始分析...")

    for i, video_path in enumerate(video_files, 1):
        print(f"[{i}/{len(video_files)}] 分析视频: {video_path.name}")
        try:
            # 分析视频质量
            analysis = analyze_video(str(video_path))

            # 添加文件名信息
            analysis["filename"] = video_path.name

            results["video_analysis"].append(analysis)
            print(f"  ✓ 完成分析: SSIM={analysis['ssim']['mean']:.4f}, PSNR={analysis['psnr']['mean']:.2f}dB")

        except Exception as e:
            print(f"  ✗ 分析失败: {str(e)}")
            results["video_analysis"].append({
                "filename": video_path.name,
                "error": str(e)
            })

    # 计算总体统计信息
    if results["video_analysis"]:
        valid_analyses = [a for a in results["video_analysis"] if "error" not in a]
        if valid_analyses:
            ssim_values = [a["ssim"]["mean"] for a in valid_analyses]
            psnr_values = [a["psnr"]["mean"] for a in valid_analyses]

            results["overall_stats"] = {
                "avg_ssim": sum(ssim_values) / len(ssim_values),
                "avg_psnr": sum(psnr_values) / len(psnr_values),
                "min_ssim": min(ssim_values),
                "max_ssim": max(ssim_values),
                "min_psnr": min(psnr_values),
                "max_psnr": max(psnr_values)
            }

    # 保存结果
    if output_file:
        with open(output_file, 'w', encoding='utf-8') as f:
            json.dump(results, f, indent=2, ensure_ascii=False)
        print(f"\n结果已保存至: {output_file}")

    return results


def evaluate_benchmark_quality(benchmark_results: Dict[str, Any], report_file: str = None) -> str:
    """
    评估基准测试质量并生成报告

    Args:
        benchmark_results (Dict[str, Any]): 基准测试结果数据
        report_file (str, optional): 报告输出文件路径

    Returns:
        str: 生成的质量评估报告
    """
    report_lines = []
    report_lines.append("=" * 60)
    report_lines.append("基准测试质量评估报告")
    report_lines.append("=" * 60)
    report_lines.append("")
    report_lines.append(f"评估时间: {benchmark_results.get('timestamp', '未知')}")
    report_lines.append(f"结果目录: {benchmark_results.get('result_dir', '未知')}")
    report_lines.append(f"视频总数: {benchmark_results.get('total_videos', 0)}")
    report_lines.append("")

    # 总体统计
    if "overall_stats" in benchmark_results:
        stats = benchmark_results["overall_stats"]
        report_lines.append("总体质量统计:")
        report_lines.append("-" * 30)
        report_lines.append(f"平均 SSIM: {stats['avg_ssim']:.4f}")
        report_lines.append(f"平均 PSNR: {stats['avg_psnr']:.2f} dB")
        report_lines.append(f"SSIM 范围: {stats['min_ssim']:.4f} - {stats['max_ssim']:.4f}")
        report_lines.append(f"PSNR 范围: {stats['min_psnr']:.2f} - {stats['max_psnr']:.2f}")
        report_lines.append("")

    # 详细分析
    report_lines.append("详细视频分析:")
    report_lines.append("-" * 30)

    valid_analyses = [a for a in benchmark_results.get("video_analysis", []) if "error" not in a]

    for i, analysis in enumerate(valid_analyses, 1):
        report_lines.append(f"{i}. 文件: {analysis['filename']}")
        report_lines.append(f"   SSIM: {analysis['ssim']['mean']:.4f}")
        report_lines.append(f"   PSNR: {analysis['psnr']['mean']:.2f} dB")

        # 质量评估
        ssim_score = analysis['ssim']['mean']
        psnr_score = analysis['psnr']['mean']

        if ssim_score >= 0.95 and psnr_score >= 35:
            quality = "优秀"
        elif ssim_score >= 0.90 and psnr_score >= 30:
            quality = "良好"
        elif ssim_score >= 0.85 and psnr_score >= 25:
            quality = "一般"
        else:
            quality = "较差"

        report_lines.append(f"   质量等级: {quality}")
        report_lines.append("")

    # 错误分析
    error_analyses = [a for a in benchmark_results.get("video_analysis", []) if "error" in a]
    if error_analyses:
        report_lines.append("错误分析:")
        report_lines.append("-" * 30)
        for i, analysis in enumerate(error_analyses, 1):
            report_lines.append(f"{i}. 文件: {analysis['filename']}")
            report_lines.append(f"   错误: {analysis['error']}")
        report_lines.append("")

    # 总结
    report_lines.append("总结:")
    report_lines.append("-" * 30)
    if valid_analyses:
        avg_ssim = benchmark_results["overall_stats"]["avg_ssim"]
        avg_psnr = benchmark_results["overall_stats"]["avg_psnr"]

        if avg_ssim >= 0.95 and avg_psnr >= 35:
            summary = "整体视频质量优秀，帧间一致性良好，适合高质量播放。"
        elif avg_ssim >= 0.90 and avg_psnr >= 30:
            summary = "整体视频质量良好，帧间一致性较好，适合一般播放需求。"
        elif avg_ssim >= 0.85 and avg_psnr >= 25:
            summary = "整体视频质量一般，可能存在轻微的帧间不一致问题。"
        else:
            summary = "整体视频质量较差，存在明显的帧间不一致或失真问题。"
    else:
        summary = "未能成功分析任何视频文件，请检查测试结果。"

    report_lines.append(summary)
    report_lines.append("")
    report_lines.append("=" * 60)
    report_lines.append("评估完成")
    report_lines.append("=" * 60)

    report_content = "\n".join(report_lines)

    # 保存报告
    if report_file:
        with open(report_file, 'w', encoding='utf-8') as f:
            f.write(report_content)
        print(f"质量评估报告已保存至: {report_file}")

    return report_content


def main():
    """主函数"""
    parser = argparse.ArgumentParser(description='基准数据收集与质量评估工具')
    parser.add_argument('result_dir', help='基准测试结果目录')
    parser.add_argument('-o', '--output', help='输出JSON文件路径')
    parser.add_argument('-r', '--report', help='报告输出文件路径')
    parser.add_argument('--no-report', action='store_true', help='不生成详细报告')

    args = parser.parse_args()

    try:
        # 收集基准数据
        print("开始收集基准数据...")
        benchmark_results = collect_benchmark_data(args.result_dir, args.output)

        # 评估质量并生成报告
        if not args.no_report:
            print("\n开始质量评估...")
            report = evaluate_benchmark_quality(benchmark_results, args.report)
            print("\n" + report)

        print("\n基准数据收集与质量评估完成!")

    except Exception as e:
        print(f"错误: {e}")
        return 1

    return 0


if __name__ == "__main__":
    exit(main())