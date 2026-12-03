//! Board geometry, piece dimensions, and physics constants in fixed-point sub-units.
//!
//! Logical world: `740 x 740` units centered at `(0, 0)`.
//! `SCALE = 1_000` sub-units per logical unit (10 logical units = 1 cm).

pub const SCALE: i64 = 1_000;

/// Half-width and half-height of the inner playing surface (`370.0` units).
pub const HALF_BOARD: i64 = 370 * SCALE;

/// Outer wooden frame half-width (`430.0` units).
pub const OUTER_BOARD: i64 = 430 * SCALE;

/// Corner pocket center offset from origin (`±343.0` units).
pub const POCKET_OFFSET: i64 = 343 * SCALE;

/// Corner pocket capture radius (`22.25` units).
pub const POCKET_RADIUS: i64 = 22_250;

/// Coin radius (`15.5` units).
pub const COIN_RADIUS: i64 = 15_500;

/// Striker radius (`20.5` units).
pub const STRIKER_RADIUS: i64 = 20_500;

/// Relative mass of a standard coin (`1.0`).
pub const COIN_MASS: i64 = 1_000;

/// Relative mass of the striker (`2.7`).
pub const STRIKER_MASS: i64 = 2_700;

/// Center inner circle radius (`16.0` units).
pub const CENTER_INNER_RADIUS: i64 = 16 * SCALE;

/// Center outer decorative circle radius (`85.0` units).
pub const CENTER_OUTER_RADIUS: i64 = 85 * SCALE;

/// Baseline Y distance from center (`255.0` units).
/// Player A (White) shoots from `-BASELINE_Y`; Player B (Black) shoots from `+BASELINE_Y`.
pub const BASELINE_Y: i64 = 255 * SCALE;

/// Half-length of the striker baseline (`235.0` units).
pub const BASELINE_HALF_LEN: i64 = 235 * SCALE;

/// Baseline end-circle radius (`15.9` units).
pub const BASELINE_END_RADIUS: i64 = 15_900;

/// Total number of carrom coins (9 White + 9 Black + 1 Red Queen).
pub const NUM_COINS: usize = 19;

/// Index range for White coins (`0..9`).
pub const WHITE_RANGE: core::ops::Range<usize> = 0..9;

/// Index range for Black coins (`9..18`).
pub const BLACK_RANGE: core::ops::Range<usize> = 9..18;

/// Index of the Red Queen (`18`).
pub const QUEEN_INDEX: usize = 18;

/// Index of the Striker in combined physics arrays (`19`).
pub const STRIKER_INDEX: usize = 19;

/// Minimum shot speed (`80.0` units/sec — delicate touch shots).
pub const V_MIN: i64 = 80 * SCALE;

/// Maximum shot speed (`1350.0` units/sec — realistic tournament break).
pub const V_MAX: i64 = 1_350 * SCALE;

/// Fixed simulation frequency (120 Hz).
pub const SIM_HZ: u32 = 120;

/// Maximum simulation ticks per shot (10 seconds at 120 Hz).
pub const MAX_TICKS_PER_SHOT: u32 = 1_200;

/// Velocity magnitude below which a piece snaps to rest (`2.5` units/sec).
pub const V_STOP: i64 = 2_500;

/// Pocket centers: Bottom-Left, Bottom-Right, Top-Left, Top-Right.
pub const POCKET_CENTERS: [(i64, i64); 4] = [
    (-POCKET_OFFSET, -POCKET_OFFSET),
    (POCKET_OFFSET, -POCKET_OFFSET),
    (-POCKET_OFFSET, POCKET_OFFSET),
    (POCKET_OFFSET, POCKET_OFFSET),
];
