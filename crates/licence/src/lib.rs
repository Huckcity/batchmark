//! Offline Ed25519 licence keys for Batchmark Pro.
//!
//! A key is three dot-separated parts:
//!
//! ```text
//! BMK1.<base64url(payload JSON)>.<base64url(Ed25519 signature over "BMK1.<payload>")>
//! ```
//!
//! The payload is:
//!
//! ```text
//! {"v":1,"tier":"pro","email":"buyer@example.com","session":"cs_...","iat":1712345678,"exp":1743881678}
//! ```
//!
//! `exp` is optional; a key without it never expires. Verification needs only the public key
//! below, so a key works offline, in CI, and on a machine with no network.

use std::time::{SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};

/// The public half of the signing key. The private half lives only in the licence service and
/// the local issuance bin.
pub const PUBLIC_KEY: &str = "h8tzU24qynHmmF39v3MBcdl6KtCtOdK83YDelQQ0Jq4";

/// The first dot-separated part of every key.
pub const PREFIX: &str = "BMK1";

/// Stripe gives sandbox checkouts this prefix. A key signed for one is never a sale, so the live
/// public key does not accept it even though the signature is good.
const TEST_SESSION_PREFIX: &str = "cs_test_";

/// The payload version this build understands.
pub const PAYLOAD_VERSION: u32 = 1;

/// Why a key was rejected. Every message is a sentence a person can act on.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LicenceError {
    #[error("That is not a Batchmark licence key. Keys start with BMK1.")]
    Format,
    #[error("The key is damaged. Copy it again in full.")]
    Damaged,
    #[error("That key does not check out. Copy it again in full.")]
    Signature,
    #[error("That key is for a different version of Batchmark.")]
    Version,
    #[error("That licence expired on {0}. Buy a new one at batchmark.dev, or write to support@batchmark.dev.")]
    Expired(String),
    #[error("That key came from a test payment, so it does not unlock Batchmark Pro.")]
    TestPayment,
    #[error("The licence payload could not be encoded.")]
    Encode,
    #[error("The signing seed is not 32 base64url bytes.")]
    Seed,
    #[error("The licence payload is missing {0}.")]
    Missing(&'static str),
}

/// Result alias for licence operations.
pub type Result<T, E = LicenceError> = std::result::Result<T, E>;

/// The signed part of a licence key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claims {
    pub v: u32,
    pub tier: String,
    pub email: String,
    #[serde(default)]
    pub session: String,
    /// Issue time, unix seconds.
    pub iat: u64,
    /// Expiry, unix seconds; absent means the key never expires.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exp: Option<u64>,
}

impl Claims {
    /// Build a claim set for one purchase.
    pub fn new(
        tier: impl Into<String>,
        email: impl Into<String>,
        session: impl Into<String>,
        issued_at: u64,
        expires_at: Option<u64>,
    ) -> Self {
        Self {
            v: PAYLOAD_VERSION,
            tier: tier.into(),
            email: email.into(),
            session: session.into(),
            iat: issued_at,
            exp: expires_at,
        }
    }

    /// Whether the key is past its expiry at `at` (unix seconds).
    pub fn is_expired_at(&self, at: u64) -> bool {
        self.exp.is_some_and(|exp| at > exp)
    }
}

/// Strip whitespace and quotes that email clients and chat windows add around a pasted key.
pub fn clean_key(value: &str) -> String {
    value
        .chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '"' | '\'' | '<' | '>'))
        .collect()
}

/// The current unix time in seconds.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

/// Verify a key against the embedded Batchmark public key.
pub fn verify(key: &str) -> Result<Claims> {
    verify_at(key, PUBLIC_KEY, now())
}

/// Verify a key against a given public key at a given time. Tests and the licence service use
/// this directly; callers normally want [`verify`].
pub fn verify_at(key: &str, public_key: &str, at: u64) -> Result<Claims> {
    check(key, public_key, at, public_key == PUBLIC_KEY)
}

