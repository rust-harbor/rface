//! The brand formulas twice: as the browser reads them, with the source written
//! as `SRC`, and computed in Rust.

use super::*;

/// Not `oklch`: a browser drops the hue of a nearly gray color, and the color shifts to red.
pub(super) const STEP_9: &str = "color(from SRC xyz-d65 x y z / 1)";
pub(super) const LINE: &str = "oklch(from SRC calc(0.565 - min(c, 0.18) * 0.00005 * max(0, (h - 90) * (255 - h))) min(c, 0.18) h / 1)";
pub(super) const MIX: &str = "color(from SRC xyz-d65 calc(x * KEEP + 0.95046 * LIGHT) calc(y * KEEP + LIGHT) calc(z * KEEP + 1.08906 * LIGHT) / 1)";
pub(super) const KEEP: &str = "(1 - LIGHT - (1 - UP) * (DARK + WHITE * MORE))";
pub(super) const LIGHT: &str = "(UP * STEP * (y + 0.05))";
pub(super) const UP: &str = "clamp(0, (y - 0.07) * (y - 0.179) * (0.28 - y) * 1e9, 1)";
pub(super) const CONTRAST: &str =
    "color(from SRC xyz-d65 calc(0.95046 * WHITE) WHITE calc(1.08906 * WHITE) / 1)";
pub(super) const WHITE: &str = "clamp(0, (0.179 - y) * 1e9, 1)";

/// How far a state goes from step 9.
pub(super) struct State {
    /// Part of white mixed in, when the color gets lighter.
    pub(super) light: f64,
    /// Part of light removed, when the color gets darker.
    pub(super) dark: f64,
    /// The same, added for a color with white text.
    pub(super) more: f64,
}

pub(super) const HOVER: State = State {
    light: 0.25,
    dark: 0.17,
    more: 0.03,
};
pub(super) const PRESSED: State = State {
    light: 0.7,
    dark: 0.35,
    more: 0.21,
};

impl State {
    pub(super) fn formula(&self) -> String {
        MIX.replace("KEEP", KEEP)
            .replace("LIGHT", LIGHT)
            .replace("UP", UP)
            .replace("WHITE", WHITE)
            .replace("STEP", &self.light.to_string())
            .replace("DARK", &self.dark.to_string())
            .replace("MORE", &self.more.to_string())
    }
}

/// Formulas [`MIX`] and [`CONTRAST`] for one client color.
pub(super) struct Brand(pub(super) [u8; 3]);

impl Brand {
    /// Mixing in linear light: a part of the color is kept, and white is added.
    pub(super) fn mix(&self, state: State) -> [u8; 3] {
        let y = luminance(self.0);
        let up = (y - 0.07) * (y - 0.179) * (0.28 - y) > 0.0;
        let (keep, light) = if up {
            let light = state.light * (y + 0.05);
            (1.0 - light, light)
        } else if y < 0.179 {
            (1.0 - state.dark - state.more, 0.0)
        } else {
            (1.0 - state.dark, 0.0)
        };
        self.0.map(|channel| encode(decode(channel) * keep + light))
    }

    pub(super) fn contrast(&self) -> [u8; 3] {
        if luminance(self.0) < 0.179 {
            [255; 3]
        } else {
            [0; 3]
        }
    }
}

/// Formula [`LINE`].
pub(super) fn brand_line([_, chroma, hue]: [f64; 3]) -> [f64; 3] {
    let chroma = chroma.min(0.18);
    let bend = ((hue - 90.0) * (255.0 - hue)).max(0.0);
    [0.565 - chroma * 0.00005 * bend, chroma, hue]
}
