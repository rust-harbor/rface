mod brand;
mod color;
mod css;
mod semantic;

use super::*;
use brand::*;
use color::*;
use css::*;

const PRIMITIVE_CSS: &str = include_str!("../css/primitive.css");

/// Every ramp keeps one hue. The brand hue comes from the source color.
const RAMPS: [(&str, f64); 12] = [
    ("gray", 250.0),
    ("brand", 255.0),
    ("red", 25.0),
    ("green", 145.0),
    ("amber", 75.0),
    ("blue", 240.0),
    ("cyan", 210.0),
    ("purple", 305.0),
    ("orange", 50.0),
    ("pink", 350.0),
    ("teal", 180.0),
    ("yellow", 100.0),
];

/// Ramps with a light step 9 that takes black text.
const BRIGHT_SOLIDS: [&str; 2] = ["amber", "yellow"];

const ALPHA_SCALES: [&str; 3] = ["black", "white", "gray"];

/// The color a client sets. The CSS reads it and never declares it.
const BRAND_SOURCE: &str = "--rface-palette-brand-source";
/// Holds the client color or the default one. Not a public name.
const PRIVATE_SOURCE: &str = "--rface-private-brand-source";

/// Words of the brand ramp next to its 12 steps.
const BRAND_WORDS: [&str; 3] = ["pressed", "contrast", "line"];
/// Parts of the brand formulas. Not public names.
const PRIVATE_PARTS: [&str; 6] = [
    "up",
    "hover-light",
    "hover-keep",
    "pressed-light",
    "pressed-keep",
    "white",
];

// ---------------------------------------------------------------- structure

#[test]
fn primitive_css_has_four_rules() {
    let sheet = Sheet::read();
    assert_eq!(sheet.fallback.selector, ":root");
    assert_eq!(sheet.fallback.condition, "");
    assert_eq!(sheet.modern.selector, ":root");
    assert_eq!(sheet.modern.condition, "(color: oklch(0 0 0))");
    assert_eq!(sheet.property.selector, format!("@property {BRAND_SOURCE}"));
    assert_eq!(sheet.property.condition, "");
    assert_eq!(sheet.brand.selector, format!(":root, .{SCOPE_CLASS}"));
}

/// An `oklch()` line after a hex line in one rule is not a fallback: a custom
/// property keeps the last line even when the browser cannot read it. So the
/// plain rule holds every name, and newer syntax sits inside `@supports`.
#[test]
fn every_browser_gets_a_readable_value() {
    let sheet = Sheet::read();
    assert_eq!(sheet.fallback.names(), sorted(declared_names()));
    assert_eq!(declared_names().len() + 1, 174, "with the brand source");

    let (mut brand, other): (Vec<_>, Vec<_>) = ramp_names()
        .into_iter()
        .partition(|name| name.contains("-brand-"));
    brand.extend(brand_words());
    brand.extend(PRIVATE_PARTS.map(|part| format!("{PRIVATE_BRAND}{part}")));
    assert_eq!(sheet.modern.names(), sorted(other));
    let mut expected = brand;
    expected.push(PRIVATE_SOURCE.into());
    assert_eq!(sheet.brand.names(), sorted(expected));
}

/// Each value has the exact form of its rule, so a lost bracket, semicolon, or
/// digit fails here.
#[test]
fn every_value_is_well_formed() {
    let sheet = Sheet::read();
    for (name, value) in &sheet.fallback.declarations {
        if name.starts_with("--rface-alpha-") {
            alpha(value);
        } else {
            hex(value);
        }
    }
    for (_, value) in &sheet.modern.declarations {
        oklch(value);
    }
    for step in PALE_STEPS {
        sheet.brand_step(step, sheet.default_source());
    }
}

// ---------------------------------------------------------------- brand

