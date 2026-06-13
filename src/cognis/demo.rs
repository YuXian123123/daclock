//! 惰性量子纠缠演示程序（测试版）
//!
//! 运行方式: cargo test demo_lazy_entanglement -- --nocapture

#[cfg(test)]
mod demo_tests {
    use crate::cognis::{
        BackgroundVerifier, CogniFactStore, CogniParticle, EntanglementMonitor,
        VerificationStatus, constraints, cascade_mark_pending_review,
    };
    use std::collections::{HashMap, HashSet};

    /// 演示1：级联标记截断（超过500节点）
    #[test]
    fn demo_cascade_truncation() {
        println!();
        println!("========================================");
        println!("[演示1] 级联标记截断（超过500节点）");
        println!("========================================");
        println!();

        let mut store = CogniFactStore::new();

        // 创建一个核心事实
        let core_id = store.add(CogniParticle::Entity {
            id: 1,
            name: "核心知识".to_string(),
        });

        // 创建 600 个依赖节点
        println!("[构建] 创建 600 个依赖节点...");
        for i in 1..=600 {
            store.add_with_dependencies(
                CogniParticle::Entity {
                    id: (i + 1) as u64,
                    name: format!("派生知识_{}", i),
                },
                &[core_id],
            );
        }
        println!("[构建] 完成，总节点数: {}", store.len());
        println!();

        // 尝试级联标记
        println!("[触发] 标记核心知识为已反驳...");
        println!("[约束] MAX_CASCADE_NODES = {}", constraints::MAX_CASCADE_NODES);
        println!();

        match store.mark_contradicted_with_cascade(core_id) {
            Ok(count) => {
                println!("[结果] 成功，受影响节点数: {}", count);
                panic!("应该触发截断！");
            }
            Err(e) => {
                println!("[截断] ⚠️  级联标记被截断！");
                println!("[截断] 错误信息: {}", e);
                assert!(e.contains("硬性约束") || e.contains("500"));
            }
        }
        println!();
    }

    /// 演示2：真实级联标记场景（100节点以内）
    #[test]
    fn demo_normal_cascade() {
        println!();
        println!("========================================");
        println!("[演示2] 真实级联标记场景（100节点以内）");
        println!("========================================");
        println!();

        let mut store = CogniFactStore::new();
        let mut monitor = EntanglementMonitor::new();
        let mut verifier = BackgroundVerifier::new();

        // 构建知识网络：一条被100条认知素依赖的核心知识
        println!("[构建] 创建知识网络...");

        // 核心知识
        let core_id = store.add(CogniParticle::Entity {
            id: 1,
            name: "地球是圆的".to_string(),
        });
        println!("[构建] 核心知识: 地球是圆的 (ID: {})", core_id);

        // 100 条派生知识
        for i in 1..=100 {
            store.add_with_dependencies(
                CogniParticle::Entity {
                    id: (i + 1) as u64,
                    name: format!("派生知识_{}", i),
                },
                &[core_id],
            );
        }
        println!("[构建] 创建 100 条派生知识");
        println!("[构建] 总节点数: {}", store.len());
        println!();

        // 反驳核心知识
        println!("[触发] 发现核心知识错误，标记为已反驳...");
        println!();

        match store.mark_contradicted_with_cascade(core_id) {
            Ok(count) => {
                println!("[级联] ✓ 级联标记成功");
                println!("[级联] 受影响节点数: {}", count);
                println!("[级联] - 已反驳: 1 (核心知识)");
                println!("[级联] - 待审查: {} (派生知识)", count - 1);

                // 记录到监控器
                monitor.record_cascade(count - 1).ok();

                assert_eq!(count, 101); // 核心 + 100 派生
            }
            Err(e) => {
                println!("[截断] 级联标记被截断: {}", e);
                panic!("100节点不应该触发截断");
            }
        }
        println!();

        // 验证状态统计
        let stats = store.verification_stats();
        println!("[统计] 验证状态:");
        println!("[统计]   - 已验证: {}", stats.verified);
        println!("[统计]   - 待审查: {}", stats.pending_review);
        println!("[统计]   - 已反驳: {}", stats.contradicted);
        println!();

        assert_eq!(stats.contradicted, 1);
        assert_eq!(stats.pending_review, 100);

        // 惰性验证：重新验证派生知识
        println!("[验证] 开始惰性验证...");

        // 模拟：前50条通过验证，后50条失败
        let pending_ids = store.get_pending_review_ids();
        let mut passed_count = 0;
        let mut failed_count = 0;

        for (idx, &id) in pending_ids.iter().enumerate() {
            let outcome = verifier.verify_lazy(id, &mut store, |_| idx < 50);
            match outcome {
                crate::cognis::VerificationOutcome::Passed => passed_count += 1,
                crate::cognis::VerificationOutcome::Failed { .. } => failed_count += 1,
                _ => {}
            }
        }

        println!("[验证] 验证完成:");
        println!("[验证]   - 通过: {}", passed_count);
        println!("[验证]   - 失败: {}", failed_count);
        println!();

        assert_eq!(passed_count, 50);
        assert_eq!(failed_count, 50);

        // 监控报告
        println!("[监控] 性能监控报告:");
        let report = monitor.report();
        println!("{}", report);
        println!();

        assert!(monitor.is_healthy());
    }

