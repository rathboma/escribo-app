//! Asks escriboapp.com whether this copy's commercial license is still valid,
//! so a business can disable a license and give it to someone else.
//!
//! Asked when escribo starts and every hour after, and when a key is entered.
//! Only the license id is sent, and copies without a key never ask.
//!
//! A license is only ever turned off by the API's own "no valid license": a
//! 404 whose JSON body says so and names the license asked about. Everything
//! else (no network, a timeout, a server error, a bare 404 from a bad deploy
//! or a Wi-Fi sign-in page) says nothing about the license, which stays as it
//! was until a later check gets through.

use crate::app::Shared;
use gpui::App;
use std::time::Duration;

const API: &str = "https://escriboapp.com/api/license-check";
const EVERY: Duration = Duration::from_secs(60 * 60);
/// Short, as someone who has just pasted a key is waiting for it.
const TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Valid,
    /// Disabled, or not a license we sold.
    Invalid,
    /// No answer that can be trusted; carry on as before.
    NoAnswer,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Reply {
    valid: bool,
    license_id: String,
}

/// What a response says about `license_id`.
fn read_answer(status: u16, body: &str, license_id: &str) -> Answer {
    let Ok(reply) = serde_json::from_str::<Reply>(body) else {
        return Answer::NoAnswer;
    };
    match (status, reply.valid) {
        _ if reply.license_id != license_id => Answer::NoAnswer,
        (200, true) => Answer::Valid,
        (404, false) => Answer::Invalid,
        _ => Answer::NoAnswer,
    }
}

fn url() -> String {
    // Debug builds can be pointed at a local copy of the site.
    #[cfg(debug_assertions)]
    if let Ok(url) = std::env::var("ESCRIBO_LICENSE_API") {
        return url;
    }
    API.into()
}

/// Asks about a license id. Blocks: call it off the main thread.
pub fn ask(license_id: &str) -> Answer {
    ask_at(&url(), license_id)
}

fn ask_at(url: &str, license_id: &str) -> Answer {
    let send = || -> anyhow::Result<(u16, String)> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .user_agent(concat!("escribo/", env!("CARGO_PKG_VERSION")))
            .timeout_global(Some(TIMEOUT))
            .http_status_as_error(false)
            .tls_config(ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build())
            .build()
            .into();
        let body = serde_json::json!({ "licenseId": license_id }).to_string();
        let mut response = agent.post(url).header("Content-Type", "application/json").send(body)?;
        let status = response.status().as_u16();
        Ok((status, response.body_mut().with_config().limit(64 * 1024).read_to_string()?))
    };
    match send() {
        Ok((status, body)) => {
            let answer = read_answer(status, &body, license_id);
            if answer == Answer::NoAnswer {
                log::warn!("license check: unexpected answer (HTTP {status}); nothing changed");
            }
            answer
        }
        Err(err) => {
            log::warn!("license check failed; nothing changed: {err:#}");
            Answer::NoAnswer
        }
    }
}

/// Checks the license now and every hour, for as long as escribo runs.
pub fn start(cx: &mut App) {
    let model = Shared::get(cx).license.clone();
    cx.spawn(async move |cx| {
        loop {
            // Read afresh each time: a key may have been entered or replaced.
            if let Some(id) = cx.update(|cx| model.read(cx).license.license_id()) {
                let asked = id.clone();
                let answer = cx.background_executor().spawn(async move { ask(&asked) }).await;
                if answer != Answer::NoAnswer {
                    cx.update(|cx| model.update(cx, |m, cx| m.set_validity(&id, answer == Answer::Valid, cx)));
                }
            }
            cx.background_executor().timer(EVERY).await;
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    const ID: &str = "0123456789abcdef";

    fn body(valid: bool, id: &str) -> String {
        format!("{{\"valid\":{valid},\"licenseId\":\"{id}\"}}")
    }

    #[test]
    fn only_the_apis_own_404_is_invalid() {
        assert_eq!(read_answer(200, &body(true, ID), ID), Answer::Valid);
        assert_eq!(read_answer(404, &body(false, ID), ID), Answer::Invalid);
        // A missing route, a sign-in page, an outage, someone else's answer.
        for (status, text) in [
            (404, "<!DOCTYPE html><title>Not found</title>".to_string()),
            (404, String::new()),
            (404, "{\"error\":\"Not found\"}".to_string()),
            (404, body(false, "ffffffffffffffff")),
            (404, body(true, ID)),
            (200, body(false, ID)),
            (200, "<html>Sign in to Wi-Fi</html>".to_string()),
            (500, body(false, ID)),
            (503, "{\"error\":\"soon\"}".to_string()),
        ] {
            assert_eq!(read_answer(status, &text, ID), Answer::NoAnswer, "{status} {text}");
        }
    }

    /// Answers one request with `status` and `body`; returns the URL to ask
    /// and what was sent.
    fn serve(status: &'static str, body: String) -> (String, std::thread::JoinHandle<String>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/api/license-check", listener.local_addr().unwrap());
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut seen = String::new();
            let mut buf = [0u8; 4096];
            while !seen.contains('}') {
                let n = stream.read(&mut buf).unwrap();
                assert!(n > 0, "request ended early: {seen}");
                seen.push_str(&String::from_utf8_lossy(&buf[..n]));
            }
            let head = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            stream.write_all((head + &body).as_bytes()).unwrap();
            seen
        });
        (url, handle)
    }

    #[test]
    fn asks_over_http() {
        let (url, server) = serve("404 Not Found", body(false, ID));
        assert_eq!(ask_at(&url, ID), Answer::Invalid);
        let request = server.join().unwrap();
        assert!(request.starts_with("POST /api/license-check "));
        assert!(request.ends_with(&format!("{{\"licenseId\":\"{ID}\"}}")), "{request}");

        let (url, _) = serve("200 OK", body(true, ID));
        assert_eq!(ask_at(&url, ID), Answer::Valid);
        let (url, _) = serve("503 Service Unavailable", String::new());
        assert_eq!(ask_at(&url, ID), Answer::NoAnswer);
    }

    #[test]
    fn being_offline_is_no_answer() {
        // Nothing listens on a port just given back.
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        assert_eq!(ask_at(&format!("http://127.0.0.1:{port}/"), ID), Answer::NoAnswer);
    }
}
