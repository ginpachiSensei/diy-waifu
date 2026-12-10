//! Eval: reply-emotion and tool-call parsing against `fixtures/parsing.json`.
//! Compiled as a test-only child of `ollama` (see the `#[path]` line there),
//! so it calls the real private parsers. Run with `cargo test eval_parsing`.

use super::{extract_emotion, parse_tool_call};
use crate::tools::{self, ToolCall, ToolContext};
use serde_json::Value;

const FIXTURE: &str = include_str!("fixtures/parsing.json");

fn fixture() -> Value {
    serde_json::from_str(FIXTURE).expect("eval/fixtures/parsing.json is not valid JSON")
}

/// One result line for eval/run.cjs: EVAL <tab> suite <tab> case <tab> PASS|FAIL <tab> detail
fn report(suite: &str, case: &str, ok: bool, detail: &str) {
    let detail = detail.replace(['\n', '\t'], " ");
    println!("EVAL\t{suite}\t{case}\t{}\t{detail}", if ok { "PASS" } else { "FAIL" });
}

#[test]
fn eval_emotion_tags() {
    let f = fixture();
    let cases = f["emotion"].as_array().unwrap();
    let mut failed = Vec::new();
    for c in cases {
        let case = c["case"].as_str().unwrap();
        let raw = c["raw"].as_str().unwrap();
        let want = (c["text"].as_str().unwrap().to_string(), c["emotion"].as_str().unwrap().to_string());
        let got = extract_emotion(raw);
        let ok = got == want;
        report("emotion", case, ok, &format!("{raw:?} -> ({:?}, {})", got.0, got.1));
        if !ok {
            failed.push(format!("{case}: expected {want:?}, got {got:?}"));
        }
    }
    println!("EVALSUM\temotion\tpassed\t{}/{}", cases.len() - failed.len(), cases.len());
    assert!(failed.is_empty(), "emotion parsing failures:\n{}", failed.join("\n"));
}

#[tokio::test]
async fn eval_tool_calls() {
    let f = fixture();
    let cases = f["tool_calls"].as_array().unwrap();
    let ctx = ToolContext::default();
    let mut failed = Vec::new();
    for c in cases {
        let case = c["case"].as_str().unwrap();
        let got: Option<ToolCall> = parse_tool_call(&c["call"]);
        let expect = &c["expect"];
        let mut problems = Vec::new();
        match (&got, expect.is_null()) {
            (None, true) => {}
            (Some(g), true) => problems.push(format!("expected no call, got {} {}", g.name, g.arguments)),
            (None, false) => problems.push("expected a call, got none".to_string()),
            (Some(g), false) => {
                if g.name != expect["name"].as_str().unwrap() {
                    problems.push(format!("name {:?}", g.name));
                }
                if g.arguments != expect["arguments"] {
                    problems.push(format!("arguments {}", g.arguments));
                }
                let label = tools::label(g);
                if label != expect["label"].as_str().unwrap() {
                    problems.push(format!("label {label:?}"));
                }
                if expect["run_fails_offline"].as_bool() == Some(true) {
                    // A missing argument is refused before any network request
                    let out = tools::run(g, &ctx).await;
                    if !out.content.starts_with("The lookup failed: no ") || !out.sources.is_empty() {
                        problems.push(format!("run gave {:?}", out.content));
                    }
                }
            }
        }
        let ok = problems.is_empty();
        let detail = match &got {
            Some(g) => format!("{} {} label={:?}", g.name, g.arguments, tools::label(g)),
            None => "no call".into(),
        };
        report("tool_call", case, ok, &if ok { detail } else { problems.join("; ") });
        if !ok {
            failed.push(format!("{case}: {}", problems.join("; ")));
        }
    }
    println!("EVALSUM\ttool_call\tpassed\t{}/{}", cases.len() - failed.len(), cases.len());
    assert!(failed.is_empty(), "tool-call parsing failures:\n{}", failed.join("\n"));
}