#[test]
fn brand_formulas_are_the_ones_computed_here() {
    let sheet = Sheet::read();
    for (name, formula) in [
        ("9", STEP_9.to_string()),
        ("10", HOVER.formula()),
        ("pressed", PRESSED.formula()),
        ("contrast", CONTRAST.replace("WHITE", WHITE)),
        ("line", LINE.to_string()),
    ] {
        assert_eq!(sheet.brand_formula(name), formula, "brand {name}");
    }
}

/// A shorter sample in the condition would let in a browser that cannot read
/// the real formula, and the brand color would be empty there. "pressed" has
/// the form of step 10, and the pale steps have the form of step 11.
#[test]
fn brand_condition_repeats_the_real_formulas() {
    let sheet = Sheet::read();
    let condition = ["11", "line", "10", "contrast"]
        .map(|name| {
            let formula = sheet.brand_formula(name).replace("from SRC", "from red");
            format!("(color: {formula})")
        })
        .join(" and ");
    assert_eq!(sheet.brand.condition, condition);
    // Firefox 150 rejects trigonometry on a color channel.
    assert!(!condition.contains("cos("));
}

/// The CSS reads the source and never sets it, so a client rule wins in any
/// order of files. The registered type turns a mistyped client color into the
/// color of the parent or the default one instead of an empty ramp.
#[test]
fn client_sets_the_brand_source() {
    let sheet = Sheet::read();
    for rule in [&sheet.fallback, &sheet.modern, &sheet.brand] {
        assert!(!rule.names().contains(&BRAND_SOURCE.to_string()));
    }
    assert_eq!(sheet.property.value("syntax"), "\"<color>\"");
    assert_eq!(sheet.property.value("inherits"), "true");
    assert_eq!(
        sheet.brand.value(PRIVATE_SOURCE),
        format!(
            "var({BRAND_SOURCE}, {})",
            sheet.property.value("initial-value")
        )
    );
}

#[test]
fn brand_button_is_readable_for_any_client_color() {
    let levels = || (0..=255u8).step_by(15);
    for r in levels() {
        for g in levels() {
            for b in levels() {
                let source = [r, g, b];
                let brand = Brand(source);
                let text = brand.contrast();
                let fills = [source, brand.mix(HOVER), brand.mix(PRESSED)];
                for fill in fills {
                    let contrast = wcag(text, fill);
                    assert!(
                        contrast >= 4.5,
                        "text on {fill:?} of {source:?}: {contrast}"
                    );
                }
                let [rest, hover, pressed] = fills.map(lightness);
                assert!((rest - hover).abs() >= 0.025, "hover of {source:?}");
                assert!((hover - pressed).abs() >= 0.04, "pressed of {source:?}");
            }
        }
    }
}

#[test]
fn brand_lines_and_texts_are_readable_for_any_hue() {
    let sheet = Sheet::read();
    let backgrounds =
        ["white", "gray-1", "gray-2", "gray-3"].map(|name| sheet.hex(&format!("{PALETTE}{name}")));
    for hue in (0..360).step_by(5) {
        for chroma in (0..=40).step_by(2) {
            let source = [0.5, f64::from(chroma) / 100.0, f64::from(hue)];
            let step = |step| srgb(sheet.brand_step(step, source));
            let line = srgb(brand_line(source));
            let check = |label: &str, contrast: f64, least: f64| {
                assert!(contrast >= least, "{label} is {contrast} for {source:?}");
            };
            check("step 11 on step 2", wcag(step(11), step(2)), 4.5);
            check("step 12 on step 2", wcag(step(12), step(2)), 4.5);
            check("line on step 2", wcag(line, step(2)), 3.0);
            for background in backgrounds {
                check("line on background", wcag(line, background), 3.0);
            }
        }
    }
}

// ---------------------------------------------------------------- values

