//! Eval: memory recall against `fixtures/memory_recall.json`. Compiled as a
//! test-only child of `memory` (see the `#[path]` line there), so it uses the
//! real embedding path: `embed_document` / `embed_query` (with the
//! nomic-embed-text prefixes) through Ollama, `cosine`, and `pick_facts`.
//!
//! `cargo test eval_memory` checks the fixture. The measurement needs Ollama
//! running with nomic-embed-text downloaded:
//! `cargo test eval_memory_recall_at_3 -- --ignored --nocapture`

use super::{cosine, embed_document, embed_query, embed_ready, pick_facts, FACTS_TOP};
use crate::db::Fact;
use serde_json::Value;

const FIXTURE: &str = include_str!("fixtures/memory_recall.json");
const K: usize = 3;

fn fixture() -> (Vec<String>, Vec<(String, usize)>) {
    let f: Value = serde_json::from_str(FIXTURE).expect("eval/fixtures/memory_recall.json is not valid JSON");
    let facts = f["facts"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    let queries = f["queries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| (q["q"].as_str().unwrap().to_string(), q["expect"].as_u64().unwrap() as usize))
        .collect();
    (facts, queries)
}

#[test]
fn eval_memory_fixture_is_well_formed() {
    let (facts, queries) = fixture();
    assert_eq!(facts.len(), 30);
    assert_eq!(queries.len(), 30);
    let mut seen = vec![false; facts.len()];
    for (q, i) in &queries {
        assert!(*i < facts.len(), "{q:?} expects fact {i}, which doesn't exist");
        seen[*i] = true;
    }
    assert!(seen.iter().all(|s| *s), "every fact should be the answer to one query");
}

#[tokio::test]
#[ignore]
async fn eval_memory_recall_at_3() {
    assert!(
        embed_ready().await,
        "needs Ollama on :11434 with {} downloaded (Memory tab, or `ollama pull {}`)",
        super::EMBED_MODEL,
        super::EMBED_MODEL
    );
    let (fact_texts, queries) = fixture();

    let mut fact_vecs = Vec::new();
    for t in &fact_texts {
        fact_vecs.push(embed_document(t).await.expect("embedding a fact failed"));
    }
    // As stored by the app: newest first (pick_facts tops up with the newest)
    let stored: Vec<(Fact, Option<Vec<f32>>)> = fact_texts
        .iter()
        .zip(&fact_vecs)
        .enumerate()
        .rev()
        .map(|(i, (t, v))| {
            let fact = Fact {
                id: i as i64,
                text: t.clone(),
                origin: "user".into(),
                created: i as i64,
                last_used: 0,
            };
            (fact, Some(v.clone()))
        })
        .collect();

    let (mut hits_at_k, mut hits_at_1, mut in_prompt, mut rr_sum) = (0, 0, 0, 0.0f64);
    for (q, want) in &queries {
        let qv = embed_query(q).await.expect("embedding a query failed");
        let mut ranked: Vec<(f32, usize)> = fact_vecs.iter().enumerate().map(|(i, v)| (cosine(&qv, v), i)).collect();
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
        let rank = ranked.iter().position(|(_, i)| i == want).unwrap() + 1;
        let hit = rank <= K;
        hits_at_k += hit as usize;
        hits_at_1 += (rank == 1) as usize;
        rr_sum += 1.0 / rank as f64;
        // What the app would actually put in the prompt for this message
        let picked = pick_facts(stored.clone(), Some(&qv));
        let prompted = picked.iter().any(|f| f.id == *want as i64);
        in_prompt += prompted as usize;
        let top = &fact_texts[ranked[0].1];
        println!(
            "EVAL\tmemory\t{q}\t{}\trank {rank} (sim {:.3}); top: {top:?}; in prompt: {prompted}",
            if hit { "PASS" } else { "MISS" },
            ranked.iter().find(|(_, i)| i == want).unwrap().0,
        );
    }
    let n = queries.len();
    println!("EVALSUM\tmemory\trecall@{K}\t{hits_at_k}/{n} ({:.1}%)", 100.0 * hits_at_k as f64 / n as f64);
    println!("EVALSUM\tmemory\trecall@1\t{hits_at_1}/{n} ({:.1}%)", 100.0 * hits_at_1 as f64 / n as f64);
    println!("EVALSUM\tmemory\tMRR\t{:.3}", rr_sum / n as f64);
    println!(
        "EVALSUM\tmemory\tin prompt (pick_facts, {FACTS_TOP} of {})\t{in_prompt}/{n} ({:.1}%)",
        fact_texts.len(),
        100.0 * in_prompt as f64 / n as f64
    );
}
