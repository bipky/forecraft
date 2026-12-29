mod blizzard;
mod commodities;
mod compare;
mod inspect;

use std::path::Path;
use std::process::ExitCode;

use blizzard::Saved;

const USAGE: &str = "\
usage:
  forecraft snapshot         download the EU commodities snapshot into snapshots/
  forecraft inspect <file>   print stats for a saved snapshot
  forecraft compare <old> <new>
                             check how lot ids change between two snapshots";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["snapshot"] => snapshot(),
        ["inspect", file] => inspect::run(Path::new(file)),
        ["compare", old, new] => compare::run(Path::new(old), Path::new(new)),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn snapshot() -> blizzard::Result<()> {
    // A missing .env is fine: the variables may come from the environment.
    dotenvy::dotenv().ok();
    let id = env_var("BLIZZARD_CLIENT_ID")?;
    let secret = env_var("BLIZZARD_CLIENT_SECRET")?;

    let token = blizzard::fetch_token(&id, &secret)?;
    match blizzard::save_commodities(&token, Path::new("snapshots"))? {
        Saved::New(path, bytes) => {
            println!("saved {} ({:.1} MB)", path.display(), bytes as f64 / 1e6)
        }
        Saved::AlreadyHave(path) => println!("unchanged, already have {}", path.display()),
    }
    Ok(())
}

fn env_var(name: &str) -> blizzard::Result<String> {
    match std::env::var(name) {
        Ok(v) if !v.is_empty() => Ok(v),
        _ => Err(format!("{name} is not set (see .env.example)").into()),
    }
}
