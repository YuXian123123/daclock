#!/bin/bash
# 智能涌现知识投喂脚本
# 用途：将精选的训练资源投喂给大时钟系统

echo "🧠 开始智能涌现知识投喂..."
echo "================================"

# 定义训练资源路径
TRAIN_DATA="/d/训练数据"
AI_CLOCK_DIR="$(pwd)"

# 创建知识投喂目录
mkdir -p "$AI_CLOCK_DIR/data/knowledge_feeding"
FEED_DIR="$AI_CLOCK_DIR/data/knowledge_feeding"

echo "📁 准备投喂目录: $FEED_DIR"

# ============================================
# 第一批：核心理论（立即投喂）
# ============================================
echo ""
echo "🔥 第一批：核心理论投喂"
echo "--------------------------------------------"

# 1. 逻辑推理训练手册
echo "1️⃣ 投喂：逻辑推理训练手册"
if [ -f "$TRAIN_DATA/aireader/逻辑推理训练手册.md" ]; then
    cp "$TRAIN_DATA/aireader/逻辑推理训练手册.md" "$FEED_DIR/01_logic_reasoning.md"
    echo "   ✅ 逻辑推理训练手册已复制"
else
    echo "   ❌ 文件不存在"
fi

# 2. AI前沿论文资料库
echo "2️⃣ 投喂：AI前沿论文资料库"
if [ -f "$TRAIN_DATA/ai/AI前沿论文资料库.md" ]; then
    cp "$TRAIN_DATA/ai/AI前沿论文资料库.md" "$FEED_DIR/02_ai_frontier_papers.md"
    echo "   ✅ AI前沿论文资料库已复制"
else
    echo "   ❌ 文件不存在"
fi

# 3. 博弈进化理论
echo "3️⃣ 投喂：博弈进化理论"
if [ -f "$TRAIN_DATA/ai/博弈进化.txt" ]; then
    cp "$TRAIN_DATA/ai/博弈进化.txt" "$FEED_DIR/03_game_evolution.txt"
    echo "   ✅ 博弈进化理论已复制"
else
    echo "   ❌ 文件不存在"
fi

# 4. 知识黑洞引擎
echo "4️⃣ 投喂：知识黑洞引擎数学推导"
if [ -f "$TRAIN_DATA/ai/知识黑洞引擎数学推导与实现.html" ]; then
    cp "$TRAIN_DATA/ai/知识黑洞引擎数学推导与实现.html" "$FEED_DIR/04_knowledge_blackhole.html"
    echo "   ✅ 知识黑洞引擎已复制"
else
    echo "   ❌ 文件不存在"
fi

# ============================================
# 第二批：数学基础（近期投喂）
# ============================================
echo ""
echo "📚 第二批：数学基础投喂"
echo "--------------------------------------------"

# 离散数学
echo "5️⃣ 投喂：离散数学"
if [ -d "$TRAIN_DATA/aireader/数学知识体系/06-离散数学" ]; then
    cp -r "$TRAIN_DATA/aireader/数学知识体系/06-离散数学" "$FEED_DIR/05_discrete_math/"
    echo "   ✅ 离散数学已复制"
else
    echo "   ❌ 目录不存在"
fi

# 进阶数学
echo "6️⃣ 投喂：进阶数学"
if [ -d "$TRAIN_DATA/aireader/数学知识体系/07-进阶数学" ]; then
    cp -r "$TRAIN_DATA/aireader/数学知识体系/07-进阶数学" "$FEED_DIR/06_advanced_math/"
    echo "   ✅ 进阶数学已复制"
else
    echo "   ❌ 目录不存在"
fi

# ============================================
# 第三批：算法基础
# ============================================
echo ""
echo "🧮 第三批：算法基础投喂"
echo "--------------------------------------------"

# 经典算法
echo "7️⃣ 投喂：经典算法"
if [ -d "$TRAIN_DATA/aireader/程序设计与算法/05-经典算法" ]; then
    cp -r "$TRAIN_DATA/aireader/程序设计与算法/05-经典算法" "$FEED_DIR/07_classic_algorithms/"
    echo "   ✅ 经典算法已复制"
else
    echo "   ❌ 目录不存在"
fi

# 高级算法
echo "8️⃣ 投喂：高级算法专题"
if [ -d "$TRAIN_DATA/aireader/程序设计与算法/06-高级算法专题" ]; then
    cp -r "$TRAIN_DATA/aireader/程序设计与算法/06-高级算法专题" "$FEED_DIR/08_advanced_algorithms/"
    echo "   ✅ 高级算法已复制"
else
    echo "   ❌ 目录不存在"
fi

# ============================================
# 生成投喂清单
# ============================================
echo ""
echo "📋 生成投喂清单..."
echo "--------------------------------------------"

cat > "$FEED_DIR/FEEDING_MANIFEST.md" << 'EOF'
# 知识投喂清单

## 投喂时间
$(date '+%Y-%m-%d %H:%M:%S')

## 已投喂资源

### 核心理论（第一批）
1. `01_logic_reasoning.md` - 逻辑推理训练手册
2. `02_ai_frontier_papers.md` - AI前沿论文资料库（69篇）
3. `03_game_evolution.txt` - 博弈进化理论
4. `04_knowledge_blackhole.html` - 知识黑洞引擎数学推导

### 数学基础（第二批）
5. `05_discrete_math/` - 离散数学
6. `06_advanced_math/` - 进阶数学

### 算法基础（第三批）
7. `07_classic_algorithms/` - 经典算法
8. `08_advanced_algorithms/` - 高级算法专题

## 预期涌现能力

- ✅ 逻辑推理能力
- ✅ 博弈决策能力
- ✅ 自进化机制理解
- ✅ 数学推理能力
- ✅ 算法设计能力

## 下一步

启动大时钟系统，开始学习：
```bash
cargo run --release
```

然后在Web界面中：
1. 访问 http://localhost:3030
2. 输入：`学习 data/knowledge_feeding/ 目录下的所有知识`
3. 观察智能涌现过程
EOF

echo "✅ 投喂清单已生成: $FEED_DIR/FEEDING_MANIFEST.md"

# ============================================
# 统计投喂结果
# ============================================
echo ""
echo "📊 投喂统计"
echo "================================"
echo "投喂目录: $FEED_DIR"
echo "文件总数: $(find "$FEED_DIR" -type f | wc -l)"
echo "目录总数: $(find "$FEED_DIR" -type d | wc -l)"
echo "总大小: $(du -sh "$FEED_DIR" | cut -f1)"

echo ""
echo "🎉 知识投喂完成！"
echo ""
echo "📖 下一步操作："
echo "1. 启动大时钟: cargo run --release"
echo "2. 访问Web界面: http://localhost:3030"
echo "3. 输入学习指令: '学习 data/knowledge_feeding/ 目录下的所有知识'"
echo "4. 观察智能涌现过程"
echo ""
echo "🧠 让大时钟自己创造超级智能！"
