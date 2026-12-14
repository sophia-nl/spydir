use std::path::PathBuf;

use clap::Parser;

#[derive(Clone)]
pub struct TargetDir(pub PathBuf);

#[derive(Parser)]
pub struct Args {
    #[arg(long, short)]
    pub full: bool,
    #[arg(value_parser = parse_path)]
    pub target_dir: TargetDir,
}

fn parse_path(input: &str) -> Result<TargetDir, String> {
    let path: PathBuf = PathBuf::from(input).components().collect();
    if path.is_dir() {
        Ok(TargetDir(path))
    } else {
        Err(format!("'{}' was not a valid directory path.", input))
    }
}
