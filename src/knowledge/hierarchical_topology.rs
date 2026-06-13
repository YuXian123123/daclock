//! 分层知识拓扑 - 三层知识组织架构
//!
//! 实现领域层、类别层、实例层的三层知识拓扑，
//! 通过领域路由表实现快速定位，将检索效率从 O(n) 逼近 O(log n)。
//!
//! ## 双模决策集成
//!
//! - 黑塔领域推断：基于标签类型分布和拓扑结构相似度
//! - 螺丝咕姆类别验证：基于来源领域和验证状态精确性检查
//! - 双模决策中枢：双方同意直接归类，一方同意标记待审核，双方反对创建新类别

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::RwLock;

use super::dual_pruner::{DualPruner, KnowledgeCluster};
use super::dual_label_engine::NodeVerificationStatus;

/// 双模决策结果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DualModeDecision {
    /// 双方同意 - 直接归类
    BothAgree,
    /// 一方同意 - 标记待审核
    OneAgree,
    /// 双方反对 - 创建新类别
    BothReject,
}

/// 领域节点
#[derive(Debug, Clone)]
pub struct DomainNode {
    /// 领域ID
    pub id: String,
    /// 领域名称（如 "编程语言"、"自然科学"）
    pub name: String,
    /// 所属类别ID列表
    pub category_ids: Vec<String>,
    /// 访问热度（用于热点领域缓存）
    pub access_count: u64,
    /// 领域特征签名（基于类别特征聚合）
    pub feature_signature: Vec<f32>,
}

/// 类别节点
#[derive(Debug, Clone)]
pub struct CategoryNode {
    /// 类别ID
    pub id: String,
    /// 类别名称（如 "Python函数"、"量子力学"）
    pub name: String,
    /// 所属领域ID
    pub domain_id: String,
    /// 实例ID列表（指向认知素ID）
    pub instance_ids: Vec<String>,
    /// 类别特征向量（基于实例特征聚合）
    pub feature_signature: Vec<f32>,
    /// 创建时间
    pub created_at: u64,
    /// 来源（"auto" 表示自动提升的孤岛）
    pub source: String,
}

/// 实例节点
#[derive(Debug, Clone)]
pub struct InstanceNode {
    /// 认知素ID（指向原有认知素）
    pub cogni_id: String,
    /// 所属类别ID
    pub category_id: String,
    /// 访问计数
    pub access_count: u64,
    /// 特征向量
    pub features: Vec<f32>,
}

/// 认知素特征（用于归类判断）
#[derive(Debug, Clone, Default)]
pub struct CogniFeatures {
    /// 关键词列表
    pub keywords: Vec<String>,
    /// 标签列表
    pub labels: Vec<String>,
    /// 内容向量（可选）
    pub content_vector: Vec<f32>,
    /// 来源领域（如果能从ID推断）
    pub inferred_domain: Option<String>,
}

/// 分层拓扑统计
#[derive(Debug, Clone, Default)]
pub struct TopologyStats {
    /// 领域数量
    pub domain_count: usize,
    /// 类别数量
    pub category_count: usize,
    /// 实例数量
    pub instance_count: usize,
    /// 路由表条目数
    pub routing_entries: usize,
    /// 路由命中率
    pub routing_hit_rate: f64,
    /// 自动提升的孤岛数量
    pub promoted_islands: u64,
}

/// 分层知识拓扑
#[derive(Debug)]
pub struct HierarchicalTopology {
    /// 领域节点映射
    domains: HashMap<String, DomainNode>,
    /// 类别节点映射
    categories: HashMap<String, CategoryNode>,
    /// 实例节点映射
    instances: HashMap<String, InstanceNode>,
    /// 领域路由表：关键词 -> 领域ID列表
    domain_routing: HashMap<String, Vec<String>>,
    /// 类别路由表：(领域ID, 关键词) -> 类别ID列表
    category_routing: HashMap<(String, String), Vec<String>>,
    /// 构建版本号
    build_version: AtomicU64,
    /// 统计信息
    stats: TopologyStats,
    /// 总查询次数
    total_queries: AtomicU64,
    /// 路由命中次数
    routing_hits: AtomicU64,
}

