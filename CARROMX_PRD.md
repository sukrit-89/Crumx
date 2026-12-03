# CarromX — End-to-End Product Requirements Document (PRD)

**Version:** 1.0.0  
**Date:** 2026-11-28  
**Status:** Implementation-Ready Draft  
**Target Stack:** Rust · Bevy (WASM) · Custom Fixed-Point 2D Physics · Solana (Anchor) · MagicBlock Ephemeral Rollups

---

## 1. Executive Summary

**CarromX** is a browser-based, real-time 1v1 multiplayer carrom board game built in **Rust** and **Bevy**, compiled to **WebAssembly (WASM)**, and powered by **Solana** and **MagicBlock Ephemeral Rollups (ER)** for verifiable, low-latency, blockchain-native gameplay.

Traditional board games on blockchains fail when they feel like DeFi dashboards—forcing players to approve wallet popups every turn, wait 400ms–2s per move, or pay gas for every action. CarromX solves this by separating **visual presentation** (60 FPS Bevy rendering in the browser) from **authoritative match execution** (MagicBlock Ephemeral Rollups with ~10–50ms execution and browser-managed Session Keys) and **durable settlement** (Solana L1).

During a match, the `MatchAccount` PDA is initialized on Solana L1, delegated to a MagicBlock Ephemeral Rollup, and mutated turn-by-turn via silent Session Key signatures. When the match concludes, the final state is committed and undelegated back to Solana L1 in a single settlement transaction. No token speculation or real-money wagering is required for the MVP.

---

## 2. Product Vision and Objectives

### 2.1 Vision
Deliver an authentic, tactile, wooden-board digital carrom experience in the browser where competitive fairness is cryptographically enforced, while blockchain interactions remain largely invisible during active play.

### 2.2 Core Objectives

| Objective ID | Objective | Success Indicator |
|---|---|---|
| **OBJ-01** | Recreate traditional physical carrom feel digitally | 60 FPS rendering, accurate elastic collisions, smooth wooden friction, intuitive mouse aiming |
| **OBJ-02** | Support real-time 1v1 online multiplayer | End-to-end turn sync under 150ms on MagicBlock ER with automatic reconnection |
| **OBJ-03** | Enforce authoritative, cheat-resistant game state | Client cannot forge scores, turns, or illegal shots; deterministic `carrom-physics` crate |
| **OBJ-04** | Seamless Web3 UX | Zero wallet popups during gameplay turns via Session Keys; playable offline without a wallet |
| **OBJ-05** | Modular, testable Rust architecture | Pure `no_std`-compatible `carrom-core` / `carrom-physics` / `carrom-rules` shared across client & verifier |

### 2.3 Product Philosophy
- **Gameplay First:** The game must be fun and responsive offline before any blockchain layer is attached.
- **Zero Unnecessary On-Chain Noise:** Animations, hover states, aiming previews, and cosmetics never touch the chain.
- **Explicit Trust Boundaries:** Every assumption about physics determinism, CU limits, and ER availability is documented and testable.

---

## 3. Product Scope

### 3.1 Phase Overview
1. **Phase 1 — Offline Game Engine:** Complete local 2-player pass-and-play / practice carrom in Bevy WASM (board, 19 coins, striker, physics, full ICF-aligned rules, scoring). Zero blockchain dependency.
2. **Phase 2 — Solana Foundation:** Wallet Standard connection, `PlayerProfile` & `MatchAccount` PDAs, match creation/joining/cancellation on Solana L1.
3. **Phase 3 — MagicBlock Integration:** Account delegation, Ephemeral Rollup routing (`getDelegationStatus`), Session Key authorization, authoritative `submit_shot` execution, `commit_and_undelegate` settlement, and failure recovery.
4. **Phase 4 — Online Multiplayer:** Lobby/matchmaking, readiness handshake, real-time ER state subscription, disconnect/timeout/abandonment handling, and reconnection.
5. **Phase 5 — Competitive Features (Post-MVP):** ELO/Glicko-2 rankings, seasonal leaderboards, bracket tournaments, spectator mode, and cosmetic board/striker NFTs.

---

## 4. Target Audience and Personas

| Persona | Profile | Primary Needs | Pain Points Solved |
|---|---|---|---|
| **Casual Carrom Player ("Aarav")** | Plays mobile/web board games; little or no crypto experience | Instant browser play, familiar wooden board, no wallet friction | Eliminates per-turn wallet popups; offers offline practice mode |
| **Competitive Strategist ("Meera")** | Knows traditional carrom rules (Queen cover, fouls, break angles) | Precise aiming, consistent physics, fair opponent matching, no cheating | Deterministic physics + on-chain/ER turn & rule enforcement |
| **Web3 Gamer ("Liam")** | Uses Phantom/Solflare; values verifiable match history & ownership | Provable match outcomes on Solana, fast UX, clean UI without DeFi clutter | MagicBlock ER ~10–50ms turns + verifiable L1 settlement |

---

## 5. User Stories

| ID | As a... | I want to... | So that... | Priority |
|---|---|---|---|---|
| **US-001** | Player | Play a full carrom match offline in my browser | I can practice and enjoy the game without connecting a wallet | MVP |
| **US-002** | Player | Aim and adjust shot power smoothly using my mouse | My shots feel natural, accurate, and responsive | MVP |
| **US-003** | Web3 Player | Connect my Solana browser wallet via Wallet Standard | My identity and match history are tied to my public key | MVP |
| **US-004** | Player A | Create an online match and share a Match ID / invite link | My friend or an opponent can join my board | MVP |
| **US-005** | Player B | Join an open match and confirm readiness | Both players start from a synchronized initial board | MVP |
| **US-006** | Active Player | Authorize a temporary Session Key once at match start | I can take every shot without signing wallet popups | MVP |
| **US-007** | Active Player | Execute a shot and see my opponent's board update in real time | The 1v1 match flows like a real tabletop game | MVP |
| **US-008** | Player | Reconnect to an active match after a brief browser refresh or network drop | I do not unfairly lose my match progress | MVP |
| **US-009** | Player | Claim a timeout win if my opponent abandons the match | Stalled games resolve cleanly on-chain | MVP |
| **US-010** | Player | View my settled match history and win/loss record | I can track my performance over time | MVP |
| **US-011** | Competitive Player | Play ranked matches and climb a global leaderboard | I can compete for top ratings | Post-MVP |

