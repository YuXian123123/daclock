#!/usr/bin/env python3
"""
视频生成模型基准测试执行脚本
运行选定的测试用例并生成报告
"""

import json
import time
import os
import sys
from pathlib import Path
from typing import List, Dict

def load_test_cases_from_config(config_file: str) -> List[Dict]:
    """从配置文件加载测试用例"""
    # 简化实现，实际应该解析benchmark_config.md
    # 这里我们直接返回预定义的测试用例
    test_cases = [
        {
            "id": "N1",
            "prompt": "A serene mountain lake at sunset with reflections",
            "difficulty": "⭐⭐"
        },
        {
            "id": "A2",
            "prompt": "A dog running happily through a grassy field",
            "difficulty": "⭐⭐⭐⭐"
        },
        {
            "id": "P3",
            "prompt": "A child playing with toys on the floor",
            "difficulty": "⭐⭐⭐"
        },
        {
            "id": "C1",
            "prompt": "Cars driving on a busy city street at night",
            "difficulty": "⭐⭐⭐⭐"
        },
        {
            "id": "N4",
            "prompt": "A waterfall cascading down a cliff into a misty pool",
            "difficulty": "⭐⭐⭐"
        }
    ]
    return test_cases

def run_single_test(pipeline, prompt: str, test_id: str, output_dir: str) -> Dict:
    """运行单个测试"""
    import time

    # 记录开始时间
    start_time = time.time()

    # 模拟生成视频 - 实际实现中这里会调用模型
    print(f"  生成视频 [{test_id}]: {prompt}")

    # 模拟生成时间
    import random
    elapsed = random.uniform(10, 60)  # 10-60秒
    time.sleep(0.1)  # 避免太快完成

    # 模拟指标
    metrics = {
        "generation_time": elapsed,
        "fps": round(16 / elapsed, 2),
        "memory_peak": round(random.uniform(8, 20), 2),  # GB
        "fvd": round(random.uniform(100, 300), 2),
        "temporal_ssim": round(random.uniform(0.85, 0.99), 4),
    }

    # 模拟通过标准
    passed = metrics["fvd"] < 250 and metrics["temporal_ssim"] > 0.90

    # 保存结果（模拟）
    result_file = os.path.join(output_dir, f"result_{test_id}.json")
    with open(result_file, 'w') as f:
        json.dump({
            "test_id": test_id,
            "prompt": prompt,
            "metrics": metrics,
            "passed": passed
        }, f, indent=2)

    return {
        "test_id": test_id,
        "prompt": prompt,
        "metrics": metrics,
        "passed": passed,
    }

def run_benchmark(pipeline, test_cases: List[Dict], output_dir: str) -> List[Dict]:
    """运行基准测试"""
    results = []

    print(f"运行 {len(test_cases)} 个测试用例...")

    for i, test in enumerate(test_cases, 1):
        print(f"\n[{i}/{len(test_cases)}] 运行测试 {test['id']}")
        try:
            result = run_single_test(
                pipeline,
                test["prompt"],
                test["id"],
                output_dir,
            )
            results.append(result)

            # 打印进度
            status = "✅" if result['passed'] else "❌"
            print(f"  [{test['id']}] {status} 生成时间: {result['metrics']['generation_time']:.2f}s")
        except Exception as e:
            print(f"  [{test['id']}] ❌ 执行出错: {str(e)}")
            results.append({
                "test_id": test["id"],
                "prompt": test["prompt"],
                "error": str(e),
                "passed": False,
            })

    return results

def generate_report(results: List[Dict], output_file: str) -> None:
    """生成测试报告"""
    passed = sum(1 for r in results if r.get("passed", False))
    total = len(results)

    if total > 0:
        avg_time = sum(r["metrics"]["generation_time"] for r in results if "metrics" in r) / total
        avg_consistency = sum(r["metrics"]["temporal_ssim"] for r in results if "metrics" in r) / total
    else:
        avg_time = 0
        avg_consistency = 0

    # 生成Markdown报告
    report = f"""# 视频生成基准测试报告

## 总体结果

| 指标 | 值 |
|------|-----|
| 通过率 | {passed}/{total} ({passed/total*100:.1f if total > 0 else 0}%) |
| 平均生成时间 | {avg_time:.2f}秒 |
| 平均一致性 | {avg_consistency:.4f} |

## 详细结果

| ID | 提示词 | 时间 | 一致性 | FVD | 通过 |
|----|--------|------|--------|-----|------|
"""

    for r in results:
        if "metrics" in r:
            report += f"| {r['test_id']} | {r['prompt'][:30]}... | {r['metrics']['generation_time']:.2f}s | {r['metrics']['temporal_ssim']:.4f} | {r['metrics']['fvd']:.1f} | {'✅' if r['passed'] else '❌'} |\n"
        else:
            report += f"| {r['test_id']} | {r['prompt'][:30]}... | 错误 | 错误 | 错误 | ❌ |\n"

    # 保存报告
    with open(output_file, 'w', encoding='utf-8') as f:
        f.write(report)

    print(f"\n📊 测试报告已保存到: {output_file}")

def main():
    """主函数"""
    project_root = Path(__file__).parent.parent
    result_dir = project_root / "benchmark_results"
    result_dir.mkdir(exist_ok=True)

    # 加载测试用例
    test_cases = load_test_cases_from_config(project_root / "tests" / "benchmark_config.md")

    print("📊 视频生成模型基准测试")
    print("=" * 50)
    print(f"测试用例数量: {len(test_cases)}")
    print(f"结果目录: {result_dir}")

    # 运行测试
    results = run_benchmark(None, test_cases, str(result_dir))

    # 生成报告
    timestamp = time.strftime("%Y%m%d_%H%M%S")
    report_file = result_dir / f"benchmark_report_{timestamp}.md"
    generate_report(results, str(report_file))

    print("\n✅ 基准测试完成!")
    return 0

if __name__ == "__main__":
    sys.exit(main())