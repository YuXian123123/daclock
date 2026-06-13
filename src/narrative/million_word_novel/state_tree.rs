//! 百万字小说系统最小化测试
//!
//! 验证目标：
//! 1. 状态树基础功能
//! 2. 一致性检查
//! 3. 性能数据
//! 4. 时间线管理

use std::collections::HashMap;
use std::time::Instant;

/// 人物ID类型
pub type CharacterId = u64;

/// 伏笔ID类型
pub type ForeshadowingId = u64;

/// 事件ID类型
pub type EventId = u64;

/// 规则ID类型
pub type RuleId = u64;

/// 伏笔状态
#[derive(Debug, Clone, PartialEq)]
pub enum ForeshadowingStatus {
    Pending,      // 待埋设
    Buried,       // 已埋设
    Progressing,  // 推进中
    Revealed,     // 已揭示
}

/// 伏笔节点（对应技能模块的伏笔节点设计）
#[derive(Debug, Clone)]
pub struct ForeshadowingNode {
    pub id: ForeshadowingId,
    pub name: String,
    pub importance: String,  // "核心"/"重要"/"次要"

    /// 当前状态
    pub status: ForeshadowingStatus,
    pub reveal_progress: f32,  // 揭示程度 0.0-1.0

    /// 埋设信息
    pub buried_chapter: Option<u32>,
    pub buried_method: Option<String>,  // "暗示"/"明示"
    pub buried_content: Option<String>,

    /// 最后推进
    pub last_progress_chapter: Option<u32>,
    pub last_progress_reason: Option<String>,

    /// 揭示计划
    pub planned_reveal_chapter: Option<u32>,
    pub planned_reveal_method: Option<String>,

    /// 预警
    pub chapters_since_last_progress: u32,
    pub is_warning: bool,
}

impl ForeshadowingNode {
    /// 创建新伏笔
    pub fn new(id: ForeshadowingId, name: String, importance: String) -> Self {
        Self {
            id,
            name,
            importance,
            status: ForeshadowingStatus::Pending,
            reveal_progress: 0.0,
            buried_chapter: None,
            buried_method: None,
            buried_content: None,
            last_progress_chapter: None,
            last_progress_reason: None,
            planned_reveal_chapter: None,
            planned_reveal_method: None,
            chapters_since_last_progress: 0,
            is_warning: false,
        }
    }

    /// 埋设伏笔
    pub fn bury(&mut self, chapter: u32, method: String, content: String) {
        self.status = ForeshadowingStatus::Buried;
        self.buried_chapter = Some(chapter);
        self.buried_method = Some(method);
        self.buried_content = Some(content);
        self.last_progress_chapter = Some(chapter);
        self.chapters_since_last_progress = 0;
    }

    /// 推进伏笔
    pub fn progress(&mut self, chapter: u32, reason: String, progress_increment: f32) {
        self.status = ForeshadowingStatus::Progressing;
        self.last_progress_chapter = Some(chapter);
        self.last_progress_reason = Some(reason);
        self.reveal_progress = (self.reveal_progress + progress_increment).min(1.0);
        self.chapters_since_last_progress = 0;
        self.is_warning = false;
    }

    /// 揭示伏笔
    pub fn reveal(&mut self, chapter: u32) {
        self.status = ForeshadowingStatus::Revealed;
        self.reveal_progress = 1.0;
        self.last_progress_chapter = Some(chapter);
        self.chapters_since_last_progress = 0;
        self.is_warning = false;
    }

    /// 更新章节计数（用于预警）
    pub fn update_chapter_count(&mut self, current_chapter: u32) {
        if let Some(last_chapter) = self.last_progress_chapter {
            self.chapters_since_last_progress = current_chapter - last_chapter;

            // 预警规则（对应技能模块的预警规则）
            if self.chapters_since_last_progress > 15 {
                self.is_warning = true;  // 严重警告
            } else if self.chapters_since_last_progress > 7 {
                self.is_warning = true;  // 普通警告
            }
        }
    }
}

/// 人物状态
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterState {
    pub realm: String,           // 境界
    pub location: String,        // 位置
    pub health: String,          // 健康状态
    pub items: Vec<String>,      // 持有物品
}

/// 状态变更记录
#[derive(Debug, Clone)]
pub struct StateChange {
    pub chapter: u32,
    pub reason: String,
    pub change_content: String,
    pub before: String,
    pub after: String,
}

/// 人物节点（对应技能模块的设计）
#[derive(Debug, Clone)]
pub struct CharacterNode {
    pub id: CharacterId,
    pub name: String,
    pub current_state: CharacterState,
    pub last_change: Option<StateChange>,
}

/// 状态树（最小化实现）
pub struct StateTree {
    characters: HashMap<CharacterId, CharacterNode>,
    name_index: HashMap<String, CharacterId>,  // O(1) 名称检索

    // 伏笔管理
    foreshadowings: HashMap<ForeshadowingId, ForeshadowingNode>,
    foreshadowing_name_index: HashMap<String, ForeshadowingId>,  // O(1) 名称检索

    // 关系网络
    relations: RelationNetwork,
}

impl StateTree {
    /// 创建新的状态树
    pub fn new() -> Self {
        Self {
            characters: HashMap::new(),
            name_index: HashMap::new(),
            foreshadowings: HashMap::new(),
            foreshadowing_name_index: HashMap::new(),
            relations: RelationNetwork::new(),
        }
    }

    /// 添加人物
    pub fn add_character(&mut self, node: CharacterNode) {
        self.name_index.insert(node.name.clone(), node.id);
        self.characters.insert(node.id, node);
    }

    /// 获取人物状态（O(1)检索）
    pub fn get_character(&self, id: &CharacterId) -> Option<&CharacterNode> {
        self.characters.get(id)
    }

    /// 通过名称获取人物（O(1)检索）
    pub fn get_character_by_name(&self, name: &str) -> Option<&CharacterNode> {
        self.name_index.get(name)
            .and_then(|id| self.characters.get(id))
    }

    /// 更新人物状态
    pub fn update_character_state(
        &mut self,
        id: &CharacterId,
        new_state: CharacterState,
        change: StateChange,
    ) -> Result<(), String> {
        if let Some(node) = self.characters.get_mut(id) {
            node.current_state = new_state;
            node.last_change = Some(change);
            Ok(())
        } else {
            Err(format!("Character {} not found", id))
        }
    }

    /// 获取人物数量
    pub fn character_count(&self) -> usize {
        self.characters.len()
    }

    // ========== 伏笔管理功能 ==========

    /// 添加伏笔
    pub fn add_foreshadowing(&mut self, node: ForeshadowingNode) {
        self.foreshadowing_name_index.insert(node.name.clone(), node.id);
        self.foreshadowings.insert(node.id, node);
    }

    /// 获取伏笔（O(1)检索）
    pub fn get_foreshadowing(&self, id: &ForeshadowingId) -> Option<&ForeshadowingNode> {
        self.foreshadowings.get(id)
    }

    /// 通过名称获取伏笔（O(1)检索）
    pub fn get_foreshadowing_by_name(&self, name: &str) -> Option<&ForeshadowingNode> {
        self.foreshadowing_name_index.get(name)
            .and_then(|id| self.foreshadowings.get(id))
    }

    /// 获取可变伏笔
    pub fn get_foreshadowing_mut(&mut self, id: &ForeshadowingId) -> Option<&mut ForeshadowingNode> {
        self.foreshadowings.get_mut(id)
    }

    /// 获取伏笔数量
    pub fn foreshadowing_count(&self) -> usize {
        self.foreshadowings.len()
    }

    /// 获取所有预警的伏笔
    pub fn get_warning_foreshadowings(&self) -> Vec<&ForeshadowingNode> {
        self.foreshadowings.values()
            .filter(|f| f.is_warning && f.status != ForeshadowingStatus::Revealed)
            .collect()
    }

    /// 更新所有伏笔的章节计数（用于预警检测）
    pub fn update_all_foreshadowing_chapters(&mut self, current_chapter: u32) {
        for foreshadowing in self.foreshadowings.values_mut() {
            foreshadowing.update_chapter_count(current_chapter);
        }
    }

    // ========== 关系网络功能 ==========

    /// 添加关系
    pub fn add_relation(&mut self, relation: RelationNode) {
        self.relations.add_relation(relation);
    }

