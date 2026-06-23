use orion::{aead, kex::SecretKey};

const SECRET: &[u8; 32] = b"top-secret-key-must-be-32bytes!!";

pub fn encrypt(plan_text: String) -> Result<String, orion::errors::UnknownCryptoError> {
    let secret_key = SecretKey::from_slice(SECRET)?;

    let cipher_bytes = aead::seal(&secret_key, plan_text.as_bytes())?;

    let hex_string = cipher_bytes.iter().map(|b| format!("{:02x}", b)).collect();
    Ok(hex_string)
}

#[allow(dead_code)]
pub fn decrypt(cipher_text: String) -> Result<String, orion::errors::UnknownCryptoError> {
    let secret_key = SecretKey::from_slice(SECRET)?;

    if cipher_text.len() % 2 != 0 {
        return Err(orion::errors::UnknownCryptoError);
    }
    let mut cipher_bytes = Vec::with_capacity(cipher_text.len() / 2);
    for i in (0..cipher_text.len()).step_by(2) {
        let byte = u8::from_str_radix(&cipher_text[i..i + 2], 16)
            .map_err(|_| orion::errors::UnknownCryptoError)?;
        cipher_bytes.push(byte);
    }

    let plain_bytes = aead::open(&secret_key, &cipher_bytes)?;

    match String::from_utf8(plain_bytes) {
        Err(_) => panic!("Error: cannot convert decrypted_bytes to String"),
        Ok(pain_text) => Ok(pain_text),
    }
}