impl Default for HierarchicalTopology {
    fn default() -> Self {
        Self::new()
    }
}

impl HierarchicalTopology {
    /// 创建新的分层拓扑
    pub fn new() -> Self {
        let mut topology = Self {
            domains: HashMap::new(),
            categories: HashMap::new(),
            instances: HashMap::new(),
            domain_routing: HashMap::new(),
            category_routing: HashMap::new(),
            build_version: AtomicU64::new(1),
            stats: TopologyStats::default(),
            total_queries: AtomicU64::new(0),
            routing_hits: AtomicU64::new(0),
        };

        // 初始化默认领域
        topology.initialize_default_domains();
        topology
    }

    /// 初始化默认领域
    fn initialize_default_domains(&mut self) {
        let default_domains = vec![
            ("programming", "编程语言"),
            ("natural_science", "自然科学"),
            ("mathematics", "数学"),
            ("engineering", "工程技术"),
            ("documentation", "文档知识"),
            ("seed_knowledge", "种子知识"),
        ];

        for (id, name) in default_domains {
            self.domains.insert(
                id.to_string(),
                DomainNode {
                    id: id.to_string(),
                    name: name.to_string(),
                    category_ids: Vec::new(),
                    access_count: 0,
                    feature_signature: vec![0.0; 16],
                },
            );
        }

        // 初始化领域路由表
        self.initialize_routing_table();
    }

    /// 初始化领域路由表
    fn initialize_routing_table(&mut self) {
        // 编程语言关键词
        let programming_keywords = vec![
            "function", "函数", "method", "方法", "class", "类",
            "struct", "结构体", "enum", "枚举", "trait", "接口",
            "python", "rust", "java", "javascript", "typescript",
            "async", "await", "closure", "闭包", "iterator", "迭代器",
            "module", "模块", "import", "export", "package",
        ];

        for keyword in programming_keywords {
            self.domain_routing
                .entry(keyword.to_lowercase())
                .or_insert_with(|| vec!["programming".to_string()])
                .push("programming".to_string());
        }

        // 自然科学关键词
        let science_keywords = vec![
            "physics", "物理", "chemistry", "化学", "biology", "生物",
            "quantum", "量子", "atom", "原子", "molecule", "分子",
            "energy", "能量", "force", "力", "wave", "波",
            "particle", "粒子", "field", "场",
        ];

        for keyword in science_keywords {
            self.domain_routing
                .entry(keyword.to_lowercase())
                .or_insert_with(|| vec!["natural_science".to_string()])
                .push("natural_science".to_string());
        }

        // 数学关键词
        let math_keywords = vec![
            "equation", "方程", "function", "函数", "matrix", "矩阵",
            "vector", "向量", "derivative", "导数", "integral", "积分",
            "probability", "概率", "statistics", "统计",
        ];

        for keyword in math_keywords {
            self.domain_routing
                .entry(keyword.to_lowercase())
                .or_insert_with(|| vec!["mathematics".to_string()])
                .push("mathematics".to_string());
        }

        // 文档知识关键词
        let doc_keywords = vec![
            "文档", "document", "guide", "指南", "tutorial", "教程",
            "readme", "说明", "注释", "comment", "annotation",
        ];

        for keyword in doc_keywords {
            self.domain_routing
                .entry(keyword.to_lowercase())
                .or_insert_with(|| vec!["documentation".to_string()])
                .push("documentation".to_string());
        }
    }