#[test]
fn hex_is_the_same_color_as_oklch() {
    let sheet = Sheet::read();
    for name in ramp_names() {
        if name != palette("brand", 10) {
            assert_eq!(sheet.hex(&name), srgb(sheet.oklch(&name)), "{name}");
        }
    }
    let source = srgb(sheet.default_source());
    let brand = |word: &str| sheet.hex(&format!("{PALETTE}brand-{word}"));
    assert_eq!(brand("10"), Brand(source).mix(HOVER));
    assert_eq!(brand("pressed"), Brand(source).mix(PRESSED));
    assert_eq!(brand("contrast"), Brand(source).contrast());
    assert_eq!(brand("line"), srgb(brand_line(sheet.default_source())));
}

/// The same step number looks equally light on every ramp, and a ramp keeps its
/// hue, so a color pasted from another ramp fails.
#[test]
fn ramps_share_lightness_and_keep_their_hue() {
    let sheet = Sheet::read();
    for (ramp, ramp_hue) in RAMPS {
        for step in steps(ramp) {
            let name = palette(ramp, step);
            let [lightness, _, hue] = sheet.oklch(&name);
            assert_eq!(hue, ramp_hue, "{name} hue");
            if step <= 8 {
                let [gray, ..] = sheet.oklch(&palette("gray", step));
                assert_eq!(lightness, gray, "{name} lightness");
            }
        }
    }
}

#[test]
fn alpha_scales_share_their_steps() {
    let sheet = Sheet::read();
    let gray = sheet.hex(&palette("gray", 12));
    for (scale, color) in ALPHA_SCALES.into_iter().zip([[0; 3], [255; 3], gray]) {
        let mut previous = 0.0;
        for step in 1..=8 {
            let read = |scale| {
                alpha(
                    sheet
                        .fallback
                        .value(&format!("--rface-alpha-{scale}-{step}")),
                )
            };
            let (channels, opacity) = read(scale);
            assert_eq!(channels, color, "{scale} {step} color");
            assert_eq!(opacity, read("black").1, "{scale} {step} opacity");
            assert!(
                opacity > previous && opacity < 1.0,
                "{scale} {step} opacity"
            );
            previous = opacity;
        }
    }
}

#[test]
fn steps_meet_their_jobs() {
    let sheet = Sheet::read();
    for (ramp, _) in RAMPS {
        let color = |step| sheet.hex(&palette(ramp, step));
        let [_, c9, _] = sheet.oklch(&palette(ramp, 9));

        for step in steps(ramp) {
            let [_, chroma, _] = sheet.oklch(&palette(ramp, step));
            assert!(
                c9 + 0.001 >= chroma,
                "{ramp} step 9 is paler than step {step}"
            );
        }
        let hover = (lightness(color(9)) - lightness(color(10))).abs();
        assert!(hover >= 0.034, "{ramp} hover lightness delta is {hover}");

        for (step, least_apca) in [(11, 60.0), (12, 90.0)] {
            let contrast = wcag(color(step), color(2));
            assert!(contrast >= 4.5, "{ramp} step {step} on step 2: {contrast}");
            let contrast = apca(color(step), color(2)).abs();
            assert!(
                contrast >= least_apca,
                "{ramp} step {step} APCA: {contrast}"
            );
        }

        let text = if BRIGHT_SOLIDS.contains(&ramp) {
            [0; 3]
        } else {
            [255; 3]
        };
        let contrast = wcag(text, color(9));
        assert!(contrast >= 4.5, "{ramp} text on step 9: {contrast}");
    }
}

