#[derive(thiserror::Error, Debug)]
pub enum VkxError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Zip error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("Invalid VKX format: {0}")]
    Format(String),

    #[error("Unsupported bit depth: {0}")]
    UnsupportedBitDepth(u32),
}
