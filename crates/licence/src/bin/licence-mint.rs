//! Mint a Batchmark licence key locally, using the same format as the licence service.
//!
//! The Ed25519 seed comes from `LICENCE_SIGNING_KEY` (base64url, 32 bytes). The key is printed to
//! stdout and nothing else, so it can be piped or redirected.
//!
//! ```text
//! licence-mint --email buyer@example.com [--session cs_test_...] [--days 365] [--no-expiry]
//! ```

use std::process::ExitCode;

use batchmark_licence::{sign, signing_key, Claims};

const DEFAULT_DAYS: u64 = 365;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("licence-mint: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let email = flag(&args, "--email")?.to_string();
    let session = optional(&args, "--session").unwrap_or("local").to_string();
    let tier = optional(&args, "--tier").unwrap_or("pro").to_string();
    let days = match optional(&args, "--days") {
        Some(value) => value
            .parse::<u64>()
            .map_err(|_| format!("bad --days {value:?}"))?,
        None => DEFAULT_DAYS,
    };
    let seed = std::env::var("LICENCE_SIGNING_KEY")
        .map_err(|_| "LICENCE_SIGNING_KEY is not set (base64url Ed25519 seed)".to_string())?;
    let signing_key = signing_key(&seed).map_err(|error| error.to_string())?;

    let issued_at = batchmark_licence::now();
    let expires_at = if args.iter().any(|argument| argument == "--no-expiry") || days == 0 {
        None
    } else {
        Some(issued_at + days * 86_400)
    };
    let claims = Claims::new(tier, email, session, issued_at, expires_at);
    let key = sign(&claims, &signing_key).map_err(|error| error.to_string())?;
    println!("{key}");
    Ok(())
}

fn flag<'a>(args: &'a [String], name: &str) -> Result<&'a str, String> {
    optional(args, name).ok_or_else(|| format!("missing {name}"))
}

fn optional<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|argument| argument == name)
        .and_then(|index| args.get(index + 1))
        .map(String::as_str)
}
