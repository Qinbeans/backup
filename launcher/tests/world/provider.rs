//! A provider that lets everybody in as the same one, without asking for a password.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use base64::prelude::{BASE64_STANDARD, BASE64_URL_SAFE_NO_PAD, Engine};
use openidconnect::core::{CoreEdDsaPrivateSigningKey, CoreJsonWebKeySet, CoreJwsSigningAlgorithm};
use openidconnect::url::form_urlencoded;
use openidconnect::{JsonWebKeyId, PrivateSigningKey};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::web::{Reply, serve};

pub const CLIENT: &str = "launcher";

fn read(query: &str) -> BTreeMap<String, String> {
    form_urlencoded::parse(query.as_bytes())
        .into_owned()
        .collect()
}

fn key() -> CoreEdDsaPrivateSigningKey {
    // How such a key begins, and then 32 random bytes.
    let mut key = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20".to_vec();
    key.extend(Uuid::new_v4().as_bytes());
    key.extend(Uuid::new_v4().as_bytes());
    let text = BASE64_STANDARD.encode(key);
    let pem = format!("-----BEGIN PRIVATE KEY-----\n{text}\n-----END PRIVATE KEY-----\n");
    let name = JsonWebKeyId::new("only".into());
    CoreEdDsaPrivateSigningKey::from_ed25519_pem(&pem, Some(name)).unwrap()
}

/// Returns what it calls itself.
pub fn start(port: u16, who: &'static str) -> String {
    let key = key();
    // What was asked with each code.
    let codes: Arc<Mutex<BTreeMap<String, BTreeMap<String, String>>>> = Arc::default();
    let at = Arc::new(Mutex::new(String::new()));
    let issuer = Arc::clone(&at);
    let address = serve(port, move |asked| {
        let issuer = issuer.lock().unwrap().clone();
        match asked.what.as_str() {
            "GET /a/.well-known/openid-configuration" => {
                let about = json!({
                    "issuer": issuer,
                    "authorization_endpoint": format!("{issuer}authorize"),
                    "token_endpoint": format!("{issuer}token"),
                    "jwks_uri": format!("{issuer}keys"),
                    "response_types_supported": ["code"],
                    "subject_types_supported": ["public"],
                    "id_token_signing_alg_values_supported": ["EdDSA"],
                });
                Reply::ok(about.to_string())
            }
            "GET /a/keys" => {
                let keys = CoreJsonWebKeySet::new(vec![key.as_verification_key()]);
                Reply::ok(serde_json::to_string(&keys).unwrap())
            }
            "GET /a/authorize" => {
                let asks = read(&asked.query);
                assert_eq!(asks["client_id"], CLIENT);
                assert_eq!(asks["response_type"], "code");
                assert_eq!(asks["code_challenge_method"], "S256");
                assert!(asks["scope"].split(' ').any(|scope| scope == "openid"));
                let code = Uuid::new_v4().to_string();
                let to = format!(
                    "{}?code={code}&state={}",
                    asks["redirect_uri"], asks["state"]
                );
                codes.lock().unwrap().insert(code, asks);
                Reply::to(to)
            }
            "POST /a/token" => {
                let asks = read(&asked.body);
                let Some(first) = codes.lock().unwrap().remove(&asks["code"]) else {
                    return Reply::code(400);
                };
                let verifier = Sha256::digest(asks["code_verifier"].as_bytes());
                assert_eq!(
                    first["code_challenge"],
                    BASE64_URL_SAFE_NO_PAD.encode(verifier)
                );
                assert_eq!(first["redirect_uri"], asks["redirect_uri"]);
                assert_eq!(asks["client_id"], CLIENT);
                let answer = json!({
                    "access_token": "nobody needs this one",
                    "token_type": "Bearer",
                    "id_token": token(&key, &issuer, who, &first["nonce"]),
                });
                Reply::ok(answer.to_string())
            }
            _ => Reply::code(404),
        }
    });
    let issuer = format!("{address}/a/");
    at.lock().unwrap().clone_from(&issuer);
    issuer
}

fn token(key: &CoreEdDsaPrivateSigningKey, issuer: &str, who: &str, nonce: &str) -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let now = now.as_secs();
    let encode = |value: Value| BASE64_URL_SAFE_NO_PAD.encode(value.to_string());
    let head = encode(json!({ "alg": "EdDSA", "typ": "JWT", "kid": "only" }));
    let said = encode(json!({
        "iss": issuer, "sub": format!("id of {who}"), "aud": CLIENT, "nonce": nonce,
        "iat": now, "exp": now + 300, "preferred_username": who,
    }));
    let said = format!("{head}.{said}");
    let signed = key.sign(&CoreJwsSigningAlgorithm::EdDsa, said.as_bytes());
    format!("{said}.{}", BASE64_URL_SAFE_NO_PAD.encode(signed.unwrap()))
}
