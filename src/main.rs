// src/main.rs
use clap::Parser;
use conf_lang_v27::translate_to_yaml;
use std::fs;
use std::path::PathBuf;
use std::process;

/// Инструмент командной строки для учебного конфигурационного языка (Вариант №27).
#[derive(Parser, Debug)]
#[command(name = "cfg_lang_v27", about = "Translates config language v27 to YAML")]
struct CliArgs {
    /// Путь к входному файлу конфигурации.
    #[arg(short = 'i', long = "input")]
    input: PathBuf,

    /// Путь к выходному YAML-файлу.
    #[arg(short = 'o', long = "output")]
    output: PathBuf,
}

fn run_cli(args: CliArgs) -> Result<(), String> {
    let source = fs::read_to_string(&args.input)
        .map_err(|err| format!("Failed to read '{}': {err}", args.input.display()))?;
    let yaml_out = translate_to_yaml(&source)?;
    fs::write(&args.output, yaml_out)
        .map_err(|err| format!("Failed to write '{}': {err}", args.output.display()))?;
    Ok(())
}

fn main() {
    let args = CliArgs::parse();
    if let Err(err) = run_cli(args) {
        eprintln!("{err}");
        process::exit(1);
    }
}