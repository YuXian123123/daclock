# 参数自优化实现计划

## 一、需求重述

让大时钟的所有硬编码数学参数能够根据数据自动调整，实现程序随数据一起"生长"。

**核心目标：**
- 硬编码参数变为可进化参数
- 经验矿场监控性能指标并生成调整建议
- 三维天才裁决审批参数变更
- 自动持久化 + 回滚保护

---

## 二、架构分析

### 2.1 现有基础设施

| 模块 | 现状 | 可复用程度 |
|------|------|-----------|
| 配置系统 | `src/config.rs` 已有 `CanvasConfig`、`CreationConfig` | ⭐⭐⭐⭐⭐ 完全可扩展 |
| 经验矿场 | `ExperienceMine` 已实现策略归纳 | ⭐⭐⭐⭐ 可扩展监控 |
| 三维裁决 | `TrinityAdjudicator` 已实现研究循环控制 | ⭐⭐⭐ 需要扩展通用决策 |
| 配置持久化 | TOML 文件 + 热加载 | ⭐⭐⭐⭐ 需要增加版本控制 |

### 2.2 可进化参数清单

**推理画布参数：**
```
confidence_threshold: 0.7    → 置信度阈值
max_depth: 10              → 最大推理深度
parallel_branch_threshold: 0.7 → 并行分支阈值
max_parallel_branches: 3   → 最大并行分支数
```

**决策中枢参数：**
```
black_tower_risk_tolerance: 0.7   → 黑塔风险容忍度
screwllum_strictness: 1.0         → 螺丝严格度
latio_elegance_threshold: 0.5     → 拉蒂奥优雅度阈值
```

**知识闭环参数：**
```
similarity_threshold: 0.6   → 相似度阈值
quality_threshold: 0.5      → 质量阈值
closure_batch_size: 100     → 闭环批次大小
```

---

## 三、实现阶段

### Phase 1: 参数进化框架 (核心架构)

**文件变更：**
- `src/evolution/mod.rs` - 新建模块入口
- `src/evolution/evolvable_param.rs` - 可进化参数定义
- `src/evolution/param_adjuster.rs` - 参数调整建议生成器
- `src/evolution/version_control.rs` - 参数版本控制

**核心数据结构：**

```rust
/// 可进化参数
pub struct EvolvableParam {
    pub name: String,
    pub current_value: f64,
    pub min_value: f64,
    pub max_value: f64,
    pub adjustment_step: f64,
    pub history: Vec<ParamSnapshot>,
    pub performance_baseline: f64,
}

/// 参数快照
pub struct ParamSnapshot {
    pub value: f64,
    pub timestamp: DateTime<Utc>,
    pub performance_metrics: HashMap<String, f64>,
    pub adjustment_reason: String,
    pub approved_by: TrinityApproval,
}

/// 三维审批结果
pub struct TrinityApproval {
    pub black_tower_approve: bool,
    pub screwllum_approve: bool,
    pub latio_approve: bool,
    pub final_decision: bool,
}
```

### Phase 2: 性能监控集成

**扩展 `ExperienceMine`：**

```rust
impl ExperienceMine {
    /// 监控模块性能指标
    pub fn monitor_module_performance(&mut self, module: &str, metrics: ModuleMetrics);
    
    /// 检测性能偏离
    pub fn detect_performance_deviation(&self, module: &str) -> Option<DeviationReport>;
    
    /// 生成参数调整建议
    pub fn suggest_param_adjustment(&self, param_name: &str) -> Option<AdjustmentSuggestion>;
}
```

**性能指标定义：**

```rust
pub struct ModuleMetrics {
    /// 推理模块
    pub inference_success_rate: f64,
    pub avg_confidence: f64,
    pub avg_depth_used: f64,
    
    /// 决策模块
    pub decision_consistency: f64,
    pub black_tower_approve_rate: f64,
    pub screwllum_veto_rate: f64,
    
    /// 知识模块
    pub knowledge_density: f64,
    pub closure_rate: f64,
    pub similarity_accuracy: f64,
}
```

