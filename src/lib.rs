//! A Pomodoro timer widget for Grimoire. The widget ABI is in Grimoire's docs/WIDGETS.md.

#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod timer;

#[cfg(target_arch = "wasm32")]
mod widget;