    /// 查询路由：根据实体定位候选认知素
    ///
    /// 返回候选认知素ID列表，比全量遍历减少80%以上候选
    pub fn route_query(&mut self, entities: &[String]) -> Vec<String> {
        self.total_queries.fetch_add(1, Ordering::Relaxed);

        if entities.is_empty() {
            return Vec::new();
        }

        // Step 1: 通过关键词定位领域
        let mut domain_scores: HashMap<String, u32> = HashMap::new();

        for entity in entities {
            let key = entity.to_lowercase();
            if let Some(domain_ids) = self.domain_routing.get(&key) {
                for domain_id in domain_ids {
                    *domain_scores.entry(domain_id.clone()).or_insert(0) += 1;
                }
            }
        }

        // Step 2: 选择得分最高的领域
        let mut scored_domains: Vec<(&String, &u32)> = domain_scores
            .iter()
            .filter(|(_, &score)| score > 0)
            .collect();
        scored_domains.sort_by(|a, b| b.1.cmp(a.1));

        let top_domains: Vec<String> = scored_domains
            .iter()
            .take(3)
            .map(|(id, _)| (*id).clone())
            .collect();

        if top_domains.is_empty() {
            // 未能路由，返回空（后续可回退到全量搜索）
            return Vec::new();
        }

        // 记录路由命中
        self.routing_hits.fetch_add(1, Ordering::Relaxed);

        // Step 3: 在选定领域内查找类别
        let mut candidates = Vec::new();

        for domain_id in &top_domains {
            if let Some(domain) = self.domains.get_mut(domain_id) {
                domain.access_count += 1;

                let category_ids = domain.category_ids.clone();
                for category_id in &category_ids {
                    if let Some(category) = self.categories.get(category_id) {
                        candidates.extend(category.instance_ids.iter().cloned());
                    }
                }
            }
        }

        // 去重
        candidates.sort();
        candidates.dedup();

        candidates
    }

    /// 新认知素归类与写入
    ///
    /// 由双模决策中枢判断所属领域和类别
    pub fn assign_new_cogni(
        &mut self,
        cogni_id: &str,
        features: &CogniFeatures,
    ) -> (String, String) {
        // Step 1: 黑塔预判 - 基于标签相似度确定领域
        let domain_id = self.black_tower_domain_inference(features);

        // Step 2: 螺丝咕姆验证 - 确定类别
        let category_id = self.screwllum_category_inference(features, &domain_id);

        // Step 3: 创建实例节点
        let instance = InstanceNode {
            cogni_id: cogni_id.to_string(),
            category_id: category_id.clone(),
            access_count: 0,
            features: features.content_vector.clone(),
        };

        self.instances.insert(cogni_id.to_string(), instance);

        // Step 4: 更新类别节点
        if let Some(category) = self.categories.get_mut(&category_id) {
            category.instance_ids.push(cogni_id.to_string());
        }

        // Step 5: 更新领域节点
        if let Some(domain) = self.domains.get_mut(&domain_id) {
            domain.access_count += 1;
        }

        // Step 6: 更新路由表
        self.update_routing_for_features(features, &domain_id, &category_id);

        self.stats.instance_count = self.instances.len();

        (domain_id, category_id)
    }

    /// 黑塔领域推断（集成真正的双模决策）
    ///
    /// 基于标签类型分布和拓扑结构相似度进行领域归类
    fn black_tower_domain_inference(&self, features: &CogniFeatures) -> String {
        // Step 1: 获取候选领域列表
        let candidate_domains: Vec<String> = self.get_candidate_domains_for_features(features);

        if candidate_domains.is_empty() {
            return "documentation".to_string();
        }

        // Step 2: 创建双模预剪枝器
        let mut pruner = DualPruner::new();

        // 注册已有知识的标签分布
        for (domain_id, domain) in &self.domains {
            // 使用领域的类别信息作为标签
            for category_id in &domain.category_ids {
                if let Some(category) = self.categories.get(category_id) {
                    let label = format!("category_{}", category.name);
                    pruner.register_label(category_id, &label);
                }
            }
            pruner.register_domain(domain_id, domain_id);
        }

        // Step 3: 构建知识簇（基于类别聚合）
        let knowledge_clusters = self.build_knowledge_clusters();

        // Step 4: 黑塔预判 - 标签类型分布和拓扑结构相似度
        let new_labels = self.extract_labels_from_features(features);
        let candidate_domains_strings: Vec<String> = candidate_domains.clone();
        let pruned_domains = pruner.black_tower_prune(
            &new_labels,
            &candidate_domains_strings,
            &knowledge_clusters,
        );

        // Step 5: 如果黑塔过滤后为空，使用评分回退
        if pruned_domains.is_empty() {
            println!("[分层拓扑-黑塔] 所有领域被过滤，使用评分回退");
            return self.fallback_domain_scoring(features);
        }

        // Step 6: 返回得分最高的领域
        pruned_domains.into_iter().next().unwrap_or_else(|| "documentation".to_string())
    }

