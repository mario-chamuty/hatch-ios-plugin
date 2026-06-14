//! `hatch-ios` — the Mac-free iOS build/sign/publish plugin for the `hatch` CLI.
//!
//! Invoked either as `hatch ios <subcommand>` (the `hatch` core CLI discovers
//! this binary on PATH / `~/.hatch/plugins/bin` and execs it) or directly as
//! `hatch-ios <subcommand>`. It answers `--hatch-manifest` with JSON describing
//! its subcommands so core can list it under `hatch --help`.

use clap::Parser;
use hatch_ios::{cli, IosCommands};

#[derive(Parser)]
#[command(
    name = "hatch-ios",
    bin_name = "hatch ios",
    version,
    about = "Build & sign iOS apps without a Mac, and manage App Store Connect"
)]
struct Cli {
    #[command(subcommand)]
    command: IosCommands,
}

#[tokio::main]
async fn main() {
    // The manifest probe is not a clap subcommand; answer it before parsing.
    if std::env::args().any(|a| a == hatch_plugin_api::manifest::MANIFEST_FLAG) {
        print!("{}", hatch_ios::manifest().to_json());
        return;
    }

    let cli = Cli::parse();
    if let Err(e) = cli::execute(cli.command).await {
        eprintln!("Error: {e:#}");
        std::process::exit(1);
    }
}
