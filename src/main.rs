//! CLI to read and set macOS built-in display brightness and keyboard backlight.

mod macos;

use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use clap_complete::{Shell, generate};

#[derive(Parser)]
#[command(about = "Get or set macOS built-in display brightness and keyboard backlight")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Read brightness (defaults to both display and keyboard).
    #[command(alias = "g")]
    Get { target: Option<Target> },
    /// Set brightness (0.0 to 1.0).
    #[command(alias = "s")]
    Set {
        target: Target,
        #[arg(value_parser = parse_level, allow_hyphen_values = true)]
        value: f32,
    },
    /// Generate shell completion script to stdout.
    #[command(alias = "c")]
    Completions { shell: Shell },
}

#[derive(Copy, Clone, ValueEnum)]
enum Target {
    #[value(alias = "d")]
    Display,
    #[value(alias = "k")]
    Keyboard,
}

fn parse_level(s: &str) -> Result<f32, String> {
    let v: f32 = s.parse().map_err(|_| format!("invalid number: {s}"))?;
    // `RangeInclusive::contains` returns false for NaN and ±inf.
    (0.0..=1.0)
        .contains(&v)
        .then_some(v)
        .ok_or_else(|| "value must be between 0.0 and 1.0".into())
}

fn main() -> Result<(), String> {
    match Cli::parse().command {
        Command::Get { target } => {
            if matches!(target, None | Some(Target::Display)) {
                let (id, level) = macos::display::get()?;
                println!("Display 0x{id:08x}: {level:.4}");
            }
            // External display printing (disabled for now):
            // for d in macos::display::get_all()? {
            //     let kind = if d.builtin { "built-in" } else { "external" };
            //     match d.brightness {
            //         Ok(level) => println!("Display 0x{:08x} ({kind}): {level:.4}", d.id),
            //         Err(rc) => println!("Display 0x{:08x} ({kind}): error {rc}", d.id),
            //     }
            // }
            if matches!(target, None | Some(Target::Keyboard)) {
                let level = macos::keyboard::get()?;
                println!("Keyboard (id={}): {level:.4}", macos::keyboard::BUILTIN_ID);
            }
        }
        Command::Set {
            target: Target::Display,
            value,
        } => {
            let (id, actual) = macos::display::set(value)?;
            println!("Display 0x{id:08x}: {actual:.4}");
        }
        Command::Set {
            target: Target::Keyboard,
            value,
        } => {
            let actual = macos::keyboard::set(value)?;
            println!("Keyboard (id={}): {actual:.4}", macos::keyboard::BUILTIN_ID);
        }
        Command::Completions { shell } => {
            let mut cmd = Cli::command();
            let name = cmd.get_name().to_owned();
            generate(shell, &mut cmd, name, &mut std::io::stdout());
        }
    }
    Ok(())
}