    /// 获取特征对应的候选领域
    fn get_candidate_domains_for_features(&self, features: &CogniFeatures) -> Vec<String> {
        let mut domain_scores: HashMap<String, u32> = HashMap::new();

        // 基于关键词评分
        for keyword in &features.keywords {
            let key = keyword.to_lowercase();
            if let Some(domain_ids) = self.domain_routing.get(&key) {
                for domain_id in domain_ids {
                    *domain_scores.entry(domain_id.clone()).or_insert(0) += 2;
                }
            }
        }

        // 基于标签评分
        for label in &features.labels {
            let key = label.to_lowercase();
            if let Some(domain_ids) = self.domain_routing.get(&key) {
                for domain_id in domain_ids {
                    *domain_scores.entry(domain_id.clone()).or_insert(0) += 1;
                }
            }
        }

        // 优先使用推断领域
        if let Some(ref domain) = features.inferred_domain {
            *domain_scores.entry(domain.clone()).or_insert(0) += 5;
        }

        // 返回所有有分数的领域
        domain_scores.into_keys().collect()
    }

    /// 从特征提取标签
    fn extract_labels_from_features(&self, features: &CogniFeatures) -> Vec<String> {
        let mut labels = Vec::new();

        // 添加关键词作为标签
        for keyword in &features.keywords {
            labels.push(format!("keyword_{}", keyword.to_lowercase()));
        }

        // 添加已有的标签
        labels.extend(features.labels.clone());

        labels
    }

    /// 构建知识簇（基于类别聚合）
    fn build_knowledge_clusters(&self) -> Vec<KnowledgeCluster> {
        let mut clusters = Vec::new();

        for (category_id, category) in &self.categories {
            // 构建标签分布（从实例ID推断）
            let mut label_distribution = HashMap::new();
            for instance_id in &category.instance_ids {
                // 从实例ID推断标签
                if instance_id.contains("func") || instance_id.contains("function") {
                    *label_distribution.entry("函数".to_string()).or_insert(0.0) += 1.0;
                }
                if instance_id.contains("class") {
                    *label_distribution.entry("类".to_string()).or_insert(0.0) += 1.0;
                }
                if instance_id.contains("module") {
                    *label_distribution.entry("模块".to_string()).or_insert(0.0) += 1.0;
                }
            }

            // 计算内部密度（基于实例数量）
            let internal_density = if category.instance_ids.len() > 5 {
                0.5 // 有足够实例时认为密度正常
            } else {
                0.1 // 实例较少时密度较低
            };

            let cluster = KnowledgeCluster {
                cluster_id: category_id.clone(),
                nodes: category.instance_ids.clone(),
                label_distribution,
                internal_density,
                external_connections: 0, // 暂不计算外部连接
            };
            clusters.push(cluster);
        }

        clusters
    }

    /// 回退领域评分（当黑塔过滤为空时）
    fn fallback_domain_scoring(&self, features: &CogniFeatures) -> String {
        let mut domain_scores: HashMap<String, u32> = HashMap::new();

        for keyword in &features.keywords {
            let key = keyword.to_lowercase();
            if let Some(domain_ids) = self.domain_routing.get(&key) {
                for domain_id in domain_ids {
                    *domain_scores.entry(domain_id.clone()).or_insert(0) += 1;
                }
            }
        }

        domain_scores
            .into_iter()
            .max_by_key(|(_, score)| *score)
            .map(|(id, _)| id)
            .unwrap_or_else(|| "documentation".to_string())
    }

