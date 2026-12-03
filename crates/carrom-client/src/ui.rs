use bevy::prelude::*;
use carrom_core::{PieceKind, PlayerSide, QueenState};
use carrom_network::{ConnectionStatus, MultiplayerSession};

use crate::state::{AppScreen, GameMode, GameSession, NetworkBridgeRes, TurnPhase};

#[derive(Component)]
pub struct MenuUiRoot;

#[derive(Component)]
pub struct LobbyUiRoot;

#[derive(Component)]
pub struct LobbySubtitleText;

#[derive(Component)]
pub struct ResultUiRoot;

#[derive(Component)]
pub struct HudTopBar;

#[derive(Component)]
pub struct HudPlayerACard;

#[derive(Component)]
pub struct HudPlayerBCard;

#[derive(Component)]
pub struct HudPlayerAText;

#[derive(Component)]
pub struct HudPlayerBText;

#[derive(Component)]
pub struct HudCenterText;

#[derive(Component)]
pub struct HudToastText;

#[derive(Component, Clone, Copy)]
pub enum MenuAction {
    PlayVsAi,
    PlayPassAndPlay,
    OpenLobby,
    ConnectWallet,
    StartOnlineDemo,
    BackToMenu,
    Rematch,
}

pub fn spawn_hud(mut commands: Commands) {
    // Top scoreboard bar
    commands
        .spawn((
            HudTopBar,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(10.0),
                left: Val::Px(14.0),
                right: Val::Px(14.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                ..default()
            },
        ))
        .with_children(|bar| {
            bar.spawn((
                HudPlayerACard,
                Node {
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.16, 0.10, 0.05, 0.92)),
                BorderColor::all(Color::srgb(0.88, 0.68, 0.24)),
            ))
            .with_children(|c| {
                c.spawn((
                    HudPlayerAText,
                    Text::new(""),
                    TextFont { font_size: 14.0, ..default() },
                    TextColor(Color::srgb(0.97, 0.93, 0.84)),
                ));
            });

            bar.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                    border: UiRect::all(Val::Px(1.5)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.14, 0.08, 0.04, 0.90)),
                BorderColor::all(Color::srgb(0.42, 0.26, 0.14)),
            ))
            .with_children(|c| {
                c.spawn((
                    HudCenterText,
                    Text::new(""),
                    TextFont { font_size: 13.0, ..default() },
                    TextColor(Color::srgb(0.95, 0.80, 0.42)),
                ));
            });

            bar.spawn((
                HudPlayerBCard,
                Node {
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.16, 0.10, 0.05, 0.92)),
                BorderColor::all(Color::srgb(0.32, 0.20, 0.12)),
            ))
            .with_children(|c| {
                c.spawn((
                    HudPlayerBText,
                    Text::new(""),
                    TextFont { font_size: 14.0, ..default() },
                    TextColor(Color::srgb(0.88, 0.85, 0.80)),
                ));
            });
        });

    // Bottom controls & floating callout toast
    commands.spawn((
        HudToastText,
        Text::new(""),
        TextFont { font_size: 16.0, ..default() },
        TextColor(Color::srgb(1.0, 0.88, 0.42)),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(10.0),
            left: Val::Px(16.0),
            ..default()
        },
    ));
}

fn coin_dots(pocketed: u8) -> String {
    let mut s = String::with_capacity(18);
    for i in 0..9 {
        s.push(if i < pocketed { '●' } else { '○' });
        if i < 8 {
            s.push(' ');
        }
    }
    s
}

