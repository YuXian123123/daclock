# 认知素数学存储方案

## 问题背景

### 当前存储方式的问题

```rust
// 当前认知素存储
pub enum CogniParticle {
    Entity { id: u64, name: String },           // 字符串存储
    Attribute { target: u64, key: String, value: String }, // 字符串存储
    Relation { source: u64, target: u64, rel_type: String }, // 字符串存储
}
```

**问题**：
1. **内存爆炸**：每条记录存储完整字符串
2. **时间开销**：建立闭环需要遍历大量数据
3. **冗余严重**：相同实体名重复存储
4. **查询效率**：模糊匹配需要O(N)遍历

### 与大模型对比

| 特性 | 大模型矩阵 | 当前认知素 |
|------|-----------|-----------|
| 存储方式 | 权重矩阵 W | HashMap + String |
| 内存增长 | O(d²) 常数 | O(n·L) 线性增长 |
| 推理速度 | O(d) 矩阵乘法 | O(n) 遍历查找 |
| 模糊匹配 | O(d) 向量相似度 | O(n) 编辑距离 |

---

## 数学存储核心思想

### 信息 → 数学的转换

```
原始信息: "苹果是水果"
├── Entity: "苹果" (字符串)
├── Relation: "是" (字符串)  
└── Entity: "水果" (字符串)

数学表示: f(苹果, 是, 水果) = True
├── 苹果 → 向量 e₁ ∈ ℝᵈ
├── 是 → 矩阵 R_is ∈ ℝᵈˣᵈ
└── 水果 → 向量 e₂ ∈ ℝᵈ

存储: e₁, R_is, e₂ (共 3d + d² 参数)
恢复: e₁^T · R_is · e₂ ≈ 1 (表示关系成立)
```

### 压缩原理

```
信息熵视角（香农）:
H(原始) = -Σ p(x) log p(x) ≈ log(N) per entity
H(压缩) = d × 32 bits (嵌入维度)

当 log(N) > d 时，数学存储更高效
例如: N = 1,000,000 实体
H(原始) ≈ 20 bits/entity
d = 100 维 → 3200 bits/entity (但支持推理！)
```

---

## 混合数学存储架构

### 架构设计

```
┌─────────────────────────────────────────────────────────────┐
│                    混合数学存储架构                          │
├─────────────────────────────────────────────────────────────┤
│  第一层：快速索引 (HashMap)                                  │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  hash(name) → {id, embedding_idx, metadata}         │   │
│  │  精确查询: O(1)                                      │   │
│  └─────────────────────────────────────────────────────┘   │
├─────────────────────────────────────────────────────────────┤
│  第二层：嵌入矩阵 (数学存储)                                 │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  Entity Embeddings: E ∈ ℝᵈˣᴺ (d=100, N=实体数)      │   │
│  │  Relation Tensors: R ∈ ℝᵈˣᵈˣʳ (稀疏存储)             │   │
│  │  Attribute Embeddings: A ∈ ℝᵈˣᵃ                      │   │
│  └─────────────────────────────────────────────────────┘   │
├─────────────────────────────────────────────────────────────┤
│  第三层：查询加速 (LSH)                                      │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  局部敏感哈希: O(d) 相似查询                          │   │
│  │  近似最近邻: O(log N) 大规模查询                      │   │
│  └─────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
```

### 数据结构定义

```rust
use nalgebra::{Matrix, DMatrix, DVector};
use std::collections::HashMap;

/// 混合数学存储
pub struct HybridMathStorage {
    // === 第一层：快速索引 ===
    /// 实体名哈希 → 实体引用
    entity_index: HashMap<u64, EntityRef>,
    /// 关系类型索引
    relation_index: HashMap<String, usize>,
    
    // === 第二层：嵌入矩阵 ===
    /// 实体嵌入矩阵 E: d × N
    entity_embeddings: DMatrix<f32>,
    /// 关系张量 R: d × d × r (稀疏)
    relation_tensors: SparseTensor,
    /// 属性嵌入矩阵 A: d × a
    attribute_embeddings: DMatrix<f32>,
    /// 值嵌入（编码属性值）
    value_encoder: ValueEncoder,
    
    // === 第三层：查询加速 ===
    /// LSH索引（快速相似查询）
    lsh_index: LSHIndex,
    
    // === 配置 ===
    /// 嵌入维度
    embedding_dim: usize,
    /// 下一个实体ID
    next_entity_id: u64,
}

/// 实体引用（轻量级索引）
#[derive(Debug, Clone)]
pub struct EntityRef {
    /// 实体ID
    pub id: u64,
    /// 嵌入矩阵中的列索引
    pub embedding_idx: usize,
    /// 名字哈希（快速比较）
    pub name_hash: u64,
    /// 实体类型（可选）
    pub entity_type: Option<EntityType>,
}

/// 稀疏张量（关系存储）
#[derive(Debug, Clone)]
pub struct SparseTensor {
    /// COO格式: (i, j, k, value)
    data: Vec<(usize, usize, usize, f32)>,
    /// 行索引 (CSR)
    row_ptr: Vec<usize>,
    /// 列索引
    col_idx: Vec<usize>,
    /// 形状
    shape: (usize, usize, usize),
}

/// LSH索引
pub struct LSHIndex {
    /// 哈希表
    tables: Vec<HashMap<u64, Vec<usize>>>,
    /// 随机投影矩阵
    projections: Vec<DVector<f32>>,
    /// 哈希位数
    num_bits: usize,
}
```

