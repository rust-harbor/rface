//! Design tokens for rface: CSS variables, themes, and density.
//!
//! Edit `css/*.css`. Build concatenates those files into [`TOKENS_CSS`].

/// Concatenated token CSS built from `css/*.css`.
pub const TOKENS_CSS: &str = include_str!(concat!(env!("OUT_DIR"), "/tokens.css"));

/// Class of a block with its own brand color. Set `--rface-palette-brand-source`
/// on the same block.
pub const SCOPE_CLASS: &str = "rface-scope";

#[cfg(test)]
mod tests {
    use super::*;

    const PRIMITIVE_CSS: &str = include_str!("../css/primitive.css");

    const RAMPS: [&str; 12] = [
        "gray", "brand", "red", "green", "amber", "blue", "cyan", "purple", "orange", "pink",
        "teal", "yellow",
    ];

    const BRIGHT_SOLIDS: [&str; 2] = ["amber", "yellow"];

    /// The color a client sets. The CSS reads it and never declares it.
    const BRAND_SOURCE: &str = "--rface-palette-brand-source";
    /// Holds the client color or the default one. Not a public name.
    const PRIVATE_SOURCE: &str = "--rface-private-brand-source";

    /// Lightness shift of brand steps 9 and 10, as written in the CSS.
    const BRAND_SHIFT: &str = " - min(c, 0.18) * 0.00005 * max(0, (h - 90) * (255 - h)))";

    #[test]
    fn primitive_css_declares_exactly_the_named_set() {
        let mut names = declared_names(PRIMITIVE_CSS);
        let mut expected = expected_names();
        expected.push(PRIVATE_SOURCE.into());
        names.sort();
        expected.sort();
        assert_eq!(names, expected);
        // 170 declared public names and the brand source, which the client sets.
        assert_eq!(expected_names().len() + 1, 171);
        assert!(!PRIMITIVE_CSS.contains("--wa-"));
        assert!(!PRIMITIVE_CSS.contains("--rface-color-"));
    }

    /// An `oklch()` line after a hex line in one rule is not a fallback: a
    /// custom property keeps the last line even when the browser cannot read it.
    #[test]
    fn every_browser_gets_a_readable_value() {
        let blocks: Vec<&str> = PRIMITIVE_CSS.split("\n@supports ").collect();
        let [fallback, modern, brand] = blocks[..] else {
            panic!("expected one plain rule and two @supports rules");
        };
        assert!(modern.starts_with("(color: oklch(0 0 0)) {"));
        assert!(brand.starts_with("(color: oklch(from red calc("));
        assert!(!PRIMITIVE_CSS.contains(":where(") && !PRIMITIVE_CSS.contains("@layer"));

        assert!(!fallback.contains(": oklch("));
        assert!(!modern.contains(": #") && !modern.contains("oklch(from"));
        assert!(!brand.contains(": #"));
        // Firefox 150 rejects trigonometry on a color channel.
        assert!(!brand.contains(" cos("));

        let mut names = declared_names(fallback);
        names.sort();
        let mut expected = expected_names();
        expected.sort();
        assert_eq!(names, expected);

        for name in declared_names(modern) {
            assert!(!name.contains("-brand-"), "{name} is in the wrong rule");
        }
        for name in declared_names(brand) {
            assert!(name.contains("-brand-"), "{name} is in the wrong rule");
        }
    }

    /// A shorter sample in the condition would let in a browser that cannot read
    /// the real formula, and the brand color would be empty there.
    #[test]
    fn brand_condition_repeats_the_real_formula() {
        let brand = PRIMITIVE_CSS.split("\n@supports ").nth(2).unwrap();
        let (condition, rule) = brand.split_once(" {\n").unwrap();
        for step in [9, 10] {
            let needle = format!("--rface-palette-brand-{step}: ");
            let formula = rule.split_once(&needle).unwrap().1;
            let formula = formula.split_once(';').unwrap().0;
            let sample = formula.replace(&format!("var({PRIVATE_SOURCE})"), "red");
            assert!(
                condition.contains(&format!("(color: {sample})")),
                "the condition does not hold step {step}"
            );
        }
    }

    #[test]
    fn client_sets_the_brand_source() {
        let brand = PRIMITIVE_CSS.split("\n@supports ").nth(2).unwrap();
        assert!(!PRIMITIVE_CSS.contains(&format!("{BRAND_SOURCE}:")));
        assert!(brand.contains(&format!(":root,\n  .{SCOPE_CLASS} {{")));
        assert!(brand.contains(&format!("{PRIVATE_SOURCE}: var({BRAND_SOURCE}, oklch(")));
    }

