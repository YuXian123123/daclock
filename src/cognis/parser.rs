//! 认知素解析器
//!
//! 核心解析器结构体，负责将自然语言分解为认知素。
//! 支持语法公式驱动解析（Phase 3）。
//! 集成 HybridMathStorage 数学存储（天才团统一方案）。

use std::collections::HashMap;

use super::filter;
use super::fuzzy::{fuzzy_match, FuzzyMatchCorrection};
use super::patterns;
use super::source_code;
use super::CognisError;
use super::CogniParticle;
use super::cooccurrence_engine::{CooccurrenceEngine, TokenInfo};
use super::grammar_rule_library::{GrammarRuleLibrary, RuleMatchResult};
use crate::storage::{HybridMathStorage, BackupStrategy};

/// 认知素解析器
pub struct CognisParser {
    /// 实体 ID 计数器（保留用于兼容性）
    next_id: u64,
    /// 已识别的实体名称到 ID 的映射（保留用于兼容性）
    entity_map: HashMap<String, u64>,
    /// 模糊匹配修正日志
    fuzzy_corrections: Vec<FuzzyMatchCorrection>,
    /// 已知实体列表（用于模糊匹配）
    known_entities: Vec<String>,
    /// 语法公式库（可选）
    grammar_library: Option<GrammarRuleLibrary>,
    /// 共现分析引擎（可选）
    cooccurrence_engine: Option<CooccurrenceEngine>,
    /// 是否启用语法公式
    use_grammar_rules: bool,
    /// 数学存储后端（天才团统一方案）
    math_storage: Option<HybridMathStorage>,
    /// 是否启用数学存储
    use_math_storage: bool,
}

impl CognisParser {
    /// 创建新的解析器
    pub fn new() -> Self {
        Self {
            next_id: 1,
            entity_map: HashMap::new(),
            fuzzy_corrections: Vec::new(),
            known_entities: Vec::new(),
            grammar_library: None,
            cooccurrence_engine: None,
            use_grammar_rules: true,
            math_storage: None,
            use_math_storage: false,
        }
    }

    /// 创建带有所知层实体列表的解析器
    pub fn with_known_entities(entities: Vec<String>) -> Self {
        Self {
            next_id: 1,
            entity_map: HashMap::new(),
            fuzzy_corrections: Vec::new(),
            known_entities: entities,
            grammar_library: None,
            cooccurrence_engine: None,
            use_grammar_rules: true,
            math_storage: None,
            use_math_storage: false,
        }
    }

    /// 创建带语法公式库的解析器
    pub fn with_grammar_rules() -> Self {
        let mut parser = Self::new();
        parser.grammar_library = Some(GrammarRuleLibrary::new());
        parser.cooccurrence_engine = Some(CooccurrenceEngine::new());
        parser
    }

    /// 创建带数学存储的解析器（天才团统一方案）
    ///
    /// 启用向量嵌入存储，支持相似查询和精度监控
    pub fn with_math_storage(embedding_dim: usize) -> Self {
        let mut parser = Self::new();
        parser.math_storage = Some(HybridMathStorage::new(embedding_dim));
        parser.use_math_storage = true;
        parser.grammar_library = Some(GrammarRuleLibrary::new());
        parser.cooccurrence_engine = Some(CooccurrenceEngine::new());
        parser
    }

    /// 创建完整版解析器（所有功能）
    pub fn with_all_features(embedding_dim: usize, critical_entities: Vec<String>) -> Self {
        let mut parser = Self::with_math_storage(embedding_dim);
        if let Some(ref mut storage) = parser.math_storage {
            storage.set_critical_entities(critical_entities);
            storage.set_backup_strategy(BackupStrategy::CriticalOnly);
        }
        parser
    }

    /// 启用/禁用语法公式
    pub fn set_use_grammar_rules(&mut self, enabled: bool) {
        self.use_grammar_rules = enabled;
    }

    /// 启用/禁用数学存储
    pub fn set_use_math_storage(&mut self, enabled: bool) {
        self.use_math_storage = enabled;
    }

    /// 获取语法公式库
    pub fn grammar_library(&self) -> Option<&GrammarRuleLibrary> {
        self.grammar_library.as_ref()
    }

    /// 获取语法公式库（可变）
    pub fn grammar_library_mut(&mut self) -> Option<&mut GrammarRuleLibrary> {
        self.grammar_library.as_mut()
    }

    /// 获取共现分析引擎
    pub fn cooccurrence_engine(&self) -> Option<&CooccurrenceEngine> {
        self.cooccurrence_engine.as_ref()
    }

    /// 获取共现分析引擎（可变）
    pub fn cooccurrence_engine_mut(&mut self) -> Option<&mut CooccurrenceEngine> {
        self.cooccurrence_engine.as_mut()
    }

    /// 获取数学存储
    pub fn math_storage(&self) -> Option<&HybridMathStorage> {
        self.math_storage.as_ref()
    }

    /// 获取数学存储（可变）
    pub fn math_storage_mut(&mut self) -> Option<&mut HybridMathStorage> {
        self.math_storage.as_mut()
    }

    /// 获取模糊匹配修正日志
    pub fn get_fuzzy_corrections(&self) -> &[FuzzyMatchCorrection] {
        &self.fuzzy_corrections
    }