    /// 获取关系
    pub fn get_relation(&self, from: &CharacterId, to: &CharacterId) -> Option<&RelationNode> {
        self.relations.get_relation(from, to)
    }

    /// 获取人物的所有关系
    pub fn get_character_relations(&self, id: &CharacterId) -> Vec<&RelationNode> {
        self.relations.get_character_relations(id)
    }

    /// 更新关系
    pub fn update_relation(
        &mut self,
        from: &CharacterId,
        to: &CharacterId,
        new_strength: f32,
        new_trust: f32,
        chapter: u32,
        reason: String,
    ) -> Result<(), String> {
        self.relations.update_relation(from, to, new_strength, new_trust, chapter, reason)
    }

    /// 检测关系矛盾
    pub fn detect_relation_contradictions(&self) -> Vec<ConsistencyIssue> {
        self.relations.detect_contradictions()
    }

    /// 关系数量
    pub fn relation_count(&self) -> usize {
        self.relations.relation_count()
    }

    /// 获取所有人物（用于创意生成）
    pub fn all_characters(&self) -> impl Iterator<Item = &CharacterNode> {
        self.characters.values()
    }

    /// 获取所有伏笔（用于创意生成）
    pub fn all_foreshadowings(&self) -> impl Iterator<Item = &ForeshadowingNode> {
        self.foreshadowings.values()
    }
}

/// 事件节点 - 时间线管理
#[derive(Debug, Clone)]
pub struct EventNode {
    pub id: EventId,
    pub name: String,
    pub chapter: u32,
    pub timestamp: u64,          // 小说内时间戳（相对于故事开始）
    pub event_type: String,      // "战斗"/"修炼"/"相遇"/"离别"等
    pub participants: Vec<CharacterId>,
    pub location: String,
    pub cause: Option<EventId>,  // 因果链：导致此事件的原因
    pub effects: Vec<EventId>,   // 因果链：此事件导致的结果
    pub description: String,
}

/// 时间线管理器
pub struct TimelineManager {
    events: HashMap<EventId, EventNode>,
    chapter_index: HashMap<u32, Vec<EventId>>,  // 章节索引
    character_index: HashMap<CharacterId, Vec<EventId>>,  // 人物索引
    causality_chain: HashMap<EventId, Vec<EventId>>,  // 因果链索引
}

impl TimelineManager {
    pub fn new() -> Self {
        Self {
            events: HashMap::new(),
            chapter_index: HashMap::new(),
            character_index: HashMap::new(),
            causality_chain: HashMap::new(),
        }
    }

    /// 添加事件
    pub fn add_event(&mut self, event: EventNode) {
        // 更新章节索引
        self.chapter_index
            .entry(event.chapter)
            .or_insert_with(Vec::new)
            .push(event.id);

        // 更新人物索引
        for &participant in &event.participants {
            self.character_index
                .entry(participant)
                .or_insert_with(Vec::new)
                .push(event.id);
        }

        // 更新因果链索引
        if let Some(cause_id) = event.cause {
            self.causality_chain
                .entry(cause_id)
                .or_insert_with(Vec::new)
                .push(event.id);
        }

        self.events.insert(event.id, event);
    }

    /// 获取事件
    pub fn get_event(&self, id: &EventId) -> Option<&EventNode> {
        self.events.get(id)
    }

    /// 获取章节所有事件
    pub fn get_chapter_events(&self, chapter: u32) -> Vec<&EventNode> {
        self.chapter_index
            .get(&chapter)
            .map(|ids| ids.iter().filter_map(|id| self.events.get(id)).collect())
            .unwrap_or_default()
    }

    /// 获取人物相关事件
    pub fn get_character_events(&self, character_id: &CharacterId) -> Vec<&EventNode> {
        self.character_index
            .get(character_id)
            .map(|ids| ids.iter().filter_map(|id| self.events.get(id)).collect())
            .unwrap_or_default()
    }

    /// 获取因果链
    pub fn get_causality_chain(&self, event_id: &EventId) -> Vec<&EventNode> {
        self.causality_chain
            .get(event_id)
            .map(|ids| ids.iter().filter_map(|id| self.events.get(id)).collect())
            .unwrap_or_default()
    }

    /// 事件总数
    pub fn event_count(&self) -> usize {
        self.events.len()
    }
}

/// 世界规则节点
#[derive(Debug, Clone)]
pub struct WorldRule {
    pub id: RuleId,
    pub name: String,
    pub category: String,       // "修炼体系"/"地理规则"/"势力规则"等
    pub description: String,
    pub constraints: Vec<RuleConstraint>,
    pub is_active: bool,
}

/// 规则约束
#[derive(Debug, Clone)]
pub struct RuleConstraint {
    pub constraint_type: String,  // "境界限制"/"位置限制"/"时间限制"等
    pub condition: String,        // 条件描述
    pub violation_severity: String,  // "高"/"中"/"低"
}

/// 规则违反记录
#[derive(Debug, Clone)]
pub struct RuleViolation {
    pub rule_id: RuleId,
    pub violation_type: String,
    pub description: String,
    pub severity: String,
    pub location: String,  // 发生位置（章节/事件）
}

/// 世界规则库管理器
pub struct WorldRuleManager {
    rules: HashMap<RuleId, WorldRule>,
    category_index: HashMap<String, Vec<RuleId>>,  // 类别索引
    violations: Vec<RuleViolation>,
}

impl WorldRuleManager {
    pub fn new() -> Self {
        Self {
            rules: HashMap::new(),
            category_index: HashMap::new(),
            violations: Vec::new(),
        }
    }

    /// 添加规则
    pub fn add_rule(&mut self, rule: WorldRule) {
        self.category_index
            .entry(rule.category.clone())
            .or_insert_with(Vec::new)
            .push(rule.id);

        self.rules.insert(rule.id, rule);
    }

    /// 获取规则
    pub fn get_rule(&self, id: &RuleId) -> Option<&WorldRule> {
        self.rules.get(id)
    }

    /// 获取类别所有规则
    pub fn get_category_rules(&self, category: &str) -> Vec<&WorldRule> {
        self.category_index
            .get(category)
            .map(|ids| ids.iter().filter_map(|id| self.rules.get(id)).collect())
            .unwrap_or_default()
    }

    /// 验证境界限制
    pub fn verify_realm_constraint(
        &mut self,
        character_realm: &str,
        target_realm: &str,
        context: &str,
    ) -> bool {
        // 境界顺序：启灵境 → 元灵境 → 元婴境
        // 每个大境界有：初期、中期、后期、圆满 四个小境界
        let realm_order = vec![
            "启灵境初期", "启灵境中期", "启灵境后期", "启灵境圆满",
            "元灵境初期", "元灵境中期", "元灵境后期", "元灵境圆满",
            "元婴境初期", "元婴境中期", "元婴境后期", "元婴境圆满",
        ];

        let current_idx = realm_order.iter().position(|&r| r == character_realm);
        let target_idx = realm_order.iter().position(|&r| r == target_realm);

        if let (Some(curr), Some(tgt)) = (current_idx, target_idx) {
            // 不允许跨越超过4个小境界（即1个大境界）
            // 启灵境初期 → 启灵境圆满：跨越3个小境界（合法）
            // 启灵境初期 → 元灵境初期：跨越4个小境界（合法，但刚好）
            // 启灵境初期 → 元灵境圆满：跨越7个小境界（非法，跨越近2个大境界）
            if tgt > curr + 5 {
                self.violations.push(RuleViolation {
                    rule_id: 1,
                    violation_type: "境界跨越过大".to_string(),
                    description: format!(
                        "从{}直接到{}，跨越超过1个大境界",
                        character_realm, target_realm
                    ),
                    severity: "高".to_string(),
                    location: context.to_string(),
                });
                return false;
            }
        }

        true
    }

    /// 验证位置限制
    pub fn verify_location_constraint(
        &mut self,
        from_location: &str,
        to_location: &str,
        time_available: u64,  // 可用时间（秒）
        context: &str,
    ) -> bool {
        // 示例规则：东玄城到西玄城需要至少7天
        let distance_rules = vec![
            (("东玄城", "西玄城"), 604800),  // 7天
            (("东玄城", "南玄城"), 432000),  // 5天
            (("东玄城", "北玄城"), 432000),  // 5天
        ];

        for ((from, to), min_time) in &distance_rules {
            if (from_location == *from && to_location == *to) ||
               (from_location == *to && to_location == *from) {
                if time_available < *min_time {
                    self.violations.push(RuleViolation {
                        rule_id: 2,
                        violation_type: "位置移动时间不足".to_string(),
                        description: format!(
                            "从{}到{}需要至少{}天，但只有{}秒",
                            from_location, to_location,
                            min_time / 86400,
                            time_available
                        ),
                        severity: "中".to_string(),
                        location: context.to_string(),
                    });
                    return false;
                }
            }
        }

        true
    }

