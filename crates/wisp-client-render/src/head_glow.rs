//! The Head Glow client module (`mods/wisp-mods/head_glow`): placed player heads are drawn at full
//! brightness, outlined (depth-tested) and light their surroundings. Off by default; not in vanilla.
use glam::{Quat, Vec3};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::Relaxed};

static ON: AtomicBool = AtomicBool::new(false);
static COLOR: AtomicU32 = AtomicU32::new(0);
static LIGHT: AtomicU8 = AtomicU8::new(0);
static OUTLINE: AtomicBool = AtomicBool::new(false);

/// How far from the camera heads glow: as far as they are drawn
/// (`BlockEntityRenderer.getViewDistance`).
pub const REACH: f64 = 64.0;
/// Half a head's edge, plus room for the skin's hat layer (0.25 px) and a gap to it.
const HALF: f32 = 0.25 + 0.035;

/// What the module asks for: outline colour (0xRRGGBB), light level and whether to outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub color: u32,
    pub light: u8,
    pub outline: bool,
}

/// Turns the module on with `settings`, or off.
pub fn set(settings: Option<Settings>) {
    if let Some(s) = settings {
        COLOR.store(s.color & 0xFF_FFFF, Relaxed);
        LIGHT.store(s.light.min(15), Relaxed);
        OUTLINE.store(s.outline, Relaxed);
    }
    ON.store(settings.is_some(), Relaxed);
}

pub fn on() -> bool {
    ON.load(Relaxed)
}

pub fn settings() -> Option<Settings> {
    on().then(|| Settings {
        color: COLOR.load(Relaxed),
        light: LIGHT.load(Relaxed),
        outline: OUTLINE.load(Relaxed),
    })
}

/// A placed head's centre within its block and its turn around y, in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Head {
    pub center: Vec3,
    pub yaw: f32,
}

impl Head {
    /// The 12 edges of the box around the head, relative to its block.
    pub fn edges(&self) -> [[Vec3; 2]; 12] {
        let turn = Quat::from_rotation_y(self.yaw);
        let corner = |i: usize| {
            let sign = |bit: usize| if i & bit == 0 { -HALF } else { HALF };
            self.center + turn * Vec3::new(sign(1), sign(2), sign(4))
        };
        let mut edges = [[Vec3::ZERO; 2]; 12];
        let mut n = 0;
        for i in 0..8 {
            for bit in [1, 2, 4] {
                if i & bit == 0 {
                    edges[n] = [corner(i), corner(i | bit)];
                    n += 1;
                }
            }
        }
        edges
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twelve_edges_of_one_box_around_the_head() {
        for yaw in [0.0, 0.7] {
            let head = Head {
                center: Vec3::new(0.5, 0.25, 0.5),
                yaw,
            };
            for [a, b] in head.edges() {
                assert!((a.distance(b) - 2.0 * HALF).abs() < 1e-5);
                for p in [a, b] {
                    let d = p.distance(head.center);
                    assert!((d - HALF * 3f32.sqrt()).abs() < 1e-5);
                }
            }
        }
    }
}
