//! Latency benchmark: 20 prompts through `ollama::chat_stream`, the same call
//! the brain makes, with the default persona system prompt. Compiled as a
//! test-only child of `ollama` (see the `#[path]` line there). Follows the
//! pattern of `live_chat_streams`: ignored, needs Ollama running.
//!
//! `cargo test bench_chat_latency -- --ignored --nocapture`
//! (set BENCH_MODEL to measure another installed model; default is the app's default model)
//!
//! - Time to first token: from sending the request to the first visible piece
//!   of reply text (`on_delta`), which is when a body starts showing text.
//! - Total: from sending the request until the full reply has arrived.
//! - One untimed warm-up reply first, so the model load isn't in the numbers;
//!   its time is printed separately as the cold start.

use super::{chat_stream, extract_emotion, ChatMessage};
use crate::companion::system_prompt;
use crate::settings::{Settings, DEFAULT_MODEL};
use serde_json::Value;
use std::time::{Duration, Instant};

const FIXTURE: &str = include_str!("fixtures/latency_prompts.json");

/// Time to first visible text, total time, reply length in characters
async fn one(model: &str, system: &str, prompt: &str) -> (Duration, Duration, usize) {
    let messages = [ChatMessage::new("system", system), ChatMessage::new("user", prompt)];
    let start = Instant::now();
    let mut first: Option<Duration> = None;
    let out = chat_stream(model, &messages, None, |_| {
        first.get_or_insert_with(|| start.elapsed());
    })
    .await
    .unwrap_or_else(|e| panic!("chat with {model} failed: {e}"));
    let total = start.elapsed();
    let (text, _) = extract_emotion(&out.raw);
    (first.unwrap_or(total), total, text.chars().count())
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// Median: mean of the two middle values for an even count
fn median(sorted: &[f64]) -> f64 {
    let n = sorted.len();
    if n.is_multiple_of(2) {
        (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
    } else {
        sorted[n / 2]
    }
}

/// p95 by nearest rank: the ceil(0.95 * n)-th smallest value
fn p95(sorted: &[f64]) -> f64 {
    let rank = (0.95 * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

#[test]
fn bench_stats_math() {
    let v: Vec<f64> = (1..=20).map(f64::from).collect();
    assert_eq!(median(&v), 10.5);
    assert_eq!(p95(&v), 19.0);
    assert_eq!(median(&[3.0]), 3.0);
    assert_eq!(p95(&[3.0]), 3.0);
}

#[tokio::test]
#[ignore]
async fn bench_chat_latency() {
    let f: Value = serde_json::from_str(FIXTURE).expect("eval/fixtures/latency_prompts.json is not valid JSON");
    let prompts: Vec<&str> = f["prompts"].as_array().unwrap().iter().map(|p| p.as_str().unwrap()).collect();
    assert_eq!(prompts.len(), 20);
    let model = std::env::var("BENCH_MODEL").unwrap_or_else(|_| DEFAULT_MODEL.to_string());
    let system = system_prompt(&Settings::default());

    let (_, cold, _) = one(&model, &system, "Hi!").await;
    println!("BENCH\tmodel\t{model}");
    println!("BENCH\tcold start (warm-up reply, includes model load) ms\t{:.0}", ms(cold));

    let (mut ttft, mut total, mut chars) = (Vec::new(), Vec::new(), Vec::new());
    for (i, p) in prompts.iter().enumerate() {
        let (t, d, c) = one(&model, &system, p).await;
        println!("BENCH\trun\t{}\t{:.0}\t{:.0}\t{c}\t{p}", i + 1, ms(t), ms(d));
        ttft.push(ms(t));
        total.push(ms(d));
        chars.push(c as f64);
    }
    for v in [&mut ttft, &mut total, &mut chars] {
        v.sort_by(f64::total_cmp);
    }
    println!("BENCH\truns\t{}", prompts.len());
    println!("BENCH\tTTFT ms median\t{:.0}", median(&ttft));
    println!("BENCH\tTTFT ms p95\t{:.0}", p95(&ttft));
    println!("BENCH\ttotal ms median\t{:.0}", median(&total));
    println!("BENCH\ttotal ms p95\t{:.0}", p95(&total));
    println!("BENCH\treply chars median\t{:.0}", median(&chars));
}