    /// 演示3：知识来源区分问题
    #[test]
    fn demo_knowledge_source_distinction() {
        println!();
        println!("========================================");
        println!("[演示3] 知识来源区分问题");
        println!("========================================");
        println!();

        println!("[问题] 当前实现中，所有新认知素默认状态都是 Verified");
        println!("[问题] 但种子知识（人工审核）和自噬产出（自动归纳）可信度不同");
        println!();

        // 展示当前问题
        let mut store = CogniFactStore::new();

        // 种子知识
        let seed_id = store.add(CogniParticle::Entity {
            id: 1,
            name: "种子知识（人工审核）".to_string(),
        });

        // 自噬产出
        let auto_id = store.add(CogniParticle::Entity {
            id: 2,
            name: "自噬产出（自动归纳）".to_string(),
        });

        println!("[当前状态]");
        println!("[当前] 种子知识状态: {:?}", store.get(seed_id).unwrap().verification_status);
        println!("[当前] 自噬产出状态: {:?}", store.get(auto_id).unwrap().verification_status);
        println!("[问题] 两者状态相同，无法区分可信度！");
        println!();

        println!("[建议方案]");
        println!("[方案] 1. 添加 KnowledgeSource 枚举:");
        println!("[方案]    - HumanVerified (人工审核，高可信度)");
        println!("[方案]    - AutoInducted (自动归纳，需验证)");
        println!("[方案]    - Imported (外部导入，需验证)");
        println!("[方案] 2. 修改默认验证状态:");
        println!("[方案]    - HumanVerified -> Verified");
        println!("[方案]    - AutoInducted -> PendingReview");
        println!("[方案]    - Imported -> PendingReview");
        println!();
    }

    /// 疑点二：BackgroundVerifier 超时实现代码展示
    #[test]
    fn demo_background_verifier_timeout_implementation() {
        println!();
        println!("========================================");
        println!("[疑点二] BackgroundVerifier 超时实现");
        println!("========================================");
        println!();

        println!("[代码位置] src/cognis/verification.rs:88-155");
        println!();
        println!("[实现方式] 内部计时器 + Instant::now() + elapsed()");
        println!();
        println!("[关键代码片段]:");
        println!("```rust");
        println!("use std::time::{{Duration, Instant}};");
        println!();
        println!("pub fn verify_lazy<F>(...)");
        println!("where F: FnOnce(&CogniParticle) -> bool,");
        println!("{{");
        println!("    // 记录开始时间");
        println!("    let start = Instant::now();");
        println!();
        println!("    // 执行验证");
        println!("    let passed = verifier_fn(&particle);");
        println!();
        println!("    // 检查时间约束");
        println!("    let elapsed = start.elapsed();");
        println!("    if elapsed > self.max_time {{");
        println!("        return VerificationOutcome::Timeout;");
        println!("    }}");
        println!("    // ...");
        println!("}}");
        println!("```");
        println!();
        println!("[问题] 当前实现在验证函数执行后才检查超时");
        println!("[问题] 如果验证函数本身耗时超过5秒，无法中断");
        println!();
        println!("[改进建议] 使用 tokio::time::timeout 包装异步验证:");
        println!("```rust");
        println!("pub async fn verify_lazy_async<F, Fut>(...)");
        println!("where F: FnOnce(&CogniParticle) -> Fut,");
        println!("      Fut: Future<Output = bool>,");
        println!("{{");
        println!("    match tokio::time::timeout(");
        println!("        self.max_time,");
        println!("        verifier_fn(&particle)");
        println!("    ).await {{");
        println!("        Ok(passed) => ...");
        println!("        Err(_) => VerificationOutcome::Timeout,");
        println!("    }}");
        println!("}}");
        println!("```");
        println!();
    }
}