### Phase 3: 三维裁决扩展

**扩展 `TrinityAdjudicator` 支持参数决策：**

```rust
impl TrinityAdjudicator {
    /// 裁决参数调整建议
    pub fn adjudicate_param_adjustment(
        &mut self,
        suggestion: &AdjustmentSuggestion,
        current_performance: &ModuleMetrics,
    ) -> ParamAdjustmentVerdict;
}
```

**裁决逻辑：**

| 天才 | 评估维度 | 通过条件 |
|------|----------|----------|
| 黑塔 | 收益评估 | 预期性能提升 > 5% |
| 螺丝咕姆 | 安全验证 | 参数仍在安全边界内 |
| 拉蒂奥 | 最优幅度 | 调整幅度在合理范围内 |

### Phase 4: 配置持久化与回滚

**扩展 `config.rs`：**

```rust
impl Config {
    /// 应用参数调整
    pub fn apply_param_adjustment(&mut self, adjustment: &ParamAdjustment);
    
    /// 保存当前配置（带版本）
    pub fn save_with_version(&self, version: &str) -> Result<(), ConfigError>;
    
    /// 回滚到指定版本
    pub fn rollback_to_version(&mut self, version: &str) -> Result<(), ConfigError>;
    
    /// 获取版本历史
    pub fn get_version_history(&self) -> Vec<ConfigVersion>;
}
```

**版本文件格式：**
```
config/
├── da_clock.toml           # 当前配置
├── versions/
│   ├── v20260528_001.toml  # 历史版本
│   ├── v20260528_002.toml
│   └── ...
└── audit.log               # 变更审计日志
```

### Phase 5: 回滚保护机制

**自动回滚条件：**

```rust
pub struct RollbackProtector {
    /// 性能恶化阈值（20%）
    degradation_threshold: f64,
    /// 观察窗口（5次执行后评估）
    observation_window: usize,
    /// 当前观察计数
    observation_count: usize,
    /// 调整前性能基线
    baseline_performance: f64,
}

impl RollbackProtector {
    /// 检查是否需要回滚
    pub fn check_rollback_needed(&self, current_performance: f64) -> Option<RollbackDecision>;
}
```

---

## 四、集成流程

### 探索流程中的参数进化触发点

```
探索完成
    ↓
[第二层异步任务]
    ↓
经验矿场分析性能指标
    ↓
检测到性能偏离？
    ├─ 否 → 跳过
    └─ 是 → 生成参数调整建议
              ↓
         三维天才裁决
              ├─ 拒绝 → 记录审计日志
              └─ 通过 → 应用调整
                        ↓
                   持久化新配置
                        ↓
                   启动回滚观察
                        ↓
                   5次执行后评估
                        ├─ 性能提升 → 确认调整
                        └─ 性能恶化 >20% → 自动回滚
```

### 日志输出格式

```
[参数进化] 检测到性能偏离：推理成功率 65% < 基线 75%
[参数进化] 生成调整建议：confidence_threshold 0.7 → 0.65
[三维裁决] 参数调整裁决开始
[黑塔裁决] 同意 (预期提升: 8%)
[螺丝裁决] 安全 (新值在安全边界内)
[拉蒂奥裁决] 通过 (调整幅度 7.1% 合理)
[参数进化] 调整已应用：confidence_threshold = 0.65
[参数进化] 版本已保存：v20260528_003
[参数进化] 进入回滚观察期（5次执行）
[参数进化] 观察完成，性能提升 12%，确认调整
```

---

## 五、文件变更清单

