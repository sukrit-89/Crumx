use bevy::prelude::*;
use carrom_core::{
    BoardState, CoinState, PieceKind, BASELINE_END_RADIUS, BASELINE_HALF_LEN, BASELINE_Y,
    CENTER_INNER_RADIUS, CENTER_OUTER_RADIUS, COIN_RADIUS, HALF_BOARD, NUM_COINS, OUTER_BOARD,
    POCKET_CENTERS, POCKET_RADIUS, SCALE, STRIKER_RADIUS,
};

pub const WORLD_SCALE: f32 = 1.0 / (SCALE as f32);

#[inline]
pub fn to_world(v: i64) -> f32 {
    (v as f32) * WORLD_SCALE
}

#[inline]
pub fn from_world(v: f32) -> i64 {
    (v * (SCALE as f32)) as i64
}

#[derive(Component)]
pub struct CoinVisual(pub usize);

#[derive(Component)]
pub struct StrikerVisual;

pub fn spawn_board_and_pieces(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
    board: &BoardState,
) {
    // 1. Outer Rosewood Frame + Brass Corner Accents
    let outer_size = to_world(OUTER_BOARD * 2);
    commands.spawn((
        Sprite::from_color(Color::srgb(0.16, 0.08, 0.04), Vec2::splat(outer_size + 20.0)),
        Transform::from_xyz(0.0, 0.0, -0.6),
    ));
    commands.spawn((
        Sprite::from_color(Color::srgb(0.28, 0.14, 0.07), Vec2::splat(outer_size)),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    // 4 Brass Corner Plates on the wooden frame
    let corner_offset = to_world(OUTER_BOARD) - 24.0;
    let brass = Color::srgb(0.76, 0.58, 0.24);
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        commands.spawn((
            Sprite::from_color(brass, Vec2::new(42.0, 42.0)),
            Transform::from_xyz(sx * corner_offset, sy * corner_offset, 0.2),
        ));
    }

    // Inner dark bevel around playing surface
    let inner_size = to_world(HALF_BOARD * 2);
    commands.spawn((
        Sprite::from_color(Color::srgb(0.12, 0.06, 0.03), Vec2::splat(inner_size + 10.0)),
        Transform::from_xyz(0.0, 0.0, 0.5),
    ));

    // 2. Warm Maple Playing Surface
    commands.spawn((
        Sprite::from_color(Color::srgb(0.93, 0.84, 0.67), Vec2::splat(inner_size)),
        Transform::from_xyz(0.0, 0.0, 1.0),
    ));

    // 3. Corner Pockets (rim + deep hole)
    let rim_mesh = meshes.add(Circle::new(to_world(POCKET_RADIUS) + 2.5));
    let rim_mat = materials.add(Color::srgb(0.26, 0.14, 0.07));
    let pocket_mesh = meshes.add(Circle::new(to_world(POCKET_RADIUS)));
    let pocket_mat = materials.add(Color::srgb(0.05, 0.04, 0.04));

    for &(px, py) in &POCKET_CENTERS {
        let wx = to_world(px);
        let wy = to_world(py);
        commands.spawn((
            Mesh2d(rim_mesh.clone()),
            MeshMaterial2d(rim_mat.clone()),
            Transform::from_xyz(wx, wy, 1.8),
        ));
        commands.spawn((
            Mesh2d(pocket_mesh.clone()),
            MeshMaterial2d(pocket_mat.clone()),
            Transform::from_xyz(wx, wy, 2.0),
        ));
    }

    // 4. 19 Coins with subtle inner ring detail
    let coin_mesh = meshes.add(Circle::new(to_world(COIN_RADIUS)));
    let ring_mesh = meshes.add(Circle::new(to_world(COIN_RADIUS) * 0.62));
    let core_mesh = meshes.add(Circle::new(to_world(COIN_RADIUS) * 0.30));

    let white_mat = materials.add(Color::srgb(0.96, 0.91, 0.78));
    let white_ring_mat = materials.add(Color::srgb(0.84, 0.77, 0.62));
    let black_mat = materials.add(Color::srgb(0.15, 0.14, 0.15));
    let black_ring_mat = materials.add(Color::srgb(0.28, 0.26, 0.28));
    let queen_mat = materials.add(Color::srgb(0.76, 0.12, 0.17));
    let queen_ring_mat = materials.add(Color::srgb(0.92, 0.36, 0.32));

    for i in 0..NUM_COINS {
        let (outer_m, inner_m) = match CoinState::kind_for_index(i) {
            PieceKind::White => (white_mat.clone(), white_ring_mat.clone()),
            PieceKind::Black => (black_mat.clone(), black_ring_mat.clone()),
            PieceKind::Queen => (queen_mat.clone(), queen_ring_mat.clone()),
            PieceKind::Striker => unreachable!(),
        };
        let c = board.coins[i];
        commands
            .spawn((
                Mesh2d(coin_mesh.clone()),
                MeshMaterial2d(outer_m.clone()),
                Transform::from_xyz(to_world(c.x as i64), to_world(c.y as i64), 4.0),
                CoinVisual(i),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh2d(ring_mesh.clone()),
                    MeshMaterial2d(inner_m),
                    Transform::from_xyz(0.0, 0.0, 0.1),
                ));
                parent.spawn((
                    Mesh2d(core_mesh.clone()),
                    MeshMaterial2d(outer_m),
                    Transform::from_xyz(0.0, 0.0, 0.2),
                ));
            });
    }

    // 5. Striker with decorative inner pattern
    let striker_mesh = meshes.add(Circle::new(to_world(STRIKER_RADIUS)));
    let striker_ring_mesh = meshes.add(Circle::new(to_world(STRIKER_RADIUS) * 0.65));
    let striker_mat = materials.add(Color::srgb(0.95, 0.75, 0.25));
    let striker_ring_mat = materials.add(Color::srgb(0.72, 0.22, 0.14));

    commands
        .spawn((
            Mesh2d(striker_mesh),
            MeshMaterial2d(striker_mat),
            Transform::from_xyz(0.0, to_world(board.current_turn.baseline_y()), 5.0),
            StrikerVisual,
        ))
        .with_children(|parent| {
            parent.spawn((
                Mesh2d(striker_ring_mesh),
                MeshMaterial2d(striker_ring_mat),
                Transform::from_xyz(0.0, 0.0, 0.1),
            ));
        });
}

