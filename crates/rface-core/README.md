# rface-core

Headless core of rface: widget state, keyboard, focus, and ARIA.

This crate does not depend on Leptos, Dioxus, Yew, HTML rendering, the DOM, CSS, or tokens. A consumer that needs a live widget takes the adapter of its stack. A test or a tool can later drive this crate without a window.

A Leptos consumer takes `rface-leptos`. A Dioxus consumer takes `rface-dioxus`. A Yew consumer takes `rface-yew`. Install and examples: the repository README.

License: MIT OR Apache-2.0.
