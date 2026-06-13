@echo off
REM 场景测试命令脚本
REM 使用最佳配置（8步，guidance 5.0）测试指定场景

REM 测试场景1: Ocean waves crashing on a rocky shore, golden hour
echo 测试场景1: Ocean waves crashing on a rocky shore, golden hour
REM inference.py 调用命令，使用8步和guidance 5.0
python scripts\python\inference.py --prompt "Ocean waves crashing on a rocky shore, golden hour" --steps 8 --guidance 5.0 --output benchmark_results\scenario1_ocean_waves.mp4

REM 测试场景2: A butterfly landing on a flower in a meadow
echo 测试场景2: A butterfly landing on a flower in a meadow
python scripts\python\inference.py --prompt "A butterfly landing on a flower in a meadow" --steps 8 --guidance 5.0 --output benchmark_results\scenario2_butterfly.mp4

REM 测试场景3: A child playing with toys on the floor
echo 测试场景3: A child playing with toys on the floor
python scripts\python\inference.py --prompt "A child playing with toys on the floor" --steps 8 --guidance 5.0 --output benchmark_results\scenario3_child_playing.mp4

echo 所有场景测试命令已生成完成，结果将保存到 benchmark_results/ 目录。
echo 请手动执行此脚本来运行测试。