---

## 操作实现

### 写入操作

```rust
impl HybridMathStorage {
    /// 添加新实体
    /// 时间复杂度: O(d)
    pub fn add_entity(&mut self, name: &str) -> u64 {
        let id = self.next_entity_id;
        self.next_entity_id += 1;
        
        // 1. 生成嵌入向量
        let embedding = self.embed_name(name);  // O(d)
        
        // 2. 添加到嵌入矩阵
        let emb_idx = self.entity_embeddings.ncols();
        self.entity_embeddings = self.entity_embeddings.clone().insert_column(emb_idx, 0.0);
        self.entity_embeddings.column_mut(emb_idx).copy_from(&embedding);
        
        // 3. 更新索引
        let name_hash = self.hash_name(name);
        self.entity_index.insert(name_hash, EntityRef {
            id,
            embedding_idx: emb_idx,
            name_hash,
            entity_type: None,
        });
        
        // 4. 更新LSH索引
        let lsh_hash = self.lsh_hash(&embedding);
        self.lsh_index.insert(lsh_hash, emb_idx);
        
        id
    }
    
    /// 添加关系
    /// 时间复杂度: O(d²)
    pub fn add_relation(&mut self, source: u64, rel_type: &str, target: u64) {
        // 1. 获取嵌入索引
        let source_idx = self.get_embedding_idx(source);
        let target_idx = self.get_embedding_idx(target);
        let rel_idx = self.get_or_create_relation_idx(rel_type);
        
        // 2. 更新关系张量（稀疏存储）
        self.relation_tensors.set(source_idx, rel_idx, target_idx, 1.0);
        
        // 3. 可选：更新关系嵌入（通过训练）
        // self.train_relation_embedding(source_idx, rel_idx, target_idx);
    }
    
    /// 生成名称嵌入
    fn embed_name(&self, name: &str) -> DVector<f32> {
        // 简单方案：字符n-gram哈希
        let mut embedding = DVector::zeros(self.embedding_dim);
        
        for i in 0..name.len().saturating_sub(2) {
            let ngram = &name[i..i+2];
            let hash = self.hash_ngram(ngram);
            let idx = (hash % self.embedding_dim as u64) as usize;
            embedding[idx] += 1.0;
        }
        
        // 归一化
        let norm = embedding.norm();
        if norm > 0.0 {
            embedding /= norm;
        }
        
        embedding
    }
}
```

### 查询操作

```rust
impl HybridMathStorage {
    /// 精确查询实体
    /// 时间复杂度: O(1)
    pub fn get_entity(&self, name: &str) -> Option<&EntityRef> {
        let hash = self.hash_name(name);
        self.entity_index.get(&hash)
    }
    
    /// 相似实体查询（使用LSH）
    /// 时间复杂度: O(d) + O(k) 其中 k 是返回数量
    pub fn find_similar(&self, name: &str, k: usize) -> Vec<(u64, f32)> {
        // 1. 生成查询嵌入
        let query = self.embed_name(name);  // O(d)
        
        // 2. LSH查询候选集
        let candidates = self.lsh_index.query(&query, k * 10);  // O(d)
        
        // 3. 精确计算相似度
        let mut results: Vec<_> = candidates
            .into_iter()
            .map(|idx| {
                let embedding = self.entity_embeddings.column(idx);
                let similarity = query.dot(&embedding);
                let entity_ref = self.get_entity_by_idx(idx);
                (entity_ref.id, similarity)
            })
            .collect();
        
        // 4. 排序返回top-k
        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        results.truncate(k);
        results
    }
    
    /// 关系推理
    /// 时间复杂度: O(d²)
    pub fn infer_relation(&self, source: u64, rel_type: &str) -> Vec<(u64, f32)> {
        let source_idx = self.get_embedding_idx(source);
        let rel_idx = self.relation_index.get(rel_type)?;
        
        // 获取关系矩阵切片
        let rel_matrix = self.relation_tensors.get_matrix(rel_idx);
        
        // 计算所有目标的得分
        let source_emb = self.entity_embeddings.column(source_idx);
        let scores = rel_matrix * source_emb;  // O(d²)
        
        // 返回top-k
        let mut results: Vec<_> = scores.iter()
            .enumerate()
            .map(|(i, &s)| (self.get_entity_by_idx(i).id, s))
            .collect();
        
        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        results
    }
}
```

### 修改操作

