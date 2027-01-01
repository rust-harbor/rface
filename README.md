# rface

Family of Rust crates for frontend UI and its collection backend.

The repository is open. Crates are not published on crates.io yet.

## Status

The kit is at its start. Ready today: primitive and semantic colors in `rface-tokens`, with a preview in `examples/tokens-preview`. `rface-core` is an empty crate so far.

Everything else on this page describes the planned kit: adapters, widgets, heavy views, data crates, and galleries are not written yet.

## Stack

- Leptos
- Dioxus
- Yew
- HTML (Maud, Askama, or hand-written markup; Axum, Actix, or static files)
- HTMX (the same HTML, with fragment swaps and no full page reload)

An application takes the adapter for its stack. Widget cores, tokens, host, and styles come with that adapter.

## Headless

`rface-core` holds widget state, keyboard, focus, and ARIA. It does not depend on Leptos, Dioxus, Yew, HTML rendering, or the DOM.

The adapter of a stack turns native signals and events into the core and writes the result back into that stack's view. HTML and HTMX use the same core through custom elements.

A consumer can drive the core without a window: tests and tools use the same state and ARIA contract as the live widgets.

An agent works with the same page as a person. It obtains the screen of the application, reads the widget tree through ARIA, and acts on those widgets: press, type, choose, open and close a dialog. The person can see the same focus, values, and ARIA that the agent changes. Direct application APIs stay with the application. The kit gives the agent the page.

## Agent

The kit supports these page cases:

- Same actions as a person: the agent uses the same buttons, fields, and dialogs.
- Test the human path: the agent repeats the actions a person would take and reads the resulting widget tree.
- Watch the agent: a person sees each step on the live page.
- Work together: the person tells the agent what to do; the agent acts on the open page.
- Person confirms: the agent fills the screen, the person reviews and saves.
- Take over the session: the person starts, the agent continues from the same screen and values.
- Read and advise: the agent reads the page and explains it, without acting.
- Replay a path: a person walks a flow once; the agent repeats the same widgets.
- Person's agent or the site's agent: an outside agent uses the page ARIA; a site agent uses the same page contract.
- Run without a window: the same human path runs headless, including in CI.

When a heavy step goes through an application API, the agent still reads the page through this kit.

## How to use

Take the outer crate of the task. Cores, tokens, host, styles, and `*-core` crates come with that crate.

1. Choose the stack: Leptos, Dioxus, Yew, HTML, or HTMX.
2. Take the matching widget adapter:
   - Leptos: `rface-leptos`
   - Dioxus: `rface-dioxus`
   - Yew: `rface-yew`
   - HTML without HTMX: `rface-web`
   - HTML with HTMX: `rface-htmx`
3. Add a heavy view or control only when the screen needs it. Keep the widget adapter of the same stack.
   - Grid: `rface-grid-leptos`, `rface-grid-dioxus`, `rface-grid-yew`, or `rface-grid-web`
   - Collection calendar: `rface-calendar-leptos`, `rface-calendar-dioxus`, `rface-calendar-yew`, or `rface-calendar-web`
   - The same pattern holds for gantt, kanban, card, editor, and charts: `rface-gantt-leptos`, `rface-kanban-web`, and the matching crate in Composition
4. Keep collection access off the Postgres crate on the frontend.
   - Local SQLite in the browser: `rface-data-server` and `rface-data-sqlite`
   - Application server: `rface-data-server` and `rface-data-sqlx`. Later, `rface-data-axum` adds HTTP handlers

HTML and HTMX are two different consumers. A plain HTML page takes `rface-web`. A page that swaps fragments with HTMX takes `rface-htmx`. HTML and HTMX share the `*-web` crates for heavy views.

The widget catalog has a simple `Table` and a form `Calendar` for picking a date. A large collection grid is `rface-grid-*`. A collection calendar is `rface-calendar-*`. A grid can stand without the collection calendar.

Headless use is separate: take `rface-core` when a test or a tool needs widget rules without a UI framework. An agent uses the live page widgets and their ARIA, so a person can see the same interface.

Take `rface-icons` alone when the page needs only icons. Take `rface-data-model` alone when the consumer needs schema and rows without a UI.

