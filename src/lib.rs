//! Shows what classic Outlook, which draws mail with Word, does to an HTML email.

pub mod css;
pub mod dom;
pub mod fix;
#[cfg(not(target_arch = "wasm32"))]
pub mod http;
pub mod json;
pub mod mail;
pub mod mcp;
pub mod remote;
#[cfg(not(target_arch = "wasm32"))]
pub mod shot;
#[cfg(target_arch = "wasm32")]
mod web;
pub mod word;

pub use word::{Shown, show, show_at, show_with};
