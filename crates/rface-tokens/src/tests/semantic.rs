//! The semantic colors: their names, comments, and pairs.

use super::*;

const SEMANTIC_CSS: &str = include_str!("../../css/semantic-color.css");

const TONES: [&str; 6] = ["neutral", "brand", "danger", "success", "info", "warning"];

/// One semantic name.
pub(super) struct Semantic {
    pub(super) name: String,
    pub(super) primitive: String,
    pub(super) job: String,
    /// Fills the name is checked on. `a/b` is the translucent fill `a` over `b`.
    pub(super) on: Vec<String>,
    pub(super) core: bool,
}

/// Reads `semantic-color.css`. A comment of another form does not pass.
pub(super) fn read_semantic() -> (Vec<Semantic>, Vec<String>) {
    let groups = fill_groups(SEMANTIC_CSS);
    let (root, scope) = SEMANTIC_CSS
        .split_once(":root {\n")
        .and_then(|(_, body)| body.split_once("\n}\n\n.rface-scope {\n"))
        .and_then(|(root, scope)| Some((root, scope.trim_end().strip_suffix('}')?)))
        .expect(":root and .rface-scope");

    let mut names = Vec::new();
    let mut rest = root;
    while !rest.trim().is_empty() {
        let (declaration, after) = rest.split_once(';').expect("semicolon");
        let after = after.trim_start();
        let comment = after
            .strip_prefix("/*")
            .and_then(|comment| comment.split_once("*/"))
            .unwrap_or_else(|| panic!("no comment after {declaration}"));
        let comment = comment.0.split_whitespace().collect::<Vec<_>>().join(" ");
        let (name, primitive) = declaration
            .trim()
            .split_once(": var(")
            .expect("name: var()");
        let primitive = primitive.strip_suffix(')').expect("end of var()");
        names.push(parse(name, primitive, &comment, &groups));
        rest = comment_end(after);
    }
    let scope = scope
        .lines()
        .map(|line| {
            let (name, _) = line.trim().split_once(": ").expect("name: value");
            assert!(line.trim().ends_with(';'), "{line}");
            name.to_string()
        })
        .collect();
    (names, scope)
}

/// Text after the comment that follows a declaration.
fn comment_end(after: &str) -> &str {
    after.split_once("*/").expect("end of comment").1
}

/// Fill groups of the header comment: `text: color-surface, ...`.
fn fill_groups(css: &str) -> Vec<(String, Vec<String>)> {
    let header = css.split_once(":root {").expect(":root").0;
    let header = header.split_once("Fill groups.").expect("fill groups").1;
    // The groups start at the first line that names one: `text: ...`.
    let first = header
        .lines()
        .position(|line| line.trim_start().starts_with("text:"))
        .expect("group `text`");
    let header = header.lines().skip(first).collect::<Vec<_>>().join("\n");
    let text = header
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join(" ")
        .replace("*/", "");
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for word in text.split_whitespace() {
        if let Some(name) = word.strip_suffix(':') {
            groups.push((name.to_string(), Vec::new()));
        } else {
            let fill = word.trim_end_matches(',').to_string();
            groups
                .last_mut()
                .unwrap_or_else(|| panic!("fill `{fill}` before any group"))
                .1
                .push(fill);
        }
    }
    groups
}

/// Fills of an `on:` list. A word that names a group stands for its fills.
fn expand(on: &str, groups: &[(String, Vec<String>)]) -> Vec<String> {
    let mut fills = Vec::new();
    for part in on.split(", ").filter(|part| !part.is_empty()) {
        assert!(
            part.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'/'),
            "fill `{part}`"
        );
        match groups.iter().find(|(name, _)| name == part) {
            Some((_, group)) => fills.extend(group.iter().cloned()),
            None => fills.push(part.to_string()),
        }
    }
    fills
}

