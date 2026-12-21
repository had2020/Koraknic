use ed25519_dalek::{
    Signature, Signer, SigningKey, Verifier, VerifyingKey, ed25519::SignatureEncoding,
};

/// These are wrapper functions for my own ease of use
pub fn wrapper_generate_new_signing_key() -> (SigningKey, VerifyingKey) {
    let mut csprng = rand::rng();
    let sign_key = SigningKey::generate(&mut csprng);
    return (sign_key.clone(), sign_key.verifying_key());
}

pub fn wrapper_sign_buffer(pri_key: SigningKey, buf: Vec<u8>) -> Signature {
    let sig = pri_key.sign(buf.as_slice());
    return sig;
}

pub fn wrapper_verify_buffer(pub_key: VerifyingKey, buf: Vec<u8>, sig: Signature) -> bool {
    pub_key.verify(buf.as_slice(), &sig).is_ok()
}

/*
pub fn setup_private_key() -> ([u8; 32], [u8; 32]) {
    let mut keypair: ([u8; 32], [u8; 32]);
    if std::fs::exists("korak_keypair.pub").expect("Failed to read korak_pri.pub with std::fs!") {
        ...
    } else {
        let keypair = wrapper_generate_new_signing_key();
        let pri_key = keypair.0.as_bytes();
        let pub_key = keypair.1.as_bytes();
        keypair = (pri_key, pub_key);
    }
    return keypair;
}*/
