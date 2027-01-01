# rface-tokens

CSS variables for the rface look. Adapters read `var(--rface-…)`. They do not hardcode colors.

Edit [`css/`](css/) only. Build concatenates those files into `TOKENS_CSS`. The compiled crate holds that string. Adapters read it from the crate.

The crate ships primitive color, semantic color, and the light and dark theme switch.

## Contract

An adapter (`rface-leptos`, `rface-dioxus`, `rface-yew`, `rface-web`, and `rface-htmx`) reads token variables. Primitive palette names are raw color. Widget CSS does not read them. Semantic roles are in `css/semantic-color.css`.

Names use the `--rface-` prefix.

## Theme

The page follows the system theme. Class `rface-theme-light` (`rface_tokens::THEME_LIGHT_CLASS`) or `rface-theme-dark` (`rface_tokens::THEME_DARK_CLASS`) on the root or on a block forces that theme for the block. The class only sets `color-scheme`. Color values stay in the other files.

The switch sits inside `@supports` with `light-dark()` of two `oklch()` colors. A browser that cannot read that stays light as a whole.

```html
<html class="rface-theme-dark">
```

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

Set one color on `:root`. The whole brand ramp follows it. Your rule may stand before or after the token CSS:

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

A mistyped color does not break the page: the browser takes the color of the parent, or the default blue. Transparency of the source is ignored.

Step 9 is your color, unchanged. Four names go with it:

| Name | Job |
| --- | --- |
| `--rface-palette-brand-contrast` | text on the brand color: black or white, whichever reads better |
| `--rface-palette-brand-10` | brand color under the pointer |
| `--rface-palette-brand-pressed` | brand color while pressed |
| `--rface-palette-brand-line` | border, icon, and focus ring: the brand hue, dark enough to see on a light page |

The text has a contrast of at least 4.5:1 on steps 9, 10, and "pressed" for any source color. The other steps take hue and chroma from the source and keep the lightness of rface.

A custom source needs relative color syntax: Chrome 125, Firefox 128, Safari 18, or later. An older browser shows the default blue ramp.

Other ramps have a fixed text color: white on step 9, and black on step 9 of amber and yellow.

The focus ring takes `--rface-palette-brand-line`. It has the 3:1 contrast with a light background that a focus ring needs.

## Semantic color

Semantic names say what a color is for. Widgets, adapters, and agents read these names, not the palette. Each name points at a primitive step.

### Names to learn first

These 25 names are enough for most screens.

| Name | Job |
| --- | --- |
| `--rface-color-surface` | page background |
| `--rface-color-surface-secondary` | second level, quiet area on the page: well, header |
| `--rface-color-surface-raised` | card above the page |
| `--rface-color-surface-overlay` | floating panel: menu, popover, dialog |
| `--rface-color-surface-hover` | row or item under the pointer |
| `--rface-color-surface-selected` | selected row or item |
| `--rface-color-surface-selected-contrast` | text on the selected row or item |
| `--rface-color-text` | primary text |
| `--rface-color-text-muted` | secondary text, help under a field |
| `--rface-color-text-link` | link |
| `--rface-color-text-danger` | error text on a regular surface |
| `--rface-color-border` | default outline: card, panel |
| `--rface-color-neutral` | neutral solid fill: button, badge |
| `--rface-color-brand` | brand solid fill: button, badge |
| `--rface-color-danger` | danger solid fill: button, badge |
| `--rface-color-success` | success solid fill: button, badge |
| `--rface-color-info` | info solid fill: button, badge |
| `--rface-color-warning` | warning solid fill: button, badge |
| `--rface-color-neutral-contrast` | neutral text on the solid fill |
| `--rface-color-brand-contrast` | brand text on the solid fill |
| `--rface-color-danger-contrast` | danger text on the solid fill |
| `--rface-color-success-contrast` | success text on the solid fill |
| `--rface-color-info-contrast` | info text on the solid fill |
| `--rface-color-warning-contrast` | warning text on the solid fill |
| `--rface-focus-ring-color` | focus ring around any widget |

### Tones

Six tones share the same nine names: `neutral`, `brand`, `danger`, `success`, `info`, `warning`.

