//! 法则库模块
//!
//! 使用 WebAssembly 模块作为可验证的法则执行环境。
//! 法则是确定性函数，接受输入状态并产生输出状态。

// 部分API待法则库强化阶段启用
#![allow(dead_code)]

use wasmtime::{Engine, Module};

pub struct LawLibrary {
    engine: Engine,
    laws: Vec<Module>,
}

impl LawLibrary {
    pub fn new() -> anyhow::Result<Self> {
        let engine = Engine::default();
        Ok(Self {
            engine,
            laws: Vec::new(),
        })
    }

    pub fn load_law(&mut self, wasm_bytes: &[u8]) -> anyhow::Result<()> {
        let module = Module::new(&self.engine, wasm_bytes)?;
        self.laws.push(module);
        Ok(())
    }

    pub fn count(&self) -> usize {
        self.laws.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_law_library_new() {
        let library = LawLibrary::new();
        assert!(library.is_ok(), "法则库创建应该成功");
        let library = library.unwrap();
        assert_eq!(library.count(), 0, "新创建的法则库应该为空");
    }

    #[test]
    fn test_law_library_count() {
        let mut library = LawLibrary::new().unwrap();
        assert_eq!(library.count(), 0);

        // 加载无效 WASM 应该失败，计数不变
        let invalid_wasm = b"\x00\x01\x02\x03";
        assert!(library.load_law(invalid_wasm).is_err());
        assert_eq!(library.count(), 0, "加载失败不应增加计数");
    }

    #[test]
    fn test_law_library_load_invalid() {
        let mut library = LawLibrary::new().unwrap();

        // 尝试加载非 WASM 格式的数据
        let not_wasm = b"this is not wasm";
        let result = library.load_law(not_wasm);
        assert!(result.is_err(), "加载非法 WASM 数据应返回错误");

        // 尝试加载空数据
        let empty: &[u8] = &[];
        let result = library.load_law(empty);
        assert!(result.is_err(), "加载空数据应返回错误");

        // 计数应保持为 0
        assert_eq!(library.count(), 0);
    }
}