---

## 6. Functional Requirements

| ID | Category | Requirement | Phase |
|---|---|---|---|
| **FR-001** | Gameplay | Render a standard square carrom board with 4 corner pockets, 4 baselines, 4 baseline circles, and center circle/star | Phase 1 |
| **FR-002** | Gameplay | Spawn 9 White coins, 9 Black coins, and 1 Red Queen in the standard hexagonal center rack | Phase 1 |
| **FR-003** | Gameplay | Allow the active player to position the striker along their baseline, avoiding overlap with existing coins | Phase 1 |
| **FR-004** | Gameplay | Support pull-back/drag mouse aiming with direction ray preview and bounded shot power gauge | Phase 1 |
| **FR-005** | Physics | Execute deterministic 2D rigid-body circle physics (coin-coin, striker-coin, wall rebounds, surface friction, pocket capture) | Phase 1 |
| **FR-006** | Rules | Enforce complete carrom rules: break, coin color assignment, turn retention, Queen pocketing & cover, striker fouls, penalty coin return, and win detection | Phase 1 |
| **FR-007** | Wallet | Connect and disconnect Solana wallets in WASM via a Wallet Standard JS bridge | Phase 2 |
| **FR-008** | On-Chain | Create, join, initialize, and cancel `MatchAccount` PDAs on Solana L1 | Phase 2 |
| **FR-009** | MagicBlock | Delegate `MatchAccount` to a MagicBlock Ephemeral Rollup and resolve ER endpoint via router `getDelegationStatus` | Phase 3 |
| **FR-010** | MagicBlock | Authorize an ephemeral Session Key scoped to a specific `MatchAccount` with expiration timestamp | Phase 3 |
| **FR-011** | MagicBlock | Submit shots to the ER (`submit_shot`), enforcing turn order, action sequence nonce, and input bounds | Phase 3 |
| **FR-012** | MagicBlock | Commit and undelegate `MatchAccount` back to Solana L1 upon match completion (`commit_and_undelegate`) | Phase 3 |
| **FR-013** | Multiplayer | Synchronize ER state updates to both clients via WebSocket/polling and render opponent shots smoothly | Phase 4 |
| **FR-014** | Multiplayer | Enforce per-turn shot clock (e.g., 45s) and allow opponent to claim timeout victory (`claim_timeout`) | Phase 4 |
| **FR-015** | Multiplayer | Support match reconnection by fetching current `MatchAccount` state from ER (or L1 if undelegated) | Phase 4 |
| **FR-016** | UI | Display player profiles, match history, and leaderboard (basic profile & history in MVP; global ELO in Post-MVP) | Phase 4/5 |

---

## 7. Game Design Document (GDD)

### 7.1 World Coordinate System
To decouple physics from screen resolution, CarromX uses a fixed **Logical World Coordinate System** centered at `(0, 0)`:
- **Playing Surface:** Square of `[-370, +370] × [-370, +370]` logical units (`740 × 740` units, mapping 1:1 to standard `74 cm × 74 cm` tournament board where `10 units = 1 cm`).
- **Wooden Frame:** Outer border from `370` to `430` units (`6 cm` frame width).
- **Responsive Rendering:** Bevy's `OrthographicProjection` scales the `860 × 860` world viewport to fit the browser canvas while preserving a 1:1 aspect ratio. Physics never reads pixel coordinates.

### 7.2 Board Geometry & Proportions

| Element | Dimensions (Logical Units) | Coordinates / Placement |
|---|---|---|
| **Playing Surface** | `740 × 740` | `x ∈ [-370, 370]`, `y ∈ [-370, 370]` |
| **Corner Pockets (×4)** | Radius `r_pocket = 22.25` (`4.45 cm` dia) | Centers at `(±343.0, ±343.0)` (inset `27.0` from walls) |
| **Center Inner Circle** | Radius `r_inner = 16.0` | Centered at `(0, 0)` (holds Queen) |
| **Center Outer Circle** | Radius `r_outer = 85.0` | Centered at `(0, 0)` |
| **Baselines (×4)** | Length `470`, separation `31.8` | Player A (Bottom): `y = -255.0`, `x ∈ [-235, 235]`; Player B (Top): `y = +255.0`, `x ∈ [-235, 235]` |
| **Baseline End Circles (×8)** | Radius `15.9` | At `x = ±235.0` on each baseline |

### 7.3 Pieces & Properties

| Piece | Count | Radius (Units) | Mass (Relative) | Restitution | Color / Visual |
|---|---|---|---|---|---|
| **White Coin** | 9 | `15.5` (`3.1 cm` dia) | `1.0` | `0.85` | Warm ivory wood grain |
| **Black Coin** | 9 | `15.5` (`3.1 cm` dia) | `1.0` | `0.85` | Dark ebony wood grain |
| **Red Queen** | 1 | `15.5` (`3.1 cm` dia) | `1.0` | `0.85` | Crimson lacquer |
| **Striker** | 1 | `20.5` (`4.1 cm` dia) | `2.7` (`~15g` vs `5.5g` coin) | `0.88` | Acrylic/ivory patterned disc |

### 7.4 Starting Arrangement (Hexagonal Rack)
- **Queen:** `(0, 0)`.
- **Inner Ring (6 coins):** Alternating White/Black at radius `2 * r_coin + 0.2 = 31.2` at `60°` intervals (`0°, 60°, ..., 300°`).
- **Outer Ring (12 coins):** Alternating/standard Y-pattern at radius `4 * r_coin + 0.4` and `2 * sqrt(3) * r_coin + 0.35`, forming a tight 19-coin hexagon with zero initial overlap.

