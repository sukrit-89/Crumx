# CarromX

**A deterministic, browser-native 1v1 Carrom board game built with Rust, Bevy, WebAssembly, Solana, and MagicBlock Ephemeral Rollups.**

CarromX recreates the tactile wooden-board Carrom experience in modern browsers and desktop environments—combining a custom `no_std` fixed-point 2D physics engine with sub-50ms MagicBlock Ephemeral Rollup turns and verifiable Solana L1 settlement.

---

## Features

- **Authentic Tabletop Carrom:** Handcrafted rosewood & brass-cornered board, 9 White, 9 Black, 1 Red Queen, and Striker with traditional ICF-aligned rules (Queen cover, striker fouls, penalty coin return, and scoring).
- **Deterministic Fixed-Point Physics (`#![no_std]`):** Pure `i64`/`i128` 2D circle physics at `120 Hz` (2 substeps/tick) with zero floating-point non-determinism across native `x86_64` and `wasm32`.
- **Tactical Carrom AI & Local 2P:** Play solo against a ghost-ball targeting Carrom Bot or challenge a friend in 2-Player Pass & Play.
- **Pro Aiming & Visual Feedback:** Dotted raycast trajectory, ghost-ball impact preview, target-coin deflection guide, striker control rail, overlap warnings, and pocket capture ripples.
- **Solana + MagicBlock Ephemeral Rollups:**
  - `MatchAccount` PDA with embedded ephemeral **Session Keys** for popup-free gameplay turns.
  - Terminal `commit_and_undelegate` via `MagicIntentBundleBuilder` (`ephemeral-rollups-sdk 0.18.0`).
  - Optimistic client re-simulation with SHA-256 `state_hash` dispute detection (`carrom-network`).

---

## Architecture

```mermaid
flowchart TB
    subgraph Browser ["Browser (Bevy WASM + TS Bridge)"]
        Client["carrom-client (Bevy 0.18)"]
        Net["carrom-network"]
        Sol["carrom-solana (wasm-bindgen)"]
        Bridge["web/src/magicblock_bridge.ts"]
        Client --> Net --> Sol --> Bridge
    end

    subgraph Core ["Deterministic Engine (#![no_std])"]
        CoreCrate["carrom-core"]
        Phys["carrom-physics"]
        Rules["carrom-rules"]
        Phys --> CoreCrate
        Rules --> CoreCrate
    end

    Client --> Phys
    Client --> Rules

    subgraph Chain ["Solana & MagicBlock"]
        L1["Solana L1 (carromx-program)"]
        Router["MagicBlock Router"]
        ER["MagicBlock Ephemeral Rollup"]
        L1 <-->|delegate / commit_and_undelegate| ER
        Router -->|getDelegationStatus| ER
    end

    Bridge -->|L1 Txs| L1
    Bridge -->|Discover ER FQDN| Router
    Bridge -->|Session Key ER Txs & WS| ER
```

### Repository Structure

| Path | Description |
|---|---|
| `crates/carrom-core` | `#![no_std]` fixed-point types (`SCALE = 1_000`), board geometry, and SHA-256 `compute_state_hash` |
| `crates/carrom-physics` | `#![no_std]` deterministic 2D circle physics (`120 Hz`, elastic collisions, pockets, friction) |
| `crates/carrom-rules` | `#![no_std]` ICF-aligned Carrom rules (Queen cover, fouls, penalty coin return, scoring) |
| `crates/carrom-shared` | Shared protocol DTOs (`DelegationInfo`, `MatchSnapshot`, `WalletState`) |
| `crates/carrom-solana` | `wasm-bindgen` + native adapter with Borsh `ShotOutcomeArg` encoder & async event queue |
| `crates/carrom-network` | Multiplayer turn sync, 60s timeout tracking, replay filtering, and remote hash verification |
| `crates/carrom-client` | Bevy `0.18.1` client (`MainMenu`, `Lobby`, `Playing`, `MatchResult`, AI bot, HUD) |
| `programs/carromx-program` | Anchor `1.0.2` + `ephemeral-rollups-sdk 0.18.0` program (`#[ephemeral]`, `#[delegate]`, `#[commit]`) |
| `web/` | Trunk WASM entrypoint and esbuild-bundled TypeScript Wallet Standard / MagicBlock bridge |
| `tests/` | Anchor TypeScript integration tests (`tests/carromx.ts`) |
| [CARROMX_PRD.md](CARROMX_PRD.md) | Full 27-section Product Requirements & Architecture Document |

---

## Quick Start

### 1. Play in the Browser (WASM + Wallet Standard)
```bash
rustup target add wasm32-unknown-unknown
npm install --prefix web
CCACHE_DISABLE=1 trunk serve --open
```

### 2. Play on Desktop (Native)
```bash
CCACHE_DISABLE=1 cargo run -p carrom-client
```

#### Controls
- **`A` / `D` or `←` / `→`**: Slide striker along the baseline
- **Click baseline or bottom/top rail**: Reposition striker directly
- **Click striker & drag back**: Aim and set shot power (release to shoot)
- **`R`**: Reset match &nbsp;|&nbsp; **`Esc`**: Return to Main Menu

### 3. Run Rust Unit & Simulation Invariant Tests
```bash
cargo test -p carrom-core -p carrom-physics -p carrom-rules -p carrom-shared -p carrom-solana -p carrom-network
```

### 4. Build & Test the Solana + MagicBlock Program
```bash
NO_DNA=1 anchor build
npm install
NO_DNA=1 anchor test
```
