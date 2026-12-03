mod ai;
mod board;
mod gameplay;
mod state;
mod ui;

use bevy::prelude::*;

use board::{draw_board_markings, spawn_board_and_pieces};
use gameplay::{
    draw_aim_gizmo, draw_and_tick_effects, fixed_sim_hz, handle_aim_input,
    handle_global_shortcuts, poll_solana_bridge, step_ai_thinking, step_physics_sim,
    sync_piece_transforms,
};
use state::{AppScreen, GameSession, NetworkBridgeRes, TurnPhase, VisualEffects};
use ui::{
    despawn_by, handle_menu_buttons, spawn_hud, spawn_lobby_ui, spawn_main_menu, spawn_result_ui,
    update_hud, update_lobby_status, LobbyUiRoot, MenuUiRoot, ResultUiRoot,
};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "CarromX — Traditional Carrom".to_string(),
                resolution: (980u32, 960u32).into(),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.10, 0.06, 0.04)))
        .insert_resource(Time::<Fixed>::from_hz(fixed_sim_hz()))
        .init_state::<AppScreen>()
        .init_state::<TurnPhase>()
        .init_resource::<GameSession>()
        .init_resource::<NetworkBridgeRes>()
        .init_resource::<VisualEffects>()
        .add_systems(Startup, (setup_camera_and_board, spawn_hud))
        .add_systems(OnEnter(AppScreen::MainMenu), spawn_main_menu)
        .add_systems(OnExit(AppScreen::MainMenu), despawn_by::<MenuUiRoot>)
        .add_systems(OnEnter(AppScreen::Lobby), spawn_lobby_ui)
        .add_systems(OnExit(AppScreen::Lobby), despawn_by::<LobbyUiRoot>)
        .add_systems(OnEnter(AppScreen::MatchResult), spawn_result_ui)
        .add_systems(OnExit(AppScreen::MatchResult), despawn_by::<ResultUiRoot>)
        .add_systems(
            Update,
            (
                handle_menu_buttons,
                handle_global_shortcuts,
                poll_solana_bridge,
                handle_aim_input
                    .run_if(in_state(AppScreen::Playing))
                    .run_if(in_state(TurnPhase::Aiming)),
                step_ai_thinking
                    .run_if(in_state(AppScreen::Playing))
                    .run_if(in_state(TurnPhase::AiThinking)),
                draw_board_markings,
                draw_and_tick_effects,
                draw_aim_gizmo
                    .run_if(in_state(AppScreen::Playing))
                    .run_if(in_state(TurnPhase::Aiming)),
                sync_piece_transforms,
                update_hud,
                update_lobby_status.run_if(in_state(AppScreen::Lobby)),
            ),
        )
        .add_systems(
            FixedUpdate,
            step_physics_sim
                .run_if(in_state(AppScreen::Playing))
                .run_if(in_state(TurnPhase::Simulating)),
        )
        .run();
}

fn setup_camera_and_board(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    session: Res<GameSession>,
) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: bevy::camera::ScalingMode::AutoMin {
                min_width: 960.0,
                min_height: 980.0,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));

    spawn_board_and_pieces(&mut commands, &mut meshes, &mut materials, &session.board);
}
