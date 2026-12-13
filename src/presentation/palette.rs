use std::sync::LazyLock;

macro_rules! inks {
    ($($name:ident = $rgb:literal,)+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(u8)]
        pub enum Ink {
            $($name,)+
        }

        const COLORS: &[u32] = &[$($rgb,)+];
    };
}

inks! {
    Night = 0x14121c,
    Outline = 0x2b2130,
    Dusk = 0x463848,
    Ash = 0x7a6a78,
    Mist = 0xb3a6ad,
    Paper = 0xf3e7cf,
    Snow = 0xfcf8ee,
    Leaf0 = 0x1d3a33,
    Leaf1 = 0x2b5a3c,
    Leaf2 = 0x3e7d41,
    Leaf3 = 0x5f9f47,
    Leaf4 = 0x8fc158,
    Leaf5 = 0xc4de7a,
    Sage0 = 0x2d4b42,
    Sage1 = 0x46705c,
    Sage2 = 0x5f8f72,
    Sage3 = 0x86ae8a,
    Sage4 = 0xb7d1a6,
    Moss0 = 0x1a2b24,
    Moss1 = 0x29412f,
    Moss2 = 0x3a5737,
    Moss3 = 0x536f40,
    Straw0 = 0x6e5326,
    Straw1 = 0x9b7833,
    Straw2 = 0xc7a046,
    Straw3 = 0xe3c46a,
    Straw4 = 0xf5e3a1,
    Bark0 = 0x2f1e1e,
    Bark1 = 0x4e3026,
    Bark2 = 0x744731,
    Bark3 = 0x9c6744,
    Bark4 = 0xc48d5e,
    Soil0 = 0x5f4031,
    Soil1 = 0x86603f,
    Soil2 = 0xa9825a,
    Soil3 = 0xc9a676,
    Soil4 = 0xe0c597,
    Sand0 = 0xcdb07c,
    Sand1 = 0xe3cb95,
    Sand2 = 0xf0e0b4,
    Stone1 = 0x4f4d62,
    Stone2 = 0x77778d,
    Stone3 = 0xa3a4b8,
    Stone4 = 0xcfd1de,
    Water0 = 0x1a2d58,
    Water1 = 0x22457a,
    Water2 = 0x2b649b,
    Water3 = 0x3b88bb,
    Water4 = 0x5fb0cf,
    Water5 = 0x95d3dc,
    Foam = 0xdaf2ee,
    GlintA = 0x3b88bb,
    GlintB = 0x3b88bb,
    GlintC = 0x3b88bb,
    Marsh0 = 0x2c4438,
    Marsh1 = 0x46644a,
    Marsh2 = 0x66845a,
    Sun0 = 0xd99a2b,
    Sun1 = 0xf4c443,
    Sun2 = 0xffe68a,
    Rose0 = 0xc2557f,
    Rose1 = 0xe987b2,
    Rose2 = 0xf8c1d8,
    Lilac0 = 0x6c4a9e,
    Lilac1 = 0x9a77cf,
    Lilac2 = 0xc9b1ec,
    Cherry = 0xd2443b,
    Orange = 0xf08a2c,
    Plum = 0x3e1f3b,
    Skin1 = 0x97603f,
    Skin2 = 0xc08458,
    Skin3 = 0xdca77a,
    Coral0 = 0x8c3a3c,
    Coral1 = 0xcc5e4e,
    Coral2 = 0xf0906c,
    Denim1 = 0x395690,
    Denim2 = 0x5a80bd,
    Denim3 = 0x8eaedb,
    Hair0 = 0x2a1b1a,
    Hair1 = 0x4b3023,
    Hair2 = 0x6e4a2d,
    Cream0 = 0xb8a079,
    Cream1 = 0xe2d1a6,
    Roof0 = 0x5e2427,
    Roof1 = 0x8e3a32,
    Roof2 = 0xbb5940,
    Roof3 = 0xdb7f57,
    Wall0 = 0xb9ab94,
    Wall1 = 0xddd2ba,
    Wall2 = 0xf4eedf,
    Trim0 = 0x2c4a73,
    Trim1 = 0x4572a6,
}

