use windkiln_engine::{Game, Input};
use windkiln_online::{Link, encode};

#[test]
fn movement_is_predicted_at_wire_precision_and_edits_wait_for_authority() {
    let mut game = Game::new(42);
    let mut link = Link::default();
    assert!(!link.active());
    link.connect(&mut game, false);
    let mut remote = Game::load(&game.save()).unwrap();
    assert!(link.active());
    let input = Input {
        forward: 1.,
        right: -0.5,
        yaw: 0.0625,
        pitch: -0.86,
        remove: true,
        select: 2,
        ..Default::default()
    };
    assert_eq!(encode(input), [127, 192, 0, 1, 61, 242, 32, 2]);
    assert!(link.step(&mut game, input));
    assert_eq!(link.inputs(), [127, 192, 0, 1, 61, 242, 32, 2]);
    assert!(link.inputs().is_empty());
    remote.tick(Input {
        right: -64. / 127.,
        pitch: -3523. / 4096.,
        remove: false,
        ..input
    });
    assert_eq!(game.hash(), remote.hash());
    link.disconnect();
    assert!(link.step(
        &mut game,
        Input {
            remove: true,
            ..Default::default()
        }
    ));
    assert_ne!(remote.blocks(), game.blocks());
    assert!(link.inputs().is_empty());
}

#[test]
fn a_visitor_can_fly_and_move_but_never_sends_edits() {
    let mut world = Game::new(42);
    let mut link = Link::default();
    link.connect(&mut world, true);
    for remove in [true, false] {
        let input = Input {
            forward: 1.,
            fly: true,
            place: !remove,
            remove,
            pitch: -1.,
            ..Default::default()
        };
        assert!(!link.step(&mut world, input));
    }
    let frames = link.inputs();
    assert_eq!(frames.len(), 16);
    assert_eq!(frames[6], 8);
    assert_eq!(frames[14], 8);
}

#[test]
fn a_builder_queues_placement_even_when_the_target_has_disappeared() {
    let mut world = Game::new(42);
    let mut link = Link::default();
    link.connect(&mut world, false);
    let place = Input {
        place: true,
        ..Default::default()
    };
    assert!(!link.step(&mut world, place));
    assert!(link.step(
        &mut world,
        Input {
            pitch: -1.,
            ..place
        }
    ));
    let frames = link.inputs();
    assert_eq!([frames[6], frames[14]], [16, 16]);
}
