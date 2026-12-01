//! The voice chat's side of a client tick in a server's world: who is where,
//! how the rooms around them sound, and what goes back to the server.
use crate::engine as vc;
use crate::engine::mix::{Ambiance, Listener};
use mod_api::{BlockState, ClientHost, HostBlockStates, LevelRef, PayloadBytes, PayloadId, Text};
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

const RANGE: f64 = 96.0;
const STONES: [&str; 11] = [
    "stone",
    "deepslate",
    "granite",
    "diorite",
    "andesite",
    "tuff",
    "terracotta",
    "basalt",
    "calcite",
    "dripstone",
    "ore",
];
const BUILT: [&str; 10] = [
    "cobble", "stairs", "slab", "wall", "brick", "polished", "smooth", "chiseled", "cut_", "tile",
];

static ROUND: AtomicU32 = AtomicU32::new(0);
static FACTS: Mutex<Option<HashMap<BlockState, (bool, bool)>>> = Mutex::new(None);

/// Run the voice chat for one tick of a joined server.
pub fn tick(host: &mut dyn ClientHost, address: &str) {
    crate::sound::ensure_installed();
    let me = host.local_player();
    let level = me.and_then(|p| p.entity().level(&*host));
    let listener = me.and_then(|p| {
        let e = p.entity();
        let [x, y, z] = e.position(&*host)?;
        let [yaw, _] = e.rotation(&*host)?;
        Some(Listener {
            eye: [x, y + vc::EYE_HEIGHT, z],
            yaw,
        })
    });
    let mut names: HashMap<String, u128> = HashMap::new();
    if let Ok(Some(list)) = host.client_session().client_tab_list() {
        let _ = list.visit_entries(&mut |entry| {
            if Some(entry.uuid()) != me.map(|p| p.uuid()) {
                names.insert(entry.name().to_owned(), entry.uuid());
            }
            std::ops::ControlFlow::Continue(())
        });
    }
    let mut players = Vec::new();
    if let (Some(l), Some(level)) = (listener, level)
        && !names.is_empty()
    {
        let own = me.map(|p| p.entity());
        let min = [l.eye[0] - RANGE, l.eye[1] - RANGE, l.eye[2] - RANGE];
        let max = [l.eye[0] + RANGE, l.eye[1] + RANGE, l.eye[2] + RANGE];
        let _ = level.visit_entities_in(&*host, min, max, &mut |entity| {
            if Some(entity) != own
                && let Some(uuid) = entity.name(&*host).and_then(|n| names.get(&n).copied())
                && let Some([x, y, z]) = entity.position(&*host)
            {
                players.push((uuid, [x, y + vc::EYE_HEIGHT, z]));
            }
            std::ops::ControlFlow::Continue(())
        });
    }
    if let (Some(l), Some(level)) = (listener, level)
        && ROUND.fetch_add(1, Ordering::Relaxed).is_multiple_of(10)
    {
        let near: HashMap<u128, Ambiance> = players
            .iter()
            .filter(|(_, p)| (0..3).map(|i| (p[i] - l.eye[i]).powi(2)).sum::<f64>() < RANGE * RANGE)
            .map(|&(uuid, p)| (uuid, ambiance(&*host, level, p)))
            .collect();
        let own = ambiance(&*host, level, l.eye);
        if let Ok(mut m) = vc::mixer().lock() {
            m.set_ambiances(near, own);
        }
    }
    let world = vc::World {
        address,
        listener,
        players,
        redirect: sunrise_protocol::server_redirect,
    };
    let done = vc::tick(Some(world), &crate::config::get);
    for (channel, data) in done.payloads {
        match crate::ENVOI.get() {
            Some(envoi) => {
                envoi(host, &channel, data);
            }
            None => {
                let _ = host.send_payload_to_server(&PayloadId(channel), PayloadBytes(data));
            }
        }
    }
    for line in done.chat {
        let _ = host.chat_line(Text::literal(line));
    }
}

fn facts(host: &dyn ClientHost, level: LevelRef, p: [i32; 3]) -> (bool, bool) {
    let Some(state) = level.block_state(host, p) else {
        return (false, false);
    };
    let mut cache = FACTS.lock().unwrap_or_else(|e| e.into_inner());
    let cache = cache.get_or_insert_with(HashMap::new);
    if let Some(&f) = cache.get(&state) {
        return f;
    }
    let full = host
        .block_states()
        .collision_is_full_block(state)
        .unwrap_or(false);
    let stone = full
        && host.block_state_string(state).is_some_and(|name| {
            let name = name.split('[').next().unwrap_or(&name);
            STONES.iter().any(|r| name.contains(r)) && !BUILT.iter().any(|c| name.contains(c))
        });
    cache.insert(state, (full, stone));
    (full, stone)
}

fn ambiance(host: &dyn ClientHost, level: LevelRef, eye: [f64; 3]) -> Ambiance {
    let at = |p: [f64; 3]| facts(host, level, p.map(|v| v.floor() as i32));
    let cast = |d: [f64; 3], start: f64, end: f64, step: f64| {
        let mut t = start;
        while t <= end {
            let (full, stone) = at([0, 1, 2].map(|i| eye[i] + d[i] * t));
            if full {
                return Some((t, stone));
            }
            t += step;
        }
        None
    };
    let mut ambiance = Ambiance::default();
    let ceiling = cast([0.0, 1.0, 0.0], 1.0, 32.0, 0.5).is_some();
    let c = 1.0 / 3f64.sqrt();
    let mut directions = vec![
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
    ];
    for sx in [-c, c] {
        for sy in [-c, c] {
            for sz in [-c, c] {
                directions.push([sx, sy, sz]);
            }
        }
    }
    let hits: Vec<f64> = directions
        .iter()
        .filter_map(|&d| cast(d, 0.5, 32.0, 0.5))
        .map(|(t, _)| t)
        .collect();
    let enclosed = hits.len() as f64 / directions.len() as f64;
    if ceiling && enclosed >= 0.6 {
        let mean = hits.iter().sum::<f64>() / hits.len().max(1) as f64;
        let strength = ((enclosed - 0.6) / 0.4).clamp(0.0, 1.0) * 0.9 + 0.1;
        let room = ((mean - 2.0) / 6.0).clamp(0.25, 1.0);
        ambiance.reverb = (strength * room) as f32;
        ambiance.taille = ((mean - 3.0) / 20.0).clamp(0.0, 1.0) as f32;
        return ambiance;
    }
    if ceiling {
        return ambiance;
    }
    let mut walls = Vec::new();
    for k in 0..8 {
        let angle = k as f64 * std::f64::consts::FRAC_PI_4;
        let d = [angle.cos(), 0.15, angle.sin()];
        if let Some((t, true)) = cast(d, 2.0, 80.0, 1.0)
            && t >= 20.0
            && [4.0, 8.0].iter().all(|&dy| {
                at([0, 1, 2].map(|i| eye[i] + d[i] * (t + 0.5) + if i == 1 { dy } else { 0.0 })).0
            })
        {
            walls.push(t);
        }
    }
    if let Some(&far) = walls.iter().max_by(|a, b| a.total_cmp(b)) {
        let distance = walls.iter().sum::<f64>() / walls.len() as f64;
        ambiance.echo = ((0.18 + 0.08 * (walls.len() - 1) as f64).min(0.45)
            * (1.0 - (distance - 20.0) / 100.0).clamp(0.2, 1.0)) as f32;
        ambiance.echo_delai = (2.0 * distance.min(far) / 343.0) as f32;
    }
    ambiance
}
