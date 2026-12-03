use carrom_core::{compute_state_hash, BoardState, PieceKind, ShotInput, BASELINE_HALF_LEN, V_MAX, V_MIN};
use carrom_physics::simulate_shot;
use carrom_rules::execute_shot;

#[test]
fn test_19_coin_conservation_and_determinism_sweep() {
    let initial = BoardState::initial();
    assert_eq!(initial.count_on_board(PieceKind::White) + initial.count_pocketed(PieceKind::White), 9);
    assert_eq!(initial.count_on_board(PieceKind::Black) + initial.count_pocketed(PieceKind::Black), 9);
    assert_eq!(initial.count_on_board(PieceKind::Queen) + initial.count_pocketed(PieceKind::Queen), 1);

    let sweep_angles: [(i32, i32, i32); 5] = [
        (0, 0, V_MAX as i32),
        (-100_000, 350_000, 1_100_000),
        (120_000, -400_000, 1_000_000),
        (-(BASELINE_HALF_LEN as i32), 600_000, 900_000),
        (50_000, -100_000, V_MIN as i32),
    ];

    for (sx, vx, vy) in sweep_angles {
        let shot = ShotInput {
            expected_seq: 0,
            striker_x: sx,
            vx,
            vy,
        };
        let sim_a = simulate_shot(&initial, &shot).expect("sweep shot valid");
        let sim_b = simulate_shot(&initial, &shot).expect("sweep shot valid");
        assert_eq!(sim_a, sim_b, "physics must be bit-identical");

        let out_a = execute_shot(&initial, &shot).unwrap();
        let out_b = execute_shot(&initial, &shot).unwrap();
        assert_eq!(
            compute_state_hash(&out_a.next_state),
            compute_state_hash(&out_b.next_state)
        );

        let total_white = out_a.next_state.count_on_board(PieceKind::White)
            + out_a.next_state.count_pocketed(PieceKind::White);
        let total_black = out_a.next_state.count_on_board(PieceKind::Black)
            + out_a.next_state.count_pocketed(PieceKind::Black);
        let total_queen = out_a.next_state.count_on_board(PieceKind::Queen)
            + out_a.next_state.count_pocketed(PieceKind::Queen);

        assert_eq!(total_white, 9);
        assert_eq!(total_black, 9);
        assert_eq!(total_queen, 1);
    }
}
