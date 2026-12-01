use crate::engine as vc;
use mod_api::Host;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex};

const FILE: &str = "voice_chat-client.toml";

static VALUES: LazyLock<Mutex<HashMap<String, String>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

static LOADED: AtomicBool = AtomicBool::new(false);

fn path(host: &dyn Host) -> PathBuf {
    host.instance_dir().join("config").join(FILE)
}

/// Load the client settings file once, writing the defaults when it is missing.
pub fn ensure_loaded(host: &dyn Host) {
    if LOADED.swap(true, Ordering::Relaxed) {
        return;
    }
    let file = path(host);
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(_) => {
            let text = vc::Settings::default_config();
            if let Some(dir) = file.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(&file, &text);
            text
        }
    };
    load(&text);
}

pub fn get(key: &str) -> Option<String> {
    VALUES.lock().unwrap().get(key).cloned()
}

fn parse(text: &str) -> HashMap<String, String> {
    text.lines()
        .filter_map(|line| {
            let (key, value) = line.split_once('=')?;
            let key = key.trim();
            let value = value.trim();
            let value = value
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .map_or_else(
                    || value.to_owned(),
                    |v| v.replace("\\\"", "\"").replace("\\\\", "\\"),
                );
            Some((key.to_owned(), value))
        })
        .collect()
}

pub fn load(text: &str) {
    *VALUES.lock().unwrap() = parse(text);
    vc::load(&get);
}

pub fn save(host: &dyn Host) {
    let changed = vc::take_store();
    if changed.is_empty() {
        return;
    }
    let text = {
        let mut values = VALUES.lock().unwrap();
        for (key, value) in changed {
            values.insert(key, value);
        }
        let mut entries: Vec<_> = values.iter().collect();
        entries.sort_by_key(|(key, _)| *key);
        entries
            .into_iter()
            .map(|(key, value)| {
                let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
                format!("{key} = \"{escaped}\"")
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n"
    };
    let file = path(host);
    let temp = file.with_extension("toml.tmp");
    let result =
        std::fs::write(&temp, text.as_bytes()).and_then(|()| std::fs::rename(&temp, &file));
    if let Err(e) = result {
        eprintln!("voice_chat: saving settings: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_defaults_match_the_settings_defaults() {
        let values = parse(&vc::Settings::default_config());
        let loaded = vc::Settings::load(&|key| values.get(key).cloned());
        assert_eq!(loaded, vc::Settings::default());
    }
}
