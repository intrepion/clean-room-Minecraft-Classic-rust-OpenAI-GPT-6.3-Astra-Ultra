//! Lightweight native HUD, with shared geometry for toolkit adapters.
use super::{Action, Desktop, Face, Menu, engine};
use font8x8::{BASIC_FONTS, UnicodeFonts};

const INK: [u8; 4] = [32, 59, 71, 255];
const PAPER: [u8; 4] = [255, 245, 216, 255];
const MINT: [u8; 4] = [52, 200, 170, 255];
const GOLD: [u8; 4] = [255, 206, 79, 255];

fn text(hud: &mut Vec<Face>, s: &str, cx: f32, cy: f32, px: f32, ink: [u8; 4]) {
    let left = (cx - s.len() as f32 * px * 4.).round();
    let top = (cy - px * 4.).round();
    for (i, ch) in s.chars().enumerate() {
        let Some(rows) = BASIC_FONTS.get(ch) else {
            continue;
        };
        for (y, row) in rows.iter().enumerate() {
            let mut x = 0;
            while x < 8 {
                if row & (1 << x) == 0 {
                    x += 1;
                    continue;
                }
                let begin = x;
                while x < 8 && row & (1 << x) != 0 {
                    x += 1;
                }
                hud.push(Face::rect(
                    [
                        left + (8 * i + begin) as f32 * px,
                        top + y as f32 * px,
                        (x - begin) as f32 * px,
                        px,
                    ],
                    ink,
                ));
            }
        }
    }
}

fn card(hud: &mut Vec<Face>, [x, y, w, h]: [f32; 4], color: [u8; 4]) {
    hud.push(Face::rect([x, y, w, h + 4.], INK));
    hud.push(Face::rect([x + 3., y + 3., w - 6., h - 6.], color));
    hud.push(Face::rect(
        [x + 3., y + 3., w - 6., 3.],
        [255, 255, 255, 105],
    ));
}

/// Draw in-world feedback, gameplay controls and transient save status.
pub fn default_hud(state: &Desktop, size: [u32; 2], hud: &mut Vec<Face>) {
    let (w, h) = (size[0] as f32, size[1] as f32);
    if state.menu == Menu::Playing {
        for (span, width, color) in [(21., 5., INK), (17., 2., PAPER)] {
            for (a, b) in [(span, width), (width, span)] {
                hud.push(Face::rect([w / 2. - a / 2., h / 2. - b / 2., a, b], color));
            }
        }
        let slots = Desktop::slots(size);
        let [_, top, side, _] = slots[0];
        for (i, rect) in slots.into_iter().enumerate() {
            let [x, y, _, _] = rect;
            card(hud, rect, if state.slot == i { GOLD } else { PAPER });
            hud.push(Face::icon(
                [x + side * 0.2, y + side * 0.2, side * 0.6, side * 0.6],
                state.hotbar[i],
            ));
            text(hud, &(i + 1).to_string(), x + 9., y + 10., 1., INK);
        }
        let selected = engine::block_name(state.hotbar[state.slot]);
        let px = (side / 28.).round().max(1.);
        let width = (selected.len() as f32 * 8. + 12.) * px;
        hud.push(Face::rect(
            [(w - width) / 2., top - 16. * px - 5., width, 16. * px],
            [22, 42, 54, 205],
        ));
        text(hud, selected, w / 2., top - 8. * px - 5., px, PAPER);
        let status = format!(
            "{}  |  {} lamps",
            if state.game.player.flying {
                "Flying"
            } else {
                "Walking"
            },
            state.game.lit_lamps()
        );
        hud.push(Face::rect(
            [14., 14., (status.len() as f32 * 8. + 12.) * px, 16. * px],
            INK,
        ));
        text(
            hud,
            &status,
            14. + (status.len() as f32 * 4. + 6.) * px,
            14. + 8. * px,
            px,
            PAPER,
        );
    }
    if !state.notice.is_empty() {
        let width = (state.notice.len() as f32 * 16.) + 30.;
        hud.push(Face::rect([(w - width) / 2., 12., width, 36.], INK));
        text(hud, &state.notice, w / 2., 31., 2., PAPER);
    }
}

pub fn default_menu(state: &Desktop, size: [u32; 2], hud: &mut Vec<Face>) {
    if state.menu == Menu::Playing {
        return;
    }
    let (w, h) = (size[0] as f32, size[1] as f32);
    let scale = (w / 960.).min(h / 640.).clamp(0.45, 1.75);
    let buttons = state.buttons(size);
    let [x, y, bw, _] = buttons[0].rect;
    let center = if state.menu == Menu::Palette {
        w / 2.
    } else {
        x + bw / 2.
    };
    let title = match state.menu {
        Menu::Title => "WINDKILN",
        Menu::Paused => "PAUSED",
        _ => "BLOCKS",
    };
    let heading = y - scale * 65.;
    let px = (5.4 * scale).round();
    if state.menu != Menu::Title {
        hud.push(Face::rect([0., 0., w, h], [10, 31, 50, 123]));
    }
    for (dx, dy) in [(0., 6.), (-3., 0.), (3., 0.), (0., -3.)] {
        text(hud, title, center + dx, heading + dy, px, INK);
    }
    text(hud, title, center, heading, px, PAPER);
    for b in buttons {
        let [x, y, w, h] = b.rect;
        let color = if b.action == Action::Play {
            MINT
        } else {
            PAPER
        };
        card(hud, b.rect, color);
        if let Action::Choose(id) = b.action {
            let side = h * 0.48;
            hud.push(Face::icon(
                [x + (w - side) * 0.5, y + 0.14 * h, side, side],
                id,
            ));
            text(
                hud,
                b.text,
                x + w * 0.5,
                y + 0.805 * h,
                (w / 69.).floor().max(1.),
                INK,
            );
        } else {
            text(
                hud,
                b.text,
                x + w * 0.5,
                y + 0.52 * h,
                (scale * 2.25).round(),
                INK,
            );
        }
    }
    let px = (scale * 1.45).round().max(1.);
    hud.push(Face::rect(
        [0., h - px * 28., w, px * 28.],
        [20, 45, 56, 225],
    ));
    text(
        hud,
        "WASD Move    Space Jump    Shift Sprint    F Fly    Ctrl Down    R Respawn",
        w / 2.,
        h - px * 20.,
        px,
        PAPER,
    );
    text(
        hud,
        "Mouse Break / Pick / Place    E Blocks    Z / Y Undo / Redo    Esc Menu",
        w / 2.,
        h - px * 8.,
        px,
        MINT,
    );
}
