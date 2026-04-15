use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("输入文件不存在: {0}")]
    InputNotFound(String),

    #[error("ffmpeg 未安装或不在 PATH 中，请先安装 ffmpeg")]
    FfmpegNotFound,

    #[error("ffmpeg 执行失败: {0}")]
    FfmpegFailed(String),

    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),
}
