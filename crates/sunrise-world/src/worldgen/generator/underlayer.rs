use super::*;
use sunrise_core::nbt::Tag;
use sunrise_core::ticks::ScheduledTick;

pub(super) struct Underlayer {
    upper: Arc<dyn SeededPipeline>,
    lower: Arc<dyn SeededPipeline>,
    offset: i32,
    depth: i32,
    seal_top: i32,
    bedrock: BlockStateId,
    keys: super::super::mod_features::ModBiomeKeys,
}

impl Underlayer {
    pub(super) fn new(
        upper: Arc<dyn SeededPipeline>,
        lower: Arc<dyn SeededPipeline>,
        json: &Value,
        keys: super::super::mod_features::ModBiomeKeys,
    ) -> Result<Self, GeneratorError> {
        let (upper_min, upper_height) = upper.level();
        let (lower_min, lower_height) = lower.level();
        let offset = json["offset"]
            .as_i64()
            .unwrap_or((upper_min - lower_min) as i64) as i32;
        let depth = json["height"].as_i64().unwrap_or(128) as i32;
        let seal_top = json["seal_top"].as_i64().unwrap_or(-64) as i32;
        if offset & 15 != 0
            || depth <= 0
            || depth > lower_height
            || lower_min + offset < upper_min
            || lower_min + depth + offset > seal_top
            || seal_top > upper_min + upper_height
        {
            return Err(resource("sunrise:underlayer does not fit the level"));
        }
        let bedrock = upper
            .data()
            .registry
            .default_state("minecraft:bedrock")
            .ok_or_else(|| resource("missing minecraft:bedrock"))?;
        Ok(Self {
            upper,
            lower,
            offset,
            depth,
            seal_top,
            bedrock,
            keys,
        })
    }

    fn take_state(&self, worker: &mut WorkerState) -> Box<WorkerState> {
        worker
            .under
            .take()
            .unwrap_or_else(|| Box::new(WorkerState::fresh(self.lower.data(), &self.keys)))
    }

    fn lower_min(&self) -> i32 {
        self.lower.level().0
    }

    fn copy_biomes(&self, lower: &ProtoChunk, upper: &mut ProtoChunk) {
        let upper_min = upper.terrain.min_y();
        let lower_min = self.lower_min();
        for section in 0..(self.depth + 15) / 16 {
            let target = ((lower_min + section * 16 + self.offset - upper_min) >> 4) as usize;
            if let (Some(from), Some(to)) = (
                lower.biomes.section(section as usize),
                upper.biomes.section_mut(target),
            ) {
                *to = from.clone();
            }
        }
    }

    fn copy_down(&self, lower: &mut ProtoChunk, upper: &mut ProtoChunk) {
        let pos = upper.position();
        let (bx, bz) = (pos.x * 16, pos.z * 16);
        let lower_min = self.lower_min();
        let mut states = [0u32; 4096];
        for section in 0..(self.depth + 15) / 16 {
            let y0 = lower_min + section * 16;
            if !lower.terrain.section_states(y0, &mut states) {
                continue;
            }
            for (i, raw) in states.iter().enumerate() {
                let ly = (i >> 8) as i32;
                if ly + section * 16 >= self.depth {
                    continue;
                }
                let x = bx + (i & 15) as i32;
                let z = bz + ((i >> 4) & 15) as i32;
                let y = y0 + ly + self.offset;
                let state = BlockStateId(*raw);
                if upper.terrain.block(x, y, z) != state {
                    let _ = upper.terrain.set_block_raw(x, y, z, state);
                }
            }
        }
        for (s, marks) in lower.terrain.postprocessing().iter().enumerate() {
            for p in marks {
                let ly = lower_min + s as i32 * 16 + ((*p as i32 >> 4) & 15);
                upper.terrain.mark_postprocessing(
                    (*p & 15) as i32,
                    ly + self.offset,
                    ((*p >> 8) & 15) as i32,
                );
            }
        }
        lower.terrain.clear_postprocessing();
        for (ticks, into) in [
            (lower.terrain.block_ticks().scheduled_ticks(), true),
            (lower.terrain.fluid_ticks().scheduled_ticks(), false),
        ] {
            for tick in ticks {
                let shifted = ScheduledTick {
                    kind: tick.kind,
                    pos: sunrise_core::position::BlockPos::new(
                        tick.pos.x,
                        tick.pos.y + self.offset,
                        tick.pos.z,
                    ),
                    trigger_tick: 0,
                    priority: tick.priority,
                    sub_tick_order: 0,
                };
                if into {
                    upper.terrain.block_ticks_mut().schedule(shifted);
                } else {
                    upper.terrain.fluid_ticks_mut().schedule(shifted);
                }
            }
        }
        *lower.terrain.block_ticks_mut() = Default::default();
        *lower.terrain.fluid_ticks_mut() = Default::default();
        for ([x, y, z], mut nbt) in lower.block_entities.drain(..) {
            if let Some(Tag::Int(v)) = nbt.get_mut(&"y".into()) {
                *v += self.offset;
            }
            upper.block_entities.push(([x, y + self.offset, z], nbt));
        }
        for mut nbt in lower.entities.drain(..) {
            if let Some(Tag::List(p)) = nbt.get_mut(&"Pos".into())
                && let Some(Tag::Double(v)) = p.get_mut(1)
            {
                *v = (f64::from_bits(*v) + self.offset as f64).to_bits();
            }
            upper.entities.push(nbt);
        }
    }