### 7.5 Striker Mechanics & Input
1. **Placement Phase:** Active player slides the striker along their baseline (`x ∈ [-235.0, +235.0]`, `y = -255.0` for Player A; `y = +255.0` for Player B). If the striker overlaps any coin on the board, the striker turns translucent red and shooting is disabled until moved to a valid non-overlapping spot.
2. **Aiming & Power (Mouse Drag-Back):**
   - Player clicks and drags *away* from the desired shot direction (slingshot mechanic) or drags a radial power ring around the striker.
   - **Aiming Ray:** Visual dotted line showing initial trajectory and first predicted wall/coin contact point (short preview only—no full multi-bounce solver cheat).
   - **Power Bounds:** `V_min = 120 units/s` (minimum threshold to count as a shot; dragging less than `V_min` cancels the aim), `V_max = 2200 units/s` (clamped).
   - **Touch Extension (Post-MVP):** Identical drag-back vector mapping using Bevy `Touches` events.

---

## 8. Carrom Rules and Scoring

CarromX implements a **unambiguous, standardized International Carrom Federation (ICF) ruleset** adapted for crisp online 1v1 play:

### 8.1 Piece Assignment & Opening Break
- **Player A (Creator)** plays **White** coins and shoots from the **Bottom** baseline (`y = -255`).
- **Player B (Joiner)** plays **Black** coins and shoots from the **Top** baseline (`y = +255`).
- *Note:* Fixed assignment (Player A = White, Player B = Black) eliminates ambiguity on the break. Player A always takes the opening break.

### 8.2 Turn Retention & Switching
- **Retain Turn:** Active player pockets at least one of their own coins without committing a foul.
- **Switch Turn:** Active player pockets zero of their own coins, OR commits any foul.

### 8.3 Queen Rules (Unambiguous Specification)
1. **Eligibility:** A player may pocket the Queen at any time, *provided* they have not already pocketed all 9 of their own coins (you cannot pocket the Queen as your very last piece without a cover, unless you pocket your last coin on the *same* shot as the Queen).
2. **Covering the Queen:**
   - **Same-Shot Cover:** If the player pockets the Queen AND at least one of their own coins in the *same* shot (with no foul), the Queen is immediately **Covered** by that player.
   - **Next-Shot Cover:** If the player pockets the Queen alone (no own coin, no foul), they **retain their turn** with `QueenState = PendingCover(player)`. On their *immediately following shot*, they must pocket at least one of their own coins (without a foul) to cover the Queen.
   - **Failed Cover:** If the player fails to pocket an own coin on the cover shot, or commits a foul, the Queen is **returned to the center `(0, 0)`** (or nearest non-overlapping spot along the center-to-striker axis), and the turn passes to the opponent.

### 8.4 Fouls & Penalties
- **Striker Pocketed:** If the striker enters any pocket:
  - Turn ends immediately (even if own coins were pocketed).
  - **Penalty:** 1 of the fouling player's already-pocketed coins is returned to the center `(0, 0)`. If the player has 0 pocketed coins, **no debt** is carried (simplified online rule; prevents infinite debt states).
  - If the Queen was pocketed on that foul shot (or was `PendingCover`), the Queen is also returned to center.
- **Opponent Coin Pocketed Only:** Not a foul, but the coin stays pocketed (helping the opponent) and the active player loses their turn.
- **Last-Coin + Striker Foul:** If a player pockets their final coin AND the striker in the same shot, the final coin + 1 penalty coin (if applicable) are returned, so the player does not win on a foul.