| Name | Job |
| --- | --- |
| `--rface-color-{tone}` | solid fill: button, badge |
| `--rface-color-{tone}-contrast` | text on the solid fill |
| `--rface-color-{tone}-hover` | solid fill under the pointer |
| `--rface-color-{tone}-pressed` | solid fill while pressed |
| `--rface-color-{tone}-muted` | quiet fill: chip, alert, field with an error or a warning |
| `--rface-color-{tone}-muted-contrast` | text on the quiet fill |
| `--rface-color-{tone}-muted-hover` | quiet fill under the pointer |
| `--rface-color-{tone}-muted-pressed` | quiet fill while pressed |
| `--rface-color-{tone}-border` | colored outline: outline button, alert, field with an error |

Brand follows the client color. `--rface-color-brand` is the exact color, `--rface-color-brand-contrast` its text, and `--rface-color-brand-border` the darker line for outlines, icons, and thin marks such as a progress fill. A light client color is hard to see as a thin mark on a white page, so thin marks take the line.

Warning is light: it takes black text, and its border and icon are dark amber.

### Surfaces

| Name | Job |
| --- | --- |
| `--rface-color-surface` | page background |
| `--rface-color-surface-secondary` | second level, quiet area on the page: well, header |
| `--rface-color-surface-tertiary` | third level, nested in a secondary area |
| `--rface-color-surface-quaternary` | fourth level, nested in a tertiary area |
| `--rface-color-surface-canvas` | frame behind the app: studio, editor |
| `--rface-color-surface-raised` | card above the page |
| `--rface-color-surface-overlay` | floating panel: menu, popover, dialog |
| `--rface-color-surface-translucent` | floating panel that shows the page through |
| `--rface-color-surface-inverse` | inverse panel: tooltip |
| `--rface-color-surface-inverse-contrast` | text on the inverse panel |
| `--rface-color-surface-inverse-link` | link or action on the inverse panel: Undo in a toast |
| `--rface-color-surface-hover` | row or item under the pointer |
| `--rface-color-surface-pressed` | row or item while pressed |
| `--rface-color-surface-focus` | item that holds keyboard focus |
| `--rface-color-surface-focus-contrast` | text on the focused item |
| `--rface-color-surface-disabled-focus` | disabled item that holds keyboard focus |
| `--rface-color-surface-selected` | selected row or item |
| `--rface-color-surface-selected-contrast` | text on the selected row or item |
| `--rface-color-surface-selected-hover` | selected row or item under the pointer |
| `--rface-color-surface-selected-focus` | selected item that holds keyboard focus |
| `--rface-color-surface-selected-inactive` | selected row or item while focus is in another pane |
| `--rface-color-surface-drop` | place that accepts the dragged card, row, or file |

### Text

| Name | Job |
| --- | --- |
| `--rface-color-text` | primary text |
| `--rface-color-text-muted` | secondary text, help under a field |
| `--rface-color-text-subtle` | third text step: meta, timestamp |
| `--rface-color-text-placeholder` | placeholder in an empty field |
| `--rface-color-text-disabled` | disabled text and icon |
| `--rface-color-text-link` | link |
| `--rface-color-text-link-hover` | link under the pointer |
| `--rface-color-text-link-visited` | visited link |
| `--rface-color-text-brand` | brand text that is not a link: active tab |
| `--rface-color-text-danger` | error text on a regular surface |
| `--rface-color-text-success` | success text on a regular surface |
| `--rface-color-text-warning` | warning text on a regular surface |
| `--rface-color-text-info` | info text on a regular surface |

### Icons

| Name | Job |
| --- | --- |
| `--rface-color-icon` | primary icon |
| `--rface-color-icon-muted` | secondary icon |
| `--rface-color-icon-brand` | brand icon on a regular surface |
| `--rface-color-icon-danger` | danger icon on a regular surface |
| `--rface-color-icon-success` | success icon on a regular surface |
| `--rface-color-icon-warning` | warning icon on a regular surface |
| `--rface-color-icon-info` | info icon on a regular surface |

### Borders and separators

| Name | Job |
| --- | --- |
| `--rface-color-border` | default outline: card, panel |
| `--rface-color-border-strong` | strong outline: splitter |
| `--rface-color-border-muted` | quiet outline, nested card |
| `--rface-color-border-hover` | outline of an interactive card under the pointer |
| `--rface-color-border-selected` | outline of a selected card or item |
| `--rface-color-separator` | divider line |
| `--rface-color-separator-muted` | divider inside a divided block |

### Selection, search, and loading

