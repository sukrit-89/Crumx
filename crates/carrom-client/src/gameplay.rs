use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use carrom_core::{
    FixedVec2, MatchStatus, PieceStatus, PlayerSide, ShotInput, BASELINE_HALF_LEN, COIN_RADIUS,
    HALF_BOARD, MAX_TICKS_PER_SHOT, NUM_COINS, SIM_HZ, STRIKER_INDEX, STRIKER_RADIUS, V_MAX,
    V_MIN,
};
use carrom_physics::{validate_shot_input, ShotSimOutput, SimulationWorld};
use carrom_rules::apply_shot_outcome;

use crate::ai::choose_ai_shot;
use crate::board::{from_world, to_world, CoinVisual, StrikerVisual};
use crate::state::{AppScreen, GameSession, NetworkBridgeRes, TurnPhase, VisualEffects};

pub fn handle_global_shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<GameSession>,
    mut next_turn: ResMut<NextState<TurnPhase>>,
    mut next_screen: ResMut<NextState<AppScreen>>,
) {
    if keys.just_pressed(KeyCode::KeyR) {
        let mode = session.mode;
        *session = GameSession::new_with_mode(mode);
        next_turn.set(TurnPhase::Aiming);
        next_screen.set(AppScreen::Playing);
    } else if keys.just_pressed(KeyCode::Escape) {
        next_screen.set(AppScreen::MainMenu);
    }
}

/// Checks if the striker at `striker_x` overlaps any on-board coin.
pub fn is_striker_overlapping(session: &GameSession) -> bool {
    let sx = session.striker_x as i64;
    let sy = session.board.current_turn.baseline_y();
    let min_dist = STRIKER_RADIUS + COIN_RADIUS;
    let min_dist_sq = (min_dist as i128) * (min_dist as i128);
    session.board.coins.iter().any(|c| {
        if c.status != PieceStatus::OnBoard {
            return false;
        }
        let dx = (sx - c.x as i64) as i128;
        let dy = (sy - c.y as i64) as i128;
        dx * dx + dy * dy < min_dist_sq
    })
}

pub fn handle_aim_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    net: Res<NetworkBridgeRes>,
    mut session: ResMut<GameSession>,
    mut next_turn: ResMut<NextState<TurnPhase>>,
) {
    if session.is_ai_turn() {
        session.pending_ai_shot = Some(choose_ai_shot(&session.board));
        session.ai_timer.reset();
        next_turn.set(TurnPhase::AiThinking);
        return;
    }

    if !net.session.is_local_turn(&session.board) {
        return;
    }

    let slide_step = 2_500;
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        session.striker_x =
            (session.striker_x as i64 - slide_step).clamp(-BASELINE_HALF_LEN, BASELINE_HALF_LEN) as i32;
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        session.striker_x =
            (session.striker_x as i64 + slide_step).clamp(-BASELINE_HALF_LEN, BASELINE_HALF_LEN) as i32;
    }

    let Ok(window) = windows.single() else { return };
    let Ok((camera, cam_tf)) = camera_q.single() else { return };
    let Some(cursor_px) = window.cursor_position() else { return };
    let Ok(cursor_world) = camera.viewport_to_world_2d(cam_tf, cursor_px) else { return };

    let striker_pos = Vec2::new(
        to_world(session.striker_x as i64),
        to_world(session.board.current_turn.baseline_y()),
    );

    if mouse.just_pressed(MouseButton::Left) {
        let rail_y = if session.board.current_turn == PlayerSide::PlayerA { -402.0 } else { 402.0 };
        if cursor_world.distance(striker_pos) <= to_world(STRIKER_RADIUS) * 2.6 {
            session.drag_start_world = Some(striker_pos);
            session.drag_current_world = Some(cursor_world);
        } else if ((cursor_world.y - striker_pos.y).abs() < 42.0
            || (cursor_world.y - rail_y).abs() < 26.0)
            && cursor_world.x.abs() <= to_world(BASELINE_HALF_LEN)
        {
            session.striker_x = from_world(cursor_world.x)
                .clamp(-BASELINE_HALF_LEN, BASELINE_HALF_LEN) as i32;
        }
    } else if mouse.pressed(MouseButton::Left) && session.drag_start_world.is_some() {
        session.drag_current_world = Some(cursor_world);
    } else if mouse.just_released(MouseButton::Left) {
        if let (Some(start), Some(end)) = (session.drag_start_world, session.drag_current_world) {
            let pull = start - end;
            let vel_world = pull * 6.0;
            let speed_world = vel_world.length();
            let clamped = if speed_world > to_world(V_MAX) {
                vel_world.normalize() * to_world(V_MAX)
            } else {
                vel_world
            };

            let input = ShotInput {
                expected_seq: session.board.action_seq,
                striker_x: session.striker_x,
                vx: from_world(clamped.x) as i32,
                vy: from_world(clamped.y) as i32,
            };

            match validate_shot_input(&session.board, &input) {
                Ok(()) => {
                    session.last_shot_input = Some(input);
                    session.sim_world = Some(SimulationWorld::from_board_and_shot(&session.board, &input));
                    session.drag_start_world = None;
                    session.drag_current_world = None;
                    next_turn.set(TurnPhase::Simulating);
                    return;
                }
                Err(_) if speed_world >= to_world(V_MIN) => {
                    session.show_toast("Overlap! Slide striker to a clear spot.");
                }
                _ => {}
            }
        }
        session.drag_start_world = None;
        session.drag_current_world = None;
    }
}

