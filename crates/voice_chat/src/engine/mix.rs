//! Voices to the speakers: each channel's decoded frames wait in a short
//! buffer, then play mixed at 48 kHz, panned and faded by distance as
//! Simple Voice Chat's OpenAL sources are (linear distance model, reference
//! distance 0).
use crate::opus::FRAME;
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

/// Frames a voice holds back before it plays: 60 ms against jitter.
const PREBUFFER: usize = 3;
/// More than this waiting means the voice fell behind: drop the oldest.
const MAX_QUEUED: usize = 16;
const IDLE: Duration = Duration::from_secs(30);

/// One 20 ms mono frame with its left and right gains.
pub struct Frame {
    pub pcm: Vec<f32>,
    pub gain: [f32; 2],
    pub muffle: u8,
    pub qui: u128,
}

struct Voice {
    frames: VecDeque<Frame>,
    playing: bool,
    /// The sender stopped: play out what is left without waiting.
    ended: bool,
    used: Instant,
    filtre: Filtre,
    amb: Ambiance,
}

struct Filtre {
    a: f32,
    z1: f32,
    z2: f32,
}

impl Filtre {
    fn cible(muffle: u8) -> f32 {
        let coupure: f32 = match muffle {
            0 => return 1.0,
            1 => 2600.0,
            2 => 1100.0,
            _ => 450.0,
        };
        1.0 - (-std::f32::consts::TAU * coupure / crate::opus::SAMPLE_RATE as f32).exp()
    }

    fn appliquer(&mut self, pcm: &[f32], muffle: u8) -> Vec<f32> {
        self.a += (Self::cible(muffle) - self.a) * 0.35;
        if self.a > 0.995 {
            self.z1 = pcm.last().copied().unwrap_or(0.0);
            self.z2 = self.z1;
            return pcm.to_vec();
        }
        pcm.iter()
            .map(|&x| {
                self.z1 += self.a * (x - self.z1);
                self.z2 += self.a * (self.z1 - self.z2);
                self.z2
            })
            .collect()
    }
}

/// Where the listener stands, as heard: a cave's reverberation and a cliff's echo.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ambiance {
    pub reverb: f32,
    pub taille: f32,
    pub echo: f32,
    pub echo_delai: f32,
}

struct Peigne {
    buf: Vec<f32>,
    i: usize,
    memoire: f32,
}

impl Peigne {
    fn new(n: usize) -> Self {
        Self {
            buf: vec![0.0; n],
            i: 0,
            memoire: 0.0,
        }
    }
    fn traiter(&mut self, x: f32, retour: f32, amorti: f32) -> f32 {
        let y = self.buf[self.i];
        self.memoire = y * (1.0 - amorti) + self.memoire * amorti;
        self.buf[self.i] = x + self.memoire * retour;
        self.i = (self.i + 1) % self.buf.len();
        y
    }
}

struct Passe {
    buf: Vec<f32>,
    i: usize,
}

impl Passe {
    fn new(n: usize) -> Self {
        Self {
            buf: vec![0.0; n],
            i: 0,
        }
    }
    fn traiter(&mut self, x: f32) -> f32 {
        let b = self.buf[self.i];
        self.buf[self.i] = x + b * 0.5;
        self.i = (self.i + 1) % self.buf.len();
        b - x
    }
}

const ECHO_MAX: usize = crate::opus::SAMPLE_RATE as usize;

struct Effets {
    peignes: [Peigne; 4],
    passes: [Passe; 2],
    echo: Vec<f32>,
    ei: usize,
    delai: f32,
    taille: f32,
    silence: u32,
    actif: bool,
}

impl Default for Effets {
    fn default() -> Self {
        Self {
            peignes: [1215, 1293, 1390, 1476].map(Peigne::new),
            passes: [605, 480].map(Passe::new),
            echo: vec![0.0; ECHO_MAX],
            ei: 0,
            delai: 0.0,
            taille: 0.0,
            silence: 0,
            actif: false,
        }
    }
}

