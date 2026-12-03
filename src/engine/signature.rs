use hmac::{Hmac, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

/// Returns `sha256=<hex>` over the raw body.
pub fn sign(secret: &str, body: &[u8]) -> String {
    let mut mac =
        Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("hmac accepts any key length");
    mac.update(body);
    format!("sha256={}", hex::encode(mac.finalize().into_bytes()))
}

pub fn verify(secret: &str, body: &[u8], header: &str) -> bool {
    sign(secret, body)
        .as_bytes()
        .ct_eq(header.trim().as_bytes())
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_and_verifies() {
        let signature = sign("secret", b"{\"a\":1}");
        assert!(signature.starts_with("sha256="));
        assert!(verify("secret", b"{\"a\":1}", &signature));
        assert!(!verify("secret", b"{\"a\":2}", &signature));
        assert!(!verify("other", b"{\"a\":1}", &signature));
        assert!(!verify("secret", b"{\"a\":1}", ""));
    }
}
