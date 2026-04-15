# video2gif

一个用 Rust 编写的命令行视频转 GIF 工具，基于 ffmpeg 两步调色板法生成高质量 GIF。

## 依赖

需要系统已安装 [ffmpeg](https://ffmpeg.org/download.html) 并在 PATH 中。

## 安装

从 [Releases](https://github.com/jiuyue1123/video2gif/releases) 下载对应平台的二进制文件，或从源码构建：

```bash
cargo install --path .
```

## 用法

```bash
video2gif [OPTIONS] --input <INPUT>
```

## 参数

| 参数         | 短参数 | 说明                           | 默认值     |
| ------------ | ------ | ------------------------------ | ---------- |
| `--input`    | `-i`   | 输入视频文件路径               | 必填       |
| `--output`   | `-o`   | 输出 GIF 文件路径              | 与输入同名 |
| `--start`    | `-s`   | 开始时间（HH:MM:SS 或秒数）    | 从头开始   |
| `--duration` | `-d`   | 持续时长（HH:MM:SS 或秒数）    | 到结尾     |
| `--fps`      | `-f`   | 输出帧率                       | 15         |
| `--width`    | `-w`   | 输出宽度（像素，高度等比缩放） | 480        |
| `--quality`  | `-q`   | 输出质量 1-100                 | 80         |

## 示例

```bash
# 基本转换
video2gif -i input.mp4

# 截取片段，指定输出路径
video2gif -i input.mp4 -o output.gif -s 00:00:10 -d 5

# 自定义帧率、宽度和质量
video2gif -i input.mp4 --fps 20 --width 640 --quality 90
```

## 构建

```bash
cargo build --release
```