    #[test]
    fn primitive_hex_matches_oklch() {
        for ramp in RAMPS {
            for step in 1..=12 {
                assert_hex_matches_oklch(&format!("--rface-palette-{ramp}-{step}"));
            }
        }
        assert_hex_matches_oklch("--rface-palette-white");
        assert_hex_matches_oklch("--rface-palette-black");
    }

    #[test]
    fn primitive_values_meet_step_jobs() {
        for ramp in RAMPS {
            let step2 = hex_of(PRIMITIVE_CSS, &format!("--rface-palette-{ramp}-2"));
            let step9 = hex_of(PRIMITIVE_CSS, &format!("--rface-palette-{ramp}-9"));
            let step11 = hex_of(PRIMITIVE_CSS, &format!("--rface-palette-{ramp}-11"));
            let step12 = hex_of(PRIMITIVE_CSS, &format!("--rface-palette-{ramp}-12"));
            let (l9, c9) = oklch_lc(PRIMITIVE_CSS, &format!("--rface-palette-{ramp}-9"));
            let (l10, _) = oklch_lc(PRIMITIVE_CSS, &format!("--rface-palette-{ramp}-10"));

            for step in 1..=12 {
                let (_, chroma) =
                    oklch_lc(PRIMITIVE_CSS, &format!("--rface-palette-{ramp}-{step}"));
                assert!(
                    c9 + 0.001 >= chroma,
                    "{ramp} step 9 chroma {c9} is below step {step} chroma {chroma}"
                );
            }

            assert!(
                (l9 - l10).abs() >= 0.035,
                "{ramp} hover lightness delta is {}",
                (l9 - l10).abs()
            );

            assert!(
                wcag(&step11, &step2) >= 4.5,
                "{ramp} step 11 on step 2 is {}",
                wcag(&step11, &step2)
            );
            assert!(
                wcag(&step12, &step2) >= 4.5,
                "{ramp} step 12 on step 2 is {}",
                wcag(&step12, &step2)
            );
            assert!(
                apca(&step11, &step2).abs() >= 60.0,
                "{ramp} step 11 APCA is {}",
                apca(&step11, &step2)
            );
            assert!(
                apca(&step12, &step2).abs() >= 90.0,
                "{ramp} step 12 APCA is {}",
                apca(&step12, &step2)
            );

            let text = if BRIGHT_SOLIDS.contains(&ramp) {
                "#000000"
            } else {
                "#ffffff"
            };
            assert!(
                wcag(text, &step9) >= 4.5,
                "{ramp} step 9 text contrast is {}",
                wcag(text, &step9)
            );
        }
    }

    /// Chips and alerts of different tones sit side by side on step 3.
    #[test]
    fn quiet_fills_differ_to_the_eye() {
        let tones = ["gray", "brand", "red", "green", "cyan", "amber"];
        for (index, left) in tones.iter().enumerate() {
            for right in &tones[index + 1..] {
                let lab = |ramp: &str| {
                    let name = format!("--rface-palette-{ramp}-3");
                    let (lightness, chroma, hue) = oklch_of(PRIMITIVE_CSS, &name);
                    let hue = hue.to_radians();
                    [lightness, chroma * hue.cos(), chroma * hue.sin()]
                };
                let distance = lab(left)
                    .into_iter()
                    .zip(lab(right))
                    .map(|(a, b)| (a - b).powi(2))
                    .sum::<f64>()
                    .sqrt();
                assert!(distance >= 0.025, "{left} and {right} differ by {distance}");
            }
        }
    }

    /// A fill more vivid than the next step would look like a solid fill.
    #[test]
    fn quiet_fill_chroma_grows_with_the_step() {
        for ramp in RAMPS {
            for step in 2..=5 {
                let chroma =
                    |step| oklch_lc(PRIMITIVE_CSS, &format!("--rface-palette-{ramp}-{step}")).1;
                assert!(
                    chroma(step) < chroma(step + 1),
                    "{ramp} step {step} is not below the next step"
                );
            }
        }
    }

    #[test]
    fn tokens_css_is_built_from_css_sources() {
        assert!(TOKENS_CSS.starts_with("/* Generated from css/*.css. Do not edit. */"));
        assert!(TOKENS_CSS.contains(PRIMITIVE_CSS.trim()));
        let names = declared_names(TOKENS_CSS);
        for name in expected_names() {
            assert!(names.contains(&name), "TOKENS_CSS is missing {name}");
        }
        assert!(!std::path::Path::new("tokens.css").exists());
    }

