mod cli;
mod converter;
mod error;

use clap::Parser;
use cli::Cli;

fn main() {
    let args = Cli::parse();

    println!("正在转换: {} ...", args.input);

    match converter::convert(&args) {
        Ok(output) => println!("转换完成: {}", output.display()),
        Err(e) => {
            eprintln!("错误: {}", e);
            std::process::exit(1);
        }
    }
}
