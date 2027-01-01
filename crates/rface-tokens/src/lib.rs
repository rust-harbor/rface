//! Design tokens for rface: CSS variables, themes, and density.
//!
//! Edit `css/*.css`. Build concatenates those files into [`TOKENS_CSS`].

/// Concatenated token CSS built from `css/*.css`.
pub const TOKENS_CSS: &str = include_str!(concat!(env!("OUT_DIR"), "/tokens.css"));

/// One semantic color: its name, its job, the fills it is checked on, and
/// whether it is one of the names to learn first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticColor {
    /// Custom property, for example `--rface-color-text`.
    pub name: &'static str,
    /// What the color is for.
    pub job: &'static str,
    /// Fills the name is checked on. `a/b` is the translucent fill `a` over `b`.
    pub on: &'static [&'static str],
    /// One of the names to learn first.
    pub core: bool,
}

include!(concat!(env!("OUT_DIR"), "/semantic_colors.rs"));

/// Class of a block with its own brand color. Set `--rface-palette-brand-source`
/// on the same block.
pub const SCOPE_CLASS: &str = "rface-scope";

/// Class that forces the light theme on the root or on a block.
pub const THEME_LIGHT_CLASS: &str = "rface-theme-light";

/// Class that forces the dark theme on the root or on a block.
pub const THEME_DARK_CLASS: &str = "rface-theme-dark";

#[cfg(test)]
mod tests;