pub fn update_hud(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    net: Res<NetworkBridgeRes>,
    mut card_a_q: Query<&mut BorderColor, (With<HudPlayerACard>, Without<HudPlayerBCard>)>,
    mut card_b_q: Query<&mut BorderColor, (With<HudPlayerBCard>, Without<HudPlayerACard>)>,
    mut pa_q: Query<&mut Text, (With<HudPlayerAText>, Without<HudPlayerBText>, Without<HudCenterText>, Without<HudToastText>)>,
    mut pb_q: Query<&mut Text, (With<HudPlayerBText>, Without<HudPlayerAText>, Without<HudCenterText>, Without<HudToastText>)>,
    mut ctr_q: Query<&mut Text, (With<HudCenterText>, Without<HudPlayerAText>, Without<HudPlayerBText>, Without<HudToastText>)>,
    mut toast_q: Query<&mut Text, (With<HudToastText>, Without<HudPlayerAText>, Without<HudPlayerBText>, Without<HudCenterText>)>,
) {
    session.toast_timer.tick(time.delta());

    let white_pocketed = session.board.count_pocketed(PieceKind::White);
    let black_pocketed = session.board.count_pocketed(PieceKind::Black);

    let active_border = Color::srgb(0.95, 0.74, 0.24);
    let idle_border = Color::srgb(0.30, 0.19, 0.11);
    if let Ok(mut b) = card_a_q.single_mut() {
        *b = BorderColor::all(if session.board.current_turn == PlayerSide::PlayerA { active_border } else { idle_border });
    }
    if let Ok(mut b) = card_b_q.single_mut() {
        *b = BorderColor::all(if session.board.current_turn == PlayerSide::PlayerB { active_border } else { idle_border });
    }

    let b_name = if session.mode == GameMode::VsAi { "Carrom Bot (Black)" } else { "Player B (Black)" };

    if let Ok(mut t) = pa_q.single_mut() {
        t.0 = format!("Player A (White)  {}/9\n{}", white_pocketed, coin_dots(white_pocketed));
    }
    if let Ok(mut t) = pb_q.single_mut() {
        t.0 = format!("{}  {}/9\n{}", b_name, black_pocketed, coin_dots(black_pocketed));
    }

    let queen = match session.board.queen_state {
        QueenState::OnBoard => "Queen: On Board",
        QueenState::PendingCover(PlayerSide::PlayerA) => "Queen: Cover Needed (A!)",
        QueenState::PendingCover(PlayerSide::PlayerB) => "Queen: Cover Needed (B!)",
        QueenState::Covered(PlayerSide::PlayerA) => "Queen: Covered (A +3)",
        QueenState::Covered(PlayerSide::PlayerB) => "Queen: Covered (B +3)",
    };

    let net_label = match net.session.status {
        ConnectionStatus::Offline => match session.mode {
            GameMode::VsAi => "Solo vs AI",
            GameMode::PassAndPlay => "2P Local",
            GameMode::Online => "Online",
        },
        ConnectionStatus::ConnectingL1 => "L1 Sync",
        ConnectionStatus::DiscoveringEr => "Router ER",
        ConnectionStatus::ConnectedEr => "MagicBlock ER",
        ConnectionStatus::Reconnecting => "Reconnecting",
        ConnectionStatus::SettledL1 => "Settled L1",
    };

    if let Ok(mut t) = ctr_q.single_mut() {
        t.0 = format!("{}  |  {}  |  Turn #{}\n{}", queen, net_label, session.board.action_seq, session.status_banner);
    }

    if let Ok(mut t) = toast_q.single_mut() {
        if !session.toast_timer.is_finished() && !session.toast_text.is_empty() {
            t.0 = format!("★ {}   |   [A/D] Slide   [Click Baseline] Move   [Drag] Shoot   [R] Reset   [Esc] Menu", session.toast_text);
        } else {
            t.0 = "[A/D] Slide Striker   |   [Click Baseline] Reposition   |   [Drag Back] Aim & Shoot   |   [R] Reset   |   [Esc] Menu".to_string();
        }
    }
}

pub fn despawn_by<T: Component>(mut commands: Commands, q: Query<Entity, With<T>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

fn spawn_overlay_panel<M: Component>(
    commands: &mut Commands,
    marker: M,
    title: &str,
    subtitle: &str,
    buttons: &[(&str, MenuAction)],
) {
    commands
        .spawn((
            marker,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.04, 0.03, 0.80)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(32.0)),
                    row_gap: Val::Px(14.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.20, 0.12, 0.07)),
            ))
            .with_children(|card| {
                card.spawn((
                    Text::new(title),
                    TextFont { font_size: 36.0, ..default() },
                    TextColor(Color::srgb(0.96, 0.89, 0.75)),
                ));
                card.spawn((
                    Text::new(subtitle),
                    TextFont { font_size: 16.0, ..default() },
                    TextColor(Color::srgb(0.84, 0.76, 0.64)),
                ));
                for &(label, action) in buttons {
                    card.spawn((
                        Button,
                        action,
                        Node {
                            width: Val::Px(310.0),
                            height: Val::Px(48.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.38, 0.22, 0.11)),
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new(label),
                            TextFont { font_size: 18.0, ..default() },
                            TextColor(Color::srgb(0.98, 0.94, 0.86)),
                        ));
                    });
                }
            });
        });
}

pub fn spawn_main_menu(mut commands: Commands) {
    spawn_overlay_panel(
        &mut commands,
        MenuUiRoot,
        "CarromX",
        "Traditional Carrom · Deterministic Physics · Solana & MagicBlock",
        &[
            ("Play vs Carrom Bot (AI)", MenuAction::PlayVsAi),
            ("2-Player Pass & Play", MenuAction::PlayPassAndPlay),
            ("Online 1v1 Lobby (Solana + ER)", MenuAction::OpenLobby),
        ],
    );
}

