use crate::commands::verify::VerifyArgs;
use crate::engine::project::Project;
use anyhow::Result;
use clap::Args;
use ignore::WalkBuilder;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

#[derive(Args)]
pub struct WatchArgs {
    /// Run as a background process.
    #[arg(long)]
    pub daemonize: bool,
    /// Port for editor communication.
    #[arg(long, default_value_t = 9876)]
    pub port: u16,
    /// Disable context injection.
    #[arg(long)]
    pub no_context: bool,
}

pub fn run(args: WatchArgs) -> Result<()> {
    let project = Project::discover_current()?;
    println!(
        "phasegate-daemon watching {} on localhost:{}{}",
        project.root.display(),
        args.port,
        if args.no_context {
            " without context injection"
        } else {
            ""
        }
    );
    if args.daemonize {
        println!("daemonize requested; running foreground in this portable build");
    }

    let mut last_seen = std::collections::HashMap::<PathBuf, std::time::SystemTime>::new();
    loop {
        for entry in WalkBuilder::new(&project.root)
            .hidden(false)
            .filter_entry(|entry| entry.file_name() != ".phasegate")
            .build()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().map(|ft| ft.is_file()).unwrap_or(false))
        {
            let path = entry.into_path();
            let modified = path.metadata()?.modified()?;
            if last_seen.get(&path).is_some_and(|seen| *seen == modified) {
                continue;
            }
            last_seen.insert(path.clone(), modified);
            let verify_args = VerifyArgs {
                filepath: path,
                phase: None,
                json: false,
                strict: false,
            };
            let _ = crate::commands::verify::run(verify_args);
        }
        thread::sleep(Duration::from_millis(750));
    }
}
