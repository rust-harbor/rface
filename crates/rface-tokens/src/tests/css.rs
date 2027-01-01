//! A strict reader of `primitive.css`.

use super::*;

/// One rule of the file. A name declared twice, or a line that is not
/// `name: value;`, does not pass the reader.
pub(super) struct Rule {
    pub(super) condition: String,
    pub(super) selector: String,
    pub(super) declarations: Vec<(String, String)>,
}

impl Rule {
    pub(super) fn names(&self) -> Vec<String> {
        sorted(
            self.declarations
                .iter()
                .map(|(name, _)| name.clone())
                .collect(),
        )
    }

    pub(super) fn value(&self, name: &str) -> &str {
        self.declarations
            .iter()
            .find(|(declared, _)| declared == name)
            .map(|(_, value)| value.as_str())
            .unwrap_or_else(|| panic!("{name} is not in {}", self.selector))
    }
}

pub(super) struct Sheet {
    pub(super) fallback: Rule,
    pub(super) modern: Rule,
    pub(super) property: Rule,
    pub(super) brand: Rule,
}

impl Sheet {
    pub(super) fn read() -> Self {
        let mut css = String::new();
        let mut rest = PRIMITIVE_CSS;
        while let Some((before, comment)) = rest.split_once("/*") {
            css.push_str(before);
            rest = comment.split_once("*/").expect("end of comment").1;
        }
        css.push_str(rest);

        let mut rules = Vec::new();
        read_rules(&css, "", &mut rules);
        let count = rules.len();
        let Ok([fallback, modern, property, brand]) = <[Rule; 4]>::try_from(rules) else {
            panic!("expected 4 rules, found {count}");
        };
        Self {
            fallback,
            modern,
            property,
            brand,
        }
    }

    pub(super) fn hex(&self, name: &str) -> [u8; 3] {
        hex(self.fallback.value(name))
    }

    pub(super) fn oklch(&self, name: &str) -> [f64; 3] {
        match name.strip_prefix("--rface-palette-brand-") {
            Some("9") => self.default_source(),
            Some(step) => self.brand_step(step.parse().unwrap(), self.default_source()),
            None => oklch(self.modern.value(name)),
        }
    }

    pub(super) fn default_source(&self) -> [f64; 3] {
        oklch(self.property.value("initial-value"))
    }

    /// Formula of a brand name with the private parts put in, as the browser
    /// does it.
    pub(super) fn brand_formula(&self, name: &str) -> String {
        let mut formula = self
            .brand
            .value(&format!("{PALETTE}brand-{name}"))
            .replace(&format!("var({PRIVATE_SOURCE})"), "SRC");
        while formula.contains("var(") {
            for part in PRIVATE_PARTS {
                let name = format!("{PRIVATE_BRAND}{part}");
                formula = formula.replace(&format!("var({name})"), self.brand.value(&name));
            }
        }
        formula
    }

    /// Brand step with a fixed lightness, computed by the formula in the CSS.
    pub(super) fn brand_step(&self, step: u8, [_, chroma, hue]: [f64; 3]) -> [f64; 3] {
        let formula = self.brand_formula(&step.to_string());
        let (lightness, ratio) = formula
            .strip_prefix("oklch(from SRC ")
            // A half-transparent source must not make the ramp transparent.
            .and_then(|body| body.strip_suffix(") h / 1)"))
            .and_then(|body| body.split_once(" calc(min(c, 0.18) * "))
            .unwrap_or_else(|| panic!("brand step {step}: {formula}"));
        [number(lightness), chroma.min(0.18) * number(ratio), hue]
    }
}

pub(super) fn read_rules(mut css: &str, condition: &str, rules: &mut Vec<Rule>) {
    while !css.trim().is_empty() {
        let (prelude, rest) = css.split_once('{').expect("rule body");
        let mut depth = 1;
        let end = rest
            .find(|c| {
                depth += match c {
                    '{' => 1,
                    '}' => -1,
                    _ => 0,
                };
                depth == 0
            })
            .expect("end of rule");
        let prelude = prelude.split_whitespace().collect::<Vec<_>>().join(" ");
        let body = &rest[..end];
        css = &rest[end + 1..];

        if let Some(condition) = prelude.strip_prefix("@supports ") {
            read_rules(body, condition, rules);
            continue;
        }
        let body = body.trim();
        let body = body.strip_suffix(';').unwrap_or_else(|| {
            panic!("no semicolon at the end of {prelude}");
        });
        let mut declarations: Vec<(String, String)> = Vec::new();
        for line in body.split(';') {
            let (name, value) = line.trim().split_once(": ").expect("name: value");
            assert!(!value.contains(':'), "no semicolon after {name}");
            assert!(
                declarations.iter().all(|(declared, _)| declared != name),
                "{name} is declared twice in {prelude}"
            );
            declarations.push((name.into(), value.into()));
        }
        rules.push(Rule {
            condition: condition.into(),
            selector: prelude,
            declarations,
        });
    }
}

pub(super) fn number(text: &str) -> f64 {
    text.parse()
        .unwrap_or_else(|_| panic!("{text} is not a number"))
}

pub(super) fn numbers<const N: usize>(text: &str) -> [f64; N] {
    let parts: Vec<f64> = text.split(' ').map(number).collect();
    parts
        .try_into()
        .unwrap_or_else(|_| panic!("expected {N} numbers: {text}"))
}

pub(super) fn hex(value: &str) -> [u8; 3] {
    let digits = value
        .strip_prefix('#')
        .filter(|digits| digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()))
        .unwrap_or_else(|| panic!("{value} is not a hex color"));
    [0, 2, 4].map(|at| u8::from_str_radix(&digits[at..at + 2], 16).unwrap())
}

pub(super) fn oklch(value: &str) -> [f64; 3] {
    let body = value
        .strip_prefix("oklch(")
        .and_then(|body| body.strip_suffix(')'))
        .unwrap_or_else(|| panic!("{value} is not an oklch color"));
    numbers(body)
}

pub(super) fn alpha(value: &str) -> ([u8; 3], f64) {
    let (channels, opacity) = value
        .strip_prefix("rgb(")
        .and_then(|body| body.strip_suffix(')'))
        .and_then(|body| body.split_once(" / "))
        .unwrap_or_else(|| panic!("{value} is not an alpha color"));
    let channels = numbers::<3>(channels).map(|channel| channel as u8);
    (channels, number(opacity))
}
