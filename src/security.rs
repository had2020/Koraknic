use ed25519_dalek::{
    Signature, Signer, SigningKey, Verifier, VerifyingKey, ed25519::SignatureEncoding,
};

/// These are wrapper functions for my own ease of use
fn wrapper_generate_new_signing_key() -> (SigningKey, VerifyingKey) {
    let mut csprng = rand::rng();
    let sign_key = SigningKey::generate(&mut csprng);
    return (sign_key.clone(), sign_key.verifying_key());
}

fn wrapper_sign_buffer(pri_key: SigningKey, buf: Vec<u8>) -> Signature {
    let sig = pri_key.sign(buf.as_slice());
    return sig;
}

fn wrapper_verify_buffer(pub_key: VerifyingKey, buf: Vec<u8>, sig: Signature) -> bool {
    pub_key.verify(buf.as_slice(), &sig).is_ok()
}

const PRI_KEY_PATH: &str = "korak_pri_key.pub";
const PUB_KEY_PATH: &str = "korak_pub_key.pub";

pub fn setup_private_key() -> ([u8; 32], [u8; 32]) {
    if std::fs::exists(PRI_KEY_PATH).unwrap_or(false)
        && std::fs::exists(PUB_KEY_PATH).unwrap_or(false)
    {
        let raw_pri_key = std::fs::read(PRI_KEY_PATH).expect("Failed to read private key file");
        let raw_pub_key = std::fs::read(PUB_KEY_PATH).expect("Failed to read public key file");
        let pri_key: [u8; 32] = raw_pri_key.try_into().expect("Invalid private key length");
        let pub_key: [u8; 32] = raw_pub_key.try_into().expect("Invalid public key length");
        (pri_key, pub_key)
    } else {
        let raw_signing_key = wrapper_generate_new_signing_key();
        let pri_key = *raw_signing_key.0.as_bytes();
        let pub_key = *raw_signing_key.1.as_bytes();
        std::fs::write(PRI_KEY_PATH, &pri_key).expect("Failed to write private key");
        std::fs::write(PUB_KEY_PATH, &pub_key).expect("Failed to write public key");
        (pri_key, pub_key)
    }
}

pub fn setup_public_key() -> [u8; 32] {
    if std::fs::exists(PUB_KEY_PATH).unwrap_or(false) {
        let raw_pub_key = std::fs::read(PUB_KEY_PATH).expect("Failed to read public key file");
        let pub_key: [u8; 32] = raw_pub_key.try_into().expect("Invalid public key length");
        pub_key
    } else {
        let raw_signing_key = wrapper_generate_new_signing_key();
        let pub_key = *raw_signing_key.1.as_bytes();
        std::fs::write(PUB_KEY_PATH, &pub_key).expect("Failed to write public key");
        pub_key
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_setup_private_key_generates_keys_when_files_missing() {
        let _ = fs::remove_file(PRI_KEY_PATH);
        let _ = fs::remove_file(PUB_KEY_PATH);

        let (pri, pub_key) = setup_private_key();

        assert!(
            fs::exists(PRI_KEY_PATH).unwrap(),
            "Private key file should exist"
        );
        assert!(
            fs::exists(PUB_KEY_PATH).unwrap(),
            "Public key file should exist"
        );
        assert_eq!(pri.len(), 32);
        assert_eq!(pub_key.len(), 32);

        let _ = fs::remove_file(PRI_KEY_PATH);
        let _ = fs::remove_file(PUB_KEY_PATH);
    }

    #[test]
    fn test_setup_private_key_returns_valid_keys_for_signing_verification() {
        let _ = fs::remove_file(PRI_KEY_PATH);
        let _ = fs::remove_file(PUB_KEY_PATH);

        let (pri, _pub_key) = setup_private_key();
        let signing_key: SigningKey = pri.into();
        let verifying_key = signing_key.verifying_key();

        let message = b"test message".to_vec();
        let signature = signing_key.sign(message.as_slice());

        assert!(verifying_key.verify(message.as_slice(), &signature).is_ok());

        let _ = fs::remove_file(PRI_KEY_PATH);
        let _ = fs::remove_file(PUB_KEY_PATH);
    }

    #[test]
    fn test_setup_public_key_can_verify_signed_data() {
        let _ = fs::remove_file(PRI_KEY_PATH);
        let _ = fs::remove_file(PUB_KEY_PATH);

        let (pri_key, _) = setup_private_key();
        let signing_key: SigningKey = pri_key.into();
        let message = b"test message for cross-verification".to_vec();
        let signature = signing_key.sign(message.as_slice());
        assert!(
            signing_key
                .verifying_key()
                .verify(message.as_slice(), &signature)
                .is_ok()
        );

        let pub_key = setup_public_key();
        let pub_signing_key: SigningKey = pub_key.into();
        let verifying_key = pub_signing_key.verifying_key();
        assert!(verifying_key.verify(message.as_slice(), &signature).is_ok());

        let _ = fs::remove_file(PRI_KEY_PATH);
        let _ = fs::remove_file(PUB_KEY_PATH);
    }
}