| 文件 | 操作 | 说明 |
|------|------|------|
| `src/evolution/mod.rs` | 新建 | 参数进化模块入口 |
| `src/evolution/evolvable_param.rs` | 新建 | 可进化参数定义 |
| `src/evolution/param_adjuster.rs` | 新建 | 参数调整建议生成器 |
| `src/evolution/version_control.rs` | 新建 | 参数版本控制 |
| `src/evolution/rollback_protector.rs` | 新建 | 回滚保护机制 |
| `src/thinking/experience_mine.rs` | 修改 | 扩展性能监控 |
| `src/web_search/trinity_adjudicator.rs` | 修改 | 扩展参数决策 |
| `src/config.rs` | 修改 | 添加版本控制 |
| `config/da_clock.toml` | 修改 | 添加可进化参数配置 |
| `src/main.rs` | 修改 | 集成参数进化到探索流程 |

---

## 六、测试计划

### 单元测试（15个）

1. `test_evolvable_param_creation` - 可进化参数创建
2. `test_param_adjustment_within_bounds` - 参数调整边界检查
3. `test_param_history_recording` - 参数历史记录
4. `test_performance_deviation_detection` - 性能偏离检测
5. `test_adjustment_suggestion_generation` - 调整建议生成
6. `test_trinity_param_approval` - 三维裁决审批
7. `test_trinity_param_rejection` - 三维裁决拒绝
8. `test_config_version_save` - 配置版本保存
9. `test_config_rollback` - 配置回滚
10. `test_rollback_trigger` - 回滚触发条件
11. `test_rollback_prevention` - 回滚阻止条件
12. `test_audit_log_recording` - 审计日志记录
13. `test_param_persistence` - 参数持久化
14. `test_concurrent_adjustment` - 并发调整保护
15. `test_safety_boundary_check` - 安全边界检查

### 集成测试（5个）

1. `test_full_evolution_cycle` - 完整进化周期
2. `test_integration_with_explore` - 与探索流程集成
3. `test_integration_with_experience_mine` - 与经验矿场集成
4. `test_multi_param_adjustment` - 多参数协同调整
5. `test_stress_evolution` - 压力测试

---

## 七、风险评估

| 风险 | 级别 | 缓解措施 |
|------|------|----------|
| 参数振荡 | 高 | 设置调整冷却期，最小调整间隔 |
| 性能崩溃 | 中 | 回滚保护 + 安全边界 |
| 配置损坏 | 低 | 版本备份 + 原子写入 |
| 并发冲突 | 低 | RwLock 保护 + 原子操作 |

---

## 八、估计复杂度

**复杂度：中等**

| 阶段 | 预估时间 |
|------|----------|
| Phase 1: 框架 | 3-4 小时 |
| Phase 2: 监控 | 2-3 小时 |
| Phase 3: 裁决 | 2-3 小时 |
| Phase 4: 持久化 | 2 小时 |
| Phase 5: 回滚 | 1-2 小时 |
| 测试 | 3-4 小时 |
| **总计** | **13-18 小时** |

---

## 九、实施顺序

1. ✅ **先建骨架** - `src/evolution/mod.rs` + 基础数据结构
2. ✅ **扩展监控** - `ExperienceMine` 添加性能监控
3. ✅ **集成裁决** - `TrinityAdjudicator` 扩展参数决策
4. ✅ **版本控制** - `Config` 添加持久化和回滚
5. ✅ **保护机制** - `RollbackProtector` 实现
6. ⏳ **主流程集成** - `main.rs` 触发点 (待完成)
7. ✅ **测试验证** - 56个测试通过

---

## 实施状态: Phase 1 完成

**已完成:**
- `src/evolution/mod.rs` - 进化引擎入口
- `src/evolution/evolvable_param.rs` - 可进化参数定义
- `src/evolution/param_adjuster.rs` - 参数调整建议生成器
- `src/evolution/version_control.rs` - 参数版本控制
- `src/evolution/rollback_protector.rs` - 回滚保护机制
- `src/thinking/experience_mine.rs` - 性能监控扩展
- `src/web_search/trinity_adjudicator.rs` - 参数裁决扩展

**待完成:**
- 主流程集成：在探索流程中添加参数进化触发点
- 配置文件更新：添加可进化参数到 `config/da_clock.toml`

---

**下一步**: 是否继续主流程集成？ (yes/no)
