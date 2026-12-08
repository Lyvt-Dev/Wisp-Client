//! The Saturation client module's page in Options > Mods; the world post pass applies it
//! (`wisp_client::saturation`).
use super::Game;
use wisp_mods::amod::{self, Definition, MAX_SATURATION, SaturationConfig};

/// One click on the page's + and − buttons.
const STEP: f32 = 0.1;

/// The installed and enabled Saturation package, with its current settings.
pub(super) struct SaturationModule {
    pub definition: Definition,
    pub config: SaturationConfig,
}

impl Game<'_> {
    /// The level this frame: `None` while the module is missing or switched off.
    fn saturation_level(&self) -> Option<f32> {
        self.saturation_module
            .as_ref()
            .filter(|m| !self.settings.mods.disabled.contains(&m.definition.id))
            .map(|m| m.config.level)
    }

    /// Hands this frame's level to the renderer.
    pub(super) fn apply_saturation(&self) {
        wisp_client::saturation::set(self.saturation_level());
    }

    /// Lists the module in Options > Mods.
    pub(super) fn saturation_mod(&self, mods: &mut Vec<crate::mod_api::NativeMod>) {
        let Some(m) = &self.saturation_module else {
            return;
        };
        mods.push(crate::mod_api::NativeMod {
            id: m.definition.id.clone(),
            title: [m.definition.name.as_str(), m.definition.version.as_str()].join(" "),
            description: m.definition.description.clone(),
            keys: Vec::new(),
        });
    }

    /// The buttons of its page.
    pub(super) fn saturation_settings(&self, id: &str, buttons: &mut Vec<String>) {
        let Some(m) = self.saturation_module.as_ref().filter(|m| m.definition.id == id) else {
            return;
        };
        let tr = |key: &str, fallback: &str| crate::lang::get_or(key, fallback);
        let percent = (m.config.level * 100.0).round() as i32;
        buttons.push(format!(
            "{}: {percent}% (+{:.0}%)",
            tr("wisp.mods.saturation.level", "Saturation"),
            STEP * 100.0
        ));
        buttons.push(format!(
            "{} (−{:.0}%)",
            tr("wisp.mods.saturation.lower", "Lower"),
            STEP * 100.0
        ));
        buttons.push(format!(
            "{}: 100%",
            tr("wisp.mods.saturation.reset", "Reset")
        ));
    }

    /// Button `button` of its page was clicked.
    pub(super) fn saturation_settings_click(&mut self, id: &str, button: usize) {
        let Some(m) = self
            .saturation_module
            .as_mut()
            .filter(|m| m.definition.id == id)
        else {
            return;
        };
        let level = m.config.level;
        // Whole steps, so that repeated clicks don't drift off 100%.
        let steps = (level / STEP).round();
        let max = (MAX_SATURATION / STEP).round();
        let next = match button {
            0 if steps >= max => 0.0,
            0 => steps + 1.0,
            1 if steps <= 0.0 => max,
            1 => steps - 1.0,
            2 => (1.0 / STEP).round(),
            _ => return,
        };
        let c = SaturationConfig {
            level: (next * STEP).clamp(0.0, MAX_SATURATION),
        };
        match amod::save_saturation_config(&Self::game_dir(), id, &c) {
            Ok(()) => m.config = c,
            Err(e) => log::warn!("Wisp: saturation not saved: {e}"),
        }
        self.apply_saturation();
    }
}