    #[test]
    fn focus_ring_step_is_visible_on_backgrounds() {
        let ring = hex_of(PRIMITIVE_CSS, "--rface-palette-brand-9");
        for background in ["white", "gray-1", "gray-2", "gray-3", "brand-1", "brand-2"] {
            let hex = hex_of(PRIMITIVE_CSS, &format!("--rface-palette-{background}"));
            let contrast = wcag(&ring, &hex);
            assert!(contrast >= 3.0, "focus ring on {background} is {contrast}");
        }
    }

    #[test]
    fn brand_ramp_is_readable_for_any_source() {
        let backgrounds = ["white", "gray-1", "gray-2", "gray-3"]
            .map(|name| hex_of(PRIMITIVE_CSS, &format!("--rface-palette-{name}")));
        for hue in (0..360).step_by(5) {
            for chroma in (0..=40).step_by(2) {
                let source = (0.5, f64::from(chroma) / 100.0, f64::from(hue));
                let step = |step| oklch_to_hex(brand_oklch(step, source));
                let check = |label: &str, contrast: f64, least: f64| {
                    assert!(contrast >= least, "{label} is {contrast} for {source:?}");
                };
                check("white on step 9", wcag("#ffffff", &step(9)), 4.5);
                check("white on step 10", wcag("#ffffff", &step(10)), 4.5);
                check("step 11 on step 2", wcag(&step(11), &step(2)), 4.5);
                check("step 12 on step 2", wcag(&step(12), &step(2)), 4.5);
                check("ring on brand-2", wcag(&step(9), &step(2)), 3.0);
                for background in &backgrounds {
                    check("ring on background", wcag(&step(9), background), 3.0);
                }
            }
        }
    }

    fn expected_names() -> Vec<String> {
        let mut names = Vec::new();
        for ramp in RAMPS {
            for step in 1..=12 {
                names.push(format!("--rface-palette-{ramp}-{step}"));
            }
        }
        names.push("--rface-palette-white".into());
        names.push("--rface-palette-black".into());
        for scale in ["black", "white", "gray"] {
            for step in 1..=8 {
                names.push(format!("--rface-alpha-{scale}-{step}"));
            }
        }
        names
    }

    fn declared_names(css: &str) -> Vec<String> {
        let mut names = Vec::new();
        for line in css.lines() {
            let line = line.trim();
            let Some(rest) = line.strip_prefix("--rface-") else {
                continue;
            };
            let Some((name, _)) = rest.split_once(':') else {
                continue;
            };
            let full = format!("--rface-{name}");
            if !names.contains(&full) {
                names.push(full);
            }
        }
        names
    }

    /// Brand step for a source color, read from the formula in the CSS.
    fn brand_oklch(step: u8, source: (f64, f64, f64)) -> (f64, f64, f64) {
        let name = format!("--rface-palette-brand-{step}");
        let needle = format!("{name}: oklch(from var({PRIVATE_SOURCE}) ");
        let start = PRIMITIVE_CSS
            .find(&needle)
            .unwrap_or_else(|| panic!("{name} does not read the source"))
            + needle.len();
        let body = PRIMITIVE_CSS[start..].lines().next().unwrap();
        let chroma = source.1.min(0.18);
        let hue = source.2;

        let (lightness, rest) = if let Some(body) = body.strip_prefix("calc(") {
            let (base, rest) = body.split_once(BRAND_SHIFT).expect("brand shift");
            let bend = ((hue - 90.0) * (255.0 - hue)).max(0.0);
            (base.parse::<f64>().unwrap() - chroma * 0.00005 * bend, rest)
        } else {
            let (base, rest) = body.split_once(' ').unwrap();
            (base.parse().unwrap(), rest)
        };
        let ratio = match rest.trim() {
            "min(c, 0.18) h);" => 1.0,
            scaled => scaled
                .strip_prefix("calc(min(c, 0.18) * ")
                .and_then(|scaled| scaled.strip_suffix(") h);"))
                .unwrap_or_else(|| panic!("{name} chroma: {scaled}"))
                .parse()
                .unwrap(),
        };
        (lightness, chroma * ratio, hue)
    }

    /// Step number of a brand ramp name.
    fn brand_step(name: &str) -> Option<u8> {
        name.strip_prefix("--rface-palette-brand-")?.parse().ok()
    }

