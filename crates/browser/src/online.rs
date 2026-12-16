//! Retain exactly the quantized input simulated for this client, including
//! ticks created by button actions between animation frames.
use super::*;

#[wasm_bindgen]
impl Game {
    pub fn multiplayer(&mut self, active: bool, visitor: bool) {
        self.held = Input::default();
        self.fraction = 0.;
        self.renderer.set_peers(&[]);
        if active {
            self.link.connect(&mut self.world, visitor);
        } else {
            self.link.disconnect();
        }
    }

    pub fn inputs(&mut self) -> Vec<u8> {
        self.link.inputs()
    }

    pub fn change(&mut self, x: i32, y: i32, z: i32, id: u8) {
        self.world.set_block(x, y, z, id);
    }

    pub fn peers(&mut self, positions: &[f32]) {
        self.renderer.set_peers(positions.as_chunks::<5>().0);
    }
}

impl Game {
    pub(super) fn step(&mut self, input: Input) -> bool {
        if let Some(attempt) = self.challenge.as_mut() {
            return attempt.run.tick(&mut self.world, input);
        }
        self.link.step(&mut self.world, input)
    }
}