pub fn step_ai_thinking(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    mut next_turn: ResMut<NextState<TurnPhase>>,
) {
    session.ai_timer.tick(time.delta());
    if let Some(shot) = session.pending_ai_shot {
        // Smoothly glide striker toward AI target X over ~1s
        let target_x = shot.striker_x;
        let t = (time.delta_secs() * 5.0).min(1.0);
        session.striker_x += ((target_x - session.striker_x) as f32 * t) as i32;
        if session.ai_timer.is_finished() {
            session.striker_x = target_x;
            session.pending_ai_shot = None;
            session.sim_world = Some(SimulationWorld::from_board_and_shot(&session.board, &shot));
            next_turn.set(TurnPhase::Simulating);
        }
    } else {
        next_turn.set(TurnPhase::Aiming);
    }
}

/// Draws striker rail, overlap warning, power ring, dotted trajectory, and target coin deflection.
pub fn draw_aim_gizmo(session: Res<GameSession>, mut gizmos: Gizmos) {
    let striker_pos = Vec2::new(
        to_world(session.striker_x as i64),
        to_world(session.board.current_turn.baseline_y()),
    );
    let striker_r = to_world(STRIKER_RADIUS);

    // Draw sleek Striker Control Rail on the wooden frame during player turn
    if !session.is_ai_turn() {
        let rail_y = if session.board.current_turn == PlayerSide::PlayerA { -402.0 } else { 402.0 };
        let half = to_world(BASELINE_HALF_LEN);
        gizmos.line_2d(
            Vec2::new(-half, rail_y),
            Vec2::new(half, rail_y),
            Color::srgba(0.76, 0.58, 0.24, 0.55),
        );
        let handle_pos = Vec2::new(striker_pos.x, rail_y);
        gizmos.circle_2d(handle_pos, 10.0, Color::srgb(0.95, 0.75, 0.25));
        gizmos.circle_2d(handle_pos, 5.0, Color::srgb(0.20, 0.10, 0.05));
    }

    if is_striker_overlapping(&session) {
        gizmos.circle_2d(striker_pos, striker_r + 4.0, Color::srgb(0.95, 0.20, 0.20));
        gizmos.circle_2d(striker_pos, striker_r + 7.5, Color::srgba(0.95, 0.20, 0.20, 0.55));
        return;
    }

    if let (Some(start), Some(end)) = (session.drag_start_world, session.drag_current_world) {
        let pull = start - end;
        let speed = (pull.length() * 6.0).min(to_world(V_MAX));

        // Slingshot pull-back cord
        gizmos.line_2d(start, end, Color::srgba(0.96, 0.88, 0.72, 0.45));
        gizmos.circle_2d(end, 5.0, Color::srgba(0.96, 0.88, 0.72, 0.75));

        if speed < to_world(V_MIN) {
            gizmos.circle_2d(start, striker_r + 5.0, Color::srgba(0.75, 0.75, 0.75, 0.55));
            return;
        }
        let dir = pull.normalize_or_zero();
        let ratio = speed / to_world(V_MAX);
        let color = Color::srgb(0.25 + 0.75 * ratio, 0.92 - 0.58 * ratio, 0.18);

        // Dual power rings around striker
        gizmos.circle_2d(start, striker_r + 6.0 + ratio * 18.0, color);
        gizmos.circle_2d(start, striker_r + 2.5, color);

        // Raycast against coins & walls for ghost-ball impact + deflection preview
        let (hit_dist, hit_coin_center) = raycast_first_hit(start, dir, &session);
        let impact_pt = start + dir * hit_dist;

        // Dotted trajectory line
        let step = 16.0_f32;
        let mut d = striker_r + 6.0;
        while d < hit_dist - 4.0 {
            let dot_pos = start + dir * d;
            gizmos.circle_2d(dot_pos, 2.2, color);
            d += step;
        }

        // Ghost ball at impact
        gizmos.circle_2d(impact_pt, striker_r * 0.90, Color::srgba(1.0, 0.92, 0.55, 0.65));

        // Target coin predicted deflection line
        if let Some(coin_ctr) = hit_coin_center {
            let push_dir = (coin_ctr - impact_pt).normalize_or_zero();
            gizmos.line_2d(
                coin_ctr,
                coin_ctr + push_dir * (75.0 + ratio * 75.0),
                Color::srgba(1.0, 0.88, 0.35, 0.85),
            );
        }
    } else if !session.is_ai_turn() {
        gizmos.circle_2d(striker_pos, striker_r + 3.5, Color::srgba(0.96, 0.85, 0.45, 0.65));
    }
}