/// The comment of a name: `job. on: fill, fill. core`. The job holds no period.
fn parse(name: &str, primitive: &str, comment: &str, groups: &[(String, Vec<String>)]) -> Semantic {
    let mut rest = comment;
    let mut core = false;
    if let Some(before) = rest.strip_suffix(". core") {
        core = true;
        rest = before;
    }
    let (job, on) = match rest.split_once(". on: ") {
        Some((job, on)) => (job, expand(on, groups)),
        None => (rest, Vec::new()),
    };
    assert!(
        !job.is_empty() && !job.contains(['.', ';']),
        "{name}: comment form"
    );
    Semantic {
        name: name.to_string(),
        primitive: primitive.to_string(),
        job: job.to_string(),
        on,
        core,
    }
}

/// Contrast a name needs on the fills it is checked on.
fn least(name: &str) -> f64 {
    let text = name.ends_with("-contrast")
        || name.starts_with("--rface-color-text")
        || name.ends_with("-fg")
        || name.ends_with("-fg-selected")
        || name == "--rface-color-surface-inverse-link"
        || name == "--rface-color-static-dark";
    if text { 4.5 } else { 3.0 }
}

/// Colors of the light theme for one brand source.
struct Theme {
    sheet: Sheet,
    brand: Option<[u8; 3]>,
}

impl Theme {
    fn primitive(&self, name: &str) -> ([u8; 3], f64) {
        if let Some(alpha) = name.strip_prefix("--rface-alpha-") {
            let (color, opacity) = alpha_of(&self.sheet, alpha);
            return (color, opacity);
        }
        let (Some(source), true) = (self.brand, name.starts_with("--rface-palette-brand-")) else {
            return (self.sheet.hex(name), 1.0);
        };
        let step = name
            .strip_prefix("--rface-palette-brand-")
            .unwrap_or_else(|| panic!("{name} is not a brand name"));
        let color = match step {
            "9" => source,
            "10" => Brand(source).mix(HOVER),
            "pressed" => Brand(source).mix(PRESSED),
            "contrast" => Brand(source).contrast(),
            "line" => srgb(brand_line(oklch_of(source))),
            _ => srgb(
                self.sheet
                    .brand_step(step.parse().expect("step"), oklch_of(source)),
            ),
        };
        (color, 1.0)
    }

    /// Color of a semantic name, or of a fill `a/b`, over `under`.
    fn semantic(&self, names: &[Semantic], fill: &str, under: [u8; 3]) -> [u8; 3] {
        let (name, under) = match fill.split_once('/') {
            Some((name, under)) => (name, self.semantic(names, under, under_of(under))),
            None => (fill, under),
        };
        let full = format!("--rface-{name}");
        let semantic = names
            .iter()
            .find(|semantic| semantic.name == full)
            .unwrap_or_else(|| panic!("{full} is not a semantic name"));
        let (color, opacity) = self.primitive(&semantic.primitive);
        [0, 1, 2].map(|i| {
            (f64::from(color[i]) * opacity + f64::from(under[i]) * (1.0 - opacity)).round() as u8
        })
    }
}

/// The fill under a translucent fill that names no surface: the page.
fn under_of(_: &str) -> [u8; 3] {
    [255; 3]
}

fn alpha_of(sheet: &Sheet, alpha: &str) -> ([u8; 3], f64) {
    alpha_value(sheet.fallback.value(&format!("--rface-alpha-{alpha}")))
}

fn alpha_value(value: &str) -> ([u8; 3], f64) {
    let (channels, opacity) = value
        .strip_prefix("rgb(")
        .and_then(|body| body.strip_suffix(')'))
        .and_then(|body| body.split_once(" / "))
        .expect("alpha color");
    let channels = channels
        .split(' ')
        .map(|channel| channel.parse().expect("channel"))
        .collect::<Vec<u8>>()
        .try_into()
        .expect("three channels");
    (channels, opacity.parse().expect("opacity"))
}

/// OKLCH of an sRGB color, for the brand formulas.
fn oklch_of(color: [u8; 3]) -> [f64; 3] {
    let [r, g, b] = color.map(|channel| {
        let channel = f64::from(channel) / 255.0;
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    });
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    let lightness = 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s;
    let a = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s;
    let b = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s;
    let hue = b.atan2(a).to_degrees().rem_euclid(360.0);
    [lightness, a.hypot(b), hue]
}

