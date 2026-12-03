//! Palette sampled from the reference painting. All art must use only these colours.

pub type Rgb = [u8; 3];

// dark teal shadows -> muted greens -> olive yellows (one ramp, darkest first)
pub const BG0: Rgb = [6, 19, 21]; // deepest shadow / foreground silhouettes
pub const BG: Rgb = [11, 30, 28]; // forest darkness between trees
pub const D1: Rgb = [14, 43, 39]; // far tree rows
pub const D2: Rgb = [19, 51, 43];
pub const D3: Rgb = [31, 65, 47]; // near tree rows
pub const D4: Rgb = [39, 75, 50];
pub const M1: Rgb = [71, 96, 52]; // half-lit
pub const M2: Rgb = [122, 139, 61]; // sunlit body / meadow shade
pub const Y1: Rgb = [185, 184, 79]; // sunlit meadow and needles
pub const Y2: Rgb = [226, 218, 128]; // brightest sun highlight
// misty shaded grass below the meadow
pub const MIST: Rgb = [84, 112, 94];
// extras
pub const FLOWER: Rgb = [238, 234, 206];
pub const SHIRT: Rgb = [188, 58, 44];
pub const SHIRT_DARK: Rgb = [118, 34, 34];
pub const PANTS: Rgb = [44, 54, 96];
pub const PANTS_DARK: Rgb = [26, 30, 62];
pub const SKIN: Rgb = [232, 182, 142];
pub const HAIR: Rgb = [18, 18, 24];
pub const SHOE: Rgb = [214, 204, 184];

// key colours for the second figure and the stones (drawn with these, then lit by `material`)
pub const COAT: Rgb = [170, 146, 96];
pub const COAT_DARK: Rgb = [124, 106, 74];
pub const HAIR_LIGHT: Rgb = [110, 82, 58];
pub const STONE: Rgb = [150, 158, 132];
pub const STONE_DARK: Rgb = [66, 82, 72];
pub const MOSS: Rgb = [120, 140, 60];

// Material ramps, lightest first. Figures and objects are drawn with the key colours
// above and then lit like the trees: the sunny upper-left edges step up the ramp, the
// right side steps down, and the whole ramp sinks in the shade. The dark ends lean
// toward the forest's teal so a figure in the shade sits in it instead of on it.
pub const SHIRT_R: [Rgb; 5] = [[222, 136, 94], [186, 90, 64], [142, 60, 52], [92, 40, 42], [48, 30, 34]];
pub const PANTS_R: [Rgb; 5] = [[92, 112, 110], [60, 76, 84], [40, 52, 62], [25, 34, 42], [13, 22, 26]];
pub const SKIN_R: [Rgb; 5] = [[244, 208, 162], [220, 168, 130], [172, 122, 98], [114, 82, 72], [60, 46, 44]];
pub const HAIR_R: [Rgb; 5] = [[92, 76, 54], [52, 42, 36], [30, 26, 28], [18, 18, 22], [10, 14, 16]];
pub const HAIR2_R: [Rgb; 5] = [[176, 140, 92], [128, 96, 66], [88, 66, 50], [54, 44, 38], [28, 28, 28]];
pub const SHOE_R: [Rgb; 5] = [[222, 214, 178], [174, 164, 132], [118, 114, 94], [70, 72, 62], [34, 42, 38]];
pub const COAT_R: [Rgb; 5] = [[212, 190, 132], [168, 146, 98], [122, 106, 76], [78, 72, 58], [40, 42, 36]];
pub const STONE_R: [Rgb; 5] = [[196, 198, 170], [148, 158, 134], [102, 118, 102], [64, 82, 72], [32, 48, 44]];
pub const MOSS_R: [Rgb; 5] = [[185, 184, 79], [122, 139, 61], [71, 96, 52], [39, 75, 50], [19, 51, 43]];

/// The ramp a key colour belongs to, and where on it the key sits.
pub fn material(c: Rgb) -> Option<(&'static [Rgb; 5], i32)> {
    Some(match c {
        SHIRT => (&SHIRT_R, 1),
        SHIRT_DARK => (&SHIRT_R, 2),
        PANTS => (&PANTS_R, 1),
        PANTS_DARK => (&PANTS_R, 2),
        SKIN => (&SKIN_R, 1),
        HAIR => (&HAIR_R, 2),
        HAIR_LIGHT => (&HAIR2_R, 1),
        SHOE => (&SHOE_R, 1),
        COAT => (&COAT_R, 1),
        COAT_DARK => (&COAT_R, 2),
        STONE => (&STONE_R, 1),
        STONE_DARK => (&STONE_R, 3),
        MOSS => (&MOSS_R, 1),
        _ => return None,
    })
}

pub const RAMP: [Rgb; 10] = [BG0, BG, D1, D2, D3, D4, M1, M2, Y1, Y2];
pub const INK: Rgb = BG0;

/// Tree tones: 4 shades each, lightest first; index = how much light the tree gets.
pub const TONES: [[Rgb; 4]; 8] = [
    [BG, BG0, BG0, BG0], // 0 backlit silhouette (gets a bright rim)
    [D1, BG, BG, BG0],   // 1 farthest rows
    [D2, D1, D1, BG],    // 2
    [D3, D2, D1, BG],    // 3
    [D4, D3, D2, D1],    // 4 nearest rows
    [M1, D4, D3, D2],    // 5 catching some sun
    [M2, M1, D4, D3],    // 6 sunlit edge
    [Y1, M2, M1, D4],    // 7 full sun (plus small Y2 highlights)
];
pub const FG_TONE: [Rgb; 4] = [BG, BG0, BG0, BG0];

/// Index of an exact ramp colour, if the colour is on the ramp.
pub fn ramp_index(c: Rgb) -> Option<usize> {
    RAMP.iter().position(|r| *r == c)
}
