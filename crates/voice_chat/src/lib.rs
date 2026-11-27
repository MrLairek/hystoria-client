#[allow(dead_code)]
pub mod config;
pub mod engine;
mod overlay;
#[cfg(not(target_arch = "wasm32"))]
mod sound;
#[cfg(not(target_arch = "wasm32"))]
mod world;
pub static ENVOI: std::sync::OnceLock<fn(&mut dyn mod_api::ClientHost, &str, Vec<u8>) -> bool> = std::sync::OnceLock::new();

include!("hooks.rs");

pub use engine::{Protocol, Settings, audio, buf, crypt, i18n, mix, net, opus, proto, ui};