### 8.5 Endgame & Scoring
- **Board Win Condition:** A board ends immediately when either player has **all 9 of their coins pocketed** AND the Queen is **Covered** (by either player) or returned.
  - *Edge Case:* If Player A pockets their 9th coin while the Queen is still on the board (`QueenState = OnBoard`), Player A does **not** win yet; wait—under strict ICF rules, if a player sinks their last coin while the Queen is still on the board, they lose the board (3 points + opponent's remaining coins)! To keep CarromX intuitive for digital players while staying fair: **you cannot win until the Queen is pocketed & covered; if you sink your 9th coin while Queen is on the board, that 9th coin is returned to center and your turn ends.** (Explicitly documented here to avoid accidental instant-loss frustration).
- **Board Score Calculation:**
  - `Points = (Opponent Remaining Coins on Board × 1) + (3 if Winner Covered Queen else 0)`.
- **Match Modes:**
  - **Quick Match (MVP Default):** Single Board (1 board; highest score / board winner wins the match).
  - **Standard Match (Post-MVP):** First to 25 points (max 8 boards).

---

## 9. Physics and Simulation Architecture

### 9.1 The Determinism & Compute Challenge
- **Rapier 2D (`rapier2d` `0.36.x` with `enhanced-determinism`):** Provides cross-platform IEEE 754-2008 determinism on x86_64, ARM64, and WASM, **but cannot run inside a Solana SBF/BPF program** cleanly due to floating-point software emulation overhead, binary size limits, and Solana's Compute Unit (CU) budget (`200,000` default, `1,400,000` max per tx).
- **Custom Fixed-Point 2D Physics (`carrom-physics`):** Pure `no_std` Rust using `i64` fixed-point arithmetic (e.g., **Q32.32** or scaled **micrometers `1 unit = 1_000_000` sub-units**).

### 9.2 Physics Model Specification
- **Timestep:** Fixed `dt = 1 / 120 s` (`120 Hz`).
- **Max Ticks per Shot:** Bounded at `MAX_TICKS = 1200` (`10.0 seconds` simulated time). Any residual micro-velocity below `V_stop = 2.0 units/s` is clamped to `0` to guarantee finite termination.
- **Surface Friction:** Coulomb/exponential damping per tick: `v_{t+1} = v_t * (1 - mu * dt)` (in fixed-point) minus constant rolling drag `drag_const`, clamping to `0` when `|v| < V_stop`.
- **Collision Resolution:**
  - **Deterministic Ordering:** Pairwise checks iterate strictly in ascending `(id_a, id_b)` order (`0..=19`, where `0..=8` = White, `9..=17` = Black, `18` = Queen, `19` = Striker).
  - **Elastic Impulse:** Standard 2D circle-circle impulse along normalized collision normal `n` using integer square root (`isqrt`), positional correction (slop + percent) to prevent tunneling/overlap, and wall rebound against `±370.0` boundaries with restitution `e_wall = 0.80`.
  - **Pocket Detection:** Center-of-mass distance `dist_sq(coin, pocket_center) < (r_pocket - 0.15 * r_coin)^2` captures the coin and removes it from active collision pairs.

### 9.3 Authoritative Simulation Architecture (Option Comparison)

| Approach | Description | Pros | Cons / Risks | Verdict |
|---|---|---|---|---|
| **A. Full Physics in ER Tx** | Run all 1200 ticks inside `submit_shot` on MagicBlock ER | 100% trustless single-tx execution | 20 bodies × 1200 ticks = ~228,000 pair checks; likely exceeds 1.4M Solana CU limit on break shots | **Needs Phase 0 CU Benchmark** (likely too heavy for 1 tx) |
| **B. Chunked ER Physics** | Execute 60–100 ticks per ER tx via client/crank loop | 100% on-rollup trustless | 10–20 txs per shot; adds latency & complexity | Viable fallback |
| **C. Deterministic Client Sim + Optimistic ER Verification (Recommended MVP)** | Active player simulates locally with `carrom-physics`, submits `(shot_input, final_state, state_hash)` to ER; opponent's client verifies by running identical `carrom-physics` in <3ms and auto-acks or raises `dispute_shot` | <50k CU per `submit_shot`; instant 60 FPS client playback; zero trust in opponent if bisection/verifier resolves disputes | Requires challenge window or trusted referee/crank for disputes | **Recommended for MVP** |

**Client Visuals vs. Authoritative State:** Both clients run the exact same `carrom-physics` crate locally at 120 Hz, interpolated to 60 FPS for Bevy rendering. Thus, what the player sees is bit-for-bit identical to the authoritative simulation.

---

## 10. Multiplayer Architecture

### 10.1 Roles & Identifiers
- **Player A (Creator):** Creates `MatchAccount`, plays White, breaks first.
- **Player B (Joiner):** Joins `MatchAccount`, plays Black.
- **Match ID:** `u64` unique seed (or 8-byte random/sequential ID) used to derive the `MatchAccount` PDA.

### 10.2 Match Lifecycle
1. **Create (L1):** Player A calls `create_match(match_id)` → `MatchAccount` created in `WaitingForOpponent`.
2. **Join (L1):** Player B calls `join_match` → `MatchAccount` transitions to `ReadyToDelegate`.
3. **Session Key & Delegation (L1):** Each player authorizes an ephemeral Session Keypair in-browser (`authorize_session` or passed at delegate/init), and `delegate_match` delegates `MatchAccount` to the MagicBlock Delegation Program.
4. **ER Discovery:** Clients query MagicBlock Router `getDelegationStatus(match_pda)` to obtain the assigned ER `fqdn` and confirm `isDelegated: true`.
5. **Gameplay Loop (ER):**
   - Active player aims and fires → `submit_shot` sent to ER signed by their Session Key.
   - Opponent client subscribes to `MatchAccount` changes on the ER endpoint (WebSocket `accountSubscribe` with polling fallback), receives `ShotInput` + resulting state, plays the shot animation locally, and verifies `state_hash`.
   - Turn repeats until `MatchStatus::Completed`.
6. **Settlement (ER → L1):** `complete_and_undelegate` calls `MagicIntentBundleBuilder::commit_and_undelegate` on the ER. State is committed to Solana L1 and ownership returns to `carromx-program`.

### 10.3 Edge Cases & Failure Handling
- **Duplicate Shot Submission:** `action_seq: u32` strictly increments per shot. ER rejects any `submit_shot` where `input.expected_seq != match.action_seq`.
- **Stale State / Concurrent Txs:** Rejected by `action_seq` and `current_turn` checks on ER.
- **Player Disconnect / Reconnection:** On reload, client reads `getDelegationStatus`: if `isDelegated == true`, fetches `MatchAccount` from ER `fqdn` and resumes; if `false`, fetches final settled state from L1.
- **Player Timeout / Abandonment:** `last_action_ts: i64` updated on every valid shot. If `clock.unix_timestamp - last_action_ts > TURN_TIMEOUT_SECS` (e.g., 60s), the waiting player calls `claim_timeout` on the ER, transitioning to `Completed` and triggering `commit_and_undelegate`.
- **ER Unavailability / Failed Commit:** If the ER becomes unreachable mid-match, a recovery timeout allows forced undelegation or match voiding via MagicBlock's recovery path; if a commit fails, client retries with exponential backoff and queries `getDelegationStatus`.

---

## 11. Solana Architecture

### 11.1 Program Overview
- **Framework:** Anchor `1.0.2` (`anchor-lang = { version = "1.0.2", features = ["init-if-needed"] }`).
- **MagicBlock SDK:** `ephemeral-rollups-sdk = { version = "0.18.0", features = ["anchor"] }` (compatible with both MagicBlock Validator 1.x on mainnet/TEE and 2.0 on devnet regional ERs).
- **Program ID:** Single cohesive program `carromx_program` decorated with `#[ephemeral]` before `#[program]`.

### 11.2 Program Accounts (PDAs)

| Account | Seeds | Owner (Normal / Delegated) | Max Size | Purpose |
|---|---|---|---|---|
| `MatchAccount` | `["match", match_id.to_le_bytes()]` | `carromx_program` / Delegation Program | ~520 bytes (well under 10,240B ER commit cap) | Stores players, turn, `action_seq`, quantized coin states, scores, Queen state, status |
| `PlayerProfile` | `["player", wallet.key()]` | `carromx_program` (L1 only) | ~128 bytes | Tracks matches played, wins, losses, ELO (never delegated) |
| `SessionAuth` | `["session", match_pda.key(), player.key()]` | `carromx_program` / Delegated if needed | ~96 bytes | Maps a player's main wallet to an ephemeral `session_pubkey` + `expires_at` |

### 11.3 Program Instructions (Consolidated & Minimal)

| Instruction | Layer | Signer(s) | Key Validation | State Changes |
|---|---|---|---|---|
| `create_match(match_id)` | L1 | `player_a` | `match_id` unused; init `MatchAccount` | Sets `player_a`, status `WaitingForOpponent`, initial coin layout |
| `join_match()` | L1 | `player_b` | `status == WaitingForOpponent`, `player_b != player_a` | Sets `player_b`, status `Ready`, `current_turn = 0` (Player A) |
| `cancel_match()` | L1 | `player_a` | `status == WaitingForOpponent` | Closes `MatchAccount`, refunds rent to `player_a` |
| `authorize_session(session_key, expires_at)` | L1 | `player` | `player` is A or B; `expires_at > now` | Creates/updates `SessionAuth` PDA |
| `delegate_match()` | L1 | `payer` (`player_a` or `player_b`) | `status == Ready` | Uses `#[delegate]` + `delegate_account` CPI with `["match", match_id]` seeds |
| `submit_shot(shot_input, outcome)` | **ER** | `signer` (player or valid `SessionAuth`) | `status == Active`, `signer` matches `current_turn`, `expected_seq == action_seq`, valid baseline & power bounds | Applies outcome (or verifies), updates coin positions/statuses, Queen state, scores, `action_seq += 1`, `last_action_ts`. If board won → calls `commit_and_undelegate` |
| `dispute_shot(proof)` | **ER** | `opponent` | `action_seq == last_seq`, `hash(proof) != submitted_hash` | Flags match `Disputed` (or runs verifier resolution) |
| `claim_timeout()` | **ER** | `waiting_player` | `now - last_action_ts > TURN_TIMEOUT` | Sets winner = `waiting_player`, status `Completed`, calls `commit_and_undelegate` |
| `finalize_profile()` | L1 | `winner` or permissionless | `match.status == Completed` (undelegated on L1), `!match.profile_settled` | Updates `PlayerProfile` win/loss stats on L1 |

---

## 12. MagicBlock Integration

### 12.1 Architecture & Endpoints
- **Base Layer RPC:** `https://rpc.magicblock.app/devnet` (or `mainnet` post-MVP).
- **Router:** `https://devnet-router.magicblock.app/` (`getDelegationStatus` returns the assigned ER `fqdn`).
- **SDK Primitives:**
  - `#[ephemeral]` on `mod carromx_program` (injects `process_undelegation` callback).
  - `#[delegate]` on `DelegateMatch` context (`#[account(mut, del, seeds = [...], bump)] pub match_account: AccountInfo<'info>`).
  - `#[commit]` on `SubmitShot` / `ClaimTimeout` contexts (adds `magic_context` and `magic_program`).
  - `MagicIntentBundleBuilder::new(...).commit_and_undelegate(&[...]).build_and_invoke()?` for terminal settlement.

### 12.2 Commit Economics & Limits (Verified)
- **Account Size Limit:** Live MagicBlock validators refuse to commit accounts larger than **10,240 bytes**. `MatchAccount` is ~520 bytes, safely within limits.
- **No-Vault Commit Cap:** Without a `magic_fee_vault` and delegated payer, plain `commit` calls fail at commit nonce 10 (`0xA0000000` on commit 11). **Design Decision:** CarromX executes **zero intermediate commits** during normal turns. Only terminal `commit_and_undelegate` is invoked at match end (allowed even at cap), minimizing cost and eliminating mid-match commit failures.

### 12.3 Sequence Diagram: Match Execution & Settlement

```mermaid
sequenceDiagram
    autonumber
    participant Browser as Bevy WASM Client
    participant Wallet as Browser Wallet (Standard)
    participant L1 as Solana L1 (carromx_program)
    participant Router as MagicBlock Router
    participant ER as MagicBlock Ephemeral Rollup

    Browser->>Wallet: Request sign create_match + authorize_session + delegate_match
    Wallet-->>Browser: Signed L1 Tx(s)
    Browser->>L1: Submit create_match / join_match / delegate_match
    L1-->>Router: MatchAccount owned by Delegation Program
    Browser->>Router: getDelegationStatus(match_pda)
    Router-->>Browser: { isDelegated: true, fqdn: "devnet-us.magicblock.app" }

    loop Every Turn (Silent Session Key)
        Browser->>Browser: Local carrom-physics simulation (120 Hz)
        Browser->>ER: submit_shot(shot_input, outcome) [signed by SessionKey]
        ER->>ER: Validate turn, seq, bounds, update MatchAccount (~10-50ms)
        ER-->>Browser: WebSocket MatchAccount update to both players
    end

    Note over Browser,ER: Match Won or Timeout Claimed
    Browser->>ER: submit_shot (winning) / claim_timeout
    ER->>ER: MagicIntentBundleBuilder.commit_and_undelegate()
    ER-->>L1: Final MatchAccount state committed & ownership restored
    Browser->>L1: finalize_profile() -> Updates PlayerProfile stats
```

---

## 13. Deterministic State and Anti-Cheat

### 13.1 Authoritative State Representation
To fit compactly on-chain and remain deterministic across WASM, x86_64, and ARM64:
- **Coordinates & Velocities:** Quantized `i32` (in `1/1000` logical units, i.e., micrometers; range `±2.14e6` units easily covers `±370` board).
- **Coins Array:** `[CoinState; 19]` where `CoinState` = `{ x: i32, y: i32, status: u8 }` (`status`: `0 = OnBoard`, `1 = PocketedWhite`, `2 = PocketedBlack`, `3 = PocketedByFoul`, etc.). Note: **resting velocities are always 0** between turns, so velocities do NOT need to be stored in `MatchAccount`!
- **State Hash:** `blake3` or `sha256` over `(match_id, action_seq, current_turn, coins[0..19], queen_state, scores)` for fast client cross-verification.

### 13.2 Shot Input Representation
```rust
pub struct ShotInput {
    pub expected_seq: u32,
    pub striker_x: i32, // Quantized baseline X in [-235_000, +235_000]
    pub vx: i32,        // Initial X velocity
    pub vy: i32,        // Initial Y velocity
}
```
Validation checks on ER:
- `striker_x` within `[-235_000, 235_000]` and does not overlap any `OnBoard` coin.
- `V_min^2 <= vx^2 + vy^2 <= V_max^2` (checked via `i64` arithmetic to prevent overflow).

### 13.3 Anti-Cheat Guarantees
- **No Client-Side Trust for Rules:** Turn order, `action_seq`, shot bounds, and win conditions are enforced by the ER program.
- **No "Impossible Shot" Cheating:** Opponent's client re-simulates `ShotInput` locally. Any discrepancy between `submitted_state_hash` and `local_sim_hash` is immediately detected and flagged via `dispute_shot`.

---

## 14. UI/UX Specification

### 14.1 Aesthetic Direction
- **Theme:** Warm, tactile, traditional rosewood/sheesham and maple wood textures, subtle brass corner accents, crisp ivory/ebony coins. Avoid neon/cyberpunk Web3 clichés.
- **Screen Real Estate:** During active gameplay, the carrom board occupies **≥75% of the viewport**.

### 14.2 Screen Inventory

| Screen | Purpose | Key Components | Navigation & States |
|---|---|---|---|
| **1. Landing Page** | First impression & quick entry | Hero board visual, "Play Offline" CTA, "Connect Wallet" CTA | Routes to Main Menu or Offline Board |
| **2. Main Menu** | Mode selection | Offline Practice, Quick Online Match, Create/Join Match, Profile, History | Shows Wallet pill top-right |
| **3. Wallet Connection** | Wallet Standard modal | Phantom, Solflare, Backpack list; connection status | Handles missing extension & user rejection |
| **4. Player Profile** | Stats overview | Pubkey (truncated), Wins/Losses, Win Rate, Matches Played | Fetches `PlayerProfile` PDA (empty state if new) |
| **5. Matchmaking** | Find open 1v1 match | Open match list / "Auto-Match" button, Refresh | Polls `getProgramAccounts` for `WaitingForOpponent` |
| **6. Create Match** | Host a new 1v1 game | Match ID generator, Shareable Invite Link, Cancel button | Transitions to Lobby on `create_match` confirmation |
| **7. Join Match** | Enter via link or ID | Match ID input, Match preview, "Join Match" button | Validates match exists and is open |
| **8. Game Lobby** | Pre-game readiness & delegation | Player A & B badges, "Authorize Session & Start" button | Shows delegation progress spinner |
| **9. Carrom Board** | Active gameplay | Wooden board, aiming ray, power gauge, Turn Banner, Coin counts, Turn Timer (45s), Connection/ER status dot | Desktop: side HUD panels; Mobile (post-MVP): top/bottom compact HUD |
| **10. Match Result** | Post-game summary | Winner banner, Score breakdown, Settlement status ("Settled on Solana"), Rematch / Menu | Shows L1 tx signature link |
| **11. Match History** | Past games | List of settled matches, opponent, score, date, explorer link | Queries L1 transactions/accounts |
| **12. Leaderboard** | Competitive rankings *(Post-MVP)* | Top players by ELO, wins | Paginated table |

---

## 15. System Architecture

### 15.1 Cargo Workspace Structure
```text
carromx/
  Cargo.toml                  # Workspace root
  README.md
  crates/
    carrom-core/              # Shared types, quantized coords, state hash (no_std)
    carrom-physics/           # Deterministic fixed-point 2D physics engine (no_std)
    carrom-rules/             # ICF rules, Queen cover, fouls, win detection (no_std)
    carrom-shared/            # Serialization DTOs & protocol messages
    carrom-client/            # Bevy 0.20 WASM app (rendering, audio, mouse input, UI)
    carrom-solana/            # WASM-compatible JS-bridge bindings for Wallet Standard & RPC
    carrom-network/           # ER WebSocket/polling sync, reconnect, timeout orchestration
  programs/
    carromx-program/          # Anchor 1.0.2 + ephemeral-rollups-sdk 0.18.0 program
  web/                        # Trunk index.html + TypeScript Wallet Standard / MagicBlock bridge
  tests/
    simulation/               # Determinism, fuzz, and CU estimation benchmarks
    integration/              # Local validator / Surfpool / MagicBlock ER tests
  assets/
    textures/                 # Wood board, coins, striker sprites
    audio/                    # Clack, pocket drop, wood thud SFX
    fonts/
```

### 15.2 Dependency & Data-Flow Diagram

```mermaid
flowchart TB
    subgraph Browser ["Browser (WASM + JS Bridge)"]
        Client["carrom-client (Bevy 0.20)"]
        Net["carrom-network"]
        SolClient["carrom-solana (wasm-bindgen)"]
        JSBridge["web/ TS Wallet & MagicBlock Bridge"]
        Client --> Net
        Net --> SolClient
        SolClient --> JSBridge
    end

    subgraph Shared ["Pure Rust (no_std)"]
        Core["carrom-core"]
        Phys["carrom-physics"]
        Rules["carrom-rules"]
        Phys --> Core
        Rules --> Core
    end

    Client --> Phys
    Client --> Rules

    subgraph Chain ["Blockchain Infrastructure"]
        L1["Solana L1 (carromx-program)"]
        Router["MagicBlock Router"]
        ER["MagicBlock Ephemeral Rollup"]
        L1 <-->|delegate / commit_and_undelegate| ER
        Router -->|getDelegationStatus| ER
    end

    Program["programs/carromx-program"] --> Core
    Program --> Rules
    JSBridge -->|L1 Txs| L1
    JSBridge -->|Discover FQDN| Router
    JSBridge -->|ER Txs & WS| ER
```

---

## 16. Data Models and Account Structures

### 16.1 `MatchAccount` (Anchor Account)
```rust
#[account]
pub struct MatchAccount {
    pub match_id: u64,              // 8B
    pub player_a: Pubkey,           // 32B (White)
    pub player_b: Pubkey,           // 32B (Black)
    pub status: MatchStatus,        // 1B (Waiting, Ready, Active, Completed, Disputed, Cancelled)
    pub current_turn: u8,           // 1B (0 = Player A, 1 = Player B)
    pub action_seq: u32,            // 4B (Monotonic shot counter)
    pub last_action_ts: i64,        // 8B (Unix timestamp for timeout)
    pub queen_state: QueenState,    // 2B (OnBoard, PendingCover(u8), Covered(u8))
    pub coins: [CoinState; 19],     // 19 * 9B = 171B (x: i32, y: i32, status: u8)
    pub score_a: u8,                // 1B
    pub score_b: u8,                // 1B
    pub winner: Option<Pubkey>,     // 33B
    pub state_hash: [u8; 32],       // 32B
    pub profile_settled: bool,      // 1B
    pub bump: u8,                   // 1B
}
// Total: 8 (discriminator) + ~358 bytes << 10,240B MagicBlock commit limit
```

---

## 17. State Machines and Sequence Diagrams

### 17.1 Match State Machine

```mermaid
stateDiagram-v2
    [*] --> WaitingForOpponent: create_match (L1)
    WaitingForOpponent --> Cancelled: cancel_match (L1)
    WaitingForOpponent --> Ready: join_match (L1)
    Ready --> Active: delegate_match (L1 -> ER)
    Active --> Active: submit_shot (ER)
    Active --> Disputed: dispute_shot (ER)
    Active --> Completed: Board Won / claim_timeout (ER -> commit_and_undelegate)
    Disputed --> Completed: Verifier / Timeout Resolution
    Completed --> [*]: finalize_profile (L1)
```

---

## 18. Security and Threat Model

| Threat | Attack Scenario | Impact | Mitigation | Residual Risk |
|---|---|---|---|---|
| **Modified Client / Forged Outcome** | Attacker modifies WASM to submit `score = 9` | Unfair win | Opponent client re-simulates `ShotInput` with `carrom-physics` and triggers `dispute_shot` on hash mismatch | Requires dispute handler / verifier availability |
| **Unauthorized Turn / Replay** | Attacker replays old `submit_shot` tx or shoots out of turn | Corrupts board state | ER program enforces `current_turn` signer check and `expected_seq == action_seq` | None if ER validates |
| **Session Key Theft** | XSS steals in-memory Session Key | Unauthorized shots in current match | Session Key is scoped strictly to `MatchAccount` + short expiry; holds zero SOL/SPL | Mitigated by CSP & non-custodial scope |
| **Delegation Lifecycle Attack** | Submitting ER tx to wrong endpoint or before delegation settles | Tx failure / stuck match | Query Router `getDelegationStatus` before routing; verify `isDelegated: true` | Network latency during handoff |
| **Rollup Downtime** | ER node goes offline mid-match | Match stalls | Detect via heartbeat/timeout; expose recovery path to void/undelegate | Temporary service disruption |

**Testing Recommendations:** `cargo-fuzz` on `carrom-physics` collision & fixed-point math; property-based tests (`proptest`) for invariant conservation (19 coins always accounted for); LiteSVM/Mollusk for Anchor instruction constraints; Surfpool + live MagicBlock devnet ER for delegation/commit lifecycle.

---

## 19. Non-Functional Requirements

| ID | Category | Requirement | Target | Scope |
|---|---|---|---|---|
| **NFR-001** | Performance | Frame rate during active physics | ≥ 60 FPS on desktop Chromium/Firefox | MVP |
| **NFR-002** | Performance | Local 1200-tick shot simulation time | < 5 ms in WASM | MVP |
| **NFR-003** | Networking | ER shot confirmation & opponent sync | < 200 ms p95 (excluding network RTT) | MVP |
| **NFR-004** | Size | WASM bundle size (gzipped) | < 8 MB | MVP |
| **NFR-005** | Reliability | Zero silent loss of accepted shots | Idempotent retry + `action_seq` check | MVP |
| **NFR-006** | Compatibility | Desktop Chrome, Edge, Firefox (WebGL2) | Latest 2 major versions | MVP |
| **NFR-007** | Compatibility | Mobile Safari / Chrome touch layout | Responsive HUD | Post-MVP |

---

## 20. Development Roadmap

- **Phase 0 — Technical Research & Validation:** Benchmark `carrom-physics` CU usage in Solana SBF; validate `bevy 0.20` + `trunk` WASM build; test `ephemeral-rollups-sdk 0.18.0` on MagicBlock devnet.
- **Phase 1 — Offline Bevy Carrom Game:** `carrom-core`, `carrom-physics`, `carrom-rules`, and `carrom-client` playable end-to-end in browser.
- **Phase 2 — Deterministic Physics & Complete Rules:** Bit-exact cross-platform tests (Linux x86_64 vs WASM), full Queen/foul/edge-case test suite.
- **Phase 3 — Solana Program Development:** `carromx-program` Anchor accounts, PDAs, Session Keys, LiteSVM/Mollusk unit tests.
- **Phase 4 — MagicBlock Integration:** Delegation, ER routing, `submit_shot`, `commit_and_undelegate`, Surfpool/Devnet ER tests.
- **Phase 5 — Multiplayer Implementation:** WebSocket sync, matchmaking lobby, turn timer, disconnect/reconnect, timeout claims.
- **Phase 6 — Security Testing & Public Testnet:** Fuzzing, invariant tests, threat-model audit, public devnet playtest.
- **Phase 7 — Production Release Preparation:** Mainnet-beta config, monitoring, error telemetry, asset optimization.
- **Phase 8 — Competitive Features:** ELO rankings, leaderboards, tournaments, spectator mode, cosmetics.

---

## 21. MVP Scope

- **Included in MVP:** Browser Bevy WASM client, offline practice mode, full ICF-aligned carrom rules, deterministic fixed-point physics, Wallet Standard connection, `MatchAccount` & `PlayerProfile` PDAs, MagicBlock ER delegation & Session Keys, 1v1 online multiplayer (Quick Match 1-board), turn timer & timeout claim, reconnection, basic profile & match history.
- **Excluded from MVP:** Token creation/wagering, ranked ELO ladders, tournaments, spectator mode, mobile touch optimization, cosmetic NFTs.

---

## 22. Testing Strategy

- **Unit Tests (`cargo test`):** Elastic collision conservation, friction decay, pocket capture thresholds, Queen cover/return, striker foul penalty return.
- **Simulation & Determinism Tests:** Identical `ShotInput` produces identical `state_hash` across `x86_64` native and `wasm32-unknown-unknown`; `MAX_TICKS` termination guaranteed.
- **Blockchain Tests (LiteSVM / Devnet):** PDA seed derivation, unauthorized signer rejection, `action_seq` replay rejection, `delegate` → ER `submit_shot` → `commit_and_undelegate` → `finalize_profile`.
- **Multiplayer & Browser Tests:** Simultaneous shot race rejection, mid-match refresh reconnection, Chromium/Firefox WASM load & 60 FPS check.

---

## 23. Risks and Mitigations

| Risk | Prob. | Impact | Mitigation | Validation Experiment & Go/No-Go |
|---|---|---|---|---|
| **R1: Full physics exceeds Solana/ER CU limit** | High | High | Use Option C (deterministic client sim + hash commit + dispute/verifier) | Benchmark 1200-tick break in SBF; if >1.4M CU, lock Option C |
| **R2: Cross-arch float non-determinism** | High | Critical | Zero `f32`/`f64` in `carrom-physics`; pure `i64` fixed-point | Compare `state_hash` of 1000 random shots on x86_64 vs WASM (0 diffs) |
| **R3: Bevy WASM + Wallet Standard friction** | Medium | Medium | Isolate wallet/RPC in TS bridge via `wasm-bindgen` | Prototype connect + sign in Trunk + Chromium |
| **R4: MagicBlock commit cap (10 commits)** | Low | High | Only invoke `commit_and_undelegate` at match end | Verify 0 intermediate commits in ER integration test |

---

## 24. Acceptance Criteria (Sample Critical Paths)

- **AC-01 (Queen Cover):** *Given* Player A pockets the Queen without a foul and no own coin, *When* Player A fails to pocket a White coin on their next shot, *Then* the Queen returns to `(0, 0)` and the turn passes to Player B.
- **AC-02 (Determinism):** *Given* any valid `BoardState` and `ShotInput`, *When* simulated on native `x86_64` and `wasm32-unknown-unknown`, *Then* both produce the exact same `state_hash` and final coin coordinates.
- **AC-03 (Session Key Gameplay):** *Given* an active delegated match with a valid `SessionAuth`, *When* Player A takes 10 consecutive shots, *Then* 0 browser wallet approval popups appear and all 10 shots settle on the MagicBlock ER.
- **AC-04 (Terminal Settlement):** *Given* Player A pockets their 9th coin with Queen covered, *When* `submit_shot` completes on ER, *Then* `commit_and_undelegate` returns `MatchAccount` ownership to `carromx_program` on L1 with `status == Completed`.

---

## 25. Open Technical Questions

1. **Dispute Resolution Authority (Option C):** Should `dispute_shot` in MVP be resolved by a deterministic on-chain bisection proof (multi-tx) or a lightweight MagicBlock TEE/verifier oracle?
2. **Matchmaking Indexer:** Should open `WaitingForOpponent` matches be queried directly via RPC `getProgramAccounts` (with `memcmp` filter) or via a lightweight off-chain lobby indexer for faster filtering?
3. **Bevy `0.20` WASM Bundle Size:** Exact gzipped binary size of Bevy `0.20` with minimal default features (`2d`, `webgl2`, `audio`) needs measurement in Phase 0.

---

## 26. Glossary

- **ER (Ephemeral Rollup):** MagicBlock's high-speed, low-latency Solana-compatible execution environment for delegated accounts.
- **Delegation:** Temporarily transferring base-layer account ownership to MagicBlock's Delegation Program so an ER validator can mutate it.
- **Session Key:** An ephemeral in-browser keypair authorized by a player's main wallet to sign gameplay transactions silently.
- **Queen Cover:** Traditional carrom rule requiring a player who pockets the Red Queen to pocket one of their own coins on the same or immediately following shot.

---

## 27. Official References

- **Bevy Engine:** https://bevy.org/ | https://github.com/bevyengine/bevy
- **Solana Docs:** https://solana.com/docs
- **Anchor Framework:** https://www.anchor-lang.com/
- **MagicBlock Docs & SDK:** https://docs.magicblock.gg/ | https://github.com/magicblock-labs
- **Rapier Physics:** https://rapier.rs/
