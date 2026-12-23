//! macOS: not built yet.
use super::Line;
pub fn read(_: &[u8], _: u32, _: u32) -> Result<Vec<Line>, String> { Err("Chế độ Đang đọc chưa có trên máy Mac".into()) }
