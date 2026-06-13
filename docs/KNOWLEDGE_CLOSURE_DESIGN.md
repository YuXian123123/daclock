# 知识闭环设计文档

**版本**: v1.0.0
**日期**: 2026-05-25
**签署人**: 黑塔、螺丝咕姆

---

## 一、设计哲学：闭环即认知

> "不是把事实堆在仓库里，而是让每一条新知识在写入时就与已有的知识编织成网。"
> "自噬引擎查询时，不再只盯着一个点，而是能看到一整片关联的知识区域。"
> — 黑塔

大时钟的知识系统不是静态仓库，而是能自我编织的活网络。核心设计原则：

1. **写入即关联**：每条新知识写入时，自动与已有知识建立关联
2. **查询即遍历**：查询时沿关联边遍历，获取关联知识区域
3. **溯源即推理**：元知识与推理来源建立追溯链

---

## 二、三级闭环架构

### 第一级：认知素互联闭环

**位置**: `src/probe/parser_generator.rs` - `FactStore::link_to_related`

**触发**: 每次调用 `add_fact` 写入新知识

**机制**:
1. 提取新知识的实体词（中文词组 + 英文单词）
2. 搜索已有知识中的语义相似事实：
   - 共享实体匹配
   - 字面重叠度 ≥ 0.3（基于 bigram）
3. 创建关联边：
   - `RelatedTo`：一般关联（双向）
   - `InstanceOf`：若包含"是一种"类别定义模式

**数据结构**:
```rust
pub enum KnowledgeEdge {
    RelatedTo,    // 语义相似
    InstanceOf,   // 实例关系
    InferredFrom, // 推理来源
}

pub struct FactStore {
    pub facts: HashMap<String, String>,
    pub knowledge_edges: HashMap<String, Vec<(KnowledgeEdge, String)>>,
}
```

**输出示例**:
```
[闭环] 事实 'div_tag' 自动关联 1 条已有知识
[闭环]   └─ RelatedTo: div_tag ↔ html_guide
```

---

### 第二级：自噬引擎闭环感知查询

**位置**: `src/probe/parser_generator.rs` - `ParserGenerator::generate_parser`

**触发**: 自噬引擎查询所知层时

**机制**:
1. **阶段一：关键词搜索** - 获取种子节点列表
2. **阶段二：关联遍历** - 从每个种子出发，沿关联边遍历 1 层
3. **合并上下文** - 将种子和邻接节点的知识合并

**方法**:
```rust
pub fn search_with_closure(&self, keywords: &[&str]) 
    -> (Vec<(String, String)>, Vec<(String, String)>)
```

**输出示例**:
```
[自噬闭环] 关键词搜索获得 1 个种子，关联遍历获得 2 个邻接，合并上下文共 3 条
[自噬闭环]   种子: bracket_fact -> 尖括号是标记语言的符号...
[自噬闭环]   邻接: html_fact -> HTML是一种标记语言...
```

---

### 第三级：推理元知识闭环

**位置**: `src/experience/integration.rs` - `inject_meta_knowledge`

**触发**: 经验学习将元知识注入所知层时

**机制**:
1. 提取推理上下文：本次推理涉及的所有认知素
2. 写入元知识到所知层
3. 创建 `InferredFrom` 关联边，追溯推理来源

**数据结构**:
```rust
pub struct InferenceContext {
    pub involved_fact_ids: Vec<String>,
    pub inference_path: String,
}
```

**输出示例**:
```
[闭环] 元知识 meta_1716632400000 InferredFrom fact_1
[闭环] 元知识 meta_1716632400000 InferredFrom fact_2
```

---

## 三、知识图谱结构

```
                    ┌─────────────────┐
                    │   元知识节点     │
                    │  (meta_12345)   │
                    └────────┬────────┘
                             │ InferredFrom
              ┌──────────────┼──────────────┐
              ▼              ▼              ▼
        ┌──────────┐   ┌──────────┐   ┌──────────┐
        │ 前提事实  │   │ 中间结论  │   │ 最终结论  │
        │ (fact_1) │   │ (fact_2) │   │ (fact_3) │
        └────┬─────┘   └────┬─────┘   └────┬─────┘
             │              │              │
             │   RelatedTo  │  RelatedTo   │
             └──────────────┼──────────────┘
                            ▼
                    ┌───────────────┐
                    │  HTML知识节点  │
                    │ (html_guide)  │
                    └───────┬───────┘
                            │ InstanceOf
                            ▼
                    ┌───────────────┐
                    │  标记语言节点   │
                    │ (markup_lang) │
                    └───────────────┘
```

---

## 四、验证测试

### 测试1：认知素互联
```rust
#[test]
fn test_knowledge_closure_link_related() {
    // 连续写入两条相关事实，验证自动建立关联边
    knowledge.add_fact("html_guide", "HTML文件使用尖括号标签...");
    knowledge.add_fact("div_tag", "<div>是HTML标签...");
    
    // 验证关联边
    assert!(!knowledge.get_neighbors("div_tag").is_empty());
}
```

### 测试2：自噬闭环搜索
```rust
#[tokio::test]
async fn test_autophagy_closure_search() {
    // 写入关联知识
    knowledge.add_fact("bracket_fact", "尖括号是标记语言的符号...");
    knowledge.add_fact("html_fact", "HTML是一种标记语言...");
    
    // 搜索"尖括号"应能通过关联边找到HTML知识
    let result = generator.generate_parser("text/html", sample).await;
    assert!(result.is_some());
}
```

### 测试3：元知识闭环
```rust
#[tokio::test]
async fn test_inject_meta_knowledge_with_inference_context() {
    // 注入元知识时建立 InferredFrom 边
    let ctx = InferenceContext { involved_fact_ids: vec!["fact_1", "fact_2"], ... };
    inject_meta_knowledge(&meta, &mut knowledge, Some(&ctx)).await;
    
    // 验证 InferredFrom 边
    assert_eq!(inferred_from_count, 2);
}
```

---

## 五、性能考量

| 操作 | 时间复杂度 | 说明 |
|------|-----------|------|
| 写入关联 | O(N × M) | N=已有事实数，M=实体词数 |
| 闭环搜索 | O(K + E) | K=种子数，E=边数 |
| 邻接遍历 | O(E) | E=直接邻接边数 |

**优化方向**：
- 实体提取使用 Trie 树加速
- 关联边使用邻接表存储
- 大规模知识图考虑图数据库

---

## 六、未来扩展

1. **多跳遍历**：支持 2+ 层关联遍历
2. **权重衰减**：关联边权重随距离衰减
3. **动态重连**：知识更新时重新计算关联
4. **可视化**：知识图谱可视化工具

---

**文档版本**: v1.0.0
**创建日期**: 2026-05-25
**更新触发**: 闭环架构重大变更时