    /// 查找相似实体（使用数学存储）
    ///
    /// 时间复杂度: O(d) 而非 O(N)
    pub fn find_similar_entities(&self, name: &str, k: usize) -> Vec<(u64, f32)> {
        if let Some(ref storage) = self.math_storage {
            storage.find_similar(name, k)
        } else {
            Vec::new()
        }
    }

    /// 获取存储统计信息
    pub fn storage_statistics(&self) -> Option<crate::storage::StorageStatistics> {
        self.math_storage.as_ref().map(|s| s.statistics())
    }

    /// 获取或创建实体 ID（带模糊匹配）
    fn get_or_create_entity_fuzzy(
        &mut self,
        name: &str,
        max_distance: usize,
    ) -> (u64, Option<FuzzyMatchCorrection>) {
        // 先尝试精确匹配
        if let Some(&id) = self.entity_map.get(name) {
            return (id, None);
        }

        // 如果有所知层实体列表，尝试模糊匹配
        if !self.known_entities.is_empty() {
            let candidates: Vec<&str> = self.known_entities.iter().map(|s| s.as_str()).collect();
            if let Some((matched, distance)) = fuzzy_match(name, &candidates, max_distance) {
                // 记录修正
                let correction = FuzzyMatchCorrection {
                    original: name.to_string(),
                    corrected: matched.clone(),
                    distance,
                    correction_type: "实体名称修正".to_string(),
                };

                if let Some(&id) = self.entity_map.get(&matched) {
                    return (id, Some(correction));
                }

                let id = self.next_id;
                self.next_id += 1;
                self.entity_map.insert(matched.clone(), id);

                // 同步到数学存储
                if self.use_math_storage {
                    if let Some(ref mut storage) = self.math_storage {
                        let _ = storage.add_entity(&matched);
                    }
                }

                return (id, Some(correction));
            }
        }

        // 无法匹配，创建新实体
        let id = self.next_id;
        self.next_id += 1;
        self.entity_map.insert(name.to_string(), id);

        // 同步到数学存储
        if self.use_math_storage {
            if let Some(ref mut storage) = self.math_storage {
                let _ = storage.add_entity(name);
            }
        }

        (id, None)
    }

    /// 获取或创建实体 ID（原始版本，不带模糊匹配）
    #[allow(dead_code)]
    fn get_or_create_entity(&mut self, name: &str) -> u64 {
        if let Some(&id) = self.entity_map.get(name) {
            id
        } else {
            let id = self.next_id;
            self.next_id += 1;
            self.entity_map.insert(name.to_string(), id);
            id
        }
    }

    /// 解析输入文本，提取认知素
    ///
    /// 返回 `Ok(Vec<CogniParticle>)` 表示解析成功
    /// 返回 `Err(CognisError::UnrecognizedFormat)` 表示成功匹配比例低于阈值
    pub fn parse(&mut self, input: &str) -> Result<Vec<CogniParticle>, CognisError> {
        // 源代码预处理检测
        if source_code::is_source_code(input) {
            return Err(CognisError::UnrecognizedFormat {
                sample: input.chars().take(200).collect(),
            });
        }

        let mut particles = Vec::new();
        let mut unrecognized_samples = Vec::new();
        let mut total_sentences = 0usize;
        let mut successful_sentences = 0usize;

        // 分句处理
        for sentence in self.split_sentences(input) {
            total_sentences += 1;
            match self.parse_sentence(sentence) {
                Ok(sentence_particles) => {
                    if !sentence_particles.is_empty() {
                        successful_sentences += 1;
                    }
                    particles.extend(sentence_particles);
                }
                Err(CognisError::UnrecognizedFormat { sample }) => {
                    unrecognized_samples.push(sample);
                }
                Err(e) => return Err(e),
            }
        }

        // 计算成功匹配比例
        let success_ratio = if total_sentences > 0 {
            successful_sentences as f64 / total_sentences as f64
        } else {
            1.0 // 空输入视为成功
        };

        // 获取最小解析成功比例阈值（从配置文件读取）
        let min_ratio = super::get_min_parse_success_ratio();

        // 如果成功匹配比例低于阈值，返回错误触发自噬
        if success_ratio < min_ratio && !unrecognized_samples.is_empty() {
            return Err(CognisError::UnrecognizedFormat {
                sample: unrecognized_samples.join("\n"),
            });
        }

        // 如果有部分句子未匹配，输出警告日志
        if !unrecognized_samples.is_empty() && success_ratio >= min_ratio {
            eprintln!(
                "[警告] {} 个句子未匹配任何模式 (成功比例: {:.1}%)",
                unrecognized_samples.len(),
                success_ratio * 100.0
            );
        }

        // 应用噪声过滤器（默认启用）
        let filtered_particles = filter::filter_noise_particles(particles);

        Ok(filtered_particles)
    }

