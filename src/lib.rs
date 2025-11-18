//! read-vk6: high-level VK6/VK7 reader 
//! Public API: `read_vkx(path: &std::path::Path, read_image_layers: bool) -> Result<RawSurface, VkxError>`

pub mod reader;
pub mod types;
pub mod error;

pub use reader::read_vk6;
pub use types::{RawSurface, Metadata};
pub use error::VkxError;
