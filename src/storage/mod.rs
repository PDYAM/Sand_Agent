//! 数据持久化模块
//!
//! 提供Redis、PostgreSQL和向量数据库的抽象接口

pub mod redis;
pub mod postgres;
pub mod vector;

// TODO: 实现具体的数据持久化逻辑