## Composition

Library crates live under `crates/`. Galleries live under `examples/`.

| Crate | Role |
| --- | --- |
| `rface-tokens` | CSS variables, themes, density |
| `rface-icons` | icons on tokens |
| `rface-styles` | component CSS |
| `rface-core` | headless widget state, keyboard, focus, ARIA |
| `rface-host` | focus, trap, outside click, clipboard |
| `rface-leptos` | Leptos adapter |
| `rface-dioxus` | Dioxus adapter |
| `rface-yew` | Yew adapter |
| `rface-web` | HTML page without HTMX: renderer and custom elements |
| `rface-htmx` | HTML page with HTMX: server HTML, widgets restart after a fragment swap |
| `rface-data-model` | collection schema, rows, query, screen |
| `rface-data-server` | query and mutation against a source |
| `rface-data-sqlite` | local SQLite |
| `rface-data-sqlx` | Postgres on the application server |
| `rface-data-axum` | HTTP handlers for the collection backend |
| `rface-grid-core` | grid: cells, selection, keyboard, virtualization |
| `rface-grid-leptos` | grid in Leptos |
| `rface-grid-dioxus` | grid in Dioxus |
| `rface-grid-yew` | grid in Yew |
| `rface-grid-web` | grid on HTML and HTMX pages |
| `rface-grid-formula` | cell formulas |
| `rface-gantt-core` | gantt scale, bars, drag, links |
| `rface-gantt-leptos` | gantt in Leptos |
| `rface-gantt-dioxus` | gantt in Dioxus |
| `rface-gantt-yew` | gantt in Yew |
| `rface-gantt-web` | gantt on HTML and HTMX pages |
| `rface-kanban-core` | kanban columns and card moves |
| `rface-kanban-leptos` | kanban in Leptos |
| `rface-kanban-dioxus` | kanban in Dioxus |
| `rface-kanban-yew` | kanban in Yew |
| `rface-kanban-web` | kanban on HTML and HTMX pages |
| `rface-card-core` | form of one record |
| `rface-card-leptos` | card in Leptos |
| `rface-card-dioxus` | card in Dioxus |
| `rface-card-yew` | card in Yew |
| `rface-card-web` | card on HTML and HTMX pages |
| `rface-calendar-core` | collection on a day grid |
| `rface-calendar-leptos` | collection calendar in Leptos |
| `rface-calendar-dioxus` | collection calendar in Dioxus |
| `rface-calendar-yew` | collection calendar in Yew |
| `rface-calendar-web` | collection calendar on HTML and HTMX pages |
| `rface-editor-core` | rich text: document, commands, selection |
| `rface-editor-leptos` | editor in Leptos |
| `rface-editor-dioxus` | editor in Dioxus |
| `rface-editor-yew` | editor in Yew |
| `rface-editor-web` | editor on HTML and HTMX pages |
| `rface-chart-core` | line, bar, pie: data and scale |
| `rface-chart-leptos` | charts in Leptos |
| `rface-chart-dioxus` | charts in Dioxus |
| `rface-chart-yew` | charts in Yew |
| `rface-chart-web` | charts on HTML and HTMX pages |

HTML and HTMX share the `*-web` crates. A separate `*-htmx` crate is only `rface-htmx` for widget pages.

## Examples

Galleries live in this repository under `examples/`. Rust galleries are workspace members, not library crates, and they are not published to crates.io.

| Example | Shows |
| --- | --- |
| `examples/tokens-preview` | token colors, a static page |
| `examples/leptos-gallery` | widgets in Leptos |
| `examples/dioxus-gallery` | widgets in Dioxus |
| `examples/yew-gallery` | widgets in Yew |
| `examples/html-gallery` | widgets on an HTML page without HTMX |
| `examples/htmx-gallery` | widgets on an HTML page with HTMX |
| `examples/collection-studio` | collection schema, grid, and related tables |

## License

MIT OR Apache-2.0. See [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).

## Contributing

Issues and review are welcome. The public API is not stable yet.

Read [`CONTRIBUTING.md`](CONTRIBUTING.md) before you open a pull request. Run the checks listed there before you commit.
