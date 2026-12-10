# diy-waifu

A desktop AI companion that runs entirely on your own PC. A local LLM (through a bundled
[Ollama](https://ollama.com) sidecar) does the thinking. The replies, each tagged with an
emotion, go out over a WebSocket to "bodies" that show the text and a matching animated GIF:

- a **floating desktop pet** window,
- an **ESP32** board with an ILI9341 screen,
- an **Android phone** running a web page.

All three can be connected at once. The app lives in the system tray: closing a window only
hides it, and **Quit** in the tray menu exits.

Built with Tauri 2 (Rust backend) and React 19 / Vite / TypeScript (frontend).

## What it does

- **Conversation:** multi-turn chat with saved history, streamed replies and a persona you
  can edit (name, personality, reply length). You pick the model; the default is `qwen2.5:3b`.
- **Memory:** learns facts about you in the background, summarizes old chat, and recalls
  relevant facts and older messages by meaning (`nomic-embed-text` embeddings). "Remember
  that…", "forget…" and "remind me in 20 min to…" work in plain language.
- **Screen awareness (Windows):** classifies the app in front (coding, video, gaming, …),
  tracks whether you're active, idle or away, and reacts to it. Window titles stay private
  unless you turn sharing on; private windows are never recorded.
- **Speaking first:** greetings, welcome-backs, break nudges and reminders, with quiet hours
  and a pause button. It pauses itself while heavy apps (games) run.
- **Internet tools (opt-in):** web search (Brave Search API, or DuckDuckGo Instant Answers),
  page reading and weather, through Ollama tool calling. An optional "ask me first" mode
  asks before each lookup. Every fetched URL goes through an SSRF guard.
- **Voice:** push-to-talk or a hands-free wake phrase, transcribed locally with whisper.cpp;
  replies read aloud with Windows voices or offline Piper voices.
- **Bodies:** paired over the local network with a pairing code (QR code in the Bodies tab).
  Clients on this PC need no code; public addresses are refused.

## Architecture

```
                         ┌──────────────────────────── Tauri app (Rust) ────────────────────────────┐
                         │                                                                          │
   Panel (React) ──invoke/events──►  companion::handle_user_message   (the brain, one chat at a time)│
                         │              │  1. save message            ┌──────────────────────────┐   │
                         │              │  2. remember / remind  ───► │ Memory  (memory.rs)      │   │
                         │              │  3. build prompt  ◄──────── │ facts, summaries, recall │   │
                         │              │     persona + activity +    │ embeddings ─┐            │   │
                         │              │     memory + history        └─────────────┼────────────┘   │
                         │              │                                           │                │
                         │              ▼  4. stream reply                          ▼                │
                         │   ┌────────────────────────┐   HTTP    ┌──────────────────────────────┐   │
                         │   │ Ollama supervisor      │ ────────► │ Ollama sidecar :11434        │   │
                         │   │ spawn, health-check    │           │ chat model + embedding model │   │
                         │   │ every 15s, respawn     │           └──────────────────────────────┘   │
                         │   └────────────────────────┘                                              │
                         │              │  tool_calls? (max 3 rounds)                                │
                         │              ▼                                                            │
                         │   ┌────────────────────────┐          ┌──────────────────────────────┐    │
                         │   │ Tool layer (tools/)    │ ───────► │ SSRF guard (guard.rs)        │──► internet
                         │   │ web_search, fetch_page │          │ public addresses only,       │    │
                         │   │ weather, ask-me-first  │          │ pinned to the checked IP     │    │
                         │   └────────────────────────┘          └──────────────────────────────┘    │
                         │              │  5. save + broadcast {"type":"token"/"reply",emotion,text} │
                         │              ▼                                                            │
                         │   ┌──────────────────────────────────────────────┐                        │
                         │   │ WebSocket hub :8080 (websocket.rs)           │  pairing code check    │
                         │   │ one broadcast channel → every client         │  (pairing.rs)          │
                         │   └──────────────────────────────────────────────┘                        │
                         │      ▲  side tasks: screen awareness, speaking first, voice,              │
                         │      │  phone page + GIF server :8081, SQLite storage                     │
                         └──────┼───────────────────────────────────────────────────────────────────┘
                 ┌──────────────┼──────────────────────┐
                 │              │                      │
        ┌────────┴───────┐ ┌────┴──────────────┐ ┌─────┴───────────────┐
        │ Desktop pet    │ │ ESP32 + ILI9341   │ │ Android phone       │
        │ src/pet/       │ │ esp32/            │ │ phone/ (web page)   │
        │ loopback       │ │ Wi-Fi + mDNS,     │ │ served from :8081,  │
        │                │ │ GIFs from :8081   │ │ ?token=<code>       │
        └────────────────┘ └───────────────────┘ └─────────────────────┘
```

Everything starts in `run()` in [src-tauri/src/lib.rs](src-tauri/src/lib.rs). The panel and
all three bodies send text into the same entry point, `companion::handle_user_message`, so
history and memory are shared. For the details (wire protocol, Tauri commands, events, the
database schema) see [CLAUDE.md](CLAUDE.md). The milestone history is in
[docs/ROADMAP.md](docs/ROADMAP.md).

| Piece | Where |
|---|---|
| WebSocket hub, pairing | [websocket.rs](src-tauri/src/websocket.rs), [pairing.rs](src-tauri/src/pairing.rs) |
| Ollama client and supervisor | [ollama.rs](src-tauri/src/ollama.rs), `supervise_ollama` in [lib.rs](src-tauri/src/lib.rs) |
| The brain | [companion.rs](src-tauri/src/companion.rs) |
| Memory and reminders | [memory.rs](src-tauri/src/memory.rs), [reminders.rs](src-tauri/src/reminders.rs) |
| Tool layer and SSRF guard | [tools/](src-tauri/src/tools/), [tools/guard.rs](src-tauri/src/tools/guard.rs) |
| Storage (SQLite) | [db.rs](src-tauri/src/db.rs) |
| Panel and pet UI | [src/](src/), [src/pet/](src/pet/) |
| Phone body | [phone/](phone/) |
| ESP32 body | [esp32/](esp32/) |

## Setup and run

Requirements: Node.js, the Rust toolchain, and the
[Tauri 2 prerequisites](https://tauri.app/start/prerequisites/) for your OS.

```sh
npm install
npm run tauri:dev      # downloads the Ollama sidecar if missing, then runs the full app (Vite on :1420 + Rust)
npm run tauri:build    # same sidecar step, then a release bundle
npm run setup:ollama   # just fetch the pinned, checksummed Ollama sidecar into src-tauri/binaries/
npm run setup:ollama:gpu  # same, but also keep the Vulkan GPU runner (Windows/Linux)
npm run setup:whisper  # just fetch the pinned, SHA-256-checked whisper.cpp server into src-tauri/binaries/whisper/
npm run dev            # frontend only in a browser (Tauri invoke/listen calls will fail)
npm run build          # tsc type-check + vite build (the only frontend "lint")
```

On first run, open the **Model** tab to download a chat model, and the **Memory** tab to
download `nomic-embed-text` for meaning-based recall (optional).

Rust checks, run from `src-tauri/`:

```sh
cargo check
cargo clippy
cargo test                                           # single test: cargo test parses_emotion_tag_variants
cargo test live_chat_streams -- --ignored --nocapture   # a real chat against a running Ollama
```

If the dev app is open, the build can't overwrite `target/debug/ollama.exe`; use
`CARGO_TARGET_DIR=target/lint` for checks.

### Bodies

- **Desktop pet:** shown automatically. Drag it by the GIF; hover for the chat and panel buttons.
- **Phone:** scan the QR code in the **Bodies** tab. See [phone/README.md](phone/README.md).
- **ESP32:** a PlatformIO project (`esp32dev` board):

  ```sh
  cd esp32
  ~/.platformio/penv/Scripts/pio.exe run                         # builds both envs
  ~/.platformio/penv/Scripts/pio.exe run -e esp32dev -t upload   # flash a real board
  ```

  On first boot it opens a `Companion-Setup` hotspot asking for Wi-Fi and the pairing code,
  then finds the PC over mDNS. The `wokwi` env runs in the Wokwi simulator.

### Adding avatar art

Drop a GIF in [gifs/](gifs/) and point a state at it in
[gifs/manifest.json](gifs/manifest.json). The pet, the phone and the ESP32 all pick it up.

## Evaluation

[eval/](eval/README.md) holds an evaluation harness that runs the real code paths:
memory recall@3 with the embedding model, reply-emotion and tool-call parsing, and the SSRF
guard. Run `node eval/run.cjs` (add `--live` for memory recall, which needs Ollama).
Chat latency (time to first token and total reply time) is in
[docs/BENCHMARKS.md](docs/BENCHMARKS.md).

## Limitations

- The macOS/Linux paths (Ollama runner location, whisper from PATH, Piper builds) are written but only checked by CI compiling them, not run. Screen awareness is Windows-only (stubs elsewhere). On Linux the global hotkey needs X11.
- Hands-free uses a simple energy detector, so a loud room makes it transcribe more (more CPU), though only wake-phrase speech is used.
