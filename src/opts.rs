use std::path::Path;
use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "rcli", version, author)]
pub struct Opts {
    #[command(subcommand)]
    pub cmd: SubCommand
}

#[derive(Debug, Parser)]
pub struct CsvOpts {
    /**
    short 和 long 分别用于设置短选项和长选项 例如：短选项 -i、-o、-d 长选项 --input、--output、--delimiter
    default_value 接收字符串字面量
    default_value_t 接收真正的目标类型值
    */
    #[arg(short, long, value_parser = verify_input_file)]
    pub input: String,

    #[arg(short, long, default_value = "output.json")]
    pub output: String,

    #[arg(short, long, default_value_t = 't')]
    pub delimiter: char,

    // header 的 short 这里面会与默认的 -h 冲突，因此只保留长选项
    #[arg(long, default_value_t = true)]
    pub header: bool,
}

#[derive(Debug, Parser)]
pub enum SubCommand{
    #[command(name="csv", about = "Covert CSV to JSON")]
    Csv(CsvOpts)
}

fn verify_input_file (file_path: &str)-> anyhow::Result<String, &'static str> {
    if Path::new(file_path).exists() {
        Ok(file_path.into())
    } else {
        Err("File does not exist!!!")
    }
}