fn raycast_first_hit(origin: Vec2, dir: Vec2, session: &GameSession) -> (f32, Option<Vec2>) {
    let limit = to_world(HALF_BOARD - STRIKER_RADIUS);
    let mut best_t = 360.0_f32;
    let mut hit_coin: Option<Vec2> = None;

    if dir.x.abs() > 1e-4 {
        let tx = if dir.x > 0.0 { (limit - origin.x) / dir.x } else { (-limit - origin.x) / dir.x };
        if tx > 0.0 {
            best_t = best_t.min(tx);
        }
    }
    if dir.y.abs() > 1e-4 {
        let ty = if dir.y > 0.0 { (limit - origin.y) / dir.y } else { (-limit - origin.y) / dir.y };
        if ty > 0.0 {
            best_t = best_t.min(ty);
        }
    }

    let r_sum = to_world(STRIKER_RADIUS + COIN_RADIUS);
    for c in &session.board.coins {
        if c.status != PieceStatus::OnBoard {
            continue;
        }
        let center = Vec2::new(to_world(c.x as i64), to_world(c.y as i64));
        let oc = origin - center;
        let b = oc.dot(dir);
        let c_term = oc.length_squared() - r_sum * r_sum;
        let disc = b * b - c_term;
        if disc >= 0.0 {
            let t = -b - disc.sqrt();
            if t > 0.0 && t < best_t {
                best_t = t;
                hit_coin = Some(center);
            }
        }
    }
    (best_t, hit_coin)
}

pub fn step_physics_sim(
    mut session: ResMut<GameSession>,
    net: Res<NetworkBridgeRes>,
    mut effects: ResMut<VisualEffects>,
    mut next_turn: ResMut<NextState<TurnPhase>>,
    mut next_screen: ResMut<NextState<AppScreen>>,
) {
    let Some(world) = session.sim_world.as_mut() else {
        next_turn.set(TurnPhase::Aiming);
        return;
    };

    let prev_pocketed = world.pocketed_coins;
    let prev_striker_p = world.striker_pocketed;
    world.step_tick();

    // Spawn golden/crimson pocket flash ripple whenever a piece drops in!
    for i in 0..NUM_COINS {
        if world.pocketed_coins[i] && !prev_pocketed[i] {
            let p = world.bodies[i].pos;
            effects.spawn_ripple(
                Vec2::new(to_world(p.x), to_world(p.y)),
                Color::srgb(1.0, 0.84, 0.25),
                42.0,
                0.40,
            );
        }
    }
    if world.striker_pocketed && !prev_striker_p {
        let p = world.bodies[STRIKER_INDEX].pos;
        effects.spawn_ripple(
            Vec2::new(to_world(p.x), to_world(p.y)),
            Color::srgb(0.95, 0.22, 0.22),
            48.0,
            0.45,
        );
    }

    if world.is_at_rest() || world.tick_count >= MAX_TICKS_PER_SHOT {
        let mut final_positions = [FixedVec2::ZERO; NUM_COINS];
        for (i, pos) in final_positions.iter_mut().enumerate() {
            *pos = world.bodies[i].pos;
        }
        let sim_out = ShotSimOutput {
            final_positions,
            pocketed_coins: world.pocketed_coins,
            striker_pocketed: world.striker_pocketed,
            ticks_taken: world.tick_count,
        };

        let prev_queen = session.board.queen_state;
        let outcome = apply_shot_outcome(&session.board, &sim_out);
        session.board = outcome.next_state;
        session.sim_world = None;
        session.striker_x = 0;

        if session.mode == crate::state::GameMode::Online {
            if let Some(shot_input) = session.last_shot_input.take() {
                net.solana.trigger_submit_shot(shot_input, &session.board);
            }
        }

        if session.board.status == MatchStatus::Completed {
            let winner_label = match session.board.winner {
                Some(PlayerSide::PlayerA) => "Player A (White)",
                Some(PlayerSide::PlayerB) => {
                    if session.mode == crate::state::GameMode::VsAi {
                        "Carrom Bot (Black)"
                    } else {
                        "Player B (Black)"
                    }
                }
                None => "Draw",
            };
            session.status_banner = format!(
                "{} WINS! Score A: {} | B: {}",
                winner_label, session.board.score_a, session.board.score_b
            );
            next_turn.set(TurnPhase::GameOver);
            next_screen.set(AppScreen::MatchResult);
        } else {
            let turn_label = match session.board.current_turn {
                PlayerSide::PlayerA => "Player A (White)",
                PlayerSide::PlayerB => {
                    if session.mode == crate::state::GameMode::VsAi {
                        "Carrom Bot (Black)"
                    } else {
                        "Player B (Black)"
                    }
                }
            };
            if outcome.foul {
                session.show_toast("FOUL! Striker pocketed — penalty coin returned.");
            } else if matches!(session.board.queen_state, carrom_core::QueenState::Covered(_))
                && !matches!(prev_queen, carrom_core::QueenState::Covered(_))
            {
                session.show_toast("QUEEN COVERED! +3 Bonus Points!");
            } else if outcome.queen_pocketed && outcome.turn_retained {
                session.show_toast("QUEEN POCKETED! Sink an own coin to cover!");
            } else if outcome.own_pocketed > 0 {
                session.show_toast(format!("NICE SHOT! +{} pocketed — shoot again!", outcome.own_pocketed));
            }
            session.status_banner = format!("{}'s turn", turn_label);
            next_turn.set(TurnPhase::Aiming);
        }
    }
}

