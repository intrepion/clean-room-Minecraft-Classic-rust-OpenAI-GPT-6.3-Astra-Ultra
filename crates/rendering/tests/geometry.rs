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