    fn oklch_to_hex((lightness, chroma, hue): (f64, f64, f64)) -> String {
        let [r, g, b] = oklch_to_srgb_u8(lightness, chroma, hue);
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    fn hex_of(css: &str, name: &str) -> String {
        let needle = format!("{name}: #");
        let start = css.find(&needle).unwrap_or_else(|| panic!("{name} hex")) + name.len() + 2;
        css[start..start + 7].to_string()
    }

    fn oklch_lc(css: &str, name: &str) -> (f64, f64) {
        let (lightness, chroma, _) = oklch_of(css, name);
        (lightness, chroma)
    }

    fn oklch_of(css: &str, name: &str) -> (f64, f64, f64) {
        if let Some(step) = brand_step(name) {
            let default = format!("{PRIVATE_SOURCE}: var({BRAND_SOURCE}, oklch(");
            return brand_oklch(step, oklch_after(css, &default));
        }
        oklch_after(css, &format!("{name}: oklch("))
    }

    fn oklch_after(css: &str, needle: &str) -> (f64, f64, f64) {
        let start = css.find(needle).unwrap_or_else(|| panic!("no {needle}")) + needle.len();
        let end = css[start..].find(')').unwrap() + start;
        let mut parts = css[start..end].split_whitespace();
        let lightness = parts.next().unwrap().parse().unwrap();
        let chroma = parts.next().unwrap().parse().unwrap();
        let hue = parts.next().unwrap().parse().unwrap();
        (lightness, chroma, hue)
    }

    fn assert_hex_matches_oklch(name: &str) {
        let hex = hex_of(PRIMITIVE_CSS, name);
        let (lightness, chroma, hue) = oklch_of(PRIMITIVE_CSS, name);
        let from_oklch = oklch_to_srgb_u8(lightness, chroma, hue);
        let from_hex = hex_u8(&hex);
        for (channel, (left, right)) in ["r", "g", "b"]
            .into_iter()
            .zip(from_hex.into_iter().zip(from_oklch))
        {
            let delta = left.abs_diff(right);
            assert!(
                delta <= 2,
                "{name} {channel}: hex {hex} is {from_hex:?}, oklch converts to {from_oklch:?}"
            );
        }
    }

    fn hex_u8(hex: &str) -> [u8; 3] {
        [
            u8::from_str_radix(&hex[1..3], 16).unwrap(),
            u8::from_str_radix(&hex[3..5], 16).unwrap(),
            u8::from_str_radix(&hex[5..7], 16).unwrap(),
        ]
    }

    fn oklch_to_srgb_u8(lightness: f64, chroma: f64, hue: f64) -> [u8; 3] {
        let hue = hue.to_radians();
        let a = chroma * hue.cos();
        let b = chroma * hue.sin();
        let l_ = lightness + 0.3963377774 * a + 0.2158037573 * b;
        let m_ = lightness - 0.1055613458 * a - 0.0638541728 * b;
        let s_ = lightness - 0.0894841775 * a - 1.2914855480 * b;
        let l = l_ * l_ * l_;
        let m = m_ * m_ * m_;
        let s = s_ * s_ * s_;
        let linear = [
            4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
            -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
            -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
        ];
        linear.map(|channel| {
            let encoded = if channel <= 0.0031308 {
                12.92 * channel
            } else {
                1.055 * channel.powf(1.0 / 2.4) - 0.055
            };
            (encoded.clamp(0.0, 1.0) * 255.0).round() as u8
        })
    }

    fn rgb(hex: &str) -> [f64; 3] {
        [
            u8::from_str_radix(&hex[1..3], 16).unwrap() as f64 / 255.0,
            u8::from_str_radix(&hex[3..5], 16).unwrap() as f64 / 255.0,
            u8::from_str_radix(&hex[5..7], 16).unwrap() as f64 / 255.0,
        ]
    }

    fn wcag(a: &str, b: &str) -> f64 {
        let lum = |hex: &str| {
            let [r, g, b] = rgb(hex).map(|c| {
                if c <= 0.04045 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let (l1, l2) = (lum(a), lum(b));
        let (lighter, darker) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
        (lighter + 0.05) / (darker + 0.05)
    }

    fn apca(text: &str, bg: &str) -> f64 {
        let y = |hex: &str| {
            let [r, g, b] = rgb(hex).map(|c| c.powf(2.4));
            0.2126729 * r + 0.7151522 * g + 0.0721750 * b
        };
        let mut y_txt = y(text);
        let mut y_bg = y(bg);
        let clamp = |v: f64| {
            if v < 0.022 {
                v + (0.022 - v).powf(1.414)
            } else {
                v
            }
        };
        y_txt = clamp(y_txt);
        y_bg = clamp(y_bg);
        if (y_bg - y_txt).abs() < 0.0005 {
            return 0.0;
        }
        let sapc = if y_bg > y_txt {
            (y_bg.powf(0.56) - y_txt.powf(0.57)) * 1.14
        } else {
            (y_bg.powf(0.65) - y_txt.powf(0.62)) * 1.14
        };
        let out = if y_bg > y_txt {
            if sapc < 0.1 { 0.0 } else { sapc - 0.027 }
        } else if sapc > -0.1 {
            0.0
        } else {
            sapc + 0.027
        };
        out * 100.0
    }
}
