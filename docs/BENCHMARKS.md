# Benchmarks

## Chat latency

How long the companion takes to answer. The benchmark is
[eval/bench_latency.rs](../eval/bench_latency.rs). It follows the pattern of the
`live_chat_streams` test: an ignored cargo test that needs Ollama running.

```sh
cd src-tauri
cargo test bench_chat_latency -- --ignored --nocapture                          # the default model
BENCH_MODEL=qwen2.5:1.5b cargo test bench_chat_latency -- --ignored --nocapture  # another installed model
```

**Method:**
- 20 prompts ([eval/fixtures/latency_prompts.json](../eval/fixtures/latency_prompts.json)),
  each a fresh conversation: the default persona system prompt (`companion::system_prompt`
  with default settings) and one user message.
- Each goes through `ollama::chat_stream`, the same call the brain makes, with no tools.
- **Time to first token (TTFT):** from sending the request to the first visible piece of
  reply text, which is when a body starts showing it.
- **Total:** from sending the request until the whole reply has arrived.
- One untimed warm-up reply runs first, so the model load isn't in the numbers. Its time is
  given separately as the cold start.
- **Median:** the mean of the two middle values. **p95:** nearest rank (the 19th of 20).

### Results

| Model | Machine | Runs | TTFT median | TTFT p95 | Total median | Total p95 | Cold start | Reply length (median) |
|---|---|---|---|---|---|---|---|---|
| `qwen2.5:3b` (app default) | TODO: run on the machine below (or another) once `qwen2.5:3b` is downloaded | TODO | TODO | TODO | TODO | TODO | TODO | TODO |
| `qwen2.5:1.5b` (Q4_K_M) | Machine A, CPU only | 20 | 185 ms | 235 ms | 943 ms | 1528 ms | 2466 ms | 132 chars |

The app's default model, `qwen2.5:3b`, wasn't downloaded on Machine A when this was run
(Ollama returned `model 'qwen2.5:3b' not found`), so its row is still to be measured. The
`qwen2.5:1.5b` row was measured with the same harness and is shown so there's a real
baseline. Expect `qwen2.5:3b` to be slower, since it's about twice the size.

### Machine A

| | |
|---|---|
| CPU | AMD Ryzen 5 7600X, 6 cores / 12 threads (AVX-512) |
| RAM | 31.1 GB (about 13.3 GB free when Ollama started) |
| GPU | NVIDIA GeForce RTX 4060, AMD Radeon integrated graphics. **Not used**: the bundled Ollama sidecar ships only the CPU runner (`npm run setup:ollama`), and Ollama reported `inference compute ... library=cpu`. |
| OS | Windows 11 Home 10.0.26200 (64-bit), Balanced power plan |
| Ollama | 0.32.4 (the bundled sidecar), `num_ctx` 4096, 6 inference threads |
| Date | 2026-12-10 |

The numbers come from one session on a desktop that was in normal use, not an isolated
benchmark machine.

### Per-run detail (`qwen2.5:1.5b`, Machine A)

| # | Prompt | TTFT (ms) | Total (ms) | Reply chars |
|---|---|---|---|---|
| 1 | Hey, how's it going? | 206 | 652 | 81 |
| 2 | I just finished a long day at work, I'm so tired. | 235 | 911 | 104 |
| 3 | Can you tell me a fun fact about octopuses? | 206 | 1333 | 217 |
| 4 | What should I cook for dinner tonight? | 214 | 882 | 118 |
| 5 | I can't focus on my code today. Any tips? | 242 | 1514 | 247 |
| 6 | Do you think I should learn Rust or Go next? | 182 | 1438 | 294 |
| 7 | Tell me a short joke. | 173 | 484 | 68 |
| 8 | I'm nervous about my exam tomorrow. | 171 | 784 | 110 |
| 9 | What's a good movie for a rainy evening? | 182 | 623 | 97 |
| 10 | I finally fixed that bug I was stuck on for two days! | 194 | 723 | 97 |
| 11 | How do I stop procrastinating? | 172 | 1119 | 195 |
| 12 | Recommend a book for someone who likes science fiction. | 220 | 974 | 145 |
| 13 | I miss my family, they live far away. | 189 | 1133 | 192 |
| 14 | What's the difference between a virus and a bacterium? | 192 | 1559 | 267 |
| 15 | Give me a quick stretching routine for my desk. | 189 | 1072 | 173 |
| 16 | Should I go for a run or take a nap? | 170 | 1528 | 269 |
| 17 | Explain what a black hole is in simple words. | 176 | 1249 | 234 |
| 18 | My cat knocked my coffee onto my keyboard. | 181 | 555 | 51 |
| 19 | What's a good name for a pet goldfish? | 173 | 551 | 58 |
| 20 | Good night! Talk to you tomorrow. | 177 | 540 | 49 |

### Not measured here

- Replies that use internet tools: each tool round adds a model call plus the lookup itself.
- Long conversations: the real prompt also carries history (about 8000 characters at most)
  and context lines (date, activity, memory), so prompt processing takes longer than in
  these one-message conversations.
- GPU inference (`npm run setup:ollama:gpu` keeps the Vulkan runner).
