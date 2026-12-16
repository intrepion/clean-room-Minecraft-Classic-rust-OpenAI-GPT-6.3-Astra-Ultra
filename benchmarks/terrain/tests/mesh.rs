use windkiln_engine::{GLASS, Game, SIZE, STONE};
use windkiln_terrain_bench::{Mode, Quad, mesh};
fn faces(quads: Vec<Quad>) -> Vec<([u8; 3], u8, u8)> {
    let mut result = vec![];
    for q in quads {
        let axis = q.side as usize / 2;
        for j in 0..q.height {
            for i in 0..q.width {
                let mut pos = q.cell;
                pos[(axis + 1) % 3] += i;
                pos[(axis + 2) % 3] += j;
                result.push((pos, q.side, q.block));
            }
        }
    }
    result.sort_unstable();
    result
}

#[test]
fn greedy_expands_to_the_exact_oriented_material_faces_on_the_real_garden() {
    let garden = Game::new(42);
    let expected = faces(mesh(garden.blocks(), Mode::Faces));
    for mode in [Mode::Strips, Mode::Greedy] {
        assert_eq!(faces(mesh(garden.blocks(), mode)), expected);
    }
}

#[test]
fn solid_boundaries_are_culled_and_merges_stop_at_chunk_edges() {
    let n = SIZE as usize;
    let solid = vec![STONE; n * n * n];
    assert_eq!(mesh(&solid, Mode::Faces).len(), 6 * n * n);
    assert_eq!(mesh(&solid, Mode::Greedy).len(), 6 * 4 * 4);
    let mut pair = vec![0; n * n * n];
    pair[15] = STONE;
    pair[16] = GLASS;
    let expanded = faces(mesh(&pair, Mode::Greedy));
    assert_eq!(expanded.len(), 11);
    assert_eq!(expanded.iter().filter(|t| t.2 == STONE).count(), 6);
}