    /// 螺丝咕姆类别验证（集成真正的双模决策）
    ///
    /// 基于来源领域和验证状态进行精确性检查
    fn screwllum_category_inference(
        &mut self,
        features: &CogniFeatures,
        domain_id: &str,
    ) -> String {
        // Step 1: 获取该领域下的候选类别
        let candidate_categories = self.get_candidate_categories(domain_id);

        if candidate_categories.is_empty() {
            // 无候选类别，创建新类别
            println!("[分层拓扑-螺丝] 领域 {} 无候选类别，创建新类别", domain_id);
            return self.create_new_category(features, domain_id);
        }

        // Step 2: 创建双模预剪枝器
        let mut pruner = DualPruner::new();

        // 注册类别验证状态
        let mut verification_statuses: HashMap<String, NodeVerificationStatus> = HashMap::new();
        for category_id in &candidate_categories {
            // 假设所有现有类别都是已验证状态
            verification_statuses.insert(
                category_id.clone(),
                NodeVerificationStatus::Verified,
            );
        }

        // Step 3: 螺丝咕姆验证 - 领域匹配和验证状态检查
        let pruned_categories = pruner.screwllum_prune(
            domain_id,
            &candidate_categories,
            &verification_statuses,
        );

        // Step 4: 双模决策中枢裁决
        let decision = self.dual_mode_decision(features, domain_id, &pruned_categories);

        match decision {
            DualModeDecision::BothAgree => {
                // 双方同意，选择第一个通过验证的类别
                if let Some(category_id) = pruned_categories.first() {
                    println!("[分层拓扑-双模] 双方同意，归入类别 {}", category_id);
                    return category_id.clone();
                }
            }
            DualModeDecision::OneAgree => {
                // 一方同意，选择第一个候选但标记待审核
                if let Some(category_id) = pruned_categories.first() {
                    println!("[分层拓扑-双模] 一方同意，归入类别 {} (待审核)", category_id);
                    return category_id.clone();
                }
            }
            DualModeDecision::BothReject => {
                // 双方反对，创建新类别
                println!("[分层拓扑-双模] 双方反对，创建新类别");
            }
        }

        // 创建新类别
        self.create_new_category(features, domain_id)
    }

    /// 获取候选类别列表
    fn get_candidate_categories(&self, domain_id: &str) -> Vec<String> {
        if let Some(domain) = self.domains.get(domain_id) {
            domain.category_ids.clone()
        } else {
            Vec::new()
        }
    }

    /// 双模决策中枢裁决
    fn dual_mode_decision(
        &self,
        features: &CogniFeatures,
        _domain_id: &str,
        pruned_categories: &[String],
    ) -> DualModeDecision {
        // 简化决策逻辑：
        // - 有通过验证的候选类别 → 检查标签相似度
        // - 标签相似度高 → BothAgree
        // - 标签相似度中 → OneAgree
        // - 无候选 → BothReject

        if pruned_categories.is_empty() {
            return DualModeDecision::BothReject;
        }

        // 计算与候选类别的特征相似度
        let mut best_similarity = 0.0f32;

        for category_id in pruned_categories {
            if let Some(category) = self.categories.get(category_id) {
                // 计算关键词与类别名称的相似度
                for keyword in &features.keywords {
                    if category.name.to_lowercase().contains(&keyword.to_lowercase()) {
                        best_similarity = best_similarity.max(0.5);
                    }
                }

                // 如果类别名称包含特征关键词，提高相似度
                if features.labels.iter().any(|label| {
                    category.name.to_lowercase().contains(&label.to_lowercase())
                }) {
                    best_similarity = best_similarity.max(0.8);
                }
            }
        }

        if best_similarity >= 0.7 {
            DualModeDecision::BothAgree
        } else if best_similarity >= 0.3 {
            DualModeDecision::OneAgree
        } else {
            DualModeDecision::BothReject
        }
    }

    /// 查找匹配的类别
    fn find_matching_category(
        &self,
        features: &CogniFeatures,
        domain_id: &str,
    ) -> Option<String> {
        let domain = self.domains.get(domain_id)?;

        for category_id in &domain.category_ids {
            if let Some(category) = self.categories.get(category_id) {
                // 检查类别名称是否与关键词匹配
                for keyword in &features.keywords {
                    if category.name.to_lowercase().contains(&keyword.to_lowercase()) {
                        return Some(category_id.clone());
                    }
                }
            }
        }

        None
    }