fn check(key: &str, public_key: &str, at: u64, refuse_test_payments: bool) -> Result<Claims> {
    let key = clean_key(key);
    let parts: Vec<&str> = key.split('.').collect();
    if parts.len() != 3 || parts[0] != PREFIX {
        return Err(LicenceError::Format);
    }
    let payload = URL_SAFE_NO_PAD
        .decode(parts[1])
        .map_err(|_| LicenceError::Damaged)?;
    let signature = URL_SAFE_NO_PAD
        .decode(parts[2])
        .map_err(|_| LicenceError::Damaged)?;
    let signature: [u8; 64] = signature.try_into().map_err(|_| LicenceError::Damaged)?;
    let public_key: [u8; 32] = URL_SAFE_NO_PAD
        .decode(public_key)
        .map_err(|_| LicenceError::Damaged)?
        .try_into()
        .map_err(|_| LicenceError::Damaged)?;
    let verifying_key = VerifyingKey::from_bytes(&public_key).map_err(|_| LicenceError::Damaged)?;
    let message = format!("{PREFIX}.{}", parts[1]);
    verifying_key
        .verify(message.as_bytes(), &Signature::from_bytes(&signature))
        .map_err(|_| LicenceError::Signature)?;

    let claims: Claims = serde_json::from_slice(&payload).map_err(|_| LicenceError::Damaged)?;
    if claims.v != PAYLOAD_VERSION {
        return Err(LicenceError::Version);
    }
    if claims.tier.trim().is_empty() {
        return Err(LicenceError::Missing("a tier"));
    }
    if claims.email.trim().is_empty() {
        return Err(LicenceError::Missing("an email address"));
    }
    if claims.is_expired_at(at) {
        return Err(LicenceError::Expired(format_date(
            claims.exp.unwrap_or_default(),
        )));
    }
    if refuse_test_payments && claims.session.starts_with(TEST_SESSION_PREFIX) {
        return Err(LicenceError::TestPayment);
    }
    Ok(claims)
}

/// Sign a claim set. Only the licence service (and the local `licence-mint` bin) needs this.
pub fn sign(claims: &Claims, signing_key: &SigningKey) -> Result<String> {
    let payload = serde_json::to_vec(claims).map_err(|_| LicenceError::Encode)?;
    let body = URL_SAFE_NO_PAD.encode(payload);
    let signature = signing_key.sign(format!("{PREFIX}.{body}").as_bytes());
    Ok(format!(
        "{PREFIX}.{body}.{}",
        URL_SAFE_NO_PAD.encode(signature.to_bytes())
    ))
}

/// Read a base64url Ed25519 seed (the 32-byte private key) from configuration.
pub fn signing_key(seed: &str) -> Result<SigningKey> {
    let seed = URL_SAFE_NO_PAD
        .decode(seed.trim())
        .map_err(|_| LicenceError::Seed)?;
    let seed: [u8; 32] = seed.try_into().map_err(|_| LicenceError::Seed)?;
    Ok(SigningKey::from_bytes(&seed))
}

/// The public half of a signing key, base64url encoded (the form [`PUBLIC_KEY`] uses).
pub fn public_key(signing_key: &SigningKey) -> String {
    URL_SAFE_NO_PAD.encode(signing_key.verifying_key().to_bytes())
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// The UTC day of a unix time in words, such as `15 January 2027`.
pub fn format_date(seconds: u64) -> String {
    let (year, month, day) = civil_date(seconds);
    format!("{day} {} {year}", MONTHS[month as usize - 1])
}

/// Format unix seconds as an RFC 3339 UTC timestamp without pulling in a date library.
pub fn format_unix(seconds: u64) -> String {
    let (year, month, day) = civil_date(seconds);
    let remainder = seconds % 86_400;
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        remainder / 3_600,
        remainder % 3_600 / 60,
        remainder % 60
    )
}

