//! Generate man pages for the Apollo CLI
//!
//! Run with: cargo run --example gen_manpages
//!
//! This will generate man pages in the ./man directory from the real CLI
//! definition in src/cli/commands.rs, so they never drift from `--help`.

#[allow(dead_code)]
#[path = "../src/cli/commands.rs"]
mod commands;

use clap::CommandFactory;
use clap_mangen::Man;
use std::fs;
use std::path::Path;

fn main() -> std::io::Result<()> {
    let out_dir = Path::new("man");
    fs::create_dir_all(out_dir)?;

    let cmd = commands::Cli::command();

    // Generate main man page
    let mut buffer: Vec<u8> = Default::default();
    Man::new(cmd.clone()).render(&mut buffer)?;
    fs::write(out_dir.join("apollo.1"), buffer)?;
    println!("Generated man/apollo.1");

    // Generate man pages for subcommands
    for subcommand in cmd.get_subcommands() {
        let name = subcommand.get_name();
        let mut buffer: Vec<u8> = Default::default();
        Man::new(subcommand.clone()).render(&mut buffer)?;
        fs::write(out_dir.join(format!("apollo-{}.1", name)), buffer)?;
        println!("Generated man/apollo-{}.1", name);
    }

    println!("\nMan pages generated in ./man/");
    println!("Install with: ./install-man.sh");

    Ok(())
}
