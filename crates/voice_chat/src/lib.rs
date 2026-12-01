#[allow(dead_code)]
pub mod config;
pub mod engine;
mod overlay;
#[cfg(not(target_arch = "wasm32"))]
mod sound;
#[cfg(not(target_arch = "wasm32"))]
mod world;
pub type Envoi = fn(&mut dyn mod_api::ClientHost, &str, Vec<u8>) -> bool;

pub static ENVOI: std::sync::OnceLock<Envoi> = std::sync::OnceLock::new();

include!("hooks.rs");

pub use engine::{Protocol, Settings, audio, buf, crypt, i18n, mix, net, opus, proto, ui};
