//! 存储模块
//!
//! 提供认知素的数学存储能力

pub mod hybrid_math_storage;

pub use hybrid_math_storage::{
    BackupSnapshot, BackupStrategy, EntityRef, EntityType, HybridMathStorage, LSHIndex,
    MathValidator, PrecisionLossRecord, PrecisionMonitor, SparseTensor, StorageError,
    StorageStatistics, ValidationError,
};
