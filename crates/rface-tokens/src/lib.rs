//! Design tokens for rface: CSS variables, themes, and density.
//!
//! Edit `css/*.css`. Build concatenates those files into [`TOKENS_CSS`].

/// Concatenated token CSS built from `css/*.css`.
pub const TOKENS_CSS: &str = include_str!(concat!(env!("OUT_DIR"), "/tokens.css"));

/// Class of a block with its own brand color. Set `--rface-palette-brand-source`
/// on the same block.
pub const SCOPE_CLASS: &str = "rface-scope";

#[cfg(test)]
mod tests;