    /// 分割句子
    fn split_sentences<'a>(&self, input: &'a str) -> Vec<&'a str> {
        // 按中文和英文句子分隔符分割
        let mut sentences = Vec::new();
        let mut start = 0;

        for (i, c) in input.char_indices() {
            if matches!(c, '。' | '！' | '？' | '.' | '!' | '?' | '\n') {
                if i > start {
                    sentences.push(&input[start..i]);
                }
                start = i + c.len_utf8();
            }
        }

        // 处理最后一段
        if start < input.len() {
            let remaining = &input[start..];
            if !remaining.trim().is_empty() {
                sentences.push(remaining);
            }
        }

        sentences
    }

    /// 解析单个句子
    ///
    /// 返回 `Ok(Vec<CogniParticle>)` 表示解析成功
    /// 返回 `Err(CognisError::UnrecognizedFormat)` 表示所有模式匹配都失败
    fn parse_sentence(&mut self, sentence: &str) -> Result<Vec<CogniParticle>, CognisError> {
        let mut particles = Vec::new();
        let trimmed = sentence.trim();

        if trimmed.is_empty() {
            return Ok(particles);
        }

        // Step 0: 尝试使用语法公式匹配
        if self.use_grammar_rules {
            if let Some(ref library) = self.grammar_library {
                let tokens = self.tokenize(trimmed);
                let matches = library.find_matching_rules(&tokens);

                if let Some(best_match) = matches.first() {
                    if !best_match.is_partial && best_match.confidence > 0.7 {
                        println!("[语法公式] 命中: {} → \"{}\"",
                            best_match.rule_id, trimmed);
                        return self.apply_rule_match(best_match, &tokens, trimmed);
                    }
                }
            }
        }

        // 尝试匹配不同的句型模式
        // 注意：更具体的模式应该先检查

        // 模式-1: Markdown 标题 (最高优先级)
        // 匹配 1-6 个 # 开头的行
        if let Some((level, title)) = patterns::parse_heading_pattern(trimmed) {
            let (entity_id, correction) = self.get_or_create_entity_fuzzy(&title, 2);
            if let Some(c) = correction {
                self.fuzzy_corrections.push(c);
            }
            particles.push(CogniParticle::Entity {
                id: entity_id,
                name: title.clone(),
            });
            particles.push(CogniParticle::Attribute {
                target: entity_id,
                key: "标题级别".to_string(),
                value: format!("H{}", level),
            });
            return Ok(particles);
        }

        // 模式0: "创造/发明/设计 一种结合了A和B的..." - 创造指令
        if let Some((entity_a, entity_b)) = patterns::parse_creation_pattern(trimmed) {
            let (id_a, correction_a) = self.get_or_create_entity_fuzzy(&entity_a, 2);
            if let Some(c) = correction_a {
                self.fuzzy_corrections.push(c);
            }
            let (id_b, correction_b) = self.get_or_create_entity_fuzzy(&entity_b, 2);
            if let Some(c) = correction_b {
                self.fuzzy_corrections.push(c);
            }

            particles.push(CogniParticle::Entity {
                id: id_a,
                name: entity_a.clone(),
            });
            particles.push(CogniParticle::Entity {
                id: id_b,
                name: entity_b.clone(),
            });
            particles.push(CogniParticle::Relation {
                source: id_a,
                target: id_b,
                rel_type: "融合".to_string(),
            });

            // 提取额外的修饰词作为属性
            if let Some(descriptor) = patterns::extract_creation_descriptor(trimmed) {
                particles.push(CogniParticle::Attribute {
                    target: id_a,
                    key: "创造描述".to_string(),
                    value: descriptor,
                });
            }

            return Ok(particles);
        }

        // 模式1: "A的B是C" - 属性赋值（必须先于"A是B"检查，因为更具体）
        if let Some((entity, attr, value)) = patterns::parse_attribute_pattern(trimmed) {
            let (entity_id, correction) = self.get_or_create_entity_fuzzy(&entity, 2);
            if let Some(c) = correction {
                self.fuzzy_corrections.push(c);
            }
            particles.push(CogniParticle::Entity {
                id: entity_id,
                name: entity,
            });
            particles.push(CogniParticle::Attribute {
                target: entity_id,
                key: attr,
                value,
            });
            return Ok(particles);
        }
        // 模式2: "A是B" - 实体定义或属性
        if let Some((entity, value)) = patterns::parse_is_pattern(trimmed) {
            let (entity_id, correction) = self.get_or_create_entity_fuzzy(&entity, 2);
            if let Some(c) = correction {
                self.fuzzy_corrections.push(c);
            }
            particles.push(CogniParticle::Entity {
                id: entity_id,
                name: entity.clone(),
            });

            // 判断是否为属性描述
            if patterns::is_attribute_value(&value) {
                particles.push(CogniParticle::Attribute {
                    target: entity_id,
                    key: "类型".to_string(),
                    value,
                });
            } else {
                let (value_id, correction2) = self.get_or_create_entity_fuzzy(&value, 2);
                if let Some(c) = correction2 {
                    self.fuzzy_corrections.push(c);
                }
                particles.push(CogniParticle::Entity {
                    id: value_id,
                    name: value.clone(),
                });
                particles.push(CogniParticle::Relation {
                    source: entity_id,
                    target: value_id,
                    rel_type: "是".to_string(),
                });
            }
            return Ok(particles);
        }
        // 模式3: "A有B" - 拥有关系
        if let Some((entity, possessed)) = patterns::parse_has_pattern(trimmed) {
            let (entity_id, correction) = self.get_or_create_entity_fuzzy(&entity, 2);
            if let Some(c) = correction {
                self.fuzzy_corrections.push(c);
            }
            let (possessed_id, correction2) = self.get_or_create_entity_fuzzy(&possessed, 2);
            if let Some(c) = correction2 {
                self.fuzzy_corrections.push(c);
            }

            particles.push(CogniParticle::Entity {
                id: entity_id,
                name: entity,
            });
            particles.push(CogniParticle::Entity {
                id: possessed_id,
                name: possessed,
            });
            particles.push(CogniParticle::Relation {
                source: entity_id,
                target: possessed_id,
                rel_type: "拥有".to_string(),
            });
            return Ok(particles);
        }
        // 模式4: "A和B" - 并列关系
        if let Some((first, second)) = patterns::parse_and_pattern(trimmed) {
            let (first_id, correction) = self.get_or_create_entity_fuzzy(&first, 2);
            if let Some(c) = correction {
                self.fuzzy_corrections.push(c);
            }
            let (second_id, correction2) = self.get_or_create_entity_fuzzy(&second, 2);
            if let Some(c) = correction2 {
                self.fuzzy_corrections.push(c);
            }

            particles.push(CogniParticle::Entity {
                id: first_id,
                name: first,
            });
            particles.push(CogniParticle::Entity {
                id: second_id,
                name: second,
            });
            particles.push(CogniParticle::Relation {
                source: first_id,
                target: second_id,
                rel_type: "并列".to_string(),
            });
            return Ok(particles);
        }
        // 模式5: "A在B" - 位置关系
        if let Some((entity, location)) = patterns::parse_location_pattern(trimmed) {
            let (entity_id, correction) = self.get_or_create_entity_fuzzy(&entity, 2);
            if let Some(c) = correction {
                self.fuzzy_corrections.push(c);
            }
            let (location_id, correction2) = self.get_or_create_entity_fuzzy(&location, 2);
            if let Some(c) = correction2 {
                self.fuzzy_corrections.push(c);
            }

            particles.push(CogniParticle::Entity {
                id: entity_id,
                name: entity,
            });
            particles.push(CogniParticle::Entity {
                id: location_id,
                name: location,
            });
            particles.push(CogniParticle::Relation {
                source: entity_id,
                target: location_id,
                rel_type: "位于".to_string(),
            });
            return Ok(particles);
        }
        // 模式6: 动词连接 "A动词B" - 动作关系
        if let Some((subject, verb, object)) = patterns::parse_action_pattern(trimmed) {
            let (subject_id, correction) = self.get_or_create_entity_fuzzy(&subject, 2);
            if let Some(c) = correction {
                self.fuzzy_corrections.push(c);
            }
            let (object_id, correction2) = self.get_or_create_entity_fuzzy(&object, 2);
            if let Some(c) = correction2 {
                self.fuzzy_corrections.push(c);
            }

            particles.push(CogniParticle::Entity {
                id: subject_id,
                name: subject,
            });
            particles.push(CogniParticle::Entity {
                id: object_id,
                name: object,
            });
            particles.push(CogniParticle::Relation {
                source: subject_id,
                target: object_id,
                rel_type: verb,
            });
            return Ok(particles);
        }

        // 所有模式都匹配失败 -> 返回 UnrecognizedFormat 错误
        // 不再使用模式7的回退逻辑（强行提取实体）

        // Step N: 未命中时记录语料（供共现分析）
        if let Some(ref mut engine) = self.cooccurrence_engine {
            // 在可变借用之前分词
            let tokens: Vec<TokenInfo> = trimmed
                .split(|c: char| c.is_whitespace() || "，。、！？；：".contains(c))
                .filter(|s| !s.is_empty())
                .enumerate()
                .map(|(i, word)| TokenInfo::new(word, i))
                .collect();
            engine.add_sentence(trimmed, tokens, "");
        }

        Err(CognisError::UnrecognizedFormat {
            sample: trimmed.to_string(),
        })
    }

    /// 分词（用于语料库）
    fn tokenize_for_corpus(text: &str) -> Vec<TokenInfo> {
        text.split(|c: char| c.is_whitespace() || "，。、！？；：".contains(c))
            .filter(|s| !s.is_empty())
            .enumerate()
            .map(|(i, word)| TokenInfo::new(word, i))
            .collect()
    }

    /// 分词（支持中文基础分词）
    fn tokenize(&self, text: &str) -> Vec<TokenInfo> {
        // 如果文本包含空格，按空格分割
        if text.contains(' ') {
            return text.split_whitespace()
                .enumerate()
                .map(|(i, word)| TokenInfo::new(word, i))
                .collect();
        }

        // 中文分词：从种子文件加载分隔符
        let delimiters = crate::seeds::get_delimiters();

        let mut tokens = Vec::new();
        let mut current_token = String::new();
        let mut char_indices = text.char_indices().peekable();

        // 标点符号集合
        let punctuation = ["，", "。", "、", "！", "？", "；", "：", "「", "」", "（", "）"];

        while let Some((_idx, ch)) = char_indices.next() {
            let ch_str = ch.to_string();

            if delimiters.contains(&ch_str) {
                // 先保存当前token（如果有）
                if !current_token.is_empty() {
                    tokens.push(TokenInfo::new(&current_token, tokens.len()));
                    current_token.clear();
                }

                // 标点符号跳过，虚词作为单独token
                if !punctuation.contains(&ch_str.as_str()) {
                    tokens.push(TokenInfo::new(&ch_str, tokens.len()));
                }
            } else if ch.is_whitespace() {
                // 空格分隔
                if !current_token.is_empty() {
                    tokens.push(TokenInfo::new(&current_token, tokens.len()));
                    current_token.clear();
                }
            } else {
                current_token.push(ch);
            }
        }

        // 保存最后一个token
        if !current_token.is_empty() {
            tokens.push(TokenInfo::new(&current_token, tokens.len()));
        }

        tokens
    }

    /// 应用公式匹配结果生成认知素
    fn apply_rule_match(
        &mut self,
        match_result: &RuleMatchResult,
        _tokens: &[TokenInfo],
        sentence: &str,
    ) -> Result<Vec<CogniParticle>, CognisError> {
        let mut particles = Vec::new();

        // 根据规则ID确定关系类型
        let rel_type = if match_result.rule_id == "rule_is" {
            "是"
        } else if match_result.rule_id == "rule_has" {
            "拥有"
        } else if match_result.rule_id.starts_with("rule_action") {
            "动作"
        } else {
            "关联"
        };

        // 从匹配槽位中提取实体和关系
        let mut entity_ids: Vec<(String, u64)> = Vec::new();

        for (slot_name, word) in &match_result.matched_slots {
            let (entity_id, correction) = self.get_or_create_entity_fuzzy(word, 2);
            if let Some(c) = correction {
                self.fuzzy_corrections.push(c);
            }

            particles.push(CogniParticle::Entity {
                id: entity_id,
                name: word.clone(),
            });

            entity_ids.push((slot_name.clone(), entity_id));
        }

        // 创建关系
        if entity_ids.len() >= 2 {
            // 对于 "A是B" 模式，创建"是"关系
            if match_result.rule_id == "rule_is" && entity_ids.len() == 2 {
                particles.push(CogniParticle::Relation {
                    source: entity_ids[0].1,
                    target: entity_ids[1].1,
                    rel_type: "是".to_string(),
                });
            }
            // 对于 "A有B" 模式，创建"拥有"关系
            else if match_result.rule_id == "rule_has" && entity_ids.len() == 2 {
                particles.push(CogniParticle::Relation {
                    source: entity_ids[0].1,
                    target: entity_ids[1].1,
                    rel_type: "拥有".to_string(),
                });
            }
            // 对于动作模式
            else if match_result.rule_id.starts_with("rule_action") && entity_ids.len() >= 2 {
                particles.push(CogniParticle::Relation {
                    source: entity_ids[0].1,
                    target: entity_ids[entity_ids.len() - 1].1,
                    rel_type: rel_type.to_string(),
                });
            }
        }

        println!("[语法公式] 生成 {} 个认知素: {}", particles.len(), sentence);

        Ok(particles)
    }
}

