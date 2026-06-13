//! 测试问题发现引擎

use std::sync::{Arc, RwLock};
use da_clock::probe::parser_generator::FactStore;
use da_clock::discovery::ProblemDiscoveryEngine;

fn main() {
    // 加载知识库
    let knowledge = Arc::new(RwLock::new(FactStore::empty()));
    
    // 从磁盘加载
    let kb_path = "data/knowledge_base.json";
    if let Ok(content) = std::fs::read_to_string(kb_path) {
        if let Ok(store) = serde_json::from_str::<FactStore>(&content) {
            *knowledge.write().unwrap() = store;
            println!("[测试] 已加载知识库: {} 条知识", knowledge.read().unwrap().facts.len());
        }
    }
    
    // 创建问题发现引擎
    let mut engine = ProblemDiscoveryEngine::new(knowledge.clone());
    
    // 执行问题发现
    println!("\n[测试] 开始问题发现...");
    let problems = engine.discover();
    
    println!("\n[测试] 发现 {} 个候选问题", problems.len());
    
    // 提交给三维裁决
    let approved = engine.discover_and_submit();
    println!("\n[测试] 通过三维裁决的问题: {} 个", approved.len());
    
    // 输出问题池状态
    println!("\n[问题池] 当前共 {} 个问题", engine.pool().len());
    for (i, p) in engine.pool().problems.iter().take(5).enumerate() {
        println!("[问题池] {}. {} (优先级: {:.2})", 
            i + 1, 
            p.statement.chars().take(50).collect::<String>(),
            p.priority_score);
    }
}
