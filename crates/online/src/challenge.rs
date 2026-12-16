//! A score is a candidate until the server reproduces its single placement.
use crate::{encode, quantize};
use windkiln_engine::{Game, Input};

#[derive(Default)]
pub struct Run {
    frames: Vec<u8>,
    finished: bool,
    won: bool,
}

impl Run {
    pub fn tick(&mut self, world: &mut Game, input: Input) -> bool {
        if self.finished {
            return false;
        }
        let input = quantize(Input {
            forward: input.forward,
            right: input.right,
            yaw: input.yaw,
            pitch: input.pitch,
            jump: input.jump,
            descend: input.descend,
            sprint: input.sprint,
            fly: input.fly,
            place: input.place,
            ..Default::default()
        });
        self.frames.extend_from_slice(&encode(input)[..7]);
        world.tick(input);
        self.finished = input.place || world.ticks >= 3600;
        if input.place {
            self.won =
                world.lit_lamps() == 3 && world.last_edit().is_some_and(|e| e.cell == [37, 25, 31]);
        }
        self.won
    }

    pub fn finished(&self) -> bool {
        self.finished
    }

    pub fn replay(&self) -> Option<&[u8]> {
        self.won.then_some(&self.frames)
    }
}