/// Chips and alerts of different tones sit side by side on step 3.
#[test]
fn quiet_fills_differ_to_the_eye() {
    let sheet = Sheet::read();
    let tones = ["gray", "brand", "red", "green", "cyan", "amber"];
    let lab = |ramp| {
        let [lightness, chroma, hue] = sheet.oklch(&palette(ramp, 3));
        let (sin, cos) = hue.to_radians().sin_cos();
        [lightness, chroma * cos, chroma * sin]
    };
    for (index, left) in tones.into_iter().enumerate() {
        for right in &tones[index + 1..] {
            let (a, b) = (lab(left), lab(right));
            let distance = (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt();
            assert!(distance >= 0.025, "{left} and {right} differ by {distance}");
        }
    }
}

/// A fill more vivid than the next step would look like a solid fill.
#[test]
fn quiet_fill_chroma_grows_with_the_step() {
    let sheet = Sheet::read();
    for (ramp, _) in RAMPS {
        for step in 2..=5 {
            let chroma = |step| sheet.oklch(&palette(ramp, step))[1];
            assert!(chroma(step) < chroma(step + 1), "{ramp} step {step}");
        }
    }
}

#[test]
fn focus_ring_is_visible_on_backgrounds() {
    let sheet = Sheet::read();
    let ring = sheet.hex(&format!("{PALETTE}brand-line"));
    for background in ["white", "gray-1", "gray-2", "gray-3", "brand-1", "brand-2"] {
        let contrast = wcag(ring, sheet.hex(&format!("{PALETTE}{background}")));
        assert!(contrast >= 3.0, "focus ring on {background} is {contrast}");
    }
}

#[test]
fn tokens_css_is_built_from_css_sources() {
    assert!(TOKENS_CSS.starts_with("/* Generated from css/*.css. Do not edit. */"));
    assert!(TOKENS_CSS.contains(PRIMITIVE_CSS.trim()));
    assert!(TOKENS_CSS.contains(include_str!("../css/semantic-color.css").trim()));
    assert!(TOKENS_CSS.contains(include_str!("../css/theme.css").trim()));
}

#[test]
fn theme_css_switches_color_scheme_only_inside_supports() {
    let css = include_str!("../css/theme.css");
    let (outside, inside) = css
        .split_once("@supports (color: light-dark(oklch(0 0 0), oklch(1 0 0))) {")
        .expect("theme switch uses the same light-dark() condition as the dark values");
    assert!(
        !outside.contains("color-scheme"),
        "color-scheme stays inside @supports"
    );
    assert!(inside.contains(":root {\n    color-scheme: light dark;\n  }"));
    assert!(inside.contains(&format!(
        ".{THEME_LIGHT_CLASS} {{\n    color-scheme: light;\n  }}"
    )));
    assert!(inside.contains(&format!(
        ".{THEME_DARK_CLASS} {{\n    color-scheme: dark;\n  }}"
    )));
    assert!(!css.contains("--rface-"), "theme.css sets no token");
    assert!(!css.contains("high-contrast"));
}

// ---------------------------------------------------------------- names

const PALETTE: &str = "--rface-palette-";
const PRIVATE_BRAND: &str = "--rface-private-brand-";

/// Brand steps with a fixed lightness. They take hue and chroma from the source.
const PALE_STEPS: [u8; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 11, 12];

/// Steps written in `oklch()`. Brand step 10 is a mix, not an `oklch()` value.
fn steps(ramp: &str) -> impl Iterator<Item = u8> + use<> {
    let brand = ramp == "brand";
    (1..=12).filter(move |step| !(brand && *step == 10))
}

fn brand_words() -> Vec<String> {
    BRAND_WORDS
        .map(|word| format!("{PALETTE}brand-{word}"))
        .into()
}

fn palette(ramp: &str, step: u8) -> String {
    format!("{PALETTE}{ramp}-{step}")
}

/// Ramps, white, and black.
fn ramp_names() -> Vec<String> {
    let mut names = vec![format!("{PALETTE}white"), format!("{PALETTE}black")];
    for (ramp, _) in RAMPS {
        names.extend((1..=12).map(|step| palette(ramp, step)));
    }
    names
}

/// Every public name the CSS declares. The brand source is set by the client.
fn declared_names() -> Vec<String> {
    let mut names = ramp_names();
    names.extend(brand_words());
    for scale in ALPHA_SCALES {
        names.extend((1..=8).map(|step| format!("--rface-alpha-{scale}-{step}")));
    }
    names
}

fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names
}
