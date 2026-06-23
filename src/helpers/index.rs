use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub fn hash_map_to_bytes(env_map: HashMap<String, String>) -> Vec<u8> {
    let mut x = String::new();
    for (key, value) in env_map {
        x.push_str(&format!("{}={}\n", key, value));
    }
    x.into_bytes()
}

pub fn is_file_redacted(path: &str) -> bool {
    let path = Path::new(path);
    let file = File::open(path).expect("Error: Unable to open the file");
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line.expect("Error: cannot read lines from file");
        if line == "!redacted" {
            return true;
        }
    }

    false
}