impl Effets {
    fn traiter(
        &mut self,
        taille: f32,
        echo_delai: f32,
        rev_in: &[f32],
        echo_in: &[f32],
        block: &mut [[f32; 2]],
    ) {
        let entree = rev_in.iter().chain(echo_in).any(|v| v.abs() > 1e-6);
        if entree {
            self.silence = 0;
            self.actif = true;
        } else if self.actif {
            self.silence += 1;
            if self.silence > 150 {
                *self = Self::default();
                return;
            }
        }
        if !self.actif {
            return;
        }
        self.taille += (taille - self.taille) * 0.08;
        if echo_delai > 0.0 {
            self.delai = if self.delai < 1.0 {
                echo_delai
            } else {
                self.delai + (echo_delai - self.delai) * 0.05
            };
        }
        let retour = 0.72 + 0.26 * self.taille.clamp(0.0, 1.0);
        let delai = (self.delai * crate::opus::SAMPLE_RATE as f32).clamp(1.0, (ECHO_MAX - 2) as f32)
            as usize;
        for (i, s) in block.iter_mut().enumerate() {
            let x = rev_in.get(i).copied().unwrap_or(0.0);
            let mut rev = 0.0;
            for p in &mut self.peignes {
                rev += p.traiter(x * 0.06, retour, 0.25);
            }
            for p in &mut self.passes {
                rev = p.traiter(rev);
            }
            let lecture = (self.ei + ECHO_MAX - delai) % ECHO_MAX;
            let e = self.echo[lecture];
            self.echo[self.ei] = echo_in.get(i).copied().unwrap_or(0.0) + e * 0.3;
            self.ei = (self.ei + 1) % ECHO_MAX;
            let ajout = rev * 1.6 + e;
            s[0] += ajout;
            s[1] += ajout;
        }
    }
}

impl Voice {
    fn new(now: Instant) -> Self {
        Self {
            frames: VecDeque::new(),
            playing: false,
            ended: false,
            used: now,
            filtre: Filtre {
                a: 1.0,
                z1: 0.0,
                z2: 0.0,
            },
            amb: Ambiance::default(),
        }
    }
}

#[derive(Default)]
pub struct Mixer {
    voices: HashMap<u128, Voice>,
    /// Mixed 48 kHz stereo not yet played.
    out: VecDeque<[f32; 2]>,
    /// The resampler: the last two source samples and the position between.
    prev: [f32; 2],
    next: [f32; 2],
    phase: f64,
    ambiances: HashMap<u128, Ambiance>,
    ecoute: Ambiance,
    effets: Effets,
}

impl Mixer {
    pub fn push(&mut self, channel: u128, frame: Frame) {
        let now = Instant::now();
        let v = self
            .voices
            .entry(channel)
            .or_insert_with(|| Voice::new(now));
        v.ended = false;
        v.used = now;
        v.frames.push_back(frame);
        while v.frames.len() > MAX_QUEUED {
            v.frames.pop_front();
        }
    }

    pub fn end(&mut self, channel: u128) {
        if let Some(v) = self.voices.get_mut(&channel) {
            v.ended = true;
            v.used = Instant::now();
        }
    }

    pub fn set_ambiances(&mut self, ambiances: HashMap<u128, Ambiance>, ecoute: Ambiance) {
        self.ambiances = ambiances;
        self.ecoute = ecoute;
    }

    pub fn clear(&mut self) {
        self.voices.clear();
        self.out.clear();
    }

