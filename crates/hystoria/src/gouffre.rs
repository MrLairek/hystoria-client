use mod_api::client::fog::{FogData, FogType};

pub const FOND: f64 = -64.0;

pub fn brouillard(camera: [f64; 3], genre: FogType, fog: &mut FogData) {
    if camera[1] >= FOND || genre != FogType::Atmospheric {
        return;
    }
    let profondeur = ((FOND - camera[1]) / 12.0).clamp(0.0, 1.0) as f32;
    let melange = |de: f32, vers: f32| de + (vers - de) * profondeur;
    fog.environmental_start = melange(fog.environmental_start, 10.0);
    fog.environmental_end = melange(fog.environmental_end, 96.0).max(fog.environmental_start + 1.0);
}