    fn seal(&self, upper: &mut ProtoChunk) {
        let pos = upper.position();
        let (bx, bz) = (pos.x * 16, pos.z * 16);
        let upper_min = upper.terrain.min_y();
        let bands = [
            (upper_min, self.lower_min() + self.offset),
            (self.lower_min() + self.offset + self.depth, self.seal_top),
        ];
        for (from, to) in bands {
            for y in from..to {
                for z in 0..16 {
                    for x in 0..16 {
                        if upper.terrain.block(bx + x, y, bz + z) != self.bedrock {
                            let _ = upper.terrain.set_block_raw(bx + x, y, bz + z, self.bedrock);
                        }
                    }
                }
            }
        }
    }

    fn sync_up(&self, upper: &ProtoChunk, lower: &mut ProtoChunk) {
        let pos = upper.position();
        let (bx, bz) = (pos.x * 16, pos.z * 16);
        let lower_min = self.lower_min();
        let kinds = lower.terrain.generation_stage().heightmaps();
        for y in lower_min..lower_min + self.depth {
            for z in 0..16 {
                for x in 0..16 {
                    let state = upper.terrain.block(bx + x, y + self.offset, bz + z);
                    if lower.terrain.block(bx + x, y, bz + z) != state {
                        let _ = lower.terrain.set_block_raw(bx + x, y, bz + z, state);
                        for kind in kinds {
                            let _ = lower
                                .terrain
                                .update_heightmap(*kind, bx + x, y, bz + z, state);
                        }
                    }
                }
            }
        }
        if upper.is_full() {
            lower.set_full();
        }
    }
}

