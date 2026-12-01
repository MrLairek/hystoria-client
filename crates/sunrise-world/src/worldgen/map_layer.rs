//! `worldgen/map_layer/<id>.json`: a grid of values the `sunrise:map_layer` density function reads.
//!
//! The file is `{"width", "height", "origin": [x, z], "blocks_per_pixel", "min", "max", "outside",
//! "data"}`, where `data` is base64 of the zlib-compressed grid: one little-endian `u16` per pixel,
//! row by row, mapping 0 to `min` and 65535 to `max`.

use serde::Deserialize;
use std::io::Read;
use sunrise_core::density::map_layer::{self, MapLayer};

#[derive(Deserialize)]
struct File {
    width: usize,
    height: usize,
    origin: [f64; 2],
    blocks_per_pixel: f64,
    min: f32,
    max: f32,
    outside: f32,
    data: String,
}

fn base64(text: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut buffer, mut bits) = (0u32, 0u32);
    for byte in text.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\n' | b'\r' => continue,
            _ => return Err(format!("invalid base64 byte {byte}")),
        };
        buffer = (buffer << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
        }
    }
    Ok(out)
}

/// Decodes a map layer file.
pub fn decode(json: &str) -> Result<MapLayer, String> {
    let file: File = serde_json::from_str(json).map_err(|e| e.to_string())?;
    if file.width == 0
        || file.height == 0
        || file.blocks_per_pixel.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
    {
        return Err("empty map layer".into());
    }
    let mut raw = Vec::new();
    flate2::read::ZlibDecoder::new(base64(&file.data)?.as_slice())
        .read_to_end(&mut raw)
        .map_err(|e| e.to_string())?;
    if raw.len() != file.width * file.height * 2 {
        return Err(format!("map layer data holds {} bytes", raw.len()));
    }
    let span = file.max - file.min;
    let values = raw
        .chunks_exact(2)
        .map(|b| file.min + f32::from(u16::from_le_bytes([b[0], b[1]])) / 65535.0 * span)
        .collect();
    Ok(MapLayer {
        width: file.width,
        height: file.height,
        origin: file.origin,
        blocks_per_pixel: file.blocks_per_pixel,
        outside: file.outside,
        values,
    })
}

/// Registers every layer of the bundle; returns one warning per layer that fails to decode.
pub fn register_all<'a>(entries: impl Iterator<Item = (&'a str, &'a str)>) -> Vec<String> {
    let mut warnings = Vec::new();
    for (id, json) in entries {
        match decode(json) {
            Ok(layer) => map_layer::register(id, layer),
            Err(error) => warnings.push(format!("map layer {id}: {error}")),
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn encode(bytes: &[u8]) -> String {
        const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for chunk in bytes.chunks(3) {
            let n = chunk
                .iter()
                .enumerate()
                .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
            for i in 0..4 {
                if i <= chunk.len() {
                    out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
                } else {
                    out.push('=');
                }
            }
        }
        out
    }

    #[test]
    fn layer_samples_pixel_centres_and_outside() {
        let grid: Vec<u8> = [0u16, 65535, 65535, 0]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        let mut zlib = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        zlib.write_all(&grid).unwrap();
        let json = format!(
            r#"{{"width":2,"height":2,"origin":[0,0],"blocks_per_pixel":1,"min":-1,"max":1,"outside":-2,"data":"{}"}}"#,
            encode(&zlib.finish().unwrap())
        );
        let layer = decode(&json).unwrap();
        assert!((layer.sample(0, 0) - -1.0).abs() < 1e-4);
        assert!((layer.sample(1, 0) - 1.0).abs() < 1e-4);
        assert!((layer.sample(0, 1) - 1.0).abs() < 1e-4);
        assert!((layer.sample(-40, -40) - -2.0).abs() < 1e-4);
    }
}