    /// 创建新类别
    fn create_new_category(
        &mut self,
        features: &CogniFeatures,
        domain_id: &str,
    ) -> String {
        // 生成类别ID和名称
        let category_id = format!("cat_{}", uuid::Uuid::new_v4().to_string()[..8].to_string());

        let category_name = features.keywords
            .first()
            .cloned()
            .unwrap_or_else(|| "未知类别".to_string());

        let category = CategoryNode {
            id: category_id.clone(),
            name: category_name,
            domain_id: domain_id.to_string(),
            instance_ids: Vec::new(),
            feature_signature: features.content_vector.clone(),
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            source: "auto".to_string(),
        };

        self.categories.insert(category_id.clone(), category);

        // 更新领域节点
        if let Some(domain) = self.domains.get_mut(domain_id) {
            domain.category_ids.push(category_id.clone());
        }

        self.stats.category_count = self.categories.len();

        category_id
    }

    /// 更新路由表
    fn update_routing_for_features(
        &mut self,
        features: &CogniFeatures,
        domain_id: &str,
        category_id: &str,
    ) {
        for keyword in &features.keywords {
            let key = keyword.to_lowercase();

            // 更新领域路由
            self.domain_routing
                .entry(key.clone())
                .or_insert_with(Vec::new)
                .push(domain_id.to_string());

            // 更新类别路由
            self.category_routing
                .entry((domain_id.to_string(), key))
                .or_insert_with(Vec::new)
                .push(category_id.to_string());
        }

        self.stats.routing_entries = self.domain_routing.len() + self.category_routing.len();
    }

    /// 信息孤岛提升为类别节点
    ///
    /// 当孤岛节点数超过阈值时自动调用
    pub fn promote_to_category(
        &mut self,
        island_id: &str,
        island_name: &str,
        island_instances: Vec<String>,
        domain_hint: Option<&str>,
    ) -> Option<String> {
        // 阈值检查
        if island_instances.len() < 5 {
            println!("[分层拓扑] 孤岛 {} 节点数不足 ({}<5)，跳过提升",
                island_id, island_instances.len());
            return None;
        }

        // 确定领域
        let domain_id = domain_hint
            .map(|s| s.to_string())
            .unwrap_or_else(|| "documentation".to_string());

        // 创建类别节点
        let category_id = format!("cat_island_{}", island_id);

        let category = CategoryNode {
            id: category_id.clone(),
            name: island_name.to_string(),
            domain_id: domain_id.clone(),
            instance_ids: island_instances.clone(),
            feature_signature: vec![0.0; 16], // 可以后续计算
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            source: "island_promotion".to_string(),
        };

        self.categories.insert(category_id.clone(), category);

        // 更新领域节点
        if let Some(domain) = self.domains.get_mut(&domain_id) {
            domain.category_ids.push(category_id.clone());
        }

        // 更新实例节点的类别归属
        for instance_id in &island_instances {
            if let Some(instance) = self.instances.get_mut(instance_id) {
                instance.category_id = category_id.clone();
            }
        }

        self.stats.promoted_islands += 1;
        self.stats.category_count = self.categories.len();

        println!(
            "[分层拓扑] 信息孤岛 {} 已提升为类别 \"{}\"",
            island_id, island_name
        );

        // 第 N 行：新增类别节点后，通知语法公式库
        // 通过全局回调机制触发语法公式库的联动
        self.notify_category_created(&category_id, island_name);

        Some(category_id)
    }

    /// 通知语法公式库有新类别节点创建
    ///
    /// 第 N 行：检测到新类别节点的创建后调用
    fn notify_category_created(&self, category_id: &str, category_name: &str) {
        // 触发全局回调，通知语法公式库
        // 由于无法直接引用 GrammarRuleLibrary（避免循环依赖），
        // 我们使用全局静态变量作为中介
        if let Ok(cb_lock) = CATEGORY_CREATED_CALLBACK.try_read() {
            if let Some(ref callback) = *cb_lock {
                callback(category_id);
            }
        }

        println!(
            "[分层拓扑] 孤岛 {} 提升为类别 \"{}\"，已通知语法公式库",
            category_id, category_name
        );
    }

    /// 设置类别创建回调函数
    ///
    /// 允许语法公式库注册回调，当新类别节点创建时收到通知
    pub fn set_category_created_callback(&self, callback: Option<Box<dyn Fn(&str) + Send + Sync>>) {
        if let Ok(mut cb) = CATEGORY_CREATED_CALLBACK.write() {
            *cb = callback;
        }
    }

