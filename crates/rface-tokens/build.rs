//! Concatenate `css/*.css` into `OUT_DIR`. The crate embeds that file as `TOKENS_CSS`.

use std::env;
use std::fs;
use std::path::PathBuf;

const SOURCES: [&str; 7] = [
    "primitive.css",
    "semantic-color.css",
    "measure.css",
    "component.css",
    "theme-light.css",
    "theme-dark.css",
    "theme-high-contrast.css",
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
}
