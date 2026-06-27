use super::super::adapters;
use super::super::error;
use super::super::helpers;

use arboard::Clipboard;
use std::thread;
use std::time::Duration;
use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader, Write},
    path::Path,
};

const THREAD_SLEEP_TIME_IN_MILISECOND: u64 = 100;

pub fn collect_env(path: &str) -> Result<HashMap<String, String>, error::index::EnvxError> {
    let mut env_map: HashMap<String, String> = HashMap::new();

    let path = Path::new(path);
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    for (index, line) in reader.lines().enumerate() {
        let line = line?;

        if line.starts_with("#") || line.starts_with("!") || line.is_empty() {
            continue;
        }

        let (key, value) = match line.split_once("=") {
            Some((key, value)) => (key, value),
            None => return Err(error::index::EnvxError::MalformedEnvError(index)),
        };

        env_map.entry(key.to_string()).or_insert(value.to_string());
    }

    Ok(env_map)
}

pub fn redact_env<'a>(
    collect: &'a mut HashMap<String, String>,
    path: &str,
) -> Result<(), error::index::EnvxError> {
    if helpers::index::is_file_redacted(path) {
        return Err(error::index::EnvxError::AlreadyRedactedError);
    }

    for (_, value) in collect.iter_mut() {
        match adapters::crypto::encrypt(value.clone()) {
            Err(e) => println!("Something went wrong, {:?}", e),
            Ok(encrypted_val) => {
                *value = encrypted_val;
            }
        }
    }

    let path = Path::new(path);
    let mut file = File::create(path)?;

    let redacted_content = helpers::index::hash_map_to_bytes(collect.clone());
    file.write(b"!redacted\n\n")?;
    file.write_all(&redacted_content)?;

    Ok(())
}

pub fn unredact_env<'a>(
    collect: &'a mut HashMap<String, String>,
    path: &str,
) -> Result<(), error::index::EnvxError> {
    for (_, value) in collect.iter_mut() {
        match adapters::crypto::decrypt(value.clone()) {
            Err(err) => return Err(error::index::EnvxError::Crypto(err)),
            Ok(encrypted_val) => {
                *value = encrypted_val;
            }
        }
    }

    let path = Path::new(path);
    let mut file = File::create(path)?;

    let redacted_content = helpers::index::hash_map_to_bytes(collect.clone());

    file.write_all(&redacted_content)?;

    Ok(())
}

pub fn show_env(
    content: HashMap<String, String>,
    var: String,
    path: &str,
) -> Result<(), error::index::EnvxError> {
    match content.get(&var) {
        Some(val) => {
            if !helpers::index::is_file_redacted(path) {
                println!("{var}={val}");
                return Ok(());
            }

            match adapters::crypto::decrypt(val.to_string()) {
                Err(_) => return Err(error::index::EnvxError::EnvVarNotFoundError(var)),
                Ok(plain_text) => {
                    println!("{var}={plain_text}");
                    Ok(())
                }
            }
        }
        None => {
            println!("Error: env var {var} not found");
            std::process::exit(1)
        }
    }
}

pub fn pick_env(
    content: HashMap<String, String>,
    var: String,
    path: &str,
    clipboard: &mut Clipboard,
) -> Result<(), error::index::EnvxError> {
    match content.get(&var) {
        Some(val) => {
            if !helpers::index::is_file_redacted(path) {
                println!("{var}={val}");
                match clipboard.set_text(val.to_string()) {
                    Err(err) => return Err(error::index::EnvxError::from(err)),
                    Ok(()) => {
                        println!("Copied {var} to clipboard!!");
                        thread::sleep(Duration::from_millis(THREAD_SLEEP_TIME_IN_MILISECOND));
                        return Ok(());
                    }
                };
            }

            match adapters::crypto::decrypt(val.to_string()) {
                Err(_) => return Err(error::index::EnvxError::EnvVarNotFoundError(var)),
                Ok(plain_text) => {
                    match clipboard.set_text(plain_text.to_string()) {
                        Err(err) => return Err(error::index::EnvxError::from(err)),
                        Ok(()) => {
                            println!("Copied {var} to clipboard!!");
                            thread::sleep(Duration::from_millis(THREAD_SLEEP_TIME_IN_MILISECOND));
                            return Ok(());
                        }
                    };
                }
            }
        }
        None => {
            println!("Error: env var {var} not found");
            std::process::exit(1)
        }
    }
}