fn civil_date(seconds: u64) -> (i64, i64, i64) {
    let days = (seconds / 86_400) as i64;
    let shifted = days + 719_468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    };
    let year = if month <= 2 { year + 1 } else { year };
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_signing_key() -> SigningKey {
        SigningKey::from_bytes(&[7u8; 32])
    }

    fn test_claims(exp: Option<u64>) -> Claims {
        Claims::new(
            "pro",
            "buyer@example.com",
            "cs_test_demo",
            1_800_000_000,
            exp,
        )
    }

    fn minted(claims: &Claims) -> String {
        sign(claims, &test_signing_key()).expect("signing a test key")
    }

    #[test]
    fn accepts_a_fresh_key() {
        let claims = test_claims(Some(1_900_000_000));
        let key = minted(&claims);
        let verified =
            verify_at(&key, &public_key(&test_signing_key()), 1_800_000_100).expect("valid key");
        assert_eq!(verified, claims);
    }

    #[test]
    fn accepts_a_key_without_expiry() {
        let key = minted(&test_claims(None));
        let verified =
            verify_at(&key, &public_key(&test_signing_key()), u64::MAX).expect("perpetual key");
        assert_eq!(verified.exp, None);
    }

    #[test]
    fn rejects_a_tampered_payload() {
        let key = minted(&test_claims(Some(1_900_000_000)));
        let parts: Vec<&str> = key.split('.').collect();
        let mut payload: serde_json::Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1]).unwrap()).unwrap();
        payload["email"] = serde_json::Value::String("attacker@example.com".into());
        let body = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&payload).unwrap());
        let tampered = format!("{PREFIX}.{body}.{}", parts[2]);
        assert_eq!(
            verify_at(&tampered, &public_key(&test_signing_key()), 1_800_000_100),
            Err(LicenceError::Signature)
        );
    }

    #[test]
    fn rejects_a_bad_signature() {
        let key = minted(&test_claims(Some(1_900_000_000)));
        let parts: Vec<&str> = key.split('.').collect();
        let mut signature = URL_SAFE_NO_PAD.decode(parts[2]).unwrap();
        signature[0] ^= 0x01;
        let tampered = format!(
            "{PREFIX}.{}.{}",
            parts[1],
            URL_SAFE_NO_PAD.encode(signature)
        );
        assert_eq!(
            verify_at(&tampered, &public_key(&test_signing_key()), 1_800_000_100),
            Err(LicenceError::Signature)
        );
    }

    #[test]
    fn rejects_an_expired_key() {
        let key = minted(&test_claims(Some(1_800_000_000)));
        assert!(matches!(
            verify_at(&key, &public_key(&test_signing_key()), 1_800_000_001),
            Err(LicenceError::Expired(_))
        ));
    }

    #[test]
    fn accepts_a_key_on_its_expiry_second() {
        let key = minted(&test_claims(Some(1_800_000_000)));
        assert!(verify_at(&key, &public_key(&test_signing_key()), 1_800_000_000).is_ok());
    }

    #[test]
    fn rejects_garbage() {
        let public = public_key(&test_signing_key());
        assert_eq!(verify_at("hello", &public, 0), Err(LicenceError::Format));
        assert_eq!(
            verify_at("BMK1.e30.AAAA", &public, 0),
            Err(LicenceError::Damaged)
        );
        assert_eq!(
            verify_at("CW1.e30.AAAA", &public, 0),
            Err(LicenceError::Format)
        );
    }

    #[test]
    fn accepts_a_pasted_key_with_whitespace_and_quotes() {
        let key = minted(&test_claims(None));
        let pasted = format!("  \"{key}\"\n");
        assert!(verify_at(&pasted, &public_key(&test_signing_key()), 0).is_ok());
    }

    #[test]
    fn derives_the_signing_key_from_a_base64url_seed() {
        let seed = URL_SAFE_NO_PAD.encode([7u8; 32]);
        let derived = signing_key(&seed).expect("seed");
        assert_eq!(derived.to_bytes(), test_signing_key().to_bytes());
        assert_eq!(
            public_key(&derived),
            URL_SAFE_NO_PAD.encode(test_signing_key().verifying_key().to_bytes())
        );
        assert_eq!(signing_key("too short"), Err(LicenceError::Seed));
    }

    #[test]
    fn embedded_public_key_is_a_valid_ed25519_point() {
        let bytes: [u8; 32] = URL_SAFE_NO_PAD
            .decode(PUBLIC_KEY)
            .expect("embedded public key is base64url")
            .try_into()
            .expect("embedded public key is 32 bytes");
        assert!(VerifyingKey::from_bytes(&bytes).is_ok());
    }

    #[test]
    fn refuses_a_key_from_a_test_payment() {
        let public = public_key(&test_signing_key());
        let key = minted(&test_claims(None));
        assert_eq!(
            check(&key, &public, 0, true),
            Err(LicenceError::TestPayment)
        );
        assert!(check(&key, &public, 0, false).is_ok());
        let sale = Claims::new("pro", "buyer@example.com", "cs_live_demo", 0, None);
        assert!(check(&minted(&sale), &public, 0, true).is_ok());
    }

    #[test]
    fn formats_timestamps() {
        assert_eq!(format_date(0), "1 January 1970");
        assert_eq!(format_date(1_800_000_000), "15 January 2027");
        assert_eq!(format_unix(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_unix(1_800_000_000), "2027-01-15T08:00:00Z");
        assert_eq!(format_unix(1_800_000_001), "2027-01-15T08:00:01Z");
    }
}
