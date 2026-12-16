use windkiln_rendering::mesh_voxels;

#[test]
fn touching_solid_blocks_hide_both_shared_faces() {
    // Two aligned solid cubes expose the six sides of a 2×1×1 prism.
    let faces = mesh_voxels([2, 1, 1], &[1, 2]);
    assert_eq!(faces.len(), 10);
}

#[test]
fn stone_visible_through_a_window_keeps_its_surface() {
    let faces = mesh_voxels([2, 1, 1], &[3, 7]);
    assert_eq!(faces.iter().filter(|face| face.material == 3.).count(), 6);
    assert_eq!(faces.len(), 11);
}

#[test]
fn the_corner_under_an_overhang_is_darker_than_the_open_side() {
    // Left voxel stands against a two-high wall on the right.
    let faces = mesh_voxels([2, 2, 1], &[3, 3, 0, 3]);
    let top = faces
        .iter()
        .find(|face| face.center == [0.5, 1., 0.5])
        .unwrap();
    assert!(top.light[1] < top.light[0]);
}

#[test]
fn flowers_have_open_sides_and_stems_visible_from_all_directions() {
    let faces = mesh_voxels([1; 3], &[12]);
    assert_eq!(faces.len(), 2);
    assert!(faces.iter().all(|f| f.u[0] != 0.0 && f.u[2] != 0.0));
}

#[test]
fn low_winter_sun_casts_shadows_across_an_air_gap() {
    let mut blocks = [0; 16];
    blocks[3] = 3;
    let top = |b: &[u8]| {
        mesh_voxels([4, 4, 1], b)
            .iter()
            .find(|f| f.center == [3.5, 1., 0.5])
            .unwrap()
            .light[0]
    };
    let exposed = top(&blocks);
    blocks[13] = 3;
    assert!(top(&blocks) < exposed);
}

#[test]
fn a_grass_cube_has_different_top_side_and_bottom_paint() {
    let grass = mesh_voxels([1; 3], &[1]);
    let tile = |axis, at| {
        grass
            .iter()
            .find(|f| f.center[axis] == at)
            .unwrap()
            .material
    };
    assert_ne!(tile(1, 1.), tile(0, 1.));
    assert_ne!(tile(1, 0.), tile(0, 1.));
}

#[test]
fn player_models_stand_on_their_feet_and_turn_to_face_their_look_direction() {
    use std::f32::consts::FRAC_PI_2;
    use windkiln_rendering::append_peer;
    let mut north = vec![];
    let mut east = vec![];
    append_peer(&mut north, [2., 5., 3., 0., 0.], 0., [0.; 3]);
    append_peer(&mut east, [2., 5., 3., FRAC_PI_2, 0.], 0., [0.; 3]);
    assert!(!north.is_empty());
    assert_eq!(north.len(), east.len());
    let sole = north
        .iter()
        .map(|f| f.center[1])
        .fold(f32::INFINITY, f32::min);
    assert!((sole - 5.).abs() < 1e-5);
    for (original, rotated) in north.iter().zip(east) {
        let [x, y, z] = original.center;
        let [a, b, c] = rotated.center;
        assert!((a - 2. + z - 3.).abs() < 1e-5);
        assert_eq!(y, b);
        assert!((c - 3. - x + 2.).abs() < 1e-5);
    }
}

#[test]
fn the_atlas_supplies_unique_icons_and_only_cutouts_have_holes() {
    use windkiln_engine::{BLOSSOM, FLOWER, GLASS, GRASS};
    let atlas = windkiln_rendering::atlas();
    let (tiles, remainder) = atlas.as_chunks::<{ 16 * 16 * 4 }>();
    assert!(remainder.is_empty());
    let mut seen = std::collections::HashSet::new();
    for id in GRASS..=BLOSSOM {
        let pixels = &tiles[usize::from(id)];
        assert!(seen.insert(pixels), "duplicate paint for block {id}");
        assert!(pixels.as_chunks::<4>().0.iter().any(|p| p[3] == 255));
        assert_eq!(
            pixels.as_chunks::<4>().0.iter().any(|p| p[3] == 0),
            matches!(id, GLASS | FLOWER)
        );
    }
}

#[test]
fn icons_and_panels_agree_on_pixel_coordinates_at_non_square_aspect_ratios() {
    use windkiln_rendering::Face;
    let bounds = [24., 35., 90., 44.];
    let panel = Face::rect(bounds, [12, 55, 120, 128]);
    let icon = Face::icon(bounds, 5);
    assert_eq!(panel.center, [69., 57., 0.]);
    assert_eq!(panel.u, [90., 0., 0.]);
    assert_eq!(panel.v, [0., 44., 0.]);
    assert_eq!(panel.light, [12., 55., 120., 128.].map(|v| v / 255.));
    assert_eq!(icon.center, panel.center);
    assert_ne!(icon.material, panel.material);
    assert_eq!(icon.light, [1.; 4]);
}

#[test]
fn looking_up_changes_the_hood_without_moving_the_boots() {
    let mesh = |pitch| {
        let mut faces = Vec::new();
        windkiln_rendering::append_peer(&mut faces, [0., 0., 0., 0., pitch], 0., [10.; 3]);
        faces
    };
    let level = mesh(0.);
    let up = mesh(0.6);
    assert!(
        level
            .iter()
            .zip(&up)
            .any(|(a, b)| a.center[1] > 1.3 && a.center != b.center)
    );
    assert!(
        level
            .iter()
            .zip(&up)
            .all(|(a, b)| a.center[1] > 0.5 || a.center == b.center)
    );
    assert!(mesh(f32::NAN).is_empty());
}

#[test]
fn a_shared_spawn_never_puts_the_camera_inside_another_players_hood() {
    let visible = |eye| {
        let mut faces = Vec::new();
        windkiln_rendering::append_peer(&mut faces, [2., 5., 3., 0.2, 0.4], 0., eye);
        !faces.is_empty()
    };
    assert!(!visible([2., 6.62, 3.]));
    assert!(!visible([2.35, 6.62, 3.2]));
    assert!(visible([2.75, 6.62, 3.]));
    assert!(visible([2., 8., 3.]));
    assert!(visible([2., 4., 3.]));
}