| Name | Job |
| --- | --- |
| `--rface-color-selection` | text selected by the user |
| `--rface-color-selection-contrast` | text on the selection |
| `--rface-color-highlight` | search or find hit |
| `--rface-color-highlight-contrast` | text on the search hit |
| `--rface-color-highlight-current` | the search hit the user is on |
| `--rface-color-skeleton` | loading placeholder |
| `--rface-color-skeleton-shimmer` | moving light on the placeholder |

### Overlay, fill, and static colors

| Name | Job |
| --- | --- |
| `--rface-color-overlay` | scrim behind a dialog or drawer |
| `--rface-color-overlay-strong` | scrim behind a lightbox or a second dialog |
| `--rface-color-overlay-inline` | dim over one region of the page |
| `--rface-color-fill` | translucent inset: tabs track |
| `--rface-color-fill-hover` | translucent inset under the pointer |
| `--rface-color-track` | empty part of a slider, progress, or switched-off switch |
| `--rface-color-static-light` | light color that ignores the theme: button over a photo, QR background |
| `--rface-color-static-dark` | dark color that ignores the theme: text over a light photo, QR module |

### Controls

| Name | Job |
| --- | --- |
| `--rface-control-color-bg` | fill |
| `--rface-control-color-bg-hover` | fill under the pointer |
| `--rface-control-color-bg-pressed` | fill while pressed |
| `--rface-control-color-bg-disabled` | fill of a disabled control or field |
| `--rface-control-color-fg` | text |
| `--rface-control-color-border` | border |
| `--rface-control-color-border-hover` | border under the pointer |
| `--rface-control-color-border-disabled` | border of a disabled control or field |

### Fields

| Name | Job |
| --- | --- |
| `--rface-field-color-bg` | fill |
| `--rface-field-color-bg-hover` | fill under the pointer |
| `--rface-field-color-bg-focus` | fill while the user types |
| `--rface-field-color-border` | border |
| `--rface-field-color-border-hover` | border under the pointer |

### Focus

| Name | Job |
| --- | --- |
| `--rface-focus-ring-color` | focus ring around any widget |
| `--rface-focus-ring-color-inset` | second ring inside a filled control |
| `--rface-focus-ring-color-inverse` | focus ring on the inverse panel |

### Scrollbar

| Name | Job |
| --- | --- |
| `--rface-scrollbar-thumb` | scrollbar thumb |
| `--rface-scrollbar-thumb-focus` | scrollbar thumb under the pointer or while dragged |
| `--rface-scrollbar-track` | scrollbar track |

### Sidebar

| Name | Job |
| --- | --- |
| `--rface-sidebar-color-bg` | sidebar fill |
| `--rface-sidebar-color-fg` | sidebar text |
| `--rface-sidebar-color-border` | sidebar edge |
| `--rface-sidebar-color-bg-selected` | current sidebar item |
| `--rface-sidebar-color-fg-selected` | text on the current sidebar item |

### Text on a fill

A text keeps its contrast on every fill it is allowed on. `--rface-color-text-subtle` and `--rface-color-text-placeholder` sit on a surface up to the third level and on a hovered row. On a pressed row, on the fourth level, and on a hovered inset, use `--rface-color-text-muted`. A status text and an icon do not sit on the fourth level; use `--rface-color-text` and `--rface-color-icon` there.

The crate tests check every pair: text at 4.5:1, icons, outlines, and the focus ring at 3:1, for the default brand and for client colors with every channel at 0, 51, 102, and so on up to 255. Disabled text, separators, layout borders, and control borders are not checked.

### A block with its own brand

A block with the class `rface-scope` recomputes the 26 names that read the brand ramp. Every other name keeps the value of the page, including a value the client set on the root.

## Primitive alpha

Eight steps, faint to dense:

- `--rface-alpha-black-1` … `--rface-alpha-black-8`
- `--rface-alpha-white-1` … `--rface-alpha-white-8`
- `--rface-alpha-gray-1` … `--rface-alpha-gray-8`

## Variables

174 primitive names, with the brand source that you set, and 142 semantic color names. Names with `--rface-private-` are internal: do not read or set them. Measure and component tokens are not in this file yet.

## Preview

Open [`examples/tokens-preview/index.html`](../../examples/tokens-preview/index.html) to inspect the ramps and alpha scales.

## License

MIT OR Apache-2.0.
