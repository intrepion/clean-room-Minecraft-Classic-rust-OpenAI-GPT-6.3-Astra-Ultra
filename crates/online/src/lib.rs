//! Quantize and predict local movement identically on native and web clients.
//! The transport owns authentication, ordering, acknowledgements and peers.
pub mod challenge;
use windkiln_engine::{Game, Input};

/// The first seven bytes match Garden.Play and Garden.Submit. The last
/// byte is the block selection, sent separately by Garden.Play.
pub fn encode(input: Input) -> [u8; 8] {
    let [forward, right] =
        [input.forward, input.right].map(|v| (v.clamp(-1., 1.) * 127.).round() as i8 as u8);
    let [yaw, pitch] = [input.yaw, input.pitch].map(|v| ((v * 4096.).round() as i16).to_le_bytes());
    let flags = u8::from(input.jump)
        | u8::from(input.descend) << 1
        | u8::from(input.sprint) << 2
        | u8::from(input.fly) << 3
        | u8::from(input.place) << 4
        | u8::from(input.remove) << 5
        | u8::from(input.respawn) << 6;
    [
        forward,
        right,
        yaw[0],
        yaw[1],
        pitch[0],
        pitch[1],
        flags,
        input.select,
    ]
}

/// Apply the same conformance rounding as the authoritative server.
pub fn quantize(mut input: Input) -> Input {
    let [forward, right, y0, y1, p0, p1, ..] = encode(input);
    input.forward = f32::from(forward as i8) / 127.;
    input.right = f32::from(right as i8) / 127.;
    input.yaw = f32::from(i16::from_le_bytes([y0, y1])) / 4096.;
    input.pitch = f32::from(i16::from_le_bytes([p0, p1])) / 4096.;
    input
}

#[derive(Default)]
pub struct Link {
    frames: Vec<u8>,
    active: bool,
    visitor: bool,
}

impl Link {
    /// Start after loading a verified initial snapshot. Match the server's
    /// respawn tick even if this snapshot already had a player in it.
    pub fn connect(&mut self, world: &mut Game, visitor: bool) {
        self.frames.clear();
        self.active = true;
        self.visitor = visitor;
        world.tick(Input {
            respawn: true,
            ..Default::default()
        });
    }

    pub fn disconnect(&mut self) {
        *self = Self::default();
    }

    pub fn active(&self) -> bool {
        self.active
    }

    /// Drain complete frames in order, including button presses sent between draws.
    pub fn inputs(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.frames)
    }

    /// Return true on an offline edit or a live request with a target.
    /// In live games only an authoritative echo can change a block.
    pub fn step(&mut self, world: &mut Game, mut input: Input) -> bool {
        if !self.active {
            world.tick(input);
            return world.last_edit().is_some();
        }
        if self.visitor {
            input.place = false;
            input.remove = false;
        }
        self.frames.extend(encode(input));
        let editing = input.place || input.remove;
        input.place = false;
        input.remove = false;
        input.undo = false;
        input.redo = false;
        world.tick(quantize(input));
        editing && world.target().is_some()
    }
}