impl SeededPipeline for Underlayer {
    fn set_saved_starts(&self, source: Arc<SavedStructureStarts>) {
        self.upper.set_saved_starts(source);
    }
    fn generate_stage(
        &self,
        worker: &mut WorkerState,
        pos: ChunkPos,
        stop_at: ProtoStage,
    ) -> Result<ProtoChunk, GeneratorError> {
        let mut upper = self.upper.generate_stage(worker, pos, stop_at)?;
        let mut state = self.take_state(worker);
        let lower = self.lower.generate_stage(&mut state, pos, stop_at);
        worker.under = Some(state);
        let mut lower = lower?;
        self.copy_biomes(&lower, &mut upper);
        self.copy_down(&mut lower, &mut upper);
        self.seal(&mut upper);
        upper.under = Some(Box::new(lower));
        Ok(upper)
    }
    fn decorate(
        &self,
        worker: &mut WorkerState,
        region: &mut [ProtoChunk; 9],
        dependencies: Option<&dyn DecorationDependencies>,
    ) -> Result<DecorateStats, GeneratorError> {
        let mut state = self.take_state(worker);
        let mut lowers = Vec::with_capacity(9);
        for chunk in region.iter_mut() {
            let lower = match chunk.under.take() {
                Some(lower) => *lower,
                None => {
                    match self.lower.generate_stage(
                        &mut state,
                        chunk.position(),
                        ProtoStage::Carvers,
                    ) {
                        Ok(lower) => lower,
                        Err(e) => {
                            worker.under = Some(state);
                            return Err(e);
                        }
                    }
                }
            };
            lowers.push(lower);
        }
        for (chunk, lower) in region.iter().zip(lowers.iter_mut()) {
            self.sync_up(chunk, lower);
        }
        let mut lowers: [ProtoChunk; 9] = match lowers.try_into() {
            Ok(lowers) => lowers,
            Err(_) => unreachable!(),
        };
        let stats = self.upper.decorate(worker, region, dependencies);
        let below = self.lower.decorate(&mut state, &mut lowers, None);
        worker.under = Some(state);
        let stats = stats?;
        below?;
        for (chunk, mut lower) in region.iter_mut().zip(lowers) {
            if !chunk.is_full() {
                self.copy_down(&mut lower, chunk);
                chunk.under = Some(Box::new(lower));
            }
        }
        Ok(stats)
    }
    fn data(&self) -> &Arc<GeneratorData> {
        self.upper.data()
    }
    fn cache_census(&self) -> CacheCensus {
        self.upper.cache_census()
    }
    fn release_caches(&self) {
        self.upper.release_caches();
        self.lower.release_caches();
    }
    fn sea_level(&self) -> i32 {
        self.upper.sea_level()
    }
    fn flat_spawn_height(&self) -> Option<i32> {
        self.upper.flat_spawn_height()
    }
    fn disable_mob_generation(&self) -> bool {
        self.upper.disable_mob_generation()
    }
    fn level(&self) -> (i32, i32) {
        self.upper.level()
    }
    fn surface_sample(
        &self,
        worker: &mut WorkerState,
        x: i32,
        z: i32,
        spans: Option<&mut Vec<(i32, i32, BlockStateId)>>,
    ) -> Option<SurfaceSample> {
        self.upper.surface_sample(worker, x, z, spans)
    }
    fn lod_grid(
        &self,
        worker: &mut WorkerState,
        x: i32,
        z: i32,
        width: i32,
        side: usize,
        approximate: bool,
    ) -> Result<Vec<LodColumn>, GeneratorError> {
        self.upper.lod_grid(worker, x, z, width, side, approximate)
    }
    fn structure_starts(
        &self,
        worker: &mut WorkerState,
        pos: ChunkPos,
    ) -> Vec<Arc<super::super::structure::start::StructureStart>> {
        self.upper.structure_starts(worker, pos)
    }
    fn structure_start(
        &self,
        worker: &mut WorkerState,
        structure: &str,
        chunk: ChunkPos,
    ) -> Option<Arc<super::super::structure::start::StructureStart>> {
        self.upper.structure_start(worker, structure, chunk)
    }
    fn unsupported_features(&self) -> Vec<(String, String)> {
        let mut all = self.upper.unsupported_features();
        all.extend(self.lower.unsupported_features());
        all
    }
    fn use_saved_start(
        &self,
        worker: &mut WorkerState,
        chunk: ChunkPos,
        structure: &str,
        pieces: &[serde_json::Value],
    ) -> Result<(), String> {
        self.upper.use_saved_start(worker, chunk, structure, pieces)
    }
    fn forget_structure_starts(&self) {
        self.upper.forget_structure_starts();
        self.lower.forget_structure_starts();
    }
    fn ring_positions(&self, worker: &mut WorkerState, set: &str) -> Option<Vec<ChunkPos>> {
        self.upper.ring_positions(worker, set)
    }
    fn spawn_position(&self) -> Result<[i32; 2], GeneratorError> {
        self.upper.spawn_position()
    }
    fn region_random(
        &self,
        center: ChunkPos,
    ) -> Box<dyn super::super::structure::legacy::PieceRandom> {
        self.upper.region_random(center)
    }
    fn locate(
        &self,
        worker: &mut WorkerState,
        names: &[String],
        from: [i32; 3],
        radius: i32,
        skip: &dyn Fn(&str, ChunkPos) -> bool,
    ) -> Option<(String, [i32; 3])> {
        self.upper.locate(worker, names, from, radius, skip)
    }
    fn set_old_world(&self, world: Arc<dyn super::super::blending::OldWorld>) {
        self.upper.set_old_world(world);
    }
    fn debug_density_line(&self, feet: [i32; 3]) -> Option<String> {
        self.upper.debug_density_line(feet)
    }
    fn find_closest_biome(
        &self,
        worker: &mut WorkerState,
        search: &BiomeSearch<'_>,
    ) -> Option<(String, [i32; 3])> {
        self.upper.find_closest_biome(worker, search)
    }
    fn noise_biomes(&self, worker: &mut WorkerState, quarts: &[[i32; 3]]) -> Vec<Option<String>> {
        self.upper.noise_biomes(worker, quarts)
    }
    fn jigsaw_pieces(
        &self,
        worker: &mut WorkerState,
        query: &JigsawQuery<'_>,
    ) -> Option<JigsawPieces> {
        self.upper.jigsaw_pieces(worker, query)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nether_lies_under_the_overworld() {
        let Some(data) = super::super::tests::prepared_with(&WorldgenOverrides::default()) else {
            return;
        };
        let ty: Value = serde_json::from_str(include_str!(
            "../../../../hystoria/serveur/data/minecraft/dimension_type/overworld.json"
        ))
        .unwrap();
        let mut stem: Value = serde_json::from_str(include_str!(
            "../../../../hystoria/serveur/data/minecraft/dimension/overworld.json"
        ))
        .unwrap();
        stem["type"] = ty;
        let generator = OverworldGenerator::from_stem(data.clone(), 42, &stem, true, None, None)
            .and_then(|mut g| {
                let lower = OverworldGenerator::for_world_with_settings(
                    data.clone(),
                    42,
                    "minecraft:normal",
                    "minecraft:the_nether",
                    true,
                    None,
                    None,
                )?;
                g.pipeline = Arc::new(Underlayer::new(
                    g.pipeline,
                    lower.pipeline,
                    &stem["generator"]["sunrise:underlayer"],
                    g.mod_biome_keys.clone(),
                )?);
                Ok(g)
            })
            .unwrap();
        let mut worker = generator.worker();
        let mut region: Vec<ProtoChunk> = (-1..=1)
            .flat_map(|z| (-1..=1).map(move |x| ChunkPos::new(x, z)))
            .map(|p| worker.generate_proto(p).unwrap())
            .collect();
        let centre = &region[4];
        assert_eq!(centre.block_name(3, -70, 3), "minecraft:bedrock");
        assert_eq!(centre.block_name(3, -208, 3), "minecraft:bedrock");
        assert!((-200..-90).any(|y| centre.block_name(3, y, 3) == "minecraft:netherrack"));
        assert!(
            centre.biome_at(3, -150, 3).starts_with("minecraft:")
                && [
                    "nether_wastes",
                    "crimson_forest",
                    "warped_forest",
                    "soul_sand_valley",
                    "basalt_deltas"
                ]
                .iter()
                .any(|b| centre.biome_at(3, -150, 3).ends_with(b))
        );
        assert!(
            (-40..120).any(|y| centre.block_name(3, y, 3) == "minecraft:stone"
                || centre.block_name(3, y, 3) == "minecraft:deepslate")
        );
        let mut region: [ProtoChunk; 9] = match std::mem::take(&mut region).try_into() {
            Ok(r) => r,
            Err(_) => unreachable!(),
        };
        worker.decorate(&mut region).unwrap();
        assert!(region[4].is_decorated());
        assert_eq!(region[4].block_name(3, -70, 3), "minecraft:bedrock");
    }
}
