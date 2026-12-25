use std::{collections::HashMap, path::PathBuf};

use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "ectool",
    about = "EffectCraft project patcher with TOML recipes"
)]
pub struct Cli {
    #[command(subcommand)]
    pub cmd: Cmd,
}

#[derive(Subcommand)]
pub enum Cmd {
    Preset {
        #[command(subcommand)]
        cmd: PresetCmd,
    },
}

#[derive(Subcommand)]
pub enum PresetCmd {
    Apply(ApplyArgs),
}

#[derive(Args)]
pub struct ApplyArgs {
    #[arg(long)]
    pub output: Option<PathBuf>,
    #[arg(long)]
    pub stdout: bool,

    pub base: PathBuf,
    pub recipe: PathBuf,

    #[arg(short = 'i', long = "input", num_args = 2, value_names = ["NAME", "VALUE"], action = clap::ArgAction::Append)]
    pub inputs: Vec<String>,
}

impl ApplyArgs {
    // clap does the lone key checking
    pub fn input_pairs(&self) -> HashMap<String, String> {
        let mut it = self.inputs.clone().into_iter();
        let mut out = HashMap::with_capacity(it.len() / 2);

        while let (Some(k), Some(v)) = (it.next(), it.next()) {
            out.insert(k, v);
        }

        out
    }
}
