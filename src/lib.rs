//! Backend Ma Sói Bịp Bợm.
//!
//! Phân lớp (phụ thuộc chỉ đi từ trên xuống):
//!
//! - [`routes`]: lớp HTTP — parse request, gọi nghiệp vụ, map sang response.
//! - [`domain`]: kiểu dữ liệu và quy tắc nghiệp vụ thuần, không biết HTTP/SQL.
//! - [`repository`]: truy cập PostgreSQL qua SQLx.
//! - Hạ tầng dùng chung: [`config`], [`db`], [`error`], [`state`], [`telemetry`], [`server`].

pub mod config;
pub mod db;
pub mod domain;
pub mod error;
pub mod repository;
pub mod routes;
pub mod server;
pub mod state;
pub mod telemetry;