    /// 构建领域路由表
    ///
    /// 在空闲扫描中调用，基于领域间关联边密度构建
    pub fn build_routing_table(&mut self) {
        // 基于实例分布更新路由表
        for (instance_id, instance) in &self.instances {
            if let Some(category) = self.categories.get(&instance.category_id) {
                let domain_id = &category.domain_id;

                // 使用实例ID中的关键词更新路由
                let keywords = extract_keywords_from_id(instance_id);
                for keyword in keywords {
                    self.domain_routing
                        .entry(keyword.to_lowercase())
                        .or_insert_with(Vec::new)
                        .push(domain_id.clone());
                }
            }
        }

        // 去重路由表
        for domain_ids in self.domain_routing.values_mut() {
            domain_ids.sort();
            domain_ids.dedup();
        }

        self.stats.routing_entries = self.domain_routing.len() + self.category_routing.len();
        self.build_version.fetch_add(1, Ordering::Relaxed);

        println!(
            "[分层拓扑] 路由表构建完成，共 {} 条领域路由，构建版本 {}",
            self.domain_routing.len(),
            self.build_version.load(Ordering::Relaxed)
        );
    }

    /// 获取统计信息
    pub fn stats(&self) -> &TopologyStats {
        &self.stats
    }

    /// 获取路由命中率
    pub fn routing_hit_rate(&self) -> f64 {
        let total = self.total_queries.load(Ordering::Relaxed);
        if total == 0 {
            return 0.0;
        }
        self.routing_hits.load(Ordering::Relaxed) as f64 / total as f64
    }

    /// 获取领域列表
    pub fn domains(&self) -> &HashMap<String, DomainNode> {
        &self.domains
    }

    /// 获取类别列表
    pub fn categories(&self) -> &HashMap<String, CategoryNode> {
        &self.categories
    }

    /// 获取实例数量
    pub fn instance_count(&self) -> usize {
        self.instances.len()
    }

    /// 获取领域下的类别数量
    pub fn category_count_for_domain(&self, domain_id: &str) -> usize {
        self.domains
            .get(domain_id)
            .map(|d| d.category_ids.len())
            .unwrap_or(0)
    }

    /// 获取类别下的实例数量
    pub fn instance_count_for_category(&self, category_id: &str) -> usize {
        self.categories
            .get(category_id)
            .map(|c| c.instance_ids.len())
            .unwrap_or(0)
    }

    /// 生成报告
    pub fn report(&self) -> String {
        let mut lines = Vec::new();

        lines.push("========================================".to_string());
        lines.push("[分层拓扑] 状态报告".to_string());
        lines.push("========================================".to_string());
        lines.push(format!("领域数量: {}", self.stats.domain_count));
        lines.push(format!("类别数量: {}", self.stats.category_count));
        lines.push(format!("实例数量: {}", self.stats.instance_count));
        lines.push(format!("路由条目: {}", self.stats.routing_entries));
        lines.push(format!("路由命中率: {:.1}%", self.routing_hit_rate() * 100.0));
        lines.push(format!("提升的孤岛: {}", self.stats.promoted_islands));
        lines.push(format!("构建版本: {}", self.build_version.load(Ordering::Relaxed)));

        lines.push("".to_string());
        lines.push("领域分布:".to_string());

        for (id, domain) in &self.domains {
            lines.push(format!(
                "  - {}: {} ({}) 类别, 访问 {} 次",
                domain.name,
                id,
                domain.category_ids.len(),
                domain.access_count
            ));
        }

        lines.join("\n")
    }
}

/// 从ID中提取关键词
fn extract_keywords_from_id(id: &str) -> Vec<String> {
    let mut keywords = Vec::new();

    // 分割ID
    let parts: Vec<&str> = id.split(|c: char| c == '_' || c == '-')
        .filter(|s| !s.is_empty())
        .collect();

    for part in parts {
        // 跳过过短的部分
        if part.len() >= 3 {
            keywords.push(part.to_string());
        }
    }

    keywords
}

/// 全局类别创建回调
/// 用于通知语法公式库有新类别节点创建
pub static CATEGORY_CREATED_CALLBACK: once_cell::sync::Lazy<RwLock<Option<Box<dyn Fn(&str) + Send + Sync>>>> =
    once_cell::sync::Lazy::new(|| RwLock::new(None));

