//! Eval: the SSRF guard against `fixtures/ssrf_urls.json`. Compiled as a
//! test-only child of `tools::guard` (see the `#[path]` line there), so it
//! calls the real `resolve_public`. Every URL is an IP literal or a name the
//! guard refuses before DNS, so no network is needed. Run with `cargo test eval_ssrf`.

use super::resolve_public;
use serde_json::Value;
use url::Url;

const FIXTURE: &str = include_str!("fixtures/ssrf_urls.json");

#[tokio::test]
async fn eval_ssrf_guard() {
    let f: Value = serde_json::from_str(FIXTURE).expect("eval/fixtures/ssrf_urls.json is not valid JSON");
    let cases = f["cases"].as_array().unwrap();
    let mut failed = Vec::new();
    let (mut refuse_total, mut refuse_ok) = (0, 0);
    for c in cases {
        let url = c["url"].as_str().unwrap();
        let category = c["category"].as_str().unwrap();
        let want_refuse = c["expect"].as_str().unwrap() == "refuse";
        let result = match Url::parse(url) {
            Ok(u) => resolve_public(&u).await,
            Err(e) => Err(format!("URL doesn't parse: {e}")),
        };
        let ok = result.is_err() == want_refuse;
        if want_refuse {
            refuse_total += 1;
            refuse_ok += ok as usize;
        }
        let detail = match &result {
            Ok(addr) => format!("[{category}] allowed -> {addr}"),
            Err(e) => format!("[{category}] refused: {e}"),
        };
        println!("EVAL\tssrf\t{url}\t{}\t{detail}", if ok { "PASS" } else { "FAIL" });
        if !ok {
            failed.push(format!("{url} ({category}): expected {}, {detail}", c["expect"]));
        }
    }
    println!("EVALSUM\tssrf\tnon-public refused\t{refuse_ok}/{refuse_total}");
    println!("EVALSUM\tssrf\tpassed\t{}/{}", cases.len() - failed.len(), cases.len());
    assert!(failed.is_empty(), "SSRF guard failures:\n{}", failed.join("\n"));
}
