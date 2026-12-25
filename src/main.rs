mod cli;

use std::{fs, io::Write, path};

use anyhow::{Context, Result, anyhow};
use clap::Parser;
use ectool::preset::Preset;

use crate::cli::{Cli, Cmd, PresetCmd};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.cmd {
        Cmd::Preset { cmd } => {
            handle_preset_cmd(cmd)?;
        }
    }

    Ok(())
}

fn handle_preset_cmd(cmd: PresetCmd) -> Result<()> {
    match cmd {
        PresetCmd::Apply(args) => {
            let base = fs::canonicalize(&args.base)?;
            let recipe = fs::canonicalize(&args.recipe)?;

            let preset = Preset::load(&base, &recipe)?;
            let result = preset.apply(args.input_pairs())?;

            let output = serde_json::to_string_pretty(&result)?;

            if args.stdout {
                println!("{}", &output);
            }

            if let Some(path) = args.output {
                let parent = path.parent().unwrap_or(path::Path::new("."));
                let file_name = path
                    .file_name()
                    .ok_or_else(|| anyhow!("invalid path: {:?}", path))?;

                let path = fs::canonicalize(parent)
                    .with_context(|| format!("path '{:?}' does not exist", parent))?
                    .join(file_name);
                let mut file = fs::File::create_new(path)?;

                file.write_all(output.as_bytes())?;
            }
        }
    }

    Ok(())
}