pub fn spawn_lobby_ui(mut commands: Commands, net: Res<NetworkBridgeRes>) {
    let sub = lobby_status_string(&net);
    commands
        .spawn((
            LobbyUiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.04, 0.03, 0.80)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(32.0)),
                    row_gap: Val::Px(14.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.20, 0.12, 0.07)),
            ))
            .with_children(|card| {
                card.spawn((
                    Text::new("Online 1v1 Lobby"),
                    TextFont { font_size: 36.0, ..default() },
                    TextColor(Color::srgb(0.96, 0.89, 0.75)),
                ));
                card.spawn((
                    LobbySubtitleText,
                    Text::new(sub),
                    TextFont { font_size: 16.0, ..default() },
                    TextColor(Color::srgb(0.84, 0.76, 0.64)),
                ));
                for &(label, action) in &[
                    ("Connect Browser Wallet", MenuAction::ConnectWallet),
                    ("Start Online Session Preview", MenuAction::StartOnlineDemo),
                    ("Back to Main Menu", MenuAction::BackToMenu),
                ] {
                    card.spawn((
                        Button,
                        action,
                        Node {
                            width: Val::Px(310.0),
                            height: Val::Px(48.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.38, 0.22, 0.11)),
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new(label),
                            TextFont { font_size: 18.0, ..default() },
                            TextColor(Color::srgb(0.98, 0.94, 0.86)),
                        ));
                    });
                }
            });
        });
}

fn lobby_status_string(net: &NetworkBridgeRes) -> String {
    match &net.solana.wallet {
        carrom_solana::WalletState::Disconnected => {
            "Devnet Lobby · Click Connect Browser Wallet (Phantom / Solflare)".to_string()
        }
        carrom_solana::WalletState::Connecting => "Connecting to browser wallet...".to_string(),
        carrom_solana::WalletState::Connected { pubkey } => {
            format!("Wallet Connected: {}...{}", &pubkey[..pubkey.len().min(6)], &pubkey[pubkey.len().saturating_sub(4)..])
        }
    }
}

pub fn update_lobby_status(
    net: Res<NetworkBridgeRes>,
    mut q: Query<&mut Text, With<LobbySubtitleText>>,
) {
    if let Ok(mut t) = q.single_mut() {
        t.0 = lobby_status_string(&net);
    }
}

pub fn spawn_result_ui(mut commands: Commands, session: Res<GameSession>) {
    spawn_overlay_panel(
        &mut commands,
        ResultUiRoot,
        "Match Completed",
        &session.status_banner,
        &[
            ("Play Again", MenuAction::Rematch),
            ("Main Menu", MenuAction::BackToMenu),
        ],
    );
}

pub fn handle_menu_buttons(
    mut interaction_q: Query<(&Interaction, &MenuAction, &mut BackgroundColor), Changed<Interaction>>,
    mut session: ResMut<GameSession>,
    mut net: ResMut<NetworkBridgeRes>,
    mut next_screen: ResMut<NextState<AppScreen>>,
    mut next_turn: ResMut<NextState<TurnPhase>>,
) {
    for (interaction, action, mut bg) in &mut interaction_q {
        match *interaction {
            Interaction::Pressed => {
                *bg = BackgroundColor(Color::srgb(0.55, 0.34, 0.16));
                match action {
                    MenuAction::PlayVsAi => {
                        *session = GameSession::new_with_mode(GameMode::VsAi);
                        net.session = MultiplayerSession::offline();
                        next_turn.set(TurnPhase::Aiming);
                        next_screen.set(AppScreen::Playing);
                    }
                    MenuAction::PlayPassAndPlay => {
                        *session = GameSession::new_with_mode(GameMode::PassAndPlay);
                        net.session = MultiplayerSession::offline();
                        next_turn.set(TurnPhase::Aiming);
                        next_screen.set(AppScreen::Playing);
                    }
                    MenuAction::Rematch => {
                        let mode = session.mode;
                        *session = GameSession::new_with_mode(mode);
                        next_turn.set(TurnPhase::Aiming);
                        next_screen.set(AppScreen::Playing);
                    }
                    MenuAction::OpenLobby => {
                        next_screen.set(AppScreen::Lobby);
                    }
                    MenuAction::ConnectWallet => {
                        net.solana.trigger_connect_wallet();
                    }
                    MenuAction::StartOnlineDemo => {
                        *session = GameSession::new_with_mode(GameMode::Online);
                        net.session = MultiplayerSession::new_online(1, PlayerSide::PlayerA, 0);
                        net.session.status = ConnectionStatus::DiscoveringEr;
                        next_turn.set(TurnPhase::Aiming);
                        next_screen.set(AppScreen::Playing);
                    }
                    MenuAction::BackToMenu => {
                        next_screen.set(AppScreen::MainMenu);
                    }
                }
            }
            Interaction::Hovered => {
                *bg = BackgroundColor(Color::srgb(0.48, 0.28, 0.14));
            }
            Interaction::None => {
                *bg = BackgroundColor(Color::srgb(0.38, 0.22, 0.11));
            }
        }
    }
}