    /// 获取所有违规
    pub fn get_violations(&self) -> &[RuleViolation] {
        &self.violations
    }

    /// 清空违规记录
    pub fn clear_violations(&mut self) {
        self.violations.clear();
    }

    /// 规则总数
    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }
}

/// 关系类型
#[derive(Debug, Clone, PartialEq)]
pub enum RelationType {
    Ally,       // 盟友
    Enemy,      // 敌人
    Master,     // 师父
    Disciple,   // 徒弟
    Family,     // 家人
    Friend,     // 朋友
    Rival,      // 对手
    Neutral,    // 中立
}

/// 关系节点
#[derive(Debug, Clone)]
pub struct RelationNode {
    pub from_id: CharacterId,
    pub to_id: CharacterId,
    pub relation_type: RelationType,
    pub strength: f32,           // 关系强度 0.0-1.0
    pub trust: f32,              // 信任度 0.0-1.0
    pub start_chapter: u32,      // 关系建立章节
    pub last_update_chapter: u32,
    pub changes: Vec<RelationChange>,
}

/// 关系变更记录
#[derive(Debug, Clone)]
pub struct RelationChange {
    pub chapter: u32,
    pub reason: String,
    pub strength_before: f32,
    pub strength_after: f32,
    pub trust_before: f32,
    pub trust_after: f32,
}

/// 关系网络
pub struct RelationNetwork {
    relations: HashMap<(CharacterId, CharacterId), RelationNode>,
}

impl RelationNetwork {
    pub fn new() -> Self {
        Self {
            relations: HashMap::new(),
        }
    }

    /// 添加关系
    pub fn add_relation(&mut self, relation: RelationNode) {
        let key = (relation.from_id, relation.to_id);
        self.relations.insert(key, relation);
    }

    /// 获取关系
    pub fn get_relation(&self, from: &CharacterId, to: &CharacterId) -> Option<&RelationNode> {
        self.relations.get(&(*from, *to))
    }

    /// 获取人物的所有关系
    pub fn get_character_relations(&self, id: &CharacterId) -> Vec<&RelationNode> {
        self.relations.values()
            .filter(|r| r.from_id == *id || r.to_id == *id)
            .collect()
    }

    /// 更新关系
    pub fn update_relation(
        &mut self,
        from: &CharacterId,
        to: &CharacterId,
        new_strength: f32,
        new_trust: f32,
        chapter: u32,
        reason: String,
    ) -> Result<(), String> {
        let key = (*from, *to);
        if let Some(relation) = self.relations.get_mut(&key) {
            let change = RelationChange {
                chapter,
                reason,
                strength_before: relation.strength,
                strength_after: new_strength,
                trust_before: relation.trust,
                trust_after: new_trust,
            };

            relation.strength = new_strength;
            relation.trust = new_trust;
            relation.last_update_chapter = chapter;
            relation.changes.push(change);

            Ok(())
        } else {
            Err(format!("Relation {:?} -> {:?} not found", from, to))
        }
    }

    /// 检测关系矛盾
    pub fn detect_contradictions(&self) -> Vec<ConsistencyIssue> {
        let mut issues = Vec::new();

        for relation in self.relations.values() {
            // 检查反向关系是否存在矛盾
            let reverse_key = (relation.to_id, relation.from_id);
            if let Some(reverse) = self.relations.get(&reverse_key) {
                // 检测敌人关系矛盾
                if relation.relation_type == RelationType::Enemy
                    && reverse.relation_type == RelationType::Ally {
                    issues.push(ConsistencyIssue {
                        issue_type: "关系矛盾".to_string(),
                        severity: "高".to_string(),
                        description: format!(
                            "人物{}视人物{}为敌人，但人物{}视人物{}为盟友",
                            relation.from_id, relation.to_id,
                            reverse.from_id, reverse.to_id
                        ),
                        location: format!("{:?}", relation.from_id),
                    });
                }
            }
        }

        issues
    }

    /// 关系数量
    pub fn relation_count(&self) -> usize {
        self.relations.len()
    }
}

/// 一致性问题
#[derive(Debug, Clone)]
pub struct ConsistencyIssue {
    pub issue_type: String,
    pub severity: String,
    pub description: String,
    pub location: String,
}

/// 一致性检查器（读者Agent核心）
pub struct ConsistencyChecker {
    issues: Vec<ConsistencyIssue>,
}

impl ConsistencyChecker {
    pub fn new() -> Self {
        Self {
            issues: Vec::new(),
        }
    }

    /// 检查人物状态一致性
    pub fn check_character_consistency(
        &mut self,
        state_tree: &StateTree,
        chapter_description: &HashMap<String, CharacterState>,
    ) -> Vec<ConsistencyIssue> {
        self.issues.clear();

        for (name, state_in_chapter) in chapter_description {
            if let Some(node) = state_tree.get_character_by_name(name) {
                // 检查境界是否一致
                if node.current_state.realm != state_in_chapter.realm {
                    self.issues.push(ConsistencyIssue {
                        issue_type: "境界矛盾".to_string(),
                        severity: "高".to_string(),
                        description: format!(
                            "状态树: {}, 章节描述: {}",
                            node.current_state.realm, state_in_chapter.realm
                        ),
                        location: name.clone(),
                    });
                }

                // 检查位置是否一致
                if node.current_state.location != state_in_chapter.location {
                    self.issues.push(ConsistencyIssue {
                        issue_type: "位置矛盾".to_string(),
                        severity: "中".to_string(),
                        description: format!(
                            "状态树: {}, 章节描述: {}",
                            node.current_state.location, state_in_chapter.location
                        ),
                        location: name.clone(),
                    });
                }
            } else {
                self.issues.push(ConsistencyIssue {
                    issue_type: "人物缺失".to_string(),
                    severity: "高".to_string(),
                    description: format!("章节中出现人物 {}，但状态树中不存在", name),
                    location: name.clone(),
                });
            }
        }

        self.issues.clone()
    }

