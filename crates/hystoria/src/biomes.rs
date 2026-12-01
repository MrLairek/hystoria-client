use mod_api::{BiomePoint, BiomeRegion, Registrar};

fn p(
    biome: &str,
    temperature: (f32, f32),
    humidity: (f32, f32),
    continentalness: (f32, f32),
    erosion: (f32, f32),
) -> BiomePoint {
    BiomePoint {
        biome: biome.into(),
        temperature,
        humidity,
        continentalness,
        erosion,
        depth: (0.0, 0.0),
        weirdness: (-1.0, 1.0),
        offset: 0.0,
    }
}

pub fn declarer(r: &mut dyn Registrar) {
    let region = BiomeRegion {
        dimension: "minecraft:overworld".into(),
        weight: 1_000_000,
        points: include!("biomes_points.rs").to_vec(),
    };
    if let Err(e) = r.declare_biome_region("continent", region) {
        log::error!("Hystoria: région de biomes refusée : {e:?}");
    }
}
