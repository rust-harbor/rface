# rface-tokens

CSS variables for the rface look. Adapters read `var(--rface-…)`. They do not hardcode colors.

Edit [`css/`](css/) only. Build concatenates those files into `TOKENS_CSS`. The compiled crate holds that string. Adapters read it from the crate.

The crate currently ships primitive color only.

## Contract

An adapter (`rface-leptos`, `rface-dioxus`, `rface-yew`, `rface-web`, and `rface-htmx`) reads token variables. Primitive palette names are raw color. Widget CSS does not read them. Semantic roles come in a later token file.

Names use the `--rface-` prefix.

## Include

Rust adapters take the compiled string:

```rust
let css = rface_tokens::TOKENS_CSS;
```

Leptos, Dioxus, and Yew put that string in a `<style>` tag. HTML and HTMX write the same string to a `tokens.css` file next to the page, then link that file.

## Primitive ramps

Each hue has 12 steps. The same step number means the same job on every ramp.

| Step | Job |
| --- | --- |
| 1 | app background |
| 2 | subtle background |
| 3 | element background |
| 4 | hovered element background |
| 5 | pressed or selected element background |
| 6 | subtle border and separator |
| 7 | element border |
| 8 | hovered element border |
| 9 | solid fill |
| 10 | hovered solid fill |
| 11 | low-contrast text |
| 12 | high-contrast text |

Ramps: `gray`, `brand`, `red`, `green`, `amber`, `blue`, `cyan`, `purple`, `orange`, `pink`, `teal`, `yellow`.

Names: `--rface-palette-{ramp}-{step}`. Also `--rface-palette-white` and `--rface-palette-black`.

Values are authored in OKLCH. Each color also has an sRGB hex value for browsers that cannot read `oklch()`. The OKLCH values sit inside `@supports`, so an older browser keeps the hex.

## Brand color

Set one color on `:root`. All 12 brand steps follow it. Your rule may stand before or after the token CSS:

```css
:root {
  --rface-palette-brand-source: #7c3aed;
}
```

A block of the page can have its own brand. Give it the class `rface-scope` (`rface_tokens::SCOPE_CLASS`) and set the source on the same block:

```css
.acme {
  --rface-palette-brand-source: #d33;
}
```

```html
<section class="rface-scope acme">…</section>
```

Without the class the block keeps the brand of the page. A scope inside a scope keeps the brand of its parent until it sets its own.

To change any other name, put your rule after the token CSS.

The ramp takes hue and chroma from the source. Lightness belongs to rface, so text stays readable for any hue. The source color itself may not appear unchanged in the ramp: a light yellow gives a darker step 9.

A custom source needs relative color syntax: Chrome 125, Firefox 128, Safari 18, or later. An older browser shows the default blue ramp.

Most ramps take light text on step 9. Amber and yellow take dark text on step 9.

The focus ring takes `--rface-palette-brand-9`. Steps 7 and 8 are too faint for it: a focus ring needs 3:1 contrast with the background.

## Primitive alpha

Eight steps, faint to dense:

- `--rface-alpha-black-1` … `--rface-alpha-black-8`
- `--rface-alpha-white-1` … `--rface-alpha-white-8`
- `--rface-alpha-gray-1` … `--rface-alpha-gray-8`

## Variables

171 primitive names, with the brand source that you set. Names with `--rface-private-` are internal: do not read or set them. Semantic color, measure, and component tokens are not in this file yet.

## Preview

Open [`examples/tokens-preview/index.html`](../../examples/tokens-preview/index.html) to inspect the ramps and alpha scales.

## License

MIT OR Apache-2.0.