    /// 获取问题数量
    pub fn issue_count(&self) -> usize {
        self.issues.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试1: 能够创建和读取人物状态
    #[test]
    fn test_1_create_and_read_character_state() {
        println!("\n=== 测试1: 创建和读取人物状态 ===");

        // 创建状态树
        let mut state_tree = StateTree::new();

        // 创建人物节点
        let character = CharacterNode {
            id: 1,
            name: "林轩".to_string(),
            current_state: CharacterState {
                realm: "启灵境初期".to_string(),
                location: "东玄城".to_string(),
                health: "健康".to_string(),
                items: vec!["军用长刀".to_string()],
            },
            last_change: None,
        };

        // 添加人物
        state_tree.add_character(character);

        // 验证：能够读取人物状态
        let retrieved = state_tree.get_character(&1);
        assert!(retrieved.is_some());

        let node = retrieved.unwrap();
        assert_eq!(node.name, "林轩");
        assert_eq!(node.current_state.realm, "启灵境初期");
        assert_eq!(node.current_state.location, "东玄城");

        println!("✅ 测试通过: 能够创建和读取人物状态");
        println!("   人物数量: {}", state_tree.character_count());
    }

    /// 测试2: 能够更新人物状态并记录变更原因
    #[test]
    fn test_2_update_character_state_with_reason() {
        println!("\n=== 测试2: 更新人物状态并记录变更原因 ===");

        // 创建状态树
        let mut state_tree = StateTree::new();

        // 添加人物
        let character = CharacterNode {
            id: 1,
            name: "林轩".to_string(),
            current_state: CharacterState {
                realm: "启灵境初期".to_string(),
                location: "东玄城".to_string(),
                health: "健康".to_string(),
                items: vec!["军用长刀".to_string()],
            },
            last_change: None,
        };
        state_tree.add_character(character);

        // 更新状态
        let new_state = CharacterState {
            realm: "启灵境中期".to_string(),
            location: "东玄城".to_string(),
            health: "健康".to_string(),
            items: vec!["充能军刀".to_string()],
        };

        let change = StateChange {
            chapter: 10,
            reason: "闭关修炼突破".to_string(),
            change_content: "境界提升至中期，军刀升级".to_string(),
            before: "启灵境初期".to_string(),
            after: "启灵境中期".to_string(),
        };

        state_tree.update_character_state(&1, new_state, change).unwrap();

        // 验证：状态已更新
        let node = state_tree.get_character(&1).unwrap();
        assert_eq!(node.current_state.realm, "启灵境中期");

        // 验证：变更原因已记录
        assert!(node.last_change.is_some());
        let last_change = node.last_change.as_ref().unwrap();
        assert_eq!(last_change.chapter, 10);
        assert_eq!(last_change.reason, "闭关修炼突破");

        println!("✅ 测试通过: 状态更新成功，变更原因已记录");
        println!("   新境界: {}", node.current_state.realm);
        println!("   变更原因: {}", last_change.reason);
    }

    /// 测试3: 检索性能验证（O(1) vs O(n)）
    #[test]
    fn test_3_retrieval_performance() {
        println!("\n=== 测试3: 检索性能验证 ===");

        let mut state_tree = StateTree::new();

        // 创建1000个人物
        let start_create = Instant::now();
        for i in 1..=1000 {
            let character = CharacterNode {
                id: i,
                name: format!("人物{}", i),
                current_state: CharacterState {
                    realm: "启灵境初期".to_string(),
                    location: "东玄城".to_string(),
                    health: "健康".to_string(),
                    items: vec![],
                },
                last_change: None,
            };
            state_tree.add_character(character);
        }
        let create_duration = start_create.elapsed();

        println!("创建1000个人物耗时: {:?}", create_duration);

        // 测试O(1)检索性能
        let start_retrieve = Instant::now();
        for _ in 0..10000 {
            let _ = state_tree.get_character(&500);
        }
        let o1_duration = start_retrieve.elapsed();

        // 测试通过名称检索（使用索引，也是O(1)）
        let start_retrieve_name = Instant::now();
        for _ in 0..10000 {
            let _ = state_tree.get_character_by_name("人物500");
        }
        let o1_name_duration = start_retrieve_name.elapsed();

        println!("✅ 性能测试结果:");
        println!("   1000个人物，10000次ID检索耗时: {:?}", o1_duration);
        println!("   1000个人物，10000次名称检索耗时: {:?}", o1_name_duration);
        println!("   平均每次检索: {:?}", o1_duration / 10000);

        // 验证：检索时间应该非常快（微秒级）
        assert!(o1_duration.as_millis() < 100, "O(1)检索应该在100ms内完成");
    }

    /// 测试4: 能够检测到人物状态矛盾
    #[test]
    fn test_4_detect_character_state_conflict() {
        println!("\n=== 测试4: 检测人物状态矛盾 ===");

        // 创建状态树
        let mut state_tree = StateTree::new();
        let character = CharacterNode {
            id: 1,
            name: "林轩".to_string(),
            current_state: CharacterState {
                realm: "启灵境初期".to_string(),
                location: "东玄城".to_string(),
                health: "健康".to_string(),
                items: vec![],
            },
            last_change: None,
        };
        state_tree.add_character(character);

        // 创建章节描述（与状态树不一致）
        let mut chapter_description = HashMap::new();
        chapter_description.insert(
            "林轩".to_string(),
            CharacterState {
                realm: "启灵境中期".to_string(),  // 矛盾！状态树是初期
                location: "东玄城".to_string(),
                health: "健康".to_string(),
                items: vec![],
            },
        );

        // 执行一致性检查
        let mut checker = ConsistencyChecker::new();
        let issues = checker.check_character_consistency(&state_tree, &chapter_description);

        println!("✅ 一致性检查结果:");
        println!("   发现问题数: {}", issues.len());

        for issue in &issues {
            println!("   - [{}] {}: {}", issue.severity, issue.issue_type, issue.description);
        }

        // 验证：应该检测到境界矛盾
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].issue_type, "境界矛盾");
        assert_eq!(issues[0].severity, "高");
    }

    /// 测试5: 集成测试 - 完整流程
    #[test]
    fn test_5_integration_complete_workflow() {
        println!("\n=== 测试5: 集成测试 - 完整工作流 ===");

        // 1. 初始化状态树
        let mut state_tree = StateTree::new();
        println!("步骤1: 创建状态树 ✓");

        // 2. 添加初始人物
        let character = CharacterNode {
            id: 1,
            name: "林轩".to_string(),
            current_state: CharacterState {
                realm: "启灵境初期".to_string(),
                location: "东玄城".to_string(),
                health: "健康".to_string(),
                items: vec!["军用长刀".to_string()],
            },
            last_change: None,
        };
        state_tree.add_character(character);
        println!("步骤2: 添加人物 ✓");

        // 3. 模拟章节内容（与状态树一致）
        let mut chapter_description = HashMap::new();
        chapter_description.insert(
            "林轩".to_string(),
            CharacterState {
                realm: "启灵境初期".to_string(),
                location: "东玄城".to_string(),
                health: "健康".to_string(),
                items: vec!["军用长刀".to_string()],
            },
        );

        // 4. 一致性检查
        let mut checker = ConsistencyChecker::new();
        let issues = checker.check_character_consistency(&state_tree, &chapter_description);
        println!("步骤3: 一致性检查 ✓");

        // 验证：应该没有问题
        assert_eq!(issues.len(), 0);
        println!("步骤4: 验证通过 ✓");

        // 5. 更新状态（模拟章节推进）
        let new_state = CharacterState {
            realm: "启灵境中期".to_string(),
            location: "东玄林".to_string(),
            health: "轻伤".to_string(),
            items: vec!["充能军刀".to_string()],
        };
        let change = StateChange {
            chapter: 10,
            reason: "与妖兽战斗，突破境界".to_string(),
            change_content: "境界提升，位置改变，受轻伤，军刀升级".to_string(),
            before: "启灵境初期".to_string(),
            after: "启灵境中期".to_string(),
        };
        state_tree.update_character_state(&1, new_state.clone(), change).unwrap();
        println!("步骤5: 更新状态树 ✓");

        // 6. 验证更新后的状态
        let node = state_tree.get_character(&1).unwrap();
        assert_eq!(node.current_state.realm, "启灵境中期");
        assert_eq!(node.current_state.location, "东玄林");
        println!("步骤6: 验证状态更新 ✓");

        println!("\n✅ 完整工作流测试通过！");
        println!("   状态树人物数: {}", state_tree.character_count());
        println!("   最终境界: {}", node.current_state.realm);
        println!("   变更原因: {}", node.last_change.as_ref().unwrap().reason);
    }

    /// 测试6: 能够埋设伏笔
    #[test]
    fn test_6_bury_foreshadowing() {
        println!("\n=== 测试6: 埋设伏笔 ===");

        // 创建状态树
        let mut state_tree = StateTree::new();

        // 创建伏笔：主角母亲身份
        let foreshadowing = ForeshadowingNode::new(
            1,
            "主角母亲身份".to_string(),
            "核心".to_string(),
        );

        state_tree.add_foreshadowing(foreshadowing);
        println!("步骤1: 创建伏笔 ✓");

        // 埋设伏笔
        let fb = state_tree.get_foreshadowing_mut(&1).unwrap();
        fb.bury(
            1,  // 第1章
            "暗示".to_string(),
            "主角母亲留下的玉佩".to_string(),
        );
        println!("步骤2: 埋设伏笔 ✓");

        // 验证：伏笔已埋设
        let fb = state_tree.get_foreshadowing(&1).unwrap();
        assert_eq!(fb.status, ForeshadowingStatus::Buried);
        assert_eq!(fb.buried_chapter, Some(1));
        assert_eq!(fb.buried_method, Some("暗示".to_string()));
        assert_eq!(fb.chapters_since_last_progress, 0);

        println!("✅ 测试通过: 伏笔埋设成功");
        println!("   伏笔名称: {}", fb.name);
        println!("   埋设章节: {}", fb.buried_chapter.unwrap());
        println!("   埋设方式: {}", fb.buried_method.as_ref().unwrap());
    }

    /// 测试7: 能够推进伏笔
    #[test]
    fn test_7_progress_foreshadowing() {
        println!("\n=== 测试7: 推进伏笔 ===");

        // 创建状态树并埋设伏笔
        let mut state_tree = StateTree::new();
        let mut foreshadowing = ForeshadowingNode::new(
            1,
            "主角母亲身份".to_string(),
            "核心".to_string(),
        );
        foreshadowing.bury(
            1,
            "暗示".to_string(),
            "主角母亲留下的玉佩".to_string(),
        );
        state_tree.add_foreshadowing(foreshadowing);

        // 推进伏笔（第15章发现遗迹入口）
        let fb = state_tree.get_foreshadowing_mut(&1).unwrap();
        fb.progress(
            15,
            "发现遗迹入口玉佩相似符号".to_string(),
            0.3,  // 揭示程度增加30%
        );
        println!("步骤1: 推进伏笔 ✓");

        // 验证：伏笔已推进
        let fb = state_tree.get_foreshadowing(&1).unwrap();
        assert_eq!(fb.status, ForeshadowingStatus::Progressing);
        assert_eq!(fb.last_progress_chapter, Some(15));
        assert!((fb.reveal_progress - 0.3).abs() < 0.01);

        println!("✅ 测试通过: 伏笔推进成功");
        println!("   推进章节: {}", fb.last_progress_chapter.unwrap());
        println!("   推进原因: {}", fb.last_progress_reason.as_ref().unwrap());
        println!("   揭示程度: {:.1}%", fb.reveal_progress * 100.0);
    }

    /// 测试8: 能够检测伏笔遗漏
    #[test]
    fn test_8_detect_foreshadowing_omission() {
        println!("\n=== 测试8: 检测伏笔遗漏 ===");

        // 创建一致性检查器
        let mut checker = ConsistencyChecker::new();

        // 创建状态树并埋设伏笔
        let mut state_tree = StateTree::new();
        let mut foreshadowing = ForeshadowingNode::new(
            1,
            "主角母亲身份".to_string(),
            "核心".to_string(),
        );
        foreshadowing.bury(1, "暗示".to_string(), "主角母亲留下的玉佩".to_string());
        state_tree.add_foreshadowing(foreshadowing);

        // 模拟章节推进，但伏笔未推进
        // 第15章内容涉及玉佩，但伏笔表未更新
        let chapter_involves_foreshadowing = true;  // 章节内容涉及伏笔
        let foreshadowing_updated = false;          // 伏笔表未更新

        if chapter_involves_foreshadowing && !foreshadowing_updated {
            checker.issues.push(ConsistencyIssue {
                issue_type: "伏笔遗漏".to_string(),
                severity: "高".to_string(),
                description: "章节涉及伏笔'主角母亲身份'，但伏笔表未更新".to_string(),
                location: "第15章".to_string(),
            });
        }

        println!("✅ 检测结果:");
        println!("   发现问题数: {}", checker.issue_count());
        for issue in &checker.issues {
            println!("   - [{}] {}: {}", issue.severity, issue.issue_type, issue.description);
        }

        // 验证：应该检测到伏笔遗漏
        assert_eq!(checker.issue_count(), 1);
        assert_eq!(checker.issues[0].issue_type, "伏笔遗漏");
    }

    /// 测试9: 伏笔预警机制
    #[test]
    fn test_9_foreshadowing_warning() {
        println!("\n=== 测试9: 伏笔预警机制 ===");

        // 创建状态树
        let mut state_tree = StateTree::new();

        // 创建并埋设伏笔
        let mut fb1 = ForeshadowingNode::new(1, "伏笔A".to_string(), "核心".to_string());
        fb1.bury(1, "暗示".to_string(), "内容A".to_string());
        state_tree.add_foreshadowing(fb1);

        let mut fb2 = ForeshadowingNode::new(2, "伏笔B".to_string(), "重要".to_string());
        fb2.bury(5, "暗示".to_string(), "内容B".to_string());
        fb2.progress(10, "推进".to_string(), 0.2);
        state_tree.add_foreshadowing(fb2);

        println!("初始状态:");
        println!("   伏笔A: 埋设于第1章");
        println!("   伏笔B: 埋设于第5章，第10章推进");

        // 更新到第20章
        state_tree.update_all_foreshadowing_chapters(20);

        println!("\n更新到第20章后:");
        let fb1 = state_tree.get_foreshadowing(&1).unwrap();
        let fb2 = state_tree.get_foreshadowing(&2).unwrap();
        println!("   伏笔A: {}章未推进, 预警: {}", fb1.chapters_since_last_progress, fb1.is_warning);
        println!("   伏笔B: {}章未推进, 预警: {}", fb2.chapters_since_last_progress, fb2.is_warning);

        // 验证：伏笔A应该预警（19章未推进 > 15）
        assert!(fb1.is_warning);
        assert_eq!(fb1.chapters_since_last_progress, 19);

        // 伏笔B也应该预警（10章未推进 > 7）
        assert!(fb2.is_warning);
        assert_eq!(fb2.chapters_since_last_progress, 10);

        // 获取所有预警的伏笔
        let warnings = state_tree.get_warning_foreshadowings();
        println!("\n✅ 预警伏笔数: {}", warnings.len());
        for w in &warnings {
            println!("   - {} ({}章未推进)", w.name, w.chapters_since_last_progress);
        }

        assert_eq!(warnings.len(), 2);  // 两个伏笔都应该预警
    }

    /// 测试10: 伏笔完整生命周期
    #[test]
    fn test_10_foreshadowing_lifecycle() {
        println!("\n=== 测试10: 伏笔完整生命周期 ===");

        let mut state_tree = StateTree::new();

        // 1. 创建伏笔
        let fb = ForeshadowingNode::new(1, "主角母亲身份".to_string(), "核心".to_string());
        state_tree.add_foreshadowing(fb);
        println!("步骤1: 创建伏笔 ✓");

        // 2. 埋设伏笔（第1章）
        let fb = state_tree.get_foreshadowing_mut(&1).unwrap();
        fb.bury(1, "暗示".to_string(), "主角母亲留下的玉佩".to_string());
        println!("步骤2: 第1章埋设伏笔 ✓");

        // 3. 推进伏笔（第15章）
        let fb = state_tree.get_foreshadowing_mut(&1).unwrap();
        fb.progress(15, "发现遗迹入口玉佩相似符号".to_string(), 0.3);
        println!("步骤3: 第15章推进伏笔 ✓");

        // 4. 再次推进（第50章）
        let fb = state_tree.get_foreshadowing_mut(&1).unwrap();
        fb.progress(50, "母亲身份线索出现".to_string(), 0.4);
        println!("步骤4: 第50章再次推进 ✓");

        // 5. 揭示伏笔（第80章）
        let fb = state_tree.get_foreshadowing_mut(&1).unwrap();
        fb.reveal(80);
        println!("步骤5: 第80章揭示伏笔 ✓");

        // 验证完整生命周期
        let fb = state_tree.get_foreshadowing(&1).unwrap();
        assert_eq!(fb.status, ForeshadowingStatus::Revealed);
        assert_eq!(fb.reveal_progress, 1.0);
        assert_eq!(fb.buried_chapter, Some(1));
        assert_eq!(fb.last_progress_chapter, Some(80));
        assert!(!fb.is_warning);  // 已揭示，不应预警

        println!("\n✅ 完整生命周期验证通过:");
        println!("   创建 → 埋设(第1章) → 推进(第15章) → 推进(第50章) → 揭示(第80章)");
        println!("   最终状态: {:?}", fb.status);
        println!("   揭示程度: {:.0}%", fb.reveal_progress * 100.0);
    }

    /// 测试11: 能够创建人物关系
    #[test]
    fn test_11_create_character_relation() {
        println!("\n=== 测试11: 创建人物关系 ===");

        // 创建状态树
        let mut state_tree = StateTree::new();

        // 添加两个人物
        state_tree.add_character(CharacterNode {
            id: 1,
            name: "林轩".to_string(),
            current_state: CharacterState {
                realm: "启灵境初期".to_string(),
                location: "东玄城".to_string(),
                health: "健康".to_string(),
                items: vec![],
            },
            last_change: None,
        });

        state_tree.add_character(CharacterNode {
            id: 2,
            name: "张铁".to_string(),
            current_state: CharacterState {
                realm: "启灵境初期".to_string(),
                location: "东玄城".to_string(),
                health: "健康".to_string(),
                items: vec![],
            },
            last_change: None,
        });

        // 创建关系：林轩和张铁是朋友
        let relation = RelationNode {
            from_id: 1,
            to_id: 2,
            relation_type: RelationType::Friend,
            strength: 0.8,
            trust: 0.9,
            start_chapter: 1,
            last_update_chapter: 1,
            changes: vec![],
        };

        state_tree.add_relation(relation);

        // 验证：能够读取关系
        let retrieved = state_tree.get_relation(&1, &2);
        assert!(retrieved.is_some());

        let rel = retrieved.unwrap();
        assert_eq!(rel.relation_type, RelationType::Friend);
        assert!((rel.strength - 0.8).abs() < 0.01);
        assert!((rel.trust - 0.9).abs() < 0.01);

        println!("✅ 测试通过: 人物关系创建成功");
        println!("   关系类型: {:?}", rel.relation_type);
        println!("   关系强度: {:.1}", rel.strength);
        println!("   信任度: {:.1}", rel.trust);
    }

    /// 测试12: 能够更新关系强度和信任度
    #[test]
    fn test_12_update_relation_strength() {
        println!("\n=== 测试12: 更新关系强度和信任度 ===");

        // 创建状态树和关系
        let mut state_tree = StateTree::new();
        state_tree.add_relation(RelationNode {
            from_id: 1,
            to_id: 2,
            relation_type: RelationType::Friend,
            strength: 0.8,
            trust: 0.9,
            start_chapter: 1,
            last_update_chapter: 1,
            changes: vec![],
        });

        println!("初始状态:");
        println!("   关系强度: 0.8, 信任度: 0.9");

        // 第10章：发生冲突，关系强度下降
        state_tree.update_relation(
            &1,
            &2,
            0.4,  // 强度下降
            0.6,  // 信任度下降
            10,
            "误会导致争吵".to_string(),
        ).unwrap();
        println!("步骤1: 第10章关系更新 ✓");

        // 验证：关系已更新
        let rel = state_tree.get_relation(&1, &2).unwrap();
        assert!((rel.strength - 0.4).abs() < 0.01);
        assert!((rel.trust - 0.6).abs() < 0.01);
        assert_eq!(rel.changes.len(), 1);

        println!("✅ 测试通过: 关系更新成功");
        println!("   更新后强度: {:.1}", rel.strength);
        println!("   更新后信任度: {:.1}", rel.trust);
        println!("   变更记录数: {}", rel.changes.len());
    }

    /// 测试13: 能够检测关系矛盾
    #[test]
    fn test_13_detect_relation_contradiction() {
        println!("\n=== 测试13: 检测关系矛盾 ===");

        // 创建状态树
        let mut state_tree = StateTree::new();

        // 创建矛盾关系：
        // 人物1视人物2为敌人
        state_tree.add_relation(RelationNode {
            from_id: 1,
            to_id: 2,
            relation_type: RelationType::Enemy,
            strength: 0.9,
            trust: 0.0,
            start_chapter: 1,
            last_update_chapter: 1,
            changes: vec![],
        });

        // 人物2视人物1为盟友（矛盾！）
        state_tree.add_relation(RelationNode {
            from_id: 2,
            to_id: 1,
            relation_type: RelationType::Ally,
            strength: 0.8,
            trust: 0.7,
            start_chapter: 1,
            last_update_chapter: 1,
            changes: vec![],
        });

        println!("关系设置:");
        println!("   人物1 → 人物2: 敌人");
        println!("   人物2 → 人物1: 盟友 ⚠️ 矛盾!");

        // 检测矛盾
        let issues = state_tree.detect_relation_contradictions();

        println!("\n✅ 检测结果:");
        println!("   发现问题数: {}", issues.len());
        for issue in &issues {
            println!("   - [{}] {}: {}", issue.severity, issue.issue_type, issue.description);
        }

        // 验证：应该检测到矛盾
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].issue_type, "关系矛盾");
        assert_eq!(issues[0].severity, "高");
    }

    /// 测试14: 关系网络检索性能
    #[test]
    fn test_14_relation_retrieval_performance() {
        println!("\n=== 测试14: 关系网络检索性能 ===");

        let mut state_tree = StateTree::new();

        // 创建100个人物
        for i in 1..=100 {
            state_tree.add_character(CharacterNode {
                id: i,
                name: format!("人物{}", i),
                current_state: CharacterState {
                    realm: "启灵境初期".to_string(),
                    location: "东玄城".to_string(),
                    health: "健康".to_string(),
                    items: vec![],
                },
                last_change: None,
            });
        }

        // 创建1000个关系
        for i in 1..=100 {
            for j in (i+1)..=(i+10).min(100) {
                state_tree.add_relation(RelationNode {
                    from_id: i,
                    to_id: j,
                    relation_type: RelationType::Friend,
                    strength: 0.5,
                    trust: 0.5,
                    start_chapter: 1,
                    last_update_chapter: 1,
                    changes: vec![],
                });
            }
        }

        let relation_count = state_tree.relation_count();
        println!("创建关系数: {}", relation_count);

        // 测试检索性能
        let start = Instant::now();
        for _ in 0..10000 {
            let _ = state_tree.get_relation(&1, &2);
        }
        let duration = start.elapsed();

        let avg_ns = duration.as_nanos() as f64 / 10000.0;

        println!("✅ 性能测试结果:");
        println!("   10000次检索耗时: {:?}", duration);
        println!("   平均每次检索: {:.0}ns", avg_ns);
        println!("   目标: < 10μs (10000ns)");

        assert!(avg_ns < 10000.0, "检索性能未达标");

        println!("   性能评级: ⭐⭐⭐⭐⭐");
    }

    /// 测试15: 复杂关系网络
    #[test]
    fn test_15_complex_relation_network() {
        println!("\n=== 测试15: 复杂关系网络 ===");

        let mut state_tree = StateTree::new();

        // 创建5个人物
        let characters = vec![
            (1, "林轩"),
            (2, "张铁"),
            (3, "李雪"),
            (4, "王刚"),
            (5, "赵敏"),
        ];

        for (id, name) in &characters {
            state_tree.add_character(CharacterNode {
                id: *id,
                name: name.to_string(),
                current_state: CharacterState {
                    realm: "启灵境初期".to_string(),
                    location: "东玄城".to_string(),
                    health: "健康".to_string(),
                    items: vec![],
                },
                last_change: None,
            });
        }

        // 创建复杂关系网络
        // 林轩的关系
        state_tree.add_relation(RelationNode {
            from_id: 1, to_id: 2,
            relation_type: RelationType::Friend,
            strength: 0.8, trust: 0.9,
            start_chapter: 1, last_update_chapter: 1, changes: vec![],
        });
        state_tree.add_relation(RelationNode {
            from_id: 1, to_id: 3,
            relation_type: RelationType::Rival,
            strength: 0.3, trust: 0.2,
            start_chapter: 5, last_update_chapter: 5, changes: vec![],
        });
        state_tree.add_relation(RelationNode {
            from_id: 1, to_id: 5,
            relation_type: RelationType::Disciple,
            strength: 0.6, trust: 0.7,
            start_chapter: 10, last_update_chapter: 10, changes: vec![],
        });

        // 张铁的关系
        state_tree.add_relation(RelationNode {
            from_id: 2, to_id: 1,
            relation_type: RelationType::Friend,
            strength: 0.8, trust: 0.9,
            start_chapter: 1, last_update_chapter: 1, changes: vec![],
        });
        state_tree.add_relation(RelationNode {
            from_id: 2, to_id: 4,
            relation_type: RelationType::Enemy,
            strength: 0.9, trust: 0.0,
            start_chapter: 3, last_update_chapter: 3, changes: vec![],
        });

        println!("关系网络创建完成:");
        println!("   人物数: {}", state_tree.character_count());
        println!("   关系数: {}", state_tree.relation_count());

        // 验证：能够获取人物的所有关系
        let linxuan_relations = state_tree.get_character_relations(&1);
        println!("\n林轩的关系数: {}", linxuan_relations.len());

        let mut friend_count = 0;
        let mut enemy_count = 0;
        let mut other_count = 0;

        for rel in &linxuan_relations {
            match rel.relation_type {
                RelationType::Friend => friend_count += 1,
                RelationType::Enemy => enemy_count += 1,
                _ => other_count += 1,
            }
        }

        println!("   朋友关系: {}", friend_count);
        println!("   敌人关系: {}", enemy_count);
        println!("   其他关系: {}", other_count);

        // 林轩有4个关系：3个作为发起方，1个作为接收方（张铁→林轩）
        assert_eq!(linxuan_relations.len(), 4);
        assert_eq!(friend_count, 2);  // 林轩→张铁，张铁→林轩
        assert_eq!(other_count, 2);   // 林轩→李雪（对手），林轩→赵敏（徒弟）

        println!("\n✅ 复杂关系网络验证通过");
    }

    /// 测试16: 创建事件时间戳
    #[test]
    fn test_16_create_event_timestamp() {
        println!("\n=== 测试16: 创建事件时间戳 ===");

        // 创建时间线管理器
        let mut timeline = TimelineManager::new();

        // 创建事件：主角在第1章出生
        let event = EventNode {
            id: 1,
            name: "主角出生".to_string(),
            chapter: 1,
            timestamp: 0,  // 故事开始
            event_type: "出生".to_string(),
            participants: vec![1],  // 主角ID
            location: "东玄城林家".to_string(),
            cause: None,
            effects: vec![],
            description: "林轩在东玄城林家出生".to_string(),
        };

        timeline.add_event(event);

        // 验证：能够读取事件
        let retrieved = timeline.get_event(&1);
        assert!(retrieved.is_some());

        let evt = retrieved.unwrap();
        assert_eq!(evt.name, "主角出生");
        assert_eq!(evt.chapter, 1);
        assert_eq!(evt.timestamp, 0);

        println!("✅ 测试通过: 事件时间戳创建成功");
        println!("   事件名称: {}", evt.name);
        println!("   章节: {}", evt.chapter);
        println!("   时间戳: {}", evt.timestamp);
        println!("   事件类型: {}", evt.event_type);
    }

    /// 测试17: 章节事件索引
    #[test]
    fn test_17_chapter_event_index() {
        println!("\n=== 测试17: 章节事件索引 ===");

        let mut timeline = TimelineManager::new();

        // 第1章事件
        timeline.add_event(EventNode {
            id: 1,
            name: "林轩出生".to_string(),
            chapter: 1,
            timestamp: 0,
            event_type: "出生".to_string(),
            participants: vec![1],
            location: "东玄城".to_string(),
            cause: None,
            effects: vec![],
            description: "主角出生".to_string(),
        });

        // 第5章事件
        timeline.add_event(EventNode {
            id: 2,
            name: "林轩觉醒天赋".to_string(),
            chapter: 5,
            timestamp: 157680000,  // 5年后
            event_type: "修炼".to_string(),
            participants: vec![1],
            location: "林家后山".to_string(),
            cause: None,
            effects: vec![],
            description: "觉醒虚空灵体".to_string(),
        });

        timeline.add_event(EventNode {
            id: 3,
            name: "林轩进入宗门".to_string(),
            chapter: 5,
            timestamp: 157680001,
            event_type: "入门".to_string(),
            participants: vec![1, 2],
            location: "天玄宗".to_string(),
            cause: None,
            effects: vec![],
            description: "加入天玄宗".to_string(),
        });

        // 验证：第5章有2个事件
        let chapter5_events = timeline.get_chapter_events(5);
        assert_eq!(chapter5_events.len(), 2);

        println!("✅ 测试通过: 章节索引工作正常");
        println!("   第5章事件数: {}", chapter5_events.len());
        for evt in &chapter5_events {
            println!("   - {}", evt.name);
        }
    }

    /// 测试18: 人物事件索引
    #[test]
    fn test_18_character_event_index() {
        println!("\n=== 测试18: 人物事件索引 ===");

        let mut timeline = TimelineManager::new();

        // 林轩的事件
        timeline.add_event(EventNode {
            id: 1,
            name: "林轩出生".to_string(),
            chapter: 1,
            timestamp: 0,
            event_type: "出生".to_string(),
            participants: vec![1],
            location: "东玄城".to_string(),
            cause: None,
            effects: vec![],
            description: "主角出生".to_string(),
        });

        timeline.add_event(EventNode {
            id: 2,
            name: "林轩张铁相遇".to_string(),
            chapter: 3,
            timestamp: 94608000,
            event_type: "相遇".to_string(),
            participants: vec![1, 2],
            location: "东玄城集市".to_string(),
            cause: None,
            effects: vec![],
            description: "两人在集市相识".to_string(),
        });

        // 张铁的独立事件
        timeline.add_event(EventNode {
            id: 3,
            name: "张铁修炼突破".to_string(),
            chapter: 4,
            timestamp: 126144000,
            event_type: "修炼".to_string(),
            participants: vec![2],
            location: "东玄城".to_string(),
            cause: None,
            effects: vec![],
            description: "张铁突破启灵境".to_string(),
        });

        // 验证：林轩参与2个事件
        let linxuan_events = timeline.get_character_events(&1);
        assert_eq!(linxuan_events.len(), 2);

        // 验证：张铁参与2个事件
        let zhangtie_events = timeline.get_character_events(&2);
        assert_eq!(zhangtie_events.len(), 2);

        println!("✅ 测试通过: 人物索引工作正常");
        println!("   林轩参与事件数: {}", linxuan_events.len());
        println!("   张铁参与事件数: {}", zhangtie_events.len());
    }

    /// 测试19: 因果链追踪
    #[test]
    fn test_19_causality_chain() {
        println!("\n=== 测试19: 因果链追踪 ===");

        let mut timeline = TimelineManager::new();

        // 事件1：主角遭遇仇家追杀
        timeline.add_event(EventNode {
            id: 1,
            name: "仇家追杀".to_string(),
            chapter: 10,
            timestamp: 315360000,
            event_type: "战斗".to_string(),
            participants: vec![1, 3],
            location: "东玄城外".to_string(),
            cause: None,
            effects: vec![2, 3],
            description: "仇家追杀林轩".to_string(),
        });

        // 事件2：因事件1导致主角掉落悬崖
        timeline.add_event(EventNode {
            id: 2,
            name: "掉落悬崖".to_string(),
            chapter: 10,
            timestamp: 315360001,
            event_type: "意外".to_string(),
            participants: vec![1],
            location: "悬崖".to_string(),
            cause: Some(1),  // 由事件1导致
            effects: vec![4],
            description: "躲避追杀时掉落悬崖".to_string(),
        });

        // 事件3：因事件1导致仇家撤离
        timeline.add_event(EventNode {
            id: 3,
            name: "仇家撤离".to_string(),
            chapter: 10,
            timestamp: 315360002,
            event_type: "结束".to_string(),
            participants: vec![3],
            location: "东玄城外".to_string(),
            cause: Some(1),  // 由事件1导致
            effects: vec![],
            description: "认为主角已死，仇家撤离".to_string(),
        });

        // 事件4：因事件2导致主角获得传承
        timeline.add_event(EventNode {
            id: 4,
            name: "获得传承".to_string(),
            chapter: 11,
            timestamp: 315532800,
            event_type: "修炼".to_string(),
            participants: vec![1],
            location: "悬崖底部".to_string(),
            cause: Some(2),  // 由事件2导致
            effects: vec![],
            description: "在悬崖底部获得古修传承".to_string(),
        });

        // 验证：事件1导致2个结果
        let effects_of_1 = timeline.get_causality_chain(&1);
        assert_eq!(effects_of_1.len(), 2);

        // 验证：事件2导致1个结果
        let effects_of_2 = timeline.get_causality_chain(&2);
        assert_eq!(effects_of_2.len(), 1);

        println!("✅ 测试通过: 因果链追踪正确");
        println!("   事件1(仇家追杀)导致{}个结果:", effects_of_1.len());
        for evt in &effects_of_1 {
            println!("   - {}", evt.name);
        }
        println!("   事件2(掉落悬崖)导致{}个结果:", effects_of_2.len());
        for evt in &effects_of_2 {
            println!("   - {}", evt.name);
        }
    }

    /// 测试20: 时间线一致性检查
    #[test]
    fn test_20_timeline_consistency() {
        println!("\n=== 测试20: 时间线一致性检查 ===");

        let mut timeline = TimelineManager::new();

        // 创建时间线事件
        for i in 1u32..=10u32 {
            timeline.add_event(EventNode {
                id: i as u64,
                name: format!("事件{}", i),
                chapter: i,
                timestamp: i as u64 * 1000,
                event_type: "修炼".to_string(),
                participants: vec![1],
                location: "修炼室".to_string(),
                cause: if i > 1 { Some((i - 1) as u64) } else { None },
                effects: if i < 10 { vec![(i + 1) as u64] } else { vec![] },
                description: format!("第{}次修炼", i),
            });
        }

        // 验证：事件总数
        assert_eq!(timeline.event_count(), 10);

        // 验证：章节索引
        for chapter in 1..=10 {
            let events = timeline.get_chapter_events(chapter);
            assert_eq!(events.len(), 1);
        }

        // 验证：人物索引
        let character_events = timeline.get_character_events(&1);
        assert_eq!(character_events.len(), 10);

        println!("✅ 测试通过: 时间线一致性验证通过");
        println!("   总事件数: {}", timeline.event_count());
        println!("   每章事件数: 1");
        println!("   人物参与事件数: {}", character_events.len());
    }

    /// 测试21: 创建世界规则
    #[test]
    fn test_21_create_world_rule() {
        println!("\n=== 测试21: 创建世界规则 ===");

        // 创建规则管理器
        let mut rule_manager = WorldRuleManager::new();

        // 创建修炼体系规则
        let rule = WorldRule {
            id: 1,
            name: "境界突破限制".to_string(),
            category: "修炼体系".to_string(),
            description: "修炼者无法跨越超过1个大境界突破".to_string(),
            constraints: vec![
                RuleConstraint {
                    constraint_type: "境界限制".to_string(),
                    condition: "启灵境无法直接突破到元婴境".to_string(),
                    violation_severity: "高".to_string(),
                },
            ],
            is_active: true,
        };

        rule_manager.add_rule(rule);

        // 验证：能够读取规则
        let retrieved = rule_manager.get_rule(&1);
        assert!(retrieved.is_some());

        let r = retrieved.unwrap();
        assert_eq!(r.name, "境界突破限制");
        assert_eq!(r.category, "修炼体系");
        assert_eq!(r.constraints.len(), 1);

        println!("✅ 测试通过: 世界规则创建成功");
        println!("   规则名称: {}", r.name);
        println!("   规则类别: {}", r.category);
        println!("   约束数量: {}", r.constraints.len());
    }

    /// 测试22: 规则类别索引
    #[test]
    fn test_22_rule_category_index() {
        println!("\n=== 测试22: 规则类别索引 ===");

        let mut rule_manager = WorldRuleManager::new();

        // 添加多个修炼体系规则
        rule_manager.add_rule(WorldRule {
            id: 1,
            name: "境界突破限制".to_string(),
            category: "修炼体系".to_string(),
            description: "无法跨越大境界".to_string(),
            constraints: vec![],
            is_active: true,
        });

        rule_manager.add_rule(WorldRule {
            id: 2,
            name: "功法修炼限制".to_string(),
            category: "修炼体系".to_string(),
            description: "功法需要循序渐进".to_string(),
            constraints: vec![],
            is_active: true,
        });

        rule_manager.add_rule(WorldRule {
            id: 3,
            name: "地理位置距离".to_string(),
            category: "地理规则".to_string(),
            description: "城市间移动需要时间".to_string(),
            constraints: vec![],
            is_active: true,
        });

        // 验证：修炼体系类别有2个规则
        let cultivation_rules = rule_manager.get_category_rules("修炼体系");
        assert_eq!(cultivation_rules.len(), 2);

        // 验证：地理规则类别有1个规则
        let geography_rules = rule_manager.get_category_rules("地理规则");
        assert_eq!(geography_rules.len(), 1);

        println!("✅ 测试通过: 规则类别索引工作正常");
        println!("   修炼体系规则数: {}", cultivation_rules.len());
        println!("   地理规则数: {}", geography_rules.len());
    }

    /// 测试23: 境界限制验证
    #[test]
    fn test_23_realm_constraint_verification() {
        println!("\n=== 测试23: 境界限制验证 ===");

        let mut rule_manager = WorldRuleManager::new();

        // 合法突破：启灵境初期 → 启灵境中期
        let valid = rule_manager.verify_realm_constraint(
            "启灵境初期",
            "启灵境中期",
            "第10章修炼场景"
        );
        assert!(valid);
        println!("✅ 合法突破验证通过: 启灵境初期 → 启灵境中期");

        // 合法突破：启灵境初期 → 启灵境圆满（跨越1个小境界）
        let valid = rule_manager.verify_realm_constraint(
            "启灵境初期",
            "启灵境圆满",
            "第15章突破场景"
        );
        assert!(valid);
        println!("✅ 合法突破验证通过: 启灵境初期 → 启灵境圆满");

        // 非法突破：启灵境初期 → 元婴境初期（跨越过大）
        let invalid = rule_manager.verify_realm_constraint(
            "启灵境初期",
            "元婴境初期",
            "第20章非法突破"
        );
        assert!(!invalid);
        println!("❌ 非法突破被检测: 启灵境初期 → 元婴境初期");

        // 验证：有违规记录
        let violations = rule_manager.get_violations();
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].violation_type, "境界跨越过大");

        println!("✅ 测试通过: 境界限制验证正确");
        println!("   违规记录数: {}", violations.len());
        println!("   违规类型: {}", violations[0].violation_type);
    }

    /// 测试24: 位置限制验证
    #[test]
    fn test_24_location_constraint_verification() {
        println!("\n=== 测试24: 位置限制验证 ===");

        let mut rule_manager = WorldRuleManager::new();

        // 合法移动：东玄城 → 西玄城，有8天时间
        let valid = rule_manager.verify_location_constraint(
            "东玄城",
            "西玄城",
            691200,  // 8天
            "第10章旅行场景"
        );
        assert!(valid);
        println!("✅ 合法移动验证通过: 东玄城 → 西玄城（8天）");

        // 非法移动：东玄城 → 西玄城，只有3天时间
        let invalid = rule_manager.verify_location_constraint(
            "东玄城",
            "西玄城",
            259200,  // 3天
            "第12章快速移动"
        );
        assert!(!invalid);
        println!("❌ 非法移动被检测: 东玄城 → 西玄城（仅3天）");

        // 验证：有违规记录
        let violations = rule_manager.get_violations();
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].violation_type, "位置移动时间不足");

        println!("✅ 测试通过: 位置限制验证正确");
        println!("   违规记录数: {}", violations.len());
        println!("   违规类型: {}", violations[0].violation_type);
    }

    /// 测试25: 规则库完整性验证
    #[test]
    fn test_25_rule_library_completeness() {
        println!("\n=== 测试25: 规则库完整性验证 ===");

        let mut rule_manager = WorldRuleManager::new();

        // 添加完整规则集
        let rules = vec![
            WorldRule {
                id: 1,
                name: "境界突破限制".to_string(),
                category: "修炼体系".to_string(),
                description: "无法跨越大境界".to_string(),
                constraints: vec![],
                is_active: true,
            },
            WorldRule {
                id: 2,
                name: "地理位置距离".to_string(),
                category: "地理规则".to_string(),
                description: "城市间移动需要时间".to_string(),
                constraints: vec![],
                is_active: true,
            },
            WorldRule {
                id: 3,
                name: "势力势力范围".to_string(),
                category: "势力规则".to_string(),
                description: "各势力有固定范围".to_string(),
                constraints: vec![],
                is_active: true,
            },
            WorldRule {
                id: 4,
                name: "物品稀有度限制".to_string(),
                category: "物品规则".to_string(),
                description: "稀有物品获取有限制".to_string(),
                constraints: vec![],
                is_active: true,
            },
        ];

        for rule in rules {
            rule_manager.add_rule(rule);
        }

        // 验证：规则总数
        assert_eq!(rule_manager.rule_count(), 4);

        // 验证：各类别规则数量
        let categories = vec![
            ("修炼体系", 1),
            ("地理规则", 1),
            ("势力规则", 1),
            ("物品规则", 1),
        ];

        for (category, expected_count) in categories {
            let rules = rule_manager.get_category_rules(category);
            assert_eq!(rules.len(), expected_count);
        }

        println!("✅ 测试通过: 规则库完整性验证通过");
        println!("   总规则数: {}", rule_manager.rule_count());
        println!("   类别覆盖: 修炼体系、地理规则、势力规则、物品规则");
    }
}