    /// Mixes the next 20 ms of every voice that is ready.
    fn render(&mut self) {
        let now = Instant::now();
        let mut block = vec![[0f32; 2]; FRAME];
        let mut rev_in = vec![0f32; FRAME];
        let mut echo_in = vec![0f32; FRAME];
        let mut taille = (0f32, 0f32);
        let mut echo_delai = (0f32, 0f32);
        let ambiances = &self.ambiances;
        let ecoute = self.ecoute;
        self.voices.retain(|_, v| {
            if !v.playing && (v.frames.len() >= PREBUFFER || (v.ended && !v.frames.is_empty())) {
                v.playing = true;
            }
            if v.playing {
                match v.frames.pop_front() {
                    Some(f) => {
                        let pcm = v.filtre.appliquer(&f.pcm, f.muffle);
                        let mut cible = ambiances.get(&f.qui).copied().unwrap_or_default();
                        if f.muffle > 0 {
                            cible.reverb = 0.0;
                            cible.echo = 0.0;
                        } else if ecoute.reverb < 0.01 {
                            cible.reverb = 0.0;
                        } else {
                            cible.reverb = cible.reverb.min(ecoute.reverb);
                        }
                        let a = &mut v.amb;
                        a.reverb += (cible.reverb - a.reverb) * 0.25;
                        a.taille += (cible.taille - a.taille) * 0.25;
                        if cible.echo > 0.01 {
                            a.echo_delai = if a.echo < 0.02 {
                                cible.echo_delai
                            } else {
                                a.echo_delai + (cible.echo_delai - a.echo_delai) * 0.1
                            };
                        }
                        a.echo += (cible.echo - a.echo) * 0.25;
                        let a = *a;
                        if a.reverb > taille.0 {
                            taille = (a.reverb, a.taille);
                        }
                        if a.echo > echo_delai.0 {
                            echo_delai = (a.echo, a.echo_delai);
                        }
                        let niveau = (f.gain[0] + f.gain[1]) * 0.5;
                        for (i, (o, s)) in block.iter_mut().zip(&pcm).enumerate() {
                            o[0] += s * f.gain[0];
                            o[1] += s * f.gain[1];
                            let m = s * niveau;
                            rev_in[i] += m * a.reverb;
                            echo_in[i] += m * a.echo;
                        }
                    }
                    // Ran dry: wait for the buffer to fill again.
                    None => v.playing = false,
                }
            }
            !(v.ended && v.frames.is_empty())
                && (!v.frames.is_empty() || v.playing || now - v.used < IDLE)
        });
        self.effets
            .traiter(taille.1, echo_delai.1, &rev_in, &echo_in, &mut block);
        self.out
            .extend(block.into_iter().map(|[l, r]| [soft_clip(l), soft_clip(r)]));
    }

    fn source(&mut self) -> [f32; 2] {
        if self.out.is_empty() {
            self.render();
        }
        self.out.pop_front().unwrap_or_default()
    }

    /// The next stereo sample at the device's `rate`.
    pub fn sample(&mut self, rate: u32) -> [f32; 2] {
        if rate == crate::opus::SAMPLE_RATE {
            return self.source();
        }
        self.phase += f64::from(crate::opus::SAMPLE_RATE) / f64::from(rate);
        while self.phase >= 1.0 {
            self.phase -= 1.0;
            self.prev = self.next;
            self.next = self.source();
        }
        let t = self.phase as f32;
        [
            self.prev[0] + (self.next[0] - self.prev[0]) * t,
            self.prev[1] + (self.next[1] - self.prev[1]) * t,
        ]
    }

    #[cfg(test)]
    pub fn voices(&self) -> usize {
        self.voices.len()
    }
}

fn soft_clip(x: f32) -> f32 {
    if x.abs() <= 0.9 {
        x
    } else {
        x.signum() * (0.9 + (x.abs() - 0.9).tanh() * 0.1)
    }
}

/// Converts any rate to 48 kHz, for the microphone.
pub struct Resampler {
    rate: u32,
    phase: f64,
    prev: f32,
}

impl Resampler {
    pub fn new(rate: u32) -> Self {
        Self {
            rate,
            phase: 0.0,
            prev: 0.0,
        }
    }

    pub fn push(&mut self, sample: f32, out: &mut impl Extend<f32>) {
        if self.rate == crate::opus::SAMPLE_RATE {
            out.extend([sample]);
            return;
        }
        let step = f64::from(self.rate) / f64::from(crate::opus::SAMPLE_RATE);
        while self.phase < 1.0 {
            let t = self.phase as f32;
            out.extend([self.prev + (sample - self.prev) * t]);
            self.phase += step;
        }
        self.phase -= 1.0;
        self.prev = sample;
    }
}

/// Where the player hears from: the eyes and the way they look.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Listener {
    pub eye: [f64; 3],
    /// Degrees; 0 faces south (+Z), 90 west.
    pub yaw: f32,
}

/// Left and right gains for a voice at `at`, heard up to `max_distance`:
/// none past it, full at the listener, linear between, and panned with equal
/// power by the side it comes from. None when out of reach.
pub fn spatial(listener: &Listener, at: [f64; 3], max_distance: f32) -> Option<[f32; 2]> {
    let d = [
        at[0] - listener.eye[0],
        at[1] - listener.eye[1],
        at[2] - listener.eye[2],
    ];
    let distance = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() as f32;
    if distance > max_distance + 1.0 {
        return None;
    }
    let gain = if distance <= 2.0 {
        1.0
    } else {
        let t = ((distance - 2.0) / (max_distance - 2.0).max(0.001)).clamp(0.0, 1.0);
        (1.0 - t) * (1.0 - t)
    };
    let yaw = listener.yaw.to_radians();
    // Facing south, the right hand points west (-X).
    let right = [-yaw.cos() as f64, -yaw.sin() as f64];
    let flat = (d[0] * d[0] + d[2] * d[2]).sqrt();
    let pan = if flat < 1e-6 {
        0.0
    } else {
        ((d[0] * right[0] + d[2] * right[1]) / flat) as f32
    };
    // A source straight ahead sounds as loud as one heard without panning.
    let angle = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
    let norm = std::f32::consts::SQRT_2;
    Some([gain * angle.cos() * norm, gain * angle.sin() * norm])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(v: f32) -> Frame {
        Frame {
            pcm: vec![v; FRAME],
            gain: [1.0, 1.0],
            muffle: 0,
            qui: 0,
        }
    }

    #[test]
    fn waits_for_the_buffer_then_plays() {
        let mut m = Mixer::default();
        m.push(1, frame(0.5));
        assert_eq!(m.sample(48_000), [0.0, 0.0]);
        for _ in 0..FRAME - 1 {
            m.sample(48_000);
        }
        m.push(1, frame(0.5));
        m.push(1, frame(0.5));
        assert_eq!(m.sample(48_000), [0.5, 0.5]);
    }

    #[test]
    fn an_ended_voice_plays_out_and_goes() {
        let mut m = Mixer::default();
        m.push(1, frame(0.25));
        m.end(1);
        assert_eq!(m.sample(48_000), [0.25, 0.25]);
        assert_eq!(m.voices(), 0);
    }

    #[test]
    fn an_idle_voice_expires_without_an_end_packet() {
        let mut m = Mixer::default();
        for _ in 0..PREBUFFER {
            m.push(1, frame(0.25));
        }
        for _ in 0..PREBUFFER * FRAME {
            m.sample(48_000);
        }
        m.voices.get_mut(&1).unwrap().used = Instant::now() - IDLE - Duration::from_secs(1);
        m.sample(48_000);
        assert_eq!(m.voices(), 0);
    }

    #[test]
    fn distance_fades_linearly_and_pans_by_side() {
        let l = Listener {
            eye: [0.0, 64.0, 0.0],
            yaw: 0.0,
        };
        let ahead = spatial(&l, [0.0, 64.0, 25.0], 48.0).unwrap();
        assert!((ahead[0] - 0.25).abs() < 1e-4 && (ahead[1] - 0.25).abs() < 1e-4);
        // Facing south, west (-X) is on the right.
        let west = spatial(&l, [-10.0, 64.0, 0.0], 48.0).unwrap();
        assert!(west[1] > 0.9 && west[0] < 1e-3);
        assert!(spatial(&l, [0.0, 64.0, 60.0], 48.0).is_none());
        let close = spatial(&l, [0.0, 64.0, 0.0], 48.0).unwrap();
        assert!((close[0] - 1.0).abs() < 1e-4);
    }

    #[test]
    fn resamples_to_48k() {
        let mut r = Resampler::new(44_100);
        let mut out = Vec::new();
        for _ in 0..44_100 {
            r.push(0.1, &mut out);
        }
        assert!((out.len() as i64 - 48_000).abs() <= 2, "{}", out.len());
    }
}