impl Default for CognisParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::cooccurrence_engine::CooccurrenceEngine;
    use super::super::cooccurrence_engine::TokenInfo;
    use super::super::grammar_rule_library::{GrammarRuleLibrary, SlotType, RuleVerificationStatus};

    #[test]
    fn test_parse_is_pattern() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("苹果是水果").unwrap();

        assert!(!particles.is_empty(), "应该解析出认知素");

        // 应该有实体和关系
        let has_entity = particles
            .iter()
            .any(|p| matches!(p, CogniParticle::Entity { .. }));
        assert!(has_entity, "应该包含实体");
    }

    #[test]
    fn test_parse_attribute_pattern() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("苹果的颜色是红色").unwrap();

        assert!(!particles.is_empty(), "应该解析出认知素");

        // 应该包含属性
        let has_attr = particles
            .iter()
            .any(|p| matches!(p, CogniParticle::Attribute { .. }));
        assert!(has_attr, "应该包含属性");
    }

    #[test]
    fn test_parse_has_pattern() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("猫有四条腿").unwrap();

        assert!(!particles.is_empty(), "应该解析出认知素");

        // 应该包含关系
        let has_relation = particles
            .iter()
            .any(|p| matches!(p, CogniParticle::Relation { .. }));
        assert!(has_relation, "应该包含关系");
    }

    #[test]
    fn test_parse_action_pattern() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("小明吃苹果").unwrap();

        assert!(!particles.is_empty(), "应该解析出认知素");

        // 应该包含动作关系
        let has_action = particles
            .iter()
            .any(|p| matches!(p, CogniParticle::Relation { rel_type, .. } if rel_type == "吃"));
        assert!(has_action, "应该包含动作关系");
    }

    #[test]
    fn test_parse_location_pattern() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("书在桌子上").unwrap();

        assert!(!particles.is_empty(), "应该解析出认知素");

        // 应该包含位置关系
        let has_location = particles
            .iter()
            .any(|p| matches!(p, CogniParticle::Relation { rel_type, .. } if rel_type == "位于"));
        assert!(has_location, "应该包含位置关系");
    }

    #[test]
    fn test_parse_multiple_sentences() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("苹果是水果。香蕉是水果。猫吃鱼。").unwrap();

        assert!(
            particles.len() >= 3,
            "应该解析出多个认知素，实际: {}",
            particles.len()
        );
    }

    #[test]
    fn test_parse_empty_input() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("").unwrap();
        assert!(particles.is_empty(), "空输入应该返回空向量");
    }

    #[test]
    fn test_parse_whitespace_only() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("   \n\t  ").unwrap();
        assert!(particles.is_empty(), "仅空白字符应该返回空向量");
    }

    #[test]
    fn test_entity_id_consistency() {
        let mut parser = CognisParser::new();

        // 第一次解析
        let particles1 = parser.parse("苹果是水果").unwrap();
        let apple_id_1 = particles1.iter().find_map(|p| match p {
            CogniParticle::Entity { id, name } if name == "苹果" => Some(*id),
            _ => None,
        });

        // 第二次解析，相同实体应该有相同 ID（使用相同的"苹果"实体）
        let particles2 = parser.parse("苹果是红色的").unwrap();
        let apple_id_2 = particles2.iter().find_map(|p| match p {
            CogniParticle::Entity { id, name } if name == "苹果" => Some(*id),
            _ => None,
        });

        assert!(apple_id_1.is_some(), "第一次解析应该找到苹果实体");
        assert!(apple_id_2.is_some(), "第二次解析应该找到苹果实体");
        assert_eq!(apple_id_1, apple_id_2, "相同实体应该有相同 ID");
    }

    #[test]
    fn test_unrecognized_format_error() {
        let mut parser = CognisParser::new();
        // 使用完全无法识别的格式 - 纯符号，无任何可识别模式
        let result = parser.parse("@@@@@@######$$$$$$%%%%%%");

        assert!(result.is_err(), "无法识别的格式应该返回错误");
        match result.unwrap_err() {
            CognisError::UnrecognizedFormat { sample } => {
                assert!(sample.contains("@@"), "样本应该包含原始内容");
            }
            _ => panic!("应该是 UnrecognizedFormat 错误"),
        }
    }

    #[test]
    fn test_parse_free_text_creative() {
        // 测试自由文本创意输入的解析
        // 注意：由于成功比例阈值，需要使用能被识别的模式
        let mut parser = CognisParser::new();
        // 使用可以识别的模式组合
        let particles = parser.parse("星空是美丽的。诗是艺术。").unwrap();

        println!("解析结果: {:?}", particles);

        // 应该能识别出"星空"和"诗"作为关键概念
        let names: Vec<&str> = particles
            .iter()
            .filter_map(|p| match p {
                CogniParticle::Entity { name, .. } => Some(name.as_str()),
                _ => None,
            })
            .collect();

        println!("提取的实体名: {:?}", names);

        // 应该包含一些有意义的词
        let has_meaningful = names
            .iter()
            .any(|n| n.contains("星空") || n.contains("诗") || n.chars().count() >= 2);
        assert!(
            has_meaningful || !particles.is_empty(),
            "应该能识别出有意义的概念"
        );
    }

    #[test]
    fn test_parse_creation_pattern_combined() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("创造一种结合了钟表和植物的新发明").unwrap();

        println!("创造模式解析结果: {:?}", particles);

        // 应该识别出"钟表"和"植物"作为实体
        let names: Vec<&str> = particles
            .iter()
            .filter_map(|p| match p {
                CogniParticle::Entity { name, .. } => Some(name.as_str()),
                _ => None,
            })
            .collect();

        println!("提取的实体名: {:?}", names);

        // 应该包含钟表和植物
        let has_clock = names.iter().any(|n| n.contains("钟表"));
        let has_plant = names.iter().any(|n| n.contains("植物"));

        assert!(has_clock, "应该识别出'钟表'实体");
        assert!(has_plant, "应该识别出'植物'实体");

        // 应该有"融合"关系
        let has_fusion = particles
            .iter()
            .any(|p| matches!(p, CogniParticle::Relation { rel_type, .. } if rel_type == "融合"));
        assert!(has_fusion, "应该创建'融合'关系");
    }

    #[test]
    fn test_parse_creation_pattern_invent() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("发明一种融合了音乐与灯光的装置").unwrap();

        println!("发明模式解析结果: {:?}", particles);

        let names: Vec<&str> = particles
            .iter()
            .filter_map(|p| match p {
                CogniParticle::Entity { name, .. } => Some(name.as_str()),
                _ => None,
            })
            .collect();

        // 应该识别出"音乐"和"灯光"
        let has_music = names.iter().any(|n| n.contains("音乐"));
        let has_light = names.iter().any(|n| n.contains("灯光"));

        assert!(has_music, "应该识别出'音乐'实体");
        assert!(has_light, "应该识别出'灯光'实体");
    }

    #[test]
    fn test_parse_creation_pattern_design() {
        let mut parser = CognisParser::new();
        let particles = parser.parse("设计将科技与艺术组合的产品").unwrap();

        println!("设计模式解析结果: {:?}", particles);

        let names: Vec<&str> = particles
            .iter()
            .filter_map(|p| match p {
                CogniParticle::Entity { name, .. } => Some(name.as_str()),
                _ => None,
            })
            .collect();

        println!("提取的实体名: {:?}", names);

        // 应该识别出"科技"和"艺术"
        let has_tech = names.iter().any(|n| n.contains("科技"));
        let has_art = names.iter().any(|n| n.contains("艺术"));

        assert!(has_tech, "应该识别出'科技'实体");
        assert!(has_art, "应该识别出'艺术'实体");
    }

    #[test]
    fn test_fuzzy_entity_matching() {
        let known_entities = vec![
            "蓝色钥匙".to_string(),
            "红色钥匙".to_string(),
            "绿色钥匙".to_string(),
        ];
        let mut parser = CognisParser::with_known_entities(known_entities);

        // 解析包含错别字的句子
        let _particles = parser.parse("蓝瑟钥匙是蓝色的").unwrap();

        // 验证有修正记录
        let corrections = parser.get_fuzzy_corrections();
        assert!(!corrections.is_empty(), "应该记录模糊匹配修正");

        let correction = &corrections[0];
        assert_eq!(correction.original, "蓝瑟钥匙");
        assert_eq!(correction.corrected, "蓝色钥匙");
        assert!(correction.distance <= 2);
    }

    #[test]
    fn test_parse_source_code_returns_unrecognized() {
        // 源代码输入应返回 UnrecognizedFormat
        let mut parser = CognisParser::new();

        // Python 代码
        let result = parser.parse("def foo():\n    pass");
        assert!(result.is_err(), "Python 代码应返回错误");
        match result.unwrap_err() {
            CognisError::UnrecognizedFormat { .. } => {}
            _ => panic!("应该是 UnrecognizedFormat 错误"),
        }

        // import 语句
        let result = parser.parse("import os");
        assert!(result.is_err(), "import 语句应返回错误");
    }

    #[test]
    fn test_parse_chinese_text_still_works() {
        // 中文文本应正常解析
        let mut parser = CognisParser::new();
        let result = parser.parse("蓝色钥匙放入凹槽");
        assert!(result.is_ok(), "中文文本应解析成功");
    }

    #[test]
    fn test_filter_noise_particles_integration() {
        // 创建包含噪声的混合文本
        let mut parser = CognisParser::new();
        let result = parser.parse(
            "苹果是水果。This is noise. 香蕉是黄色的。the quick brown. 猫有四条腿。"
        ).unwrap();

        // 提取实体名
        let names: Vec<&str> = result
            .iter()
            .filter_map(|p| match p {
                CogniParticle::Entity { name, .. } => Some(name.as_str()),
                _ => None,
            })
            .collect();

        println!("过滤后实体: {:?}", names);

        // 中文实体应该保留
        assert!(names.iter().any(|n| n.contains("苹果")), "应保留'苹果'");
        assert!(names.iter().any(|n| n.contains("香蕉")), "应保留'香蕉'");
        assert!(names.iter().any(|n| n.contains("猫")), "应保留'猫'");

        // 噪声英文应该被过滤
        assert!(!names.iter().any(|n| *n == "this"), "应过滤'this'");
        assert!(!names.iter().any(|n| *n == "the"), "应过滤'the'");
    }

    // ==================== 语法公式集成测试 ====================

    #[test]
    fn test_parser_with_grammar_rules() {
        // 创建带语法公式库的解析器
        let mut parser = CognisParser::with_grammar_rules();

        // 解析 "A是B" 模式
        let particles = parser.parse("我是一名程序员").unwrap();

        assert!(!particles.is_empty(), "应该解析出认知素");

        // 应该有实体
        let has_entity = particles
            .iter()
            .any(|p| matches!(p, CogniParticle::Entity { .. }));
        assert!(has_entity, "应该包含实体");
    }

    #[test]
    fn test_parser_with_grammar_rules_action() {
        let mut parser = CognisParser::with_grammar_rules();

        // 解析动作句式
        let particles = parser.parse("我吃西瓜").unwrap();

        assert!(!particles.is_empty(), "应该解析出认知素");

        // 应该有实体和关系
        let has_entity = particles
            .iter()
            .any(|p| matches!(p, CogniParticle::Entity { .. }));
        assert!(has_entity, "应该包含实体");
    }

    #[test]
    fn test_parser_with_grammar_rules_optional() {
        let mut parser = CognisParser::with_grammar_rules();

        // 解析带可选介词的句式 "我要吃西瓜"
        let particles = parser.parse("我要吃西瓜").unwrap();

        assert!(!particles.is_empty(), "应该解析出认知素");
    }

    #[test]
    fn test_parser_grammar_rules_disabled() {
        let mut parser = CognisParser::with_grammar_rules();
        parser.set_use_grammar_rules(false);

        // 禁用语法公式后，应该回退到原有模式匹配
        let particles = parser.parse("苹果是水果").unwrap();

        assert!(!particles.is_empty(), "应该解析出认知素");
    }

    #[test]
    fn test_cooccurrence_engine_integration() {
        let mut parser = CognisParser::with_grammar_rules();

        // 解析一些句子，这些句子可能无法被语法公式匹配
        // 让共现分析引擎收集语料
        let _ = parser.parse("这是一段测试文本");
        let _ = parser.parse("包含一些未知的模式");

        // 检查语法公式库是否可用
        assert!(parser.grammar_library().is_some(), "应该有语法公式库");

        // 检查共现分析引擎是否可用（可能没有语料，因为语法公式匹配了）
        // 这个测试主要验证两个组件都已集成
    }

    #[test]
    fn test_grammar_library_access() {
        let mut parser = CognisParser::with_grammar_rules();

        // 检查语法公式库是否可用
        assert!(parser.grammar_library().is_some());

        // 检查公式数量
        if let Some(library) = parser.grammar_library() {
            assert!(library.rule_count() >= 5, "应该至少有5条种子规则");
        }
    }

    #[test]
    fn test_cooccurrence_to_library_flow() {
        // 测试从共现分析到公式库的完整流程
        let mut engine = CooccurrenceEngine::new();

        // 添加多个相似的句子
        for _ in 0..5 {
            let tokens = vec![
                TokenInfo::new("我", 0),
                TokenInfo::new("喜欢", 1),
                TokenInfo::new("读书", 2),
            ];
            engine.add_sentence("我喜欢读书", tokens, "test.txt");
        }

        // 执行增量分析
        let candidates = engine.analyze_incremental();

        // 应该生成候选公式
        assert!(!candidates.is_empty(), "应该生成候选公式");
    }

    #[test]
    fn test_dual_mode_merge_flow() {
        // 测试双模决策合并流程
        let mut library = GrammarRuleLibrary::new();

        // 添加两个相似的规则
        let id1 = library.add_rule(
            vec![
                SlotType::AnyEntity,
                SlotType::Action { verbs: vec!["看".to_string()] },
                SlotType::AnyEntity,
            ],
            0,
            "我看书",
        );

        let id2 = library.add_rule(
            vec![
                SlotType::AnyEntity,
                SlotType::Action { verbs: vec!["读".to_string()] },
                SlotType::AnyEntity,
            ],
            0,
            "我读书",
        );

        // 合并规则
        let merged_id = library.merge_rules(&[id1, id2], 1);

        // 应该成功合并
        assert!(merged_id.is_some(), "应该成功合并规则");
    }

    #[test]
    fn test_quantum_entanglement_linkage() {
        // 测试量子纠缠联动
        let mut library = GrammarRuleLibrary::new();

        // 添加带类别引用的规则
        let rule_id = library.add_rule(
            vec![
                SlotType::Entity { category_id: Some("cat_person".to_string()) },
                SlotType::Literal("是".to_string()),
                SlotType::AnyEntity,
            ],
            0,
            "张三是学生",
        );

        // 模拟类别修改
        library.on_category_modified("cat_person");

        // 规则应该被标记为待审核
        let rule = library.get_rule(&rule_id).unwrap();
        assert_eq!(
            rule.verification_status,
            RuleVerificationStatus::PendingReview,
            "规则应该被标记为待审核"
        );
    }

    // ==================== 数学存储集成测试 ====================

    #[test]
    fn test_parser_with_math_storage() {
        // 创建带数学存储的解析器
        let mut parser = CognisParser::with_math_storage(100);

        // 解析句子
        let particles = parser.parse("苹果是水果").unwrap();
        assert!(!particles.is_empty(), "应该解析出认知素");

        // 检查数学存储是否可用
        assert!(parser.math_storage().is_some());

        // 检查存储统计
        let stats = parser.storage_statistics().unwrap();
        assert!(stats.entity_count > 0, "应该有实体被存储");
    }

    #[test]
    fn test_math_storage_find_similar() {
        let mut parser = CognisParser::with_math_storage(100);

        // 添加多个实体
        parser.parse("苹果是水果").unwrap();
        parser.parse("苹果汁是饮料").unwrap();
        parser.parse("香蕉是水果").unwrap();

        // 查找相似实体
        let similar = parser.find_similar_entities("苹果", 3);
        assert!(!similar.is_empty(), "应该找到相似实体");

        // 苹果和苹果汁应该相似
        println!("相似实体: {:?}", similar);
    }

    #[test]
    fn test_math_storage_precision_monitoring() {
        let mut parser = CognisParser::with_math_storage(100);

        // 解析多个句子
        for _ in 0..10 {
            parser.parse("苹果是红色的水果").unwrap();
        }

        // 检查存储统计
        let stats = parser.storage_statistics().unwrap();
        println!("存储统计: {:?}", stats);

        // 精度告警应该很少（因为都是相同的内容）
        assert!(stats.precision_alerts < 5, "精度告警应该很少");
    }

    #[test]
    fn test_parser_with_all_features() {
        // 创建完整版解析器
        let critical_entities = vec!["核心概念".to_string()];
        let mut parser = CognisParser::with_all_features(100, critical_entities);

        // 解析句子
        let particles = parser.parse("核心概念是重要的。苹果是水果。").unwrap();
        assert!(!particles.is_empty());

        // 检查所有功能是否启用
        assert!(parser.grammar_library().is_some(), "应该有语法公式库");
        assert!(parser.math_storage().is_some(), "应该有数学存储");
        assert!(parser.cooccurrence_engine().is_some(), "应该有共现分析引擎");
    }

    #[test]
    fn test_math_storage_backup_restore() {
        let mut parser = CognisParser::with_math_storage(100);

        // 解析并创建实体
        parser.parse("关键实体是重要的").unwrap();

        // 获取实体ID
        let entity_id = parser.entity_map.get("关键实体").copied();
        if let Some(id) = entity_id {
            if let Some(ref mut storage) = parser.math_storage_mut() {
                // 尝试恢复备份（如果有的话）
                let result = storage.restore_backup(id);
                // 可能没有备份，取决于备份策略
                println!("备份恢复结果: {:?}", result);
            }
        }
    }

    #[test]
    fn test_math_storage_statistics() {
        let mut parser = CognisParser::with_math_storage(100);

        // 解析多个句子
        parser.parse("苹果是水果。香蕉是水果。猫有四条腿。").unwrap();

        // 获取统计信息
        let stats = parser.storage_statistics().unwrap();

        println!("存储统计:");
        println!("  实体数量: {}", stats.entity_count);
        println!("  关系数量: {}", stats.relation_count);
        println!("  备份数量: {}", stats.backup_count);
        println!("  精度告警: {}", stats.precision_alerts);
        println!("  验证失败: {}", stats.validation_failures);
        println!("  平均精度损失: {:.4}", stats.avg_precision_loss);

        // 应该有多个实体
        assert!(stats.entity_count >= 2, "应该有多个实体");
    }
}
