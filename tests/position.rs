fn position(x: i32, y: i32) -> utul::Position {
    utul::Position { x, y }
}

#[test]
fn a_position_higher_up_comes_first() {
    assert!(position(5, 0) < position(0, 1));
    assert!(position(5, 1) > position(0, 0));
}

#[test]
fn positions_at_the_same_height_come_left_to_right() {
    assert!(position(0, 2) < position(1, 2));
    assert!(position(1, 2) > position(0, 2));
}

#[test]
fn the_order_is_row_major_so_a_set_keeps_it_that_way() {
    let set: std::collections::BTreeSet<utul::Position> = [
        position(1, 1),
        position(0, 1),
        position(2, 0),
        position(0, 0),
        position(1, 0),
    ]
    .into_iter()
    .collect();

    let ordered: Vec<(i32, i32)> = set.iter().map(|p| (p.x, p.y)).collect();
    assert_eq!(ordered, [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1)]);
}

#[test]
fn negative_positions_compare_the_same_way() {
    assert!(position(-1, 0) < position(0, 0));
    assert!(position(0, -1) < position(-1, 0));
}
