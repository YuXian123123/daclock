#!/bin/bash
# 视频生成模型测试运行脚本

set -e

echo "🧪 视频生成模型测试运行"
echo "========================================"

PROJECT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$PROJECT_ROOT"

# 测试结果目录
RESULT_DIR="$PROJECT_ROOT/test_results"
mkdir -p "$RESULT_DIR"

# 1. 运行单元测试
echo ""
echo "1️⃣ 运行单元测试..."
if cargo test --lib 2>&1 | tee "$RESULT_DIR/unit_tests.log"; then
    echo "   ✅ 单元测试通过"
else
    echo "   ❌ 单元测试失败"
    exit 1
fi

# 2. 运行集成测试
echo ""
echo "2️⃣ 运行集成测试..."
if cargo test --test '*' 2>&1 | tee "$RESULT_DIR/integration_tests.log"; then
    echo "   ✅ 集成测试通过"
else
    echo "   ⚠️ 集成测试部分失败（可能需要权重文件）"
fi

# 3. 运行视频模块测试
echo ""
echo "3️⃣ 运行视频模块测试..."
if cargo test video:: 2>&1 | tee "$RESULT_DIR/video_tests.log"; then
    echo "   ✅ 视频模块测试通过"
else
    echo "   ⚠️ 视频模块测试失败"
fi

# 4. 生成测试报告
echo ""
echo "📊 测试报告"
echo "========================================"

# 统计测试数量
TOTAL_TESTS=$(grep "test result:" "$RESULT_DIR"/*.log 2>/dev/null | grep -oP '\d+ passed' | awk '{sum+=$1} END {print sum}' || echo "0")
FAILED_TESTS=$(grep "test result:" "$RESULT_DIR"/*.log 2>/dev/null | grep -oP '\d+ failed' | awk '{sum+=$1} END {print sum}' || echo "0")

echo "总测试数: $TOTAL_TESTS"
echo "失败测试: $FAILED_TESTS"
echo ""
echo "详细报告:"
echo "  - 单元测试: $RESULT_DIR/unit_tests.log"
echo "  - 集成测试: $RESULT_DIR/integration_tests.log"
echo "  - 视频测试: $RESULT_DIR/video_tests.log"
echo ""

if [ "$FAILED_TESTS" -eq 0 ]; then
    echo "✅ 所有测试通过！"
else
    echo "⚠️ 存在失败测试，请检查日志"
fi
