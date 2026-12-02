use super::{DensitySampler, SampleError, SamplerContext};
use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock, RwLock};

/// A value per map pixel, read by the `sunrise:map_layer` density function.
///
/// Pixel `(0, 0)` covers the blocks from `origin` to `origin + blocks_per_pixel`. A position is
/// sampled bilinearly between pixel centres; pixels outside the grid hold `outside`.
#[derive(Debug)]
pub struct MapLayer {
    pub width: usize,
    pub height: usize,
    pub origin: [f64; 2],
    pub blocks_per_pixel: f64,
    pub outside: f32,
    pub values: Vec<f32>,
}

impl MapLayer {
    fn pixel(&self, x: i64, z: i64) -> f32 {
        if x < 0 || z < 0 || x >= self.width as i64 || z >= self.height as i64 {
            return self.outside;
        }
        self.values[z as usize * self.width + x as usize]
    }

    /// The layer's value at a block's centre.
    pub fn sample(&self, x: i32, z: i32) -> f32 {
        let fx = (f64::from(x) + 0.5 - self.origin[0]) / self.blocks_per_pixel - 0.5;
        let fz = (f64::from(z) + 0.5 - self.origin[1]) / self.blocks_per_pixel - 0.5;
        let (x0, z0) = (fx.floor(), fz.floor());
        let (tx, tz) = ((fx - x0) as f32, (fz - z0) as f32);
        let (x0, z0) = (x0 as i64, z0 as i64);
        let top = self.pixel(x0, z0) * (1.0 - tx) + self.pixel(x0 + 1, z0) * tx;
        let bottom = self.pixel(x0, z0 + 1) * (1.0 - tx) + self.pixel(x0 + 1, z0 + 1) * tx;
        top * (1.0 - tz) + bottom * tz
    }

    /// The smallest and largest value the layer can return.
    pub fn bounds(&self) -> [f32; 2] {
        self.values
            .iter()
            .fold([self.outside, self.outside], |[lo, hi], &v| {
                [lo.min(v), hi.max(v)]
            })
    }
}

static LAYERS: LazyLock<RwLock<BTreeMap<String, Arc<MapLayer>>>> =
    LazyLock::new(|| RwLock::new(BTreeMap::new()));

/// Makes a layer available to density functions under `name`, replacing any layer of that name.
pub fn register(name: &str, layer: MapLayer) {
    LAYERS
        .write()
        .unwrap_or_else(|e| e.into_inner())
        .insert(name.to_owned(), Arc::new(layer));
}

/// The layer registered under `name`.
pub fn get(name: &str) -> Option<Arc<MapLayer>> {
    LAYERS
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .get(name)
        .cloned()
}

#[derive(Debug)]
pub struct MapLayerSampler {
    pub layer: Arc<MapLayer>,
}

impl DensitySampler for MapLayerSampler {
    fn pointwise_inputs(&self) -> Option<Vec<&Arc<dyn DensitySampler>>> {
        Some(Vec::new())
    }
    fn sample_value(&self, _: &mut SamplerContext, position: [i32; 3]) -> Result<f32, SampleError> {
        Ok(self.layer.sample(position[0], position[2]))
    }
}
