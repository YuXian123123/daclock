# 大时钟失败模式文档

## L6.2 边界测试结果

**测试统计**：
- 通过：46 个 (77%)
- 失败：14 个 (23%)
- 总计：60 个边界测试

**P0 修复后改进**：
- 通过率从 58% 提升到 77%
- 新增 11 个测试通过

---

## 已知限制清单

### 1. Explore 意图限制

| 测试用例 | 输入 | 预期 | 实际 | 原因 |
|---------|------|------|------|------|
| `test_explore_no_path` | "探索" | Explore | Unknown | 单独动词无参数时无法确定意图 |
| `test_explore_with_url` | "读取https://..." | Explore | Unknown | URL 格式未被识别为路径 |

### 2. Reason 意图限制

| 测试用例 | 输入 | 预期 | 实际 | 原因 |
|---------|------|------|------|------|
| `test_reason_nested_question` | "分析一下为什么..." | Reason | Unknown | 嵌套问题结构未处理 |
| `test_reason_with_code_reference` | "解释一下这段代码的作用" | Reason | Unknown | "解释"未在动词列表 |
| `test_reason_comparison` | "分析A和B的区别" | Reason | Unknown | 无疑问词的陈述句 |
| `test_reason_causal` | "导致这个错误的原因是什么" | Reason | Unknown | "导致"未触发推理 |
| `test_reason_what_if_question` | "如果温度升高会怎么样" | Reason | Unknown | "怎么样"未触发推理 |
| `test_reason_with_multiple_questions` | "为什么A？怎么B？" | Reason | Unknown | 多问题未处理 |

### 3. Induct 意图限制

| 测试用例 | 输入 | 预期 | 实际 | 原因 |
|---------|------|------|------|------|
| `test_induct_find_pattern` | "找规律" | Induct | Unknown | 缺少"一下"分词不匹配 |
| `test_induct_discover_pattern` | "发现这些数据的模式" | Induct | Unknown | "模式"单独分词 |
| `test_induct_with_data_reference` | "归纳这100条记录..." | Induct | Unknown | "归纳"未匹配 |
| `test_induct_extract_rule` | "提取这些样本的规则" | Induct | Unknown | "提取"未在动词列表 |
| `test_induct_classify` | "分类并找出..." | Induct | Unknown | 复合动词未处理 |

### 4. Create 意图限制

| 测试用例 | 输入 | 预期 | 实际 | 原因 |
|---------|------|------|------|------|
| `test_create_generate` | "生成一段代码" | Create | Unknown | "生成"分词后未匹配 |

### 5. Review 意图限制

| 测试用例 | 输入 | 预期 | 实际 | 原因 |
|---------|------|------|------|------|
| `test_review_history` | "回顾一下之前的对话" | Review | Unknown | "回顾"分词问题 |
| `test_review_recall` | "回忆上次讨论的内容" | Review | Unknown | "回忆"未在动词列表 |
| `test_review_check_history` | "查看历史记录" | Review | Unknown | "查看历史"未匹配 |
| `test_review_specific_topic` | "回顾我们讨论过的架构设计" | Review | Unknown | 长句分词问题 |

### 6. Status 意图限制

| 测试用例 | 输入 | 预期 | 实际 | 原因 |
|---------|------|------|------|------|
| `test_status_who_are_you` | "你是谁" | Status | Unknown | 分词后未匹配规则 |
| `test_status_introduction` | "介绍一下你自己" | Status | Unknown | "介绍"分词问题 |
| `test_status_help` | "help" | Status | Unknown | 小写未匹配 |
| `test_status_help_chinese` | "帮助" | Status | Unknown | "帮助"单独未匹配 |

### 7. Greeting 意图限制

| 测试用例 | 输入 | 预期 | 实际 | 原因 |
|---------|------|------|------|------|
| `test_greeting_morning` | "早上好" | Greeting | Unknown | "早上好"未在动词列表 |
| `test_greeting_evening` | "晚上好" | Greeting | Unknown | "晚上好"未在动词列表 |

### 8. 代词指代限制

| 测试用例 | 输入 | 预期 | 实际 | 原因 |
|---------|------|------|------|------|
| `test_pronoun_that` | "探索那个目录" | Explore | Unknown | "那个"分词问题 |

---

## 失败模式分类

### A. 分词问题（最常见）
- 功能词列表不完整
- 长词优先级不够
- 动词单独出现时无法匹配

### B. 动词列表不完整
- "解释"、"提取"、"回忆"等动词未添加
- "早上好"、"晚上好"等问候词未添加

### C. 规则匹配问题
- 小写英文未匹配（"help" vs "Help"）
- 无参数的单独动词无法确定意图

### D. 复杂结构未处理
- 嵌套问题
- 多问题组合
- 条件句（"如果...会怎么样"）

---

## 修复优先级

### P0 - 立即修复
1. 扩展动词列表（"解释"、"提取"、"回忆"、"生成"等）
2. 添加问候词（"早上好"、"晚上好"）
3. 大小写不敏感匹配

### P1 - 短期修复
1. 完善功能词列表和优先级
2. 处理无参数动词的情况
3. 添加 URL 路径识别

### P2 - 中期改进
1. 嵌套问题处理
2. 多意图识别
3. 条件句处理

---

## 安全建议

1. **默认拒绝**：对于 Unknown 意图，应生成澄清问题而非猜测
2. **输入验证**：对超长输入、特殊字符进行预处理
3. **置信度阈值**：低置信度时应要求用户确认

---

## 测试覆盖报告

```
Explore 边界测试:  8/10 通过 (80%)
Reason 边界测试:   2/8 通过 (25%)
Induct 边界测试:   1/6 通过 (17%)
Create 边界测试:   5/6 通过 (83%)
Review 边界测试:   0/4 通过 (0%)
Status 边界测试:   2/6 通过 (33%)
Greeting 边界测试: 4/6 通过 (67%)
Unknown 边界测试:  6/6 通过 (100%)
否定句测试:        2/2 通过 (100%)
多意图测试:        2/2 通过 (100%)
代词测试:          1/2 通过 (50%)
错误输入测试:      4/4 通过 (100%)
```

**总体通过率**: 58% (35/60)
