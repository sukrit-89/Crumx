use bevy::prelude::*;
use carrom_core::{BoardState, PlayerSide, ShotInput};
use carrom_network::MultiplayerSession;
use carrom_physics::SimulationWorld;
use carrom_solana::SolanaBridgeClient;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppScreen {
    #[default]
    MainMenu,
    Lobby,
    Playing,
    MatchResult,
}

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TurnPhase {
    #[default]
    Aiming,
    AiThinking,
    Simulating,
    GameOver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GameMode {
    #[default]
    VsAi,
    PassAndPlay,
    Online,
}

#[derive(Resource)]
pub struct GameSession {
    pub mode: GameMode,
    pub board: BoardState,
    pub striker_x: i32,
    pub sim_world: Option<SimulationWorld>,
    pub last_shot_input: Option<ShotInput>,
    pub drag_start_world: Option<Vec2>,
    pub drag_current_world: Option<Vec2>,
    pub ai_timer: Timer,
    pub pending_ai_shot: Option<ShotInput>,
    pub toast_text: String,
    pub toast_timer: Timer,
    pub status_banner: String,
}

impl GameSession {
    pub fn new_with_mode(mode: GameMode) -> Self {
        let mut toast_timer = Timer::from_seconds(2.2, TimerMode::Once);
        toast_timer.set_elapsed(toast_timer.duration());
        Self {
            mode,
            board: BoardState::initial(),
            striker_x: 0,
            sim_world: None,
            last_shot_input: None,
            drag_start_world: None,
            drag_current_world: None,
            ai_timer: Timer::from_seconds(1.05, TimerMode::Once),
            pending_ai_shot: None,
            toast_text: String::new(),
            toast_timer,
            status_banner: match mode {
                GameMode::VsAi => "Your Turn (White) — Break! Drag back from striker to shoot.".to_string(),
                GameMode::PassAndPlay => "Player A (White) — Break! Drag back from striker to shoot.".to_string(),
                GameMode::Online => "Online Match — Player A (White) Break!".to_string(),
            },
        }
    }

    pub fn show_toast(&mut self, msg: impl Into<String>) {
        self.toast_text = msg.into();
        self.toast_timer.reset();
    }

    pub fn is_ai_turn(&self) -> bool {
        self.mode == GameMode::VsAi && self.board.current_turn == PlayerSide::PlayerB
    }
}

impl Default for GameSession {
    fn default() -> Self {
        Self::new_with_mode(GameMode::VsAi)
    }
}

#[derive(Resource, Default)]
pub struct NetworkBridgeRes {
    pub session: MultiplayerSession,
    pub solana: SolanaBridgeClient,
}

#[derive(Clone)]
pub struct RippleEffect {
    pub pos: Vec2,
    pub color: Color,
    pub max_radius: f32,
    pub timer: Timer,
}

#[derive(Resource, Default)]
pub struct VisualEffects {
    pub ripples: Vec<RippleEffect>,
}

impl VisualEffects {
    pub fn spawn_ripple(&mut self, pos: Vec2, color: Color, max_radius: f32, duration: f32) {
        self.ripples.push(RippleEffect {
            pos,
            color,
            max_radius,
            timer: Timer::from_seconds(duration, TimerMode::Once),
        });
    }
}
