//! Commercial license keys, checked offline.
//!
//! A key is a 12-byte payload signed with Ed25519 by escriboapp.com, written
//! as "ESCRIBO-" and Crockford base32 in groups of five. The signature is
//! checked against a public key built in here, so entering a key needs no
//! account or activation. Whether its owner has since disabled it is asked
//! separately: see license_check.rs.
//!
//! Payload layout (big-endian):
//!   [0]      format version (1)
//!   [1]      signing key id: which entry of TRUSTED_KEYS signed it
//!   [2..10]  license id: the key's permanent identity
//!   [10..12] issue day: days since 2026-01-01 UTC
//!
//! The site's server/keys.js writes the same format, and both test against
//! tests/fixtures/license-key.json.

use ed25519_dalek::{Signature, VerifyingKey};

pub const KEY_PREFIX: &str = "ESCRIBO-";
const FORMAT_VERSION: u8 = 1;
const PAYLOAD_LEN: usize = 12;
const KEY_LEN: usize = PAYLOAD_LEN + 64;
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// Public keys that sign license keys, by key id. Generate the pair with
/// escribo-web's `node script/license-keygen.mjs`, keep the private half in
/// the site's LICENSE_SIGNING_KEY secret, and paste the public half here.
/// Add a new id beside an old one to rotate; never remove one that has
/// signed keys people bought.
const TRUSTED_KEYS: &[(u8, [u8; 32])] = &[
    // (1, [0x.., ...]),  // TODO before release: the production key (LICENSE_KEY_ID=1)
];

/// The test key from tests/fixtures/license-key.json. Never trusted in a
/// release build.
#[cfg(test)]
const TEST_KEY: (u8, [u8; 32]) = (
    0,
    [
        0x79, 0xb5, 0x56, 0x2e, 0x8f, 0xe6, 0x54, 0xf9, 0x40, 0x78, 0xb1, 0x12, 0xe8, 0xa9, 0x8b, 0xa7, 0x90, 0x1f,
        0x85, 0x3a, 0xe6, 0x95, 0xbe, 0xd7, 0xe0, 0xe3, 0x91, 0x0b, 0xad, 0x04, 0x96, 0x64,
    ],
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyInfo {
    pub key_id: u8,
    pub license_id: [u8; 8],
    pub issue_day: u16,
}

impl KeyInfo {
    /// The license id as 16 hex characters: what the account page and
    /// support go by, and all that a license check sends.
    pub fn license_id_hex(&self) -> String {
        self.license_id.iter().map(|b| format!("{b:02x}")).collect()
    }
}

fn base32_decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() * 5 / 8);
    let (mut buffer, mut bits) = (0u32, 0u32);
    for ch in text.chars() {
        // Crockford: O reads as 0, I and L as 1.
        let ch = match ch.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        };
        let value = ALPHABET.iter().position(|&a| a as char == ch)? as u32;
        buffer = (buffer << 5) | value;
        bits += 5;
        if bits >= 8 {
            out.push((buffer >> (bits - 8)) as u8);
            bits -= 8;
            buffer &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// Checks a key against the built-in public keys.
pub fn verify(text: &str) -> Option<KeyInfo> {
    #[cfg(test)]
    {
        if let Some(info) = verify_with(text, &[TEST_KEY]) {
            return Some(info);
        }
    }
    verify_with(text, TRUSTED_KEYS)
}

fn verify_with(text: &str, keys: &[(u8, [u8; 32])]) -> Option<KeyInfo> {
    let text = text.trim();
    let body = text
        .get(..KEY_PREFIX.len())
        .filter(|p| p.eq_ignore_ascii_case(KEY_PREFIX))
        .map(|_| &text[KEY_PREFIX.len()..])?;
    let compact: String = body.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
    let bytes = base32_decode(&compact)?;
    if bytes.len() != KEY_LEN || bytes[0] != FORMAT_VERSION {
        return None;
    }
    let (payload, signature) = bytes.split_at(PAYLOAD_LEN);
    let key_id = payload[1];
    let (_, public) = keys.iter().find(|(id, _)| *id == key_id)?;
    let public = VerifyingKey::from_bytes(public).ok()?;
    let signature = Signature::from_slice(signature).ok()?;
    public.verify_strict(payload, &signature).ok()?;
    Some(KeyInfo {
        key_id,
        license_id: payload[2..10].try_into().ok()?,
        issue_day: u16::from_be_bytes([payload[10], payload[11]]),
    })
}

/// The first thing that looks like a license key in pasted text: a key on
/// its own, or a line of the site's CSV.
pub fn find_in(text: &str) -> Option<String> {
    let start = text.to_ascii_uppercase().find(KEY_PREFIX)?;
    Some(text[start..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../tests/fixtures/license-key.json");

    fn fixture(field: &str) -> serde_json::Value {
        serde_json::from_str::<serde_json::Value>(FIXTURE).unwrap()[field].clone()
    }

    #[test]
    fn the_shared_vector_verifies() {
        let key = fixture("key");
        let info = verify(key.as_str().unwrap()).expect("fixture key verifies");
        assert_eq!(info.key_id, 0);
        assert_eq!(info.license_id_hex(), fixture("license_id").as_str().unwrap());
        assert_eq!(info.issue_day as u64, fixture("issue_day").as_u64().unwrap());
    }

    #[test]
    fn the_test_key_matches_the_fixture() {
        let hex: String = TEST_KEY.1.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hex, fixture("public_key_hex").as_str().unwrap());
    }

    #[test]
    fn the_test_key_is_not_trusted_for_real() {
        assert!(verify_with(fixture("key").as_str().unwrap(), TRUSTED_KEYS).is_none());
    }

    #[test]
    fn spacing_and_case_do_not_matter() {
        let key = fixture("key").as_str().unwrap().to_string();
        let loose = format!("  escribo-{}  ", key[KEY_PREFIX.len()..].replace('-', "").to_lowercase());
        assert!(verify(&loose).is_some());
    }

    #[test]
    fn a_changed_key_fails() {
        let key = fixture("key").as_str().unwrap().to_string();
        let mut chars: Vec<char> = key.chars().collect();
        chars[20] = if chars[20] == 'A' { 'B' } else { 'A' };
        assert!(verify(&chars.into_iter().collect::<String>()).is_none());
        assert!(verify("ESCRIBO-NOPE").is_none());
        assert!(verify("").is_none());
        assert!(verify(&key[..key.len() - 5]).is_none());
    }

    #[test]
    fn finds_a_key_in_pasted_text() {
        let key = fixture("key").as_str().unwrap().to_string();
        let csv = format!("license_key,license_id,order_date,charge_id\n{key},0123456789abcdef,2026-12-04,ch_1\n");
        assert_eq!(find_in(&csv).as_deref(), Some(key.as_str()));
        assert_eq!(find_in(&format!("Your key: {key}\nThanks")).as_deref(), Some(key.as_str()));
        assert_eq!(find_in("nothing here"), None);
    }
}
