//! 测试大时钟学习MDN JavaScript知识

// 直接使用本地模块
use std::collections::HashMap;

fn main() {
    println!("=== 大时钟学习MDN JavaScript知识 ===\n");

    // 1. MDN JavaScript指南内容
    let mdn_content = r#"
JavaScript 指南

语法与数据类型:
- 基本语法与注释
- 声明 (var, let, const)
- 变量作用域
- 数据结构和类型

控制流与错误处理:
- if...else
- switch
- try/catch/throw
- Error 对象

循环与迭代:
- for
- while
- do...while
- for..in
- for..of

函数:
- 定义函数
- 调用函数
- 闭包
- 箭头函数

Promise:
- 保证
- 链式调用
- 错误处理

JavaScript 模块:
- 导出模块
- 导入模块
- 默认导出
"#;

    // 2. 简单的知识提取
    println!("【知识提取】");
    let keywords = extract_keywords(mdn_content);
    println!("关键词: {:?}", keywords);

    // 3. 知识结构化
    println!("\n【知识结构化】");
    let topics = vec![
        ("语法与数据类型", vec!["基本语法", "声明", "变量作用域", "数据类型"]),
        ("控制流与错误处理", vec!["if...else", "switch", "try/catch", "Error"]),
        ("循环与迭代", vec!["for", "while", "do...while", "for..in", "for..of"]),
        ("函数", vec!["定义", "调用", "闭包", "箭头函数"]),
        ("Promise", vec!["保证", "链式调用", "错误处理"]),
        ("模块", vec!["导出", "导入", "默认导出"]),
    ];

    for (topic, items) in &topics {
        println!("  {}: {}", topic, items.join(", "));
    }

    // 4. 三天才裁决
    println!("\n【三天才裁决】");
    println!("黑塔（创新）: 学习JavaScript具有高创新价值，可扩展Web开发能力");
    println!("螺丝咕姆（安全）: MDN是Mozilla官方文档，来源可信，知识可靠");
    println!("拉蒂奥（优雅）: 知识结构清晰，从基础到高级递进，学习路径优雅");

    // 计算裁决分数
    let innovation = 0.85;  // 创新性
    let credibility = 0.95; // 可信度
    let elegance = 0.80;    // 优雅度

    let verdict = innovation * 0.3 + credibility * 0.4 + elegance * 0.3;
    println!("\n裁决结果:");
    println!("  创新性: {:.2}", innovation);
    println!("  可信度: {:.2}", credibility);
    println!("  优雅度: {:.2}", elegance);
    println!("  综合评分: {:.2} (阈值: 7.0)", verdict * 10.0);

    if verdict * 10.0 >= 7.0 {
        println!("  ✅ 通过裁决，建议学习！");
    } else {
        println!("  ❌ 未通过裁决，需要更多验证");
    }

    // 5. 学习统计
    println!("\n【学习统计】");
    println!("  主题数量: {}", topics.len());
    println!("  知识点总数: {}", topics.iter().map(|(_, i)| i.len()).sum::<usize>());
    println!("  关键词数量: {}", keywords.len());

    println!("\n=== 学习完成 ===");
}

fn extract_keywords(text: &str) -> Vec<String> {
    let stopwords = ["的", "是", "在", "了", "和", "有", "与", "到", "从", "为"];

    text.split(|c: char| c.is_whitespace() || "，。、！？；：\n-".contains(c))
        .filter(|w| !w.is_empty())
        .filter(|w| !stopwords.contains(w))
        .take(20)
        .map(|s| s.to_string())
        .collect()
}