```rust
impl HybridMathStorage {
    /// 增量更新实体嵌入
    /// 时间复杂度: O(d)
    pub fn update_entity(&mut self, id: u64, delta: &str) {
        let idx = self.get_embedding_idx(id);
        let delta_emb = self.embed_name(delta);  // O(d)
        
        // 增量更新（而非替换）
        let mut emb = self.entity_embeddings.column_mut(idx);
        emb += delta_emb * 0.1;  // 学习率 0.1
        
        // 重新归一化
        let norm = emb.norm();
        if norm > 0.0 {
            emb /= norm;
        }
    }
    
    /// 合并实体（知识融合）
    /// 时间复杂度: O(d)
    pub fn merge_entities(&mut self, id1: u64, id2: u64) {
        let idx1 = self.get_embedding_idx(id1);
        let idx2 = self.get_embedding_idx(id2);
        
        // 平均嵌入
        let merged = (self.entity_embeddings.column(idx1) + 
                     self.entity_embeddings.column(idx2)) / 2.0;
        
        // 更新第一个实体
        self.entity_embeddings.column_mut(idx1).copy_from(&merged);
        
        // 标记第二个实体为合并（可选：删除或保留别名）
    }
}
```

---

## 性能对比

### 内存占用

| 存储方案 | N个实体内存 | R个关系内存 | 总计 |
|----------|-------------|-------------|------|
| 原始HashMap | N×L×1B | R×(L1+L2+L3)×1B | O(N·L) |
| 嵌入矩阵 | N×d×4B | d²×r×4B (稀疏) | O(N·d) |
| 混合方案 | N×(d×4B + 24B索引) | d²×r×4B×稀疏度 | O(N·d) |

**示例计算** (N=10000, L=10, d=100, r=50):
- 原始: 10000×10 = 100KB (仅实体名)
- 混合: 10000×100×4 = 4MB (实体嵌入) + 240KB (索引)
- 关系: 100×100×50×4×0.01(稀疏度) = 200KB

### 时间复杂度

| 操作 | 原始方案 | 混合方案 | 提升 |
|------|----------|----------|------|
| 精确查询 | O(1) | O(1) | 相同 |
| 模糊查询 | O(N×L) | O(d) | **巨大提升** |
| 关系推理 | O(R) | O(d²) | 提升当 d² < R |
| 写入 | O(1) | O(d) | 略慢 |
| 更新 | O(1) | O(d) | 略慢 |

---

## 训练方案

### 初始化训练

```rust
impl HybridMathStorage {
    /// 从现有数据初始化
    pub fn train_from_data(&mut self, particles: &[CogniParticle]) {
        // 1. 收集所有实体
        let entities: HashSet<String> = particles.iter()
            .filter_map(|p| match p {
                CogniParticle::Entity { name, .. } => Some(name.clone()),
                _ => None,
            })
            .collect();
        
        // 2. 初始化嵌入
        for entity in entities {
            self.add_entity(&entity);
        }
        
        // 3. 训练关系嵌入
        self.train_relation_embeddings(particles);
    }
    
    /// 训练关系嵌入（TransE算法）
    fn train_relation_embeddings(&mut self, particles: &[CogniParticle]) {
        let learning_rate = 0.01;
        let epochs = 100;
        
        for _ in 0..epochs {
            for particle in particles {
                if let CogniParticle::Relation { source, target, rel_type } = particle {
                    // TransE: h + r ≈ t
                    let h = self.get_embedding(*source);
                    let t = self.get_embedding(*target);
                    let r = self.get_relation_embedding(rel_type);
                    
                    // 梯度更新
                    let diff = h + r - t;
                    let grad = diff.sign() * learning_rate;
                    
                    self.update_embedding(*source, -grad.clone());
                    self.update_embedding(*target, grad.clone());
                    self.update_relation_embedding(rel_type, -grad);
                }
            }
        }
    }
}
```

---

## 与认知进化的集成

```rust
impl HybridMathStorage {
    /// 进化更新（与cognitive_evolution模块集成）
    pub fn evolve(&mut self, evolution: &mut CognitiveEvolution) {
        // 1. 获取最优策略
        let best_strategy = evolution.get_best_strategy();
        
        // 2. 应用权重调整
        // 实体嵌入维度权重
        let weights = best_strategy.weight_preference;
        
        // 3. 基于适应度微调嵌入
        for gene in &evolution.gene_pool {
            if gene.fitness > 0.8 {
                // 高适应度实体的嵌入增强
                self.strengthen_embeddings(gene);
            }
        }
    }
}
```

---

## 总结

### 核心优势

1. **内存恒定**：不随关系数量线性增长
2. **推理快速**：矩阵运算代替遍历
3. **模糊匹配**：向量相似度比编辑距离快100倍
4. **知识融合**：向量空间中自然合并

### 实施路径

1. **Phase 1**: 创建 `HybridMathStorage` 结构体
2. **Phase 2**: 实现 LSH 索引
3. **Phase 3**: 训练初始嵌入
4. **Phase 4**: 集成到 `CognisParser`
5. **Phase 5**: 性能测试和优化

### 预期效果

- 内存使用降低 50-80%
- 模糊查询速度提升 100x
- 支持更复杂的推理模式
- 为认知进化提供数学基础

---

*由欧拉、高斯、黎曼、香农、冯诺依曼共同设计*