pub fn sync_piece_transforms(
    session: Res<GameSession>,
    mut coins_q: Query<(&CoinVisual, &mut Transform, &mut Visibility), Without<StrikerVisual>>,
    mut striker_q: Query<(&mut Transform, &mut Visibility), With<StrikerVisual>>,
) {
    if let Some(world) = &session.sim_world {
        for (cv, mut tf, mut vis) in &mut coins_q {
            let b = world.bodies[cv.0];
            *vis = if b.active { Visibility::Visible } else { Visibility::Hidden };
            tf.translation.x = to_world(b.pos.x);
            tf.translation.y = to_world(b.pos.y);
        }
        if let Ok((mut tf, mut vis)) = striker_q.single_mut() {
            let sb = world.bodies[STRIKER_INDEX];
            *vis = if sb.active { Visibility::Visible } else { Visibility::Hidden };
            tf.translation.x = to_world(sb.pos.x);
            tf.translation.y = to_world(sb.pos.y);
        }
    } else {
        for (cv, mut tf, mut vis) in &mut coins_q {
            let c = session.board.coins[cv.0];
            *vis = if c.status == PieceStatus::OnBoard {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
            tf.translation.x = to_world(c.x as i64);
            tf.translation.y = to_world(c.y as i64);
        }
        if let Ok((mut tf, mut vis)) = striker_q.single_mut() {
            *vis = if session.board.status == MatchStatus::Active {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
            tf.translation.x = to_world(session.striker_x as i64);
            tf.translation.y = to_world(session.board.current_turn.baseline_y());
        }
    }
}

pub fn fixed_sim_hz() -> f64 {
    SIM_HZ as f64
}

pub fn draw_and_tick_effects(
    time: Res<Time>,
    mut effects: ResMut<VisualEffects>,
    mut gizmos: Gizmos,
) {
    let dt = time.delta();
    effects.ripples.retain_mut(|r| {
        r.timer.tick(dt);
        let p = r.timer.fraction();
        let radius = 12.0 + r.max_radius * p;
        let alpha = (1.0 - p).max(0.0);
        let srgba = r.color.to_srgba();
        gizmos.circle_2d(r.pos, radius, Color::srgba(srgba.red, srgba.green, srgba.blue, alpha));
        !r.timer.is_finished()
    });
}

pub fn poll_solana_bridge(
    mut net: ResMut<NetworkBridgeRes>,
    mut session: ResMut<GameSession>,
) {
    for ev in net.solana.drain_events() {
        match ev {
            carrom_solana::BridgeEvent::WalletConnected { pubkey } => {
                session.show_toast(format!("Wallet Connected: {}...", &pubkey[..pubkey.len().min(8)]));
            }
            carrom_solana::BridgeEvent::MatchCreated { match_pda, .. } => {
                session.show_toast(format!("Match Ready on ER: {}...", &match_pda[..match_pda.len().min(8)]));
            }
            carrom_solana::BridgeEvent::ShotSubmitted { signature } => {
                session.show_toast(format!("ER Tx: {}...", &signature[..signature.len().min(8)]));
            }
            carrom_solana::BridgeEvent::Error(msg) => {
                session.show_toast(msg);
            }
        }
    }
}
