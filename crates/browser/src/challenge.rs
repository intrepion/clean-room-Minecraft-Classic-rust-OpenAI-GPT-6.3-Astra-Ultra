use super::*;
use windkiln_online::challenge::Run;

pub(super) struct Attempt {
    pub run: Run,
    garden: World,
}

#[wasm_bindgen]
impl Game {
    /// Keep the original world intact, including its undo stack.
    #[wasm_bindgen(js_name = challengeStart)]
    pub fn challenge_start(&mut self) -> bool {
        if self.link.active() || self.challenge.is_some() {
            return false;
        }
        self.challenge = Some(Attempt {
            run: Run::default(),
            garden: self.replace(World::new(42)),
        });
        true
    }

    #[wasm_bindgen(js_name = challengeDone)]
    pub fn challenge_done(&self) -> bool {
        self.challenge.as_ref().is_some_and(|a| a.run.finished())
    }

    #[wasm_bindgen(js_name = challengeTicks)]
    pub fn challenge_ticks(&self) -> u32 {
        self.world.ticks as u32
    }

    #[wasm_bindgen(js_name = challengeEnd)]
    pub fn challenge_end(&mut self) -> Vec<u8> {
        let Some(attempt) = self.challenge.take() else {
            return vec![];
        };
        self.replace(attempt.garden);
        attempt.run.replay().unwrap_or_default().to_vec()
    }
}
