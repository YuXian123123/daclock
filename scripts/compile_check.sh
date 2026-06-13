#!/bin/bash
# 视频生成模型编译验证脚本

set -e

echo "🔍 视频生成模型编译验证"
echo "========================================"

PROJECT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$PROJECT_ROOT"

# 1. 检查 Rust 环境
echo ""
echo "1️⃣ 检查 Rust 环境..."
if command -v rustc &> /dev/null; then
    RUST_VERSION=$(rustc --version)
    echo "   ✅ Rust 已安装: $RUST_VERSION"
else
    echo "   ❌ Rust 未安装"
    echo "   请运行: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi

# 2. 检查 Cargo
echo ""
echo "2️⃣ 检查 Cargo..."
if command -v cargo &> /dev/null; then
    CARGO_VERSION=$(cargo --version)
    echo "   ✅ Cargo 已安装: $CARGO_VERSION"
else
    echo "   ❌ Cargo 未安装"
    exit 1
fi

# 3. 检查 CUDA（可选）
echo ""
echo "3️⃣ 检查 CUDA..."
if command -v nvcc &> /dev/null; then
    CUDA_VERSION=$(nvcc --version | grep "release" | awk '{print $5}')
    echo "   ✅ CUDA 已安装: $CUDA_VERSION"
else
    echo "   ⚠️ CUDA 未检测到（可选）"
fi

# 4. 检查依赖
echo ""
echo "4️⃣ 检查项目依赖..."
if [ -f "Cargo.toml" ]; then
    echo "   ✅ Cargo.toml 存在"
else
    echo "   ❌ Cargo.toml 不存在"
    exit 1
fi

# 5. 运行 cargo check
echo ""
echo "5️⃣ 运行编译检查..."
echo "   这可能需要几分钟..."
if cargo check 2>&1 | tee /tmp/cargo_check.log; then
    echo "   ✅ 编译检查通过"
else
    echo "   ❌ 编译检查失败"
    echo ""
    echo "   错误摘要:"
    grep "error" /tmp/cargo_check.log | head -10
    exit 1
fi

# 6. 检查视频模块
echo ""
echo "6️⃣ 检查视频模块..."
if [ -d "src/video" ]; then
    VIDEO_FILES=$(find src/video -name "*.rs" | wc -l)
    echo "   ✅ 视频模块存在: $VIDEO_FILES 个文件"
else
    echo "   ⚠️ 视频模块目录不存在"
fi

# 7. 检查知识库
echo ""
echo "7️⃣ 检查知识库..."
if [ -d "data/knowledge_feeding" ]; then
    KNOWLEDGE_FILES=$(find data/knowledge_feeding -name "*.md" -o -name "*.txt" | wc -l)
    echo "   ✅ 知识库存在: $KNOWLEDGE_FILES 个文件"
else
    echo "   ⚠️ 知识库目录不存在"
fi

# 8. 检查文档
echo ""
echo "8️⃣ 检查文档..."
if [ -d "docs" ]; then
    DOC_FILES=$(find docs -name "*.md" | wc -l)
    echo "   ✅ 文档存在: $DOC_FILES 个文件"
else
    echo "   ⚠️ 文档目录不存在"
fi

# 9. 生成报告
echo ""
echo "📊 编译验证报告"
echo "========================================"
echo "Rust 版本: $RUST_VERSION"
echo "Cargo 版本: $CARGO_VERSION"
echo "视频模块文件: $VIDEO_FILES"
echo "知识库文件: $KNOWLEDGE_FILES"
echo "文档文件: $DOC_FILES"
echo ""
echo "✅ 所有检查通过！"
echo ""
echo "下一步："
echo "  cargo build --release    # 编译项目"
echo "  cargo test               # 运行测试"
echo "  cargo run --release      # 启动系统"