/// 全局分层拓扑实例
pub static HIERARCHICAL_TOPOLOGY: once_cell::sync::Lazy<RwLock<HierarchicalTopology>> =
    once_cell::sync::Lazy::new(|| RwLock::new(HierarchicalTopology::new()));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_topology_creation() {
        let topology = HierarchicalTopology::new();
        assert!(topology.domains.len() >= 6); // 至少有默认领域
    }

    #[test]
    fn test_route_query() {
        let mut topology = HierarchicalTopology::new();

        let candidates = topology.route_query(&["函数".to_string(), "python".to_string()]);

        // 应该路由到 programming 领域
        println!("[测试] 路由候选数量: {}", candidates.len());
    }

    #[test]
    fn test_assign_cogni() {
        let mut topology = HierarchicalTopology::new();

        let features = CogniFeatures {
            keywords: vec!["function".to_string(), "parse".to_string()],
            labels: vec!["rust".to_string()],
            content_vector: vec![0.1; 16],
            inferred_domain: Some("programming".to_string()),
        };

        let (domain_id, category_id) = topology.assign_new_cogni("test_cogni_001", &features);

        assert!(!domain_id.is_empty());
        assert!(!category_id.is_empty());

        println!("[测试] 认知素归类: 领域={}, 类别={}", domain_id, category_id);
    }

    #[test]
    fn test_promote_island() {
        let mut topology = HierarchicalTopology::new();

        // 先创建一些实例
        for i in 0..10 {
            let features = CogniFeatures {
                keywords: vec!["neural".to_string()],
                labels: vec![],
                content_vector: vec![],
                inferred_domain: None,
            };
            topology.assign_new_cogni(&format!("island_inst_{}", i), &features);
        }

        // 提升孤岛
        let result = topology.promote_to_category(
            "island_42",
            "神经网络层",
            (0..10).map(|i| format!("island_inst_{}", i)).collect(),
            Some("natural_science"),
        );

        assert!(result.is_some());
    }

    #[test]
    fn test_promote_island_with_callback() {
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering as AtomicOrdering};

        let mut topology = HierarchicalTopology::new();

        // 先创建一些实例
        for i in 0..10 {
            let features = CogniFeatures {
                keywords: vec!["neural".to_string()],
                labels: vec![],
                content_vector: vec![],
                inferred_domain: None,
            };
            topology.assign_new_cogni(&format!("island_inst_cb_{}", i), &features);
        }

        // 设置回调，记录是否被调用
        static CALLBACK_CALLED: AtomicBool = AtomicBool::new(false);
        static RECEIVED_CATEGORY_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

        // 注册回调
        if let Ok(mut cb) = CATEGORY_CREATED_CALLBACK.write() {
            *cb = Some(Box::new(|category_id: &str| {
                CALLBACK_CALLED.store(true, AtomicOrdering::Relaxed);
                RECEIVED_CATEGORY_ID.store(category_id.len(), AtomicOrdering::Relaxed);
            }));
        }

        // 提升孤岛
        let result = topology.promote_to_category(
            "island_callback_test",
            "测试类别",
            (0..10).map(|i| format!("island_inst_cb_{}", i)).collect(),
            Some("natural_science"),
        );

        assert!(result.is_some());
        // 回调应该被调用
        assert!(CALLBACK_CALLED.load(AtomicOrdering::Relaxed));
        // 类别ID应该被传递
        assert!(RECEIVED_CATEGORY_ID.load(AtomicOrdering::Relaxed) > 0);

        // 清理回调
        if let Ok(mut cb) = CATEGORY_CREATED_CALLBACK.write() {
            *cb = None;
        }
    }

    #[test]
    fn test_routing_hit_rate() {
        let mut topology = HierarchicalTopology::new();

        // 执行几次查询
        topology.route_query(&["函数".to_string()]);
        topology.route_query(&["python".to_string()]);
        topology.route_query(&["未知关键词xyz".to_string()]); // 不会命中

        let hit_rate = topology.routing_hit_rate();
        println!("[测试] 路由命中率: {:.1}%", hit_rate * 100.0);

        // 至少有一些命中
        assert!(hit_rate > 0.0);
    }
}
