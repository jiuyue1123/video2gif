use clap::Parser;

/// 视频转 GIF 工具
#[derive(Debug, Parser)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    /// 输入视频文件路径
    #[arg(short, long)]
    pub input: String,

    /// 输出 GIF 文件路径（默认与输入文件同名）
    #[arg(short, long)]
    pub output: Option<String>,

    /// 开始时间，格式：HH:MM:SS 或秒数（默认从头开始）
    #[arg(short, long)]
    pub start: Option<String>,

    /// 持续时长，格式：HH:MM:SS 或秒数（默认到结尾）
    #[arg(short, long)]
    pub duration: Option<String>,

    /// 输出帧率（默认 15）
    #[arg(short, long, default_value_t = 15)]
    pub fps: u32,

    /// 输出宽度，单位像素，高度按比例缩放（默认 480）
    #[arg(short, long, default_value_t = 480)]
    pub width: u32,

    /// 输出质量 1-100，影响调色板颜色数和抖动精度（默认 80）
    #[arg(short, long, default_value_t = 80, value_parser = clap::value_parser!(u8).range(1..=100))]
    pub quality: u8,
}
