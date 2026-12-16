//! The tiny paintbox used by both the scene and the native inventory icons.
//! Each texel is authored here. No external images or asset downloads.
use windkiln_engine::*;

pub const GRASS_EDGE: u8 = 17;
pub const END_GRAIN: u8 = 18;
pub const LIT_LAMP: u8 = 19;
pub const LIVE_WIRE: u8 = 20;
pub const HERBS: u8 = 21;
pub const SAIL: u8 = 22;
pub const CLOUD: u8 = 23;
pub const DAISY: u8 = 24;
pub const CAP: u8 = 25;
pub const LENSES: u8 = 26;
pub const BOOTS: u8 = 27;
pub const SCARF: u8 = 28;
pub const TILE_COUNT: u32 = 29;

pub fn hash(mut n: u32) -> u32 {
    n ^= n >> 16;
    n = n.wrapping_mul(0x21f0aaad);
    n ^= n >> 15;
    n.wrapping_mul(0x735a2d97)
}

/// Original 16×16 RGBA8 tiles packed vertically, indexed by material ID.
/// The first rows match the block IDs used for inventory icons.
pub fn atlas() -> Vec<u8> {
    (0..TILE_COUNT * 256)
        .flat_map(|i| texel((i / 256) as u8, (i % 16) as i32, (i / 16 % 16) as i32))
        .collect()
}

fn texel(id: u8, x: i32, y: i32) -> [u8; 4] {
    let d = (2 * x - 15).abs().max((2 * y - 15).abs());
    let n = |x: i32, y: i32| (hash((x + 251 * y) as u32) % 97) as i32;
    let coarse = n(x / 2, y / 2);
    let fine = n(x, y);
    let mut jitter = fine % 11 + coarse % 17 - 13;
    let rgb: u32 = match id {
        GRASS => match coarse {
            0..10 => 0xb7d952,
            10..24 if y % 2 == 1 => 0x82bd49,
            _ => 0x9bce4c,
        },
        GRASS_EDGE if y >= 12 + n(x / 2, 4) % 3 => 0x8bbd3e,
        GRASS_EDGE if y >= 11 + n(x / 2, 4) % 3 => 0x608c37,
        CLAY | GRASS_EDGE => {
            if coarse < 10 {
                0xa36145
            } else if y / 3 % 2 == 0 {
                0xc58758
            } else {
                0xbc7956
            }
        }
        STONE => match n(x / 4, y / 3) {
            0..18 => 0x706076,
            18..32 => 0x968392,
            _ => 0x82758a,
        },
        WOOD => {
            if n(x / 2, y / 8) % 4 == 0 {
                0x623f38
            } else {
                0x8c563d
            }
        }
        LEAVES => match coarse {
            0..17 => 0x317454,
            17..67 => 0x4f9e4c,
            67..89 => 0x6db848,
            _ => 0x91c549,
        },
        PLANK => {
            if y % 8 == 0 || (y % 8 == 2 && (x == 1 || x == 14)) {
                0x975137
            } else if y % 8 == 7 {
                0xf1b979
            } else if n(x / 6, y) % 6 == 0 {
                0xcd8051
            } else {
                0xdd9660
            }
        }
        GLASS => {
            if d == 15 {
                0x5caeb1
            } else if d == 13 || matches!(x - y, -6 | -5 | 6) {
                0xc8fcf4
            } else {
                return [0; 4];
            }
        }
        WATER => {
            if n(x / 4, y) % 11 == 0 {
                0x80ebeb
            } else {
                0x36c4de
            }
        }
        LAMP | LIT_LAMP => {
            if d >= 13 || x == 7 || y == 7 {
                0x754637
            } else if id == LAMP {
                0xcb9350
            } else {
                0xfff28e
            }
        }
        COPPER | LIVE_WIRE => {
            if d == 15 || d == 9 {
                0x813e32
            } else if d > 9 {
                0xf19549
            } else if x == 7 || x == 8 || y == 7 || y == 8 {
                if id == LIVE_WIRE { 0xffec6a } else { 0xb36141 }
            } else {
                0x8b4c3c
            }
        }
        TURBINE => {
            if d >= 13 {
                0x674839
            } else if d >= 7 {
                0x3c8c87
            } else {
                0xffad49
            }
        }
        FLOWER | DAISY => {
            let (a, b) = ((x - 7).abs(), (y - 10).abs());
            if a.max(b) <= 1 {
                0xffae32
            } else if a + b <= 5 && a.max(b) <= 3 {
                if id == DAISY { 0xfff6d4 } else { 0xff5954 }
            } else if y < 10
                && (x == 7
                    || (x == 8 && y < 6)
                    || (y == 4 && (4..12).contains(&x))
                    || (y == 5 && (x == 4 || x == 11)))
            {
                0x469647
            } else {
                return [0; 4];
            }
        }
        SAND => 0xffdc99,
        BRICK => {
            if y % 5 == 0 || (x + 4 * (y / 5)) % 8 == 0 {
                0xa03e34
            } else if y % 5 == 4 {
                0xff815b
            } else {
                0xe64330
            }
        }
        CANVAS => 0xffe4ae,
        BLOSSOM => match coarse {
            0..12 => 0xd26280,
            12..62 => 0xfc8da0,
            62..82 => 0xffabb0,
            _ => 0xffc4bd,
        },
        END_GRAIN => {
            if d > 11 {
                0x784434
            } else if d % 4 == 1 {
                0xd5985e
            } else {
                0xe9b16d
            }
        }
        HERBS => {
            if y > n(x, 13) % 6 || n(x, 5) < 33 {
                return [0; 4];
            } else if y > 2 {
                0xc9e463
            } else {
                0x80b640
            }
        }
        SAIL => {
            if x == 0 || y == 0 || x == 15 || y == 15 || y % 4 == 0 {
                0x955437
            } else if x == 1 || y == 14 {
                0xf47d42
            } else {
                0xfff5cf
            }
        }
        CAP if y < 2 => 0x126478,
        CAP => 0x13adac,
        LENSES => {
            let edge = (x % 8 - 3).abs().max((y - 8).abs());
            match edge {
                0..=2 if y == 9 && x % 8 == 2 => 0xffffff,
                0..=2 => 0x203945,
                3 => 0xffb444,
                _ if (4..=11).contains(&y) => 0x215661,
                _ => 0x13adac,
            }
        }
        BOOTS => 0x253a50,
        SCARF if y < 3 => 0xffaa2f,
        SCARF => 0xff6347,
        CLOUD => {
            jitter = 0;
            0xfff9ed
        }
        _ => 0xffffff,
    };
    let [_, r, g, b] = rgb.to_be_bytes();
    let [r, g, b] = [r, g, b].map(|c| (i32::from(c) + jitter).clamp(0, 255) as u8);
    [r, g, b, 255]
}
