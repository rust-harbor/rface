//! Concatenate `css/*.css` into `OUT_DIR`. The crate embeds that file as `TOKENS_CSS`.

use std::env;
use std::fs;
use std::path::PathBuf;

const SOURCES: [&str; 6] = [
    "primitive.css",
    "semantic-color.css",
    "measure.css",
    "component.css",
    "theme.css",
    "high-contrast.css",
];

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let css_dir = manifest.join("css");
    println!("cargo:rerun-if-changed=css");

    for entry in fs::read_dir(&css_dir).expect("read css/") {
        let entry = entry.expect("css/ entry");
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.ends_with(".css") && !SOURCES.contains(&name.as_ref()) {
            panic!("css/{name} is not a token source");
        }
    }

    let mut concat = String::from("/* Generated from css/*.css. Do not edit. */\n");

    for name in SOURCES {
        let path = css_dir.join(name);
        println!("cargo:rerun-if-changed={}", path.display());
        if !path.exists() {
            if name == "primitive.css" {
                panic!("css/primitive.css is required");
            }
            continue;
        }
        let body = fs::read_to_string(&path).unwrap_or_else(|err| {
            panic!("read {}: {err}", path.display());
        });
        concat.push('\n');
        concat.push_str(body.trim_end());
        concat.push('\n');
    }

    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("tokens.css");
    fs::write(&out, concat).expect("write OUT_DIR/tokens.css");

    let semantic = css_dir.join("semantic-color.css");
    if semantic.exists() {
        let body = fs::read_to_string(&semantic).expect("read css/semantic-color.css");
        let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("semantic_colors.rs");
        fs::write(&out, agent_list(&body)).expect("write OUT_DIR/semantic_colors.rs");
    }
}

/// The list for agents, read from the comments of `semantic-color.css`. Core
/// names come first. A name without a comment, or a comment of another form,
/// stops the build.
fn agent_list(css: &str) -> String {
    let groups = fill_groups(css);
    let root = css
        .split_once(":root {\n")
        .and_then(|(_, body)| body.split_once("\n}"))
        .map(|(root, _)| root)
        .expect("semantic-color.css has a :root rule");
    let mut names = Vec::new();
    let mut rest = root;
    while !rest.trim().is_empty() {
        let (declaration, after) = rest.split_once(';').expect("semicolon");
        let after = after.trim_start();
        let name = declaration.trim().split_once(':').expect("name: value").0;
        let (comment, tail) = after
            .strip_prefix("/*")
            .and_then(|comment| comment.split_once("*/"))
            .unwrap_or_else(|| panic!("no comment after {name}"));
        let comment = comment.split_whitespace().collect::<Vec<_>>().join(" ");
        names.push((name.to_string(), parse_comment(name, &comment, &groups)));
        rest = tail;
    }
    names.sort_by_key(|(_, (_, _, core))| !core);

    let mut out = String::from(
        "/// Semantic colors, read from the comments of `css/semantic-color.css`.\n/// Core names come first.\npub const SEMANTIC_COLORS: &[SemanticColor] = &[\n",
    );
    for (name, (job, on, core)) in names {
        let on: Vec<String> = on.iter().map(|fill| format!("{fill:?}")).collect();
        out.push_str(&format!(
            "    SemanticColor {{ name: {name:?}, job: {job:?}, on: &[{}], core: {core} }},\n",
            on.join(", ")
        ));
    }
    out.push_str("];\n");
    out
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

/// The comment of a name: `job. on: fill, fill. core`. A word of the `on:`
/// list that names a group stands for the fills of the group.
fn parse_comment(
    name: &str,
    comment: &str,
    groups: &[(String, Vec<String>)],
) -> (String, Vec<String>, bool) {
    let mut rest = comment;
    let mut core = false;
    if let Some(before) = rest.strip_suffix(". core") {
        core = true;
        rest = before;
    }
    let (job, on) = match rest.split_once(". on: ") {
        Some((job, on)) => (job, on),
        None => (rest, ""),
    };
    assert!(
        !job.is_empty() && !job.contains(['.', ';']),
        "{name}: comment form"
    );
    let mut fills = Vec::new();
    for part in on.split(", ").filter(|part| !part.is_empty()) {
        assert!(
            part.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'/'),
            "{name}: fill `{part}`"
        );
        match groups.iter().find(|(group, _)| group == part) {
            Some((_, group)) => fills.extend(group.iter().cloned()),
            None => fills.push(part.to_string()),
        }
    }
    (job.to_string(), fills, core)
}
