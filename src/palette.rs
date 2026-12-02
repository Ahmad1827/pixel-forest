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
