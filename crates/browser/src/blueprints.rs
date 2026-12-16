//! Offline-only batch building. The normal input protocol and WKIL stay unchanged.
use super::*;

#[wasm_bindgen]
impl Game {
    /// X, Y, Z extents of the current clipboard, followed by the undo flag.
    #[wasm_bindgen(js_name = blueprintState)]
    pub fn blueprint_state(&self) -> Vec<i32> {
        let [x, y, z] = self.plans.dimensions().unwrap_or_default();
        vec![x, y, z, self.plans.can_undo().into()]
    }

    /// The pointed-at block, or the ground immediately below the player.
    #[wasm_bindgen(js_name = blueprintAim)]
    pub fn blueprint_aim(&self) -> Vec<i32> {
        self.world
            .target()
            .map(|hit| hit.cell)
            .unwrap_or_else(|| {
                let [x, y, z] = self.world.player.position.map(|n| n.floor() as i32);
                [x, y - 1, z].map(|n| n.clamp(0, windkiln_engine::SIZE - 1))
            })
            .to_vec()
    }

    pub fn blueprint(&mut self, action: &str, coords: &[i32], id: u8) -> Result<usize, JsValue> {
        if self.link.active() || self.challenge.is_some() {
            return Err("Blueprints are for offline gardens only.".into());
        }
        let result = match (action, coords) {
            ("copy", &[x, y, z, u, v, w]) => self
                .plans
                .copy(&self.world, [x, y, z], [u, v, w])
                .map(|_| 0),
            ("fill", &[x, y, z, u, v, w]) => {
                self.plans.fill(&mut self.world, [x, y, z], [u, v, w], id)
            }
            ("rotate", []) => self.plans.rotate().map(|_| 0),
            ("paste", &[x, y, z]) => self.plans.paste(&mut self.world, [x, y, z]),
            ("undo", []) => self.plans.undo(&mut self.world),
            _ => Err("Invalid blueprint command."),
        };
        result.map_err(Into::into)
    }
}
