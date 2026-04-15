use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use indicatif::{ProgressBar, ProgressStyle};

use crate::cli::Cli;
use crate::error::AppError;

pub fn convert(cli: &Cli) -> Result<PathBuf, AppError> {
    if !Path::new(&cli.input).exists() {
        return Err(AppError::InputNotFound(cli.input.clone()));
    }
    check_ffmpeg()?;

    let output = resolve_output(&cli.input, cli.output.as_deref());
    let vf_scale = format!("scale={}:-1:flags=lanczos", cli.width);
    let colors = (64 + cli.quality as u32 * 192 / 100).min(256);
    let bayer_scale = (cli.quality as u32 * 5 / 100).min(5);

    // 获取片段总时长（用于进度计算）
    let total_us = probe_duration_us(&cli.input, cli.start.as_deref(), cli.duration.as_deref());

    // 第一步：生成调色板
    let palette = std::env::temp_dir().join("video2gif_palette.png");
    let palette_vf = format!(
        "fps=5,{},palettegen=max_colors={}:stats_mode=diff:reserve_transparent=0",
        vf_scale, colors
    );

    let pb = new_progress_bar(total_us, "[1/2] 生成调色板");
    run_ffmpeg_with_progress(
        &cli.input,
        cli.start.as_deref(),
        cli.duration.as_deref(),
        &["-an", "-vf", &palette_vf],
        palette.to_str().unwrap(),
        &pb,
    )?;
    pb.finish_with_message("[1/2] 调色板完成");

    // 第二步：生成 GIF
    let gif_vf = format!(
        "fps={},{}[x];[x][1:v]paletteuse=dither=bayer:bayer_scale={}:diff_mode=rectangle",
        cli.fps, vf_scale, bayer_scale
    );

    let pb = new_progress_bar(total_us, "[2/2] 生成 GIF");
    run_ffmpeg_palette_with_progress(
        &cli.input,
        cli.start.as_deref(),
        cli.duration.as_deref(),
        palette.to_str().unwrap(),
        &gif_vf,
        output.to_str().unwrap(),
        &pb,
    )?;
    pb.finish_with_message("[2/2] GIF 完成");

    let _ = std::fs::remove_file(&palette);
    Ok(output)
}

// 用 ffprobe 获取片段时长（微秒），失败时返回 None（进度条退化为 spinner）
fn probe_duration_us(input: &str, start: Option<&str>, duration: Option<&str>) -> Option<u64> {
    // 如果指定了 duration，直接解析
    if let Some(d) = duration {
        return parse_time_to_us(d);
    }
    // 否则用 ffprobe 获取总时长再减去 start
    let out = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "csv=p=0",
            input,
        ])
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&out.stdout);
    let total_secs: f64 = s.trim().parse().ok()?;
    let start_secs = start.and_then(parse_time_to_us).unwrap_or(0) as f64 / 1_000_000.0;
    Some(((total_secs - start_secs) * 1_000_000.0) as u64)
}

fn parse_time_to_us(s: &str) -> Option<u64> {
    // 支持纯秒数或 HH:MM:SS[.ms]
    if let Ok(secs) = s.parse::<f64>() {
        return Some((secs * 1_000_000.0) as u64);
    }
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() == 3 {
        let h: f64 = parts[0].parse().ok()?;
        let m: f64 = parts[1].parse().ok()?;
        let s: f64 = parts[2].parse().ok()?;
        return Some(((h * 3600.0 + m * 60.0 + s) * 1_000_000.0) as u64);
    }
    None
}

fn new_progress_bar(total_us: Option<u64>, prefix: &str) -> ProgressBar {
    match total_us {
        Some(us) => {
            let pb = ProgressBar::new(us);
            pb.set_style(
                ProgressStyle::with_template(
                    "{prefix} [{bar:40.cyan/blue}] {percent}% ({elapsed})",
                )
                .unwrap()
                .progress_chars("=>-"),
            );
            pb.set_prefix(prefix.to_string());
            pb
        }
        None => {
            let pb = ProgressBar::new_spinner();
            pb.set_style(
                ProgressStyle::with_template("{prefix} {spinner} ({elapsed})")
                    .unwrap()
                    .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏"),
            );
            pb.set_prefix(prefix.to_string());
            pb
        }
    }
}

fn run_ffmpeg_with_progress(
    input: &str,
    start: Option<&str>,
    duration: Option<&str>,
    extra_args: &[&str],
    output: &str,
    pb: &ProgressBar,
) -> Result<(), AppError> {
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-y");
    if let Some(s) = start {
        cmd.args(["-ss", s]);
    }
    if let Some(d) = duration {
        cmd.args(["-t", d]);
    }
    cmd.args(["-i", input]);
    cmd.args(extra_args);
    cmd.args(["-progress", "pipe:1", "-nostats"]);
    cmd.arg(output);
    cmd.stdout(Stdio::piped()).stderr(Stdio::null());

    let mut child = cmd.spawn()?;
    let stdout = child.stdout.take().unwrap();
    for line in BufReader::new(stdout).lines().map_while(Result::ok) {
        if let Some(val) = line.strip_prefix("out_time_us=") {
            if let Ok(us) = val.trim().parse::<u64>() {
                pb.set_position(us);
            }
        }
    }
    let status = child.wait()?;
    if !status.success() {
        return Err(AppError::FfmpegFailed("调色板生成失败".into()));
    }
    Ok(())
}

fn run_ffmpeg_palette_with_progress(
    input: &str,
    start: Option<&str>,
    duration: Option<&str>,
    palette: &str,
    vf: &str,
    output: &str,
    pb: &ProgressBar,
) -> Result<(), AppError> {
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-y");
    if let Some(s) = start {
        cmd.args(["-ss", s]);
    }
    if let Some(d) = duration {
        cmd.args(["-t", d]);
    }
    cmd.args(["-i", input]);
    cmd.args(["-i", palette]);
    cmd.args(["-an", "-lavfi", vf]);
    cmd.args(["-progress", "pipe:1", "-nostats"]);
    cmd.arg(output);
    cmd.stdout(Stdio::piped()).stderr(Stdio::null());

    let mut child = cmd.spawn()?;
    let stdout = child.stdout.take().unwrap();
    for line in BufReader::new(stdout).lines().map_while(Result::ok) {
        if let Some(val) = line.strip_prefix("out_time_us=") {
            if let Ok(us) = val.trim().parse::<u64>() {
                pb.set_position(us);
            }
        }
    }
    let status = child.wait()?;
    if !status.success() {
        return Err(AppError::FfmpegFailed("GIF 生成失败".into()));
    }
    Ok(())
}

fn check_ffmpeg() -> Result<(), AppError> {
    Command::new("ffmpeg")
        .arg("-version")
        .output()
        .map_err(|_| AppError::FfmpegNotFound)?;
    Ok(())
}

fn resolve_output(input: &str, output: Option<&str>) -> PathBuf {
    match output {
        Some(o) => PathBuf::from(o),
        None => {
            let p = Path::new(input);
            let stem = p.file_stem().unwrap_or_default();
            p.with_file_name(stem).with_extension("gif")
        }
    }
}
