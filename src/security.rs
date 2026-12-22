use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};

const PRI_KEY_PATH: &str = "korak_pri_key.key";
const PUB_KEY_PATH: &str = "korak_pub_key.pub";

/// First item of the trible is pri_key, second is pub_key.
#[inline]
pub fn generate_keypair_bytes() -> ([u8; 32], [u8; 32]) {
    let mut csprng = rand::rng();
    let sign_key = SigningKey::generate(&mut csprng);
    let pri_bytes = sign_key.to_bytes();
    let pub_bytes = sign_key.verifying_key().to_bytes();
    (pri_bytes, pub_bytes)
}

/// Returns a signture buffer to send alongside the data buffer.
#[inline]
pub fn sign_buffer(pri_key: &[u8; 32], buf: &[u8]) -> [u8; 64] {
    let signing_key = SigningKey::from_bytes(pri_key);
    signing_key.sign(buf).to_bytes()
}

#[inline]
pub fn verify_buffer(pub_key: &[u8; 32], buf: &[u8], sig: &[u8; 64]) -> bool {
    let Ok(verifying_key) = VerifyingKey::from_bytes(pub_key) else {
        return false;
    };
    let signature = Signature::from_bytes(sig);
    verifying_key.verify(buf, &signature).is_ok()
}

/// First item of the trible is pri_key, second is pub_key.
pub fn setup_private_key() -> ([u8; 32], [u8; 32]) {
    if let (Ok(raw_pri), Ok(raw_pub)) = (std::fs::read(PRI_KEY_PATH), std::fs::read(PUB_KEY_PATH)) {
        let pri_key: [u8; 32] = raw_pri.try_into().expect("Invalid private key length");
        let pub_key: [u8; 32] = raw_pub.try_into().expect("Invalid public key length");
        (pri_key, pub_key)
    } else {
        let (pri_key, pub_key) = generate_keypair_bytes();
        std::fs::write(PRI_KEY_PATH, pri_key).expect("Failed to write private key");
        std::fs::write(PUB_KEY_PATH, pub_key).expect("Failed to write public key");
        (pri_key, pub_key)
    }
}

// Returns public key.
pub fn setup_public_key() -> [u8; 32] {
    let raw_pub_key = std::fs::read(PUB_KEY_PATH).expect("Failed to read public key file");
    raw_pub_key.try_into().expect("Invalid public key length")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::Mutex;

    static FILE_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn test_setup_private_key_generates_keys_when_files_missing() {
        let _guard = FILE_LOCK.lock().unwrap();
        let _ = fs::remove_file(PRI_KEY_PATH);
        let _ = fs::remove_file(PUB_KEY_PATH);

        let (pri, pub_key) = setup_private_key();

        assert!(fs::exists(PRI_KEY_PATH).unwrap());
        assert!(fs::exists(PUB_KEY_PATH).unwrap());
        assert_eq!(pri.len(), 32);
        assert_eq!(pub_key.len(), 32);

        let _ = fs::remove_file(PRI_KEY_PATH);
        let _ = fs::remove_file(PUB_KEY_PATH);
    }

    #[test]
    fn test_setup_public_key_can_verify_signed_data() {
        let _guard = FILE_LOCK.lock().unwrap();
        let _ = fs::remove_file(PRI_KEY_PATH);
        let _ = fs::remove_file(PUB_KEY_PATH);

        let (pri_key, _) = setup_private_key();
        let message = b"test message for cross-verification";
        let signature = sign_buffer(&pri_key, message);

        let pub_key = setup_public_key();
        assert!(verify_buffer(&pub_key, message, &signature));

        let _ = fs::remove_file(PRI_KEY_PATH);
        let _ = fs::remove_file(PUB_KEY_PATH);
    }
}