#[test]
fn semantic_names_point_at_primitives() {
    let sheet = Sheet::read();
    let (names, _) = read_semantic();
    assert_eq!(names.len(), 142);
    let mut seen = Vec::new();
    for semantic in &names {
        assert!(!seen.contains(&semantic.name), "{} twice", semantic.name);
        assert!(!semantic.job.is_empty(), "{} has no job", semantic.name);
        seen.push(semantic.name.clone());
        assert!(
            sheet.fallback.names().contains(&semantic.primitive),
            "{} reads {}, which is not a primitive",
            semantic.name,
            semantic.primitive
        );
        for fill in &semantic.on {
            for part in fill.split('/') {
                let full = format!("--rface-{part}");
                assert!(names.iter().any(|other| other.name == full), "{full}");
            }
        }
    }
    assert_eq!(names.iter().filter(|semantic| semantic.core).count(), 25);
}

/// A name that reads the brand ramp changes with the brand of a block. Every
/// other name inherits, so a client value on the root holds inside the block.
#[test]
fn scope_declares_the_brand_names_only() {
    let (names, scope) = read_semantic();
    let brand: Vec<_> = names
        .iter()
        .filter(|semantic| semantic.primitive.starts_with("--rface-palette-brand-"))
        .map(|semantic| semantic.name.clone())
        .collect();
    assert_eq!(brand.len(), 26);
    assert_eq!(scope, brand);
    let css = SEMANTIC_CSS;
    for semantic in names.iter().filter(|s| brand.contains(&s.name)) {
        let line = format!("  {}: var({});", semantic.name, semantic.primitive);
        assert_eq!(css.matches(&line).count(), 2, "{line}");
    }
}

#[test]
fn every_pair_meets_its_contrast() {
    let (names, _) = read_semantic();
    let sources = std::iter::once(None).chain(
        (0..=255u8)
            .step_by(51)
            .flat_map(|r| (0..=255u8).step_by(51).map(move |g| (r, g)))
            .flat_map(|(r, g)| (0..=255u8).step_by(51).map(move |b| Some([r, g, b]))),
    );
    for source in sources {
        let theme = Theme {
            sheet: Sheet::read(),
            brand: source,
        };
        let page = theme.semantic(&names, "color-surface", [255; 3]);
        for semantic in &names {
            for fill in &semantic.on {
                let background = theme.semantic(&names, fill, page);
                let text = theme.semantic(
                    &names,
                    semantic.name.trim_start_matches("--rface-"),
                    background,
                );
                let contrast = wcag(text, background);
                assert!(
                    contrast >= least(&semantic.name),
                    "{} on {fill} is {contrast} for {source:?}",
                    semantic.name
                );
            }
        }
    }
}

/// Every tone has the same nine names.
#[test]
fn tones_share_their_names() {
    let (names, _) = read_semantic();
    for tone in TONES {
        for suffix in [
            "",
            "-contrast",
            "-hover",
            "-pressed",
            "-muted",
            "-muted-contrast",
            "-muted-hover",
            "-muted-pressed",
            "-border",
        ] {
            let name = format!("--rface-color-{tone}{suffix}");
            assert!(names.iter().any(|semantic| semantic.name == name), "{name}");
        }
    }
}

/// The list for agents holds the same names, jobs, and pairs as the CSS, with
/// the core names first.
#[test]
fn agent_list_is_read_from_the_comments() {
    let (names, _) = read_semantic();
    assert_eq!(SEMANTIC_COLORS.len(), names.len());
    let core_count = SEMANTIC_COLORS
        .iter()
        .take_while(|color| color.core)
        .count();
    assert_eq!(core_count, 25);
    assert!(
        SEMANTIC_COLORS[core_count..]
            .iter()
            .all(|color| !color.core)
    );
    for color in SEMANTIC_COLORS {
        let semantic = names
            .iter()
            .find(|semantic| semantic.name == color.name)
            .unwrap_or_else(|| panic!("{} is not in the CSS", color.name));
        assert_eq!(color.job, semantic.job, "{}", color.name);
        assert_eq!(color.on, semantic.on, "{}", color.name);
        assert_eq!(color.core, semantic.core, "{}", color.name);
    }
}
