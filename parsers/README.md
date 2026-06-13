# WASM 解析器指南

## 概述
解析器是以WebAssembly (.wasm) 形式存在的模块，用于解析特定类型的文件。

## 要求
每个解析器必须：
1. 导出 `parse(input: &[u8]) -> Vec<CogniParticle>` 函数
2. 返回`CogniParticle`数组作为解析结果

## CogniParticle 结构
解析器应该返回以下类型的粒子：

### 实体 (Entity)
```rust
CogniParticle::Entity {
    id: u64,      // 实体唯一标识
    name: String, // 实体名称
}
```

### 属性 (Attribute)
```rust
CogniParticle::Attribute {
    target: u64,   // 目标实体ID
    key: String,   // 属性键
    value: String, // 属性值
}
```

### 关系 (Relation)
```rust
CogniParticle::Relation {
    source: u64,     // 源实体ID
    target: u64,     // 目标实体ID
    rel_type: String, // 关系类型
}
```

## 示例解析器
以下是几种常见解析器的实现思路：

### 文本解析器 (text.wasm)
- 解析纯文本文件
- 提取句子、段落、关键词
- 识别命名实体（人名、地名、组织名）

### JSON解析器 (json.wasm)
- 解析JSON文件
- 提取键值对、数组元素
- 建立对象之间的层次关系

### 代码解析器 (code.wasm)
- 解析源代码文件
- 提取函数、类、变量定义
- 识别导入/导出关系

### PDF解析器 (pdf.wasm)
- 解析PDF文档
- 提取文本内容、元数据
- 识别章节结构

## 开发说明
1. 使用Rust的`wasm-bindgen`或类似工具编译WASM
2. 确保导出正确的函数签名
3. 在`parsers/`目录中放置.wasm文件
4. 系统会自动加载和缓存解析器

## 调试
解析器加载时会验证：
1. 是否为有效的WASM模块
2. 是否导出`parse`函数
3. 函数签名是否正确

## 性能建议
1. 保持解析器小而专一
2. 避免在WASM模块中进行大量内存分配
3. 考虑使用流式解析处理大文件