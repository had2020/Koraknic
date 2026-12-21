use ed25519_dalek::SigningKey;

pub fn generate_new_signing_key() -> SigningKey {
    let mut csprng = rand::rng();
    SigningKey::generate(&mut csprng)
}
