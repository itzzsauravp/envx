use super::super::adapters;
use super::super::helpers;

use std::{
    collections::HashMap,
    fs::File,
    io::{self, BufRead, BufReader, Write},
    path::Path,
};

pub fn collect_env(path: &str) -> io::Result<HashMap<String, String>> {
    let mut env_map: HashMap<String, String> = HashMap::new();

    let path = Path::new(path);
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;

        if line.starts_with("#") || line.starts_with("!") || line.is_empty() {
            continue;
        }

        let (key, value) = line.split_once("=").unwrap(); // TODO: care for runtime error later;

        env_map.entry(key.to_string()).or_insert(value.to_string());
    }

    Ok(env_map)
}

pub fn redact_env<'a>(collect: &'a mut HashMap<String, String>, path: &str) -> io::Result<()> {
    // done redact the file if already redacted
    if helpers::index::is_file_redacted(path) {
        println!("File at ${} has already been redacted", path);
        std::process::exit(1)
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
    file.write(b"!redacted\n\n")?; // to indicate is the file is already redacted
    file.write_all(&redacted_content)?;

    Ok(())
}

pub fn unredact_env<'a>(collect: &'a mut HashMap<String, String>, path: &str) -> io::Result<()> {
    for (_, value) in collect.iter_mut() {
        match adapters::crypto::decrypt(value.clone()) {
            Err(e) => println!("Something went wrong, {:?}", e),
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

pub fn show_env(content: HashMap<String, String>, var: String, path: &str) {
    match content.get(&var) {
        Some(val) => {
            if !helpers::index::is_file_redacted(path) {
                println!("{var}={val}");
                return;
            }

            match adapters::crypto::decrypt(val.to_string()) {
                Err(_) => {}
                Ok(plain_text) => {
                    println!("{var}={plain_text}")
                }
            }
        }
        None => {
            println!("Error: env var {var} not found");
            std::process::exit(1)
        }
    }
}