/// Draws traditional carrom board markings: baselines, end circles, center star, and diagonal foul arrows.
pub fn draw_board_markings(mut gizmos: Gizmos) {
    let dark_line = Color::srgba(0.24, 0.13, 0.08, 0.80);
    let crimson = Color::srgba(0.74, 0.16, 0.14, 0.88);

    // Center outer & inner circles + 8-point star
    let r_inner = to_world(CENTER_INNER_RADIUS);
    let r_outer = to_world(CENTER_OUTER_RADIUS);
    gizmos.circle_2d(Vec2::ZERO, r_inner, crimson);
    gizmos.circle_2d(Vec2::ZERO, r_outer, dark_line);
    gizmos.circle_2d(Vec2::ZERO, r_outer - 5.0, dark_line);

    for k in 0..8 {
        let a1 = (k as f32) * std::f32::consts::FRAC_PI_4;
        let a2 = a1 + std::f32::consts::FRAC_PI_4 * 0.5;
        let p_outer = Vec2::new(a1.cos(), a1.sin()) * r_outer;
        let p_mid = Vec2::new(a2.cos(), a2.sin()) * (r_outer * 0.45);
        let p_in = Vec2::new(a1.cos(), a1.sin()) * r_inner;
        let col = if k % 2 == 0 { crimson } else { dark_line };
        gizmos.line_2d(p_in, p_outer, col);
        gizmos.line_2d(p_outer, p_mid, col);
    }

    // 4 Baselines (Top, Bottom, Left, Right) for authentic tournament look
    let bl_half = to_world(BASELINE_HALF_LEN);
    let bl_y = to_world(BASELINE_Y);
    let end_r = to_world(BASELINE_END_RADIUS);

    for sign in [-1.0_f32, 1.0_f32] {
        // Horizontal baselines (Player A & B)
        let y = sign * bl_y;
        gizmos.line_2d(Vec2::new(-bl_half, y + end_r), Vec2::new(bl_half, y + end_r), dark_line);
        gizmos.line_2d(Vec2::new(-bl_half, y - end_r), Vec2::new(bl_half, y - end_r), dark_line);
        gizmos.circle_2d(Vec2::new(-bl_half, y), end_r, crimson);
        gizmos.circle_2d(Vec2::new(bl_half, y), end_r, crimson);
        gizmos.circle_2d(Vec2::new(-bl_half, y), end_r * 0.5, dark_line);
        gizmos.circle_2d(Vec2::new(bl_half, y), end_r * 0.5, dark_line);

        // Decorative vertical baselines (left & right)
        let x = sign * bl_y;
        gizmos.line_2d(Vec2::new(x + end_r, -bl_half), Vec2::new(x + end_r, bl_half), dark_line);
        gizmos.line_2d(Vec2::new(x - end_r, -bl_half), Vec2::new(x - end_r, bl_half), dark_line);
        gizmos.circle_2d(Vec2::new(x, -bl_half), end_r, crimson);
        gizmos.circle_2d(Vec2::new(x, bl_half), end_r, crimson);
    }

    // 4 Diagonal Foul Arrows pointing toward each corner pocket
    for &(px, py) in &POCKET_CENTERS {
        let pocket = Vec2::new(to_world(px), to_world(py));
        let dir = pocket.normalize();
        let start = dir * (r_outer + 38.0);
        let end = pocket - dir * (to_world(POCKET_RADIUS) + 22.0);
        gizmos.line_2d(start, end, dark_line);
        // Decorative arc near pocket
        let perp = Vec2::new(-dir.y, dir.x) * 16.0;
        gizmos.line_2d(end, end - dir * 12.0 + perp, dark_line);
        gizmos.line_2d(end, end - dir * 12.0 - perp, dark_line);
    }
}
