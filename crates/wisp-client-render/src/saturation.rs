//! The Saturation client module (`mods/wisp-mods/saturation`): the world post pass
//! (`gfx/world_post.rs`) scales the world's colour saturation, under the hand and HUD.
//! Off by default; not in vanilla.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// The level's `f32` bits; 1.0 (unchanged) while the module is off.
static LEVEL: AtomicU32 = AtomicU32::new(0x3F80_0000);
/// The highest level (300%).
pub const MAX: f32 = 3.0;

/// Turns the module on at `level` (0 grey, 1 unchanged, up to [`MAX`]), or off.
pub fn set(level: Option<f32>) {
    let level = level.filter(|l| l.is_finite()).map_or(1.0, |l| l.clamp(0.0, MAX));
    LEVEL.store(level.to_bits(), Relaxed);
}

/// This frame's level, 1.0 when off.
pub fn level() -> f32 {
    f32::from_bits(LEVEL.load(Relaxed))
}

/// Whether the level changes the picture: the world then needs its own target.
pub fn active() -> bool {
    (level() - 1.0).abs() > 1e-3
}

#[cfg(test)]
mod tests {
    #[test]
    fn off_is_unchanged_and_levels_clamp() {
        super::set(None);
        assert_eq!(super::level(), 1.0);
        assert!(!super::active());
        super::set(Some(5.0));
        assert_eq!(super::level(), super::MAX);
        super::set(Some(f32::NAN));
        assert!(!super::active());
        super::set(Some(0.0));
        assert!(super::active());
        super::set(None);
    }
}