const GLINTS: [Ink; 3] = [Ink::GlintA, Ink::GlintB, Ink::GlintC];
const GLINT_CYCLE: [Ink; 6] = [
    Ink::Water3,
    Ink::Water3,
    Ink::Water4,
    Ink::Water5,
    Ink::Foam,
    Ink::Water4,
];
const GLINT_SECONDS_PER_STEP: f32 = 0.22;
const SHADOW_TONE: u32 = 0x1d1830;
const SHADOW_DEPTH: f32 = 0.36;

pub const INK_COUNT: usize = COLORS.len();
pub const SHADE: u8 = u8::MAX - 1;
pub const CLEAR: u8 = u8::MAX;
const _: () = assert!(INK_COUNT < SHADE as usize);

pub type ColorTable = [u32; 256];

static SHADOWS: LazyLock<[u8; 256]> = LazyLock::new(|| {
    let mut shadows = [0; 256];
    for (index, color) in COLORS.iter().enumerate() {
        shadows[index] = nearest_ink(mix(*color, SHADOW_TONE, SHADOW_DEPTH));
    }
    shadows
});

pub fn shadow_of(index: u8) -> u8 {
    SHADOWS[index as usize]
}

pub fn color_table(darkness: f32, seconds: f32) -> ColorTable {
    let mut table = [0; 256];
    table[..INK_COUNT].copy_from_slice(COLORS);
    for (phase, glint) in GLINTS.into_iter().enumerate() {
        let step = (seconds / GLINT_SECONDS_PER_STEP) as usize + phase * 2;
        table[glint as usize] = COLORS[GLINT_CYCLE[step % GLINT_CYCLE.len()] as usize];
    }
    if darkness > 0.0 {
        let night = COLORS[Ink::Night as usize];
        table
            .iter_mut()
            .for_each(|color| *color = mix(*color, night, darkness.min(1.0)));
    }
    table
}

fn nearest_ink(color: u32) -> u8 {
    (0..INK_COUNT)
        .filter(|index| !GLINTS.iter().any(|glint| *glint as usize == *index))
        .min_by_key(|index| distance(COLORS[*index], color))
        .map_or(0, |index| index as u8)
}

fn distance(first: u32, second: u32) -> u32 {
    let [_, red_a, green_a, blue_a] = first.to_be_bytes();
    let [_, red_b, green_b, blue_b] = second.to_be_bytes();
    let red = red_a.abs_diff(red_b) as u32;
    let green = green_a.abs_diff(green_b) as u32;
    let blue = blue_a.abs_diff(blue_b) as u32;
    2 * red * red + 4 * green * green + 3 * blue * blue
}

fn mix(from: u32, to: u32, amount: f32) -> u32 {
    let [_, red_a, green_a, blue_a] = from.to_be_bytes();
    let [_, red_b, green_b, blue_b] = to.to_be_bytes();
    let channel = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * amount).round() as u32;
    (channel(red_a, red_b) << 16) | (channel(green_a, green_b) << 8) | channel(blue_a, blue_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadows_are_never_brighter_than_the_lit_color() {
        let brightness = |color: u32| {
            color
                .to_be_bytes()
                .iter()
                .map(|byte| *byte as u32)
                .sum::<u32>()
        };
        for index in 0..INK_COUNT as u8 {
            assert!(
                brightness(COLORS[shadow_of(index) as usize]) <= brightness(COLORS[index as usize])
            );
        }
    }

    #[test]
    fn full_darkness_turns_everything_into_night() {
        let table = color_table(1.0, 0.0);
        assert!(
            table[..INK_COUNT]
                .iter()
                .all(|color| *color == COLORS[Ink::Night as usize])
        );
    }
}
