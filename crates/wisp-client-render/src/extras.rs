//! Wisp's optional extras (minimap, lighting, inventory tools): their
//! settings, kept in `wisp-extras.txt` next to `options.txt` so that file
//! stays exactly vanilla's, and the logic behind them. Every extra is off by
//! default; see `docs/extras.md`. Wisp's own switches outside the Extras page
//! (No AI, Agent Control, Discord Rich Presence) are kept here too.
use std::{
    collections::{BTreeMap, VecDeque},
    fs,
    path::Path,
};

pub mod features;

pub const FILE: &str = "wisp-extras.txt";
/// The name the options screen uses while the sort key waits for a key.
pub const SORT_KEY: &str = "wisp.sort";
/// The 3D skin layers line, here and in the `options.txt` that held it first.
const SKIN_LAYERS_KEY: &str = "threeDSkinLayers";

/// The minimap's sizes in GUI pixels, and its zooms in blocks per pixel.
pub const MINIMAP_SIZES: [(u8, &str); 3] = [(64, "Small"), (96, "Medium"), (128, "Large")];
pub const MINIMAP_ZOOMS: [f32; 4] = [0.5, 1.0, 2.0, 4.0];

/// A client module: an on/off extra that needs no settings of its own. Each is one row of
/// [`MODULES`], one `key:true|false` line in `wisp-extras.txt` and one switch on the Extras
/// page, under its `header`; all are off by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Module {
    /// The line's key in `wisp-extras.txt` and the launcher's feature id.
    pub key: &'static str,
    /// Language keys of the caption and the tooltip (`wisp.module.<key>[.tooltip]`).
    pub caption_key: &'static str,
    pub description_key: &'static str,
    /// The English caption and tooltip, the fallbacks of the language keys.
    pub caption: &'static str,
    pub description: &'static str,
    /// The Extras page header (a language key) the switch sits under.
    pub header: &'static str,
}
macro_rules! module {
    ($key:literal, $header:literal, $caption:literal, $description:literal) => {
        Module {
            key: $key,
            caption_key: concat!("wisp.module.", $key),
            description_key: concat!("wisp.module.", $key, ".tooltip"),
            caption: $caption,
            description: $description,
            header: concat!("wisp.extras.header.", $header),
        }
    };
}
/// Every client module, in the Extras page's order.
pub const MODULES: &[Module] = &[
    module!("hud_fps", "hud_info", "FPS", "Shows your frame rate."),
    module!(
        "hud_coords",
        "hud_info",
        "Coordinates",
        "Shows your position, and the way you face."
    ),
    module!(
        "hud_keystrokes",
        "hud_info",
        "Keystrokes",
        "Shows W, A, S, D, the mouse buttons and the space bar lighting up as you press them."
    ),
    module!(
        "hud_cps",
        "hud_info",
        "CPS",
        "Shows your left and right clicks per second."
    ),
    module!(
        "hud_ping",
        "hud_info",
        "Ping",
        "Shows your latency to the server, as the player list reports it."
    ),
    module!(
        "hud_direction",
        "hud_info",
        "Direction",
        "Shows the compass direction you face and your yaw."
    ),
    module!(
        "hud_biome",
        "hud_info",
        "Biome",
        "Shows the biome you stand in."
    ),
    module!(
        "hud_server",
        "hud_info",
        "Server",
        "Shows the server address, or Singleplayer."
    ),
    module!(
        "hud_speed",
        "hud_info",
        "Speed",
        "Shows your horizontal speed in blocks per second."
    ),
    module!(
        "hud_clock",
        "hud_info",
        "Clock",
        "Shows your computer's local time."
    ),
    module!(
        "hud_day_time",
        "hud_info",
        "Day Time",
        "Shows the in-game time of day and the day number."
    ),
    module!(
        "hud_weather",
        "hud_info",
        "Weather",
        "Shows clear, rain or thunder."
    ),
    module!(
        "hud_effects",
        "hud_info",
        "Potion Effects",
        "Lists your status effects with their level and time left."
    ),
    module!(
        "hud_durability",
        "hud_info",
        "Item Durability",
        "Shows the durability left on the item in your hand."
    ),
    module!(
        "hud_arrows",
        "hud_info",
        "Arrow Count",
        "Shows how many arrows you carry while holding a bow or crossbow."
    ),
    module!(
        "always_day",
        "visual",
        "Always Day",
        "Draws the sky and light at noon whatever the time. Only you see it: the world's time, mobs and the server are unchanged."
    ),
    module!(
        "item_physics",
        "visual",
        "Item Physics",
        "Dropped items lie flat on the ground instead of floating and spinning; blocks stand still. Only you see it."
    ),
    module!(
        "arrow_trails",
        "visual",
        "Arrow Trails",
        "Flying arrows leave a trail of glowing sparks. Only you see it."
    ),
    module!(
        "target_crosshair",
        "visual",
        "Target Crosshair",
        "The crosshair turns red while it is on a mob or player you can hit."
    ),
    module!(
        "wavy_capes",
        "visual",
        "Wavy Capes",
        "Capes bend and wave in the wind as you move, instead of swinging as one stiff board. Only you see it."
    ),
    module!(
        "freelook",
        "visual",
        "Freelook",
        "Hold Left Alt to look around your character in third person without turning it."
    ),
    module!(
        "health_indicators",
        "combat",
        "Health Indicators",
        "Shows the health of mobs and players near you above their heads."
    ),
    module!(
        "damage_numbers",
        "combat",
        "Damage Numbers",
        "Shows how much damage a mob or player takes, or heals, as a number that rises from it."
    ),
    module!(
        "tnt_timer",
        "combat",
        "TNT Timer",
        "Shows the seconds left on lit TNT above it."
    ),
    module!(
        "hit_info",
        "combat",
        "Hit Info",
        "Shows the reach of your last hit and your combo: hits in a row, each within two seconds of the last."
    ),
    module!(
        "item_highlighter",
        "combat",
        "Item Highlighter",
        "Dropped items glow with an outline in their rarity's colour, so you see them through walls."
    ),
    module!(
        "chat_highlights",
        "utility",
        "Chat Highlights",
        "A message that names you gets a gold bar and a ping."
    ),
    module!(
        "chat_peek",
        "utility",
        "Chat Peek",
        "Hold H to see the chat history without opening the chat."
    ),
    module!(
        "waypoints",
        "utility",
        "Waypoints",
        "Mark places with /wp add <name> (also remove, list, clear). Each shows through walls with its distance, per world and dimension."
    ),
    module!(
        "inventory_search",
        "utility",
        "Inventory Search",
        "A search box over the inventory and chests: items that don't match what you type are dimmed."
    ),
];
pub const MODULE_COUNT: usize = MODULES.len();

/// The HUD editor's scales for the Extras panels, its text colours (`None`: each line's own) and
/// its background opacities in percent.
pub const HUD_SCALES: [f32; 6] = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0];
pub const HUD_COLORS: [(Option<u32>, &str); 7] = [
    (None, "Default"),
    (Some(0xFF_FFFF), "White"),
    (Some(0xFF_D75E), "Gold"),
    (Some(0x5E_E0FF), "Aqua"),
    (Some(0x7D_FF7D), "Green"),
    (Some(0xFF_7D7D), "Red"),
    (Some(0xD2_9BFF), "Purple"),
];
pub const HUD_BACKGROUNDS: [u8; 5] = [0, 25, 47, 75, 100];
/// A panel the HUD editor moves: the information lines, or Armor Status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudPanel {
    Info = 0,
    Armor = 1,
}
fn parse_pos(value: &str) -> Option<(f32, f32)> {
    let (x, y) = value.split_once(',')?;
    let (x, y) = (x.trim().parse::<f32>().ok()?, y.trim().parse::<f32>().ok()?);
    (x.is_finite() && y.is_finite()).then(|| (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)))
}
fn pos_text(pos: Option<(f32, f32)>) -> String {
    pos.map_or_else(|| "auto".to_owned(), |(x, y)| format!("{x:.4},{y:.4}"))
}
/// The index of the module with this key.
pub fn module_index(key: &str) -> Option<usize> {
    MODULES.iter().position(|m| m.key == key)
}

/// A screen corner for an overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}
impl Corner {
    pub const ALL: [Corner; 4] = [
        Corner::TopLeft,
        Corner::TopRight,
        Corner::BottomLeft,
        Corner::BottomRight,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Corner::TopLeft => "top_left",
            Corner::TopRight => "top_right",
            Corner::BottomLeft => "bottom_left",
            Corner::BottomRight => "bottom_right",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Corner::TopLeft => "Top left",
            Corner::TopRight => "Top right",
            Corner::BottomLeft => "Bottom left",
            Corner::BottomRight => "Bottom right",
        }
    }
    fn parse(s: &str, default: Corner) -> Corner {
        Self::ALL
            .into_iter()
            .find(|c| c.name() == s)
            .unwrap_or(default)
    }
    pub fn top(self) -> bool {
        matches!(self, Corner::TopLeft | Corner::TopRight)
    }
    pub fn left(self) -> bool {
        matches!(self, Corner::TopLeft | Corner::BottomLeft)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Extras {
    /// The Select Resource Packs screen's Add button, which browses
    /// Modrinth. Off by default: it is Wisp's own and the screen is
    /// otherwise vanilla's (tools/test_pack_screen_parity.py).
    pub pack_browser: bool,
    /// How the title screen and Wisp's own screens look (`menuStyle`): Wisp's home screen (the
    /// default), the same in Wisp Christmas, or Minecraft's own title screen.
    pub menu_style: MenuStyle,
    pub apple_skin: bool,
    pub smart_f3: bool,
    pub shulker_preview: bool,
    pub armor_status: bool,
    pub mod_menu: bool,
    pub fast_items: bool,
    pub hitboxes: bool,
    pub wisp_hud: bool,
    pub fullbright: bool,
    /// Held, dropped and burning light sources light their surroundings (`dynamic_light`).
    pub dynamic_lights: bool,
    pub zoom: bool,
    /// A vanilla key name (`key.keyboard.z`).
    pub zoom_key: String,
    /// The zoom the key starts at.
    pub zoom_level: u8,
    /// Ease through vanilla's FOV easing (as the spyglass does).
    pub zoom_smooth: bool,
    /// Divide mouse turning by the zoom.
    pub zoom_sensitivity: bool,
    /// Far terrain a zoom magnifies is planned finer, so a spyglass does not
    /// show the coarse cells it was given for an unzoomed screen
    /// (`lod::Aim`). Costs far tiles while the zoom is held and gives them
    /// back after, and does nothing at all unless far terrain is on
    /// (`lodDistance`) and the view is actually zoomed. Off by default until
    /// a measurement shows the extra tiles land while the zoom is still held.
    pub lod_zoom_detail: bool,
    /// Wisp's built-in FPS counter reuses the original saved preference.
    pub fps: bool,
    pub fps_corner: Corner,
    /// Also show the minimum and 1% low.
    pub fps_lows: bool,
    pub keystrokes: bool,
    pub keystrokes_corner: Corner,
    /// Clicks per second under the mouse buttons.
    pub keystrokes_cps: bool,
    /// The official mods once installed for the extras they replace, by mod
    /// id (`movedToMods`).
    pub moved: Vec<String>,
    pub minimap: bool,
    pub minimap_corner: Corner,
    /// Side in GUI pixels (`MINIMAP_SIZES`).
    pub minimap_size: u8,
    pub minimap_round: bool,
    /// Blocks per pixel (`MINIMAP_ZOOMS`).
    pub minimap_zoom: f32,
    /// Turn with the player (forward up) instead of north up.
    pub minimap_rotate: bool,
    /// Retry lost multiplayer connections (`reconnect`).
    pub auto_reconnect: bool,
    /// Positional sounds leave a few static sound channels free for UI sounds
    /// and others played to the listener (`sound_engine::HEARD_RESERVE`).
    pub ui_sound_reserve: bool,
    /// The player's own name tag over its model in third person.
    pub own_name_tag: bool,
    /// No particles from breaking or mining a block (other particles stay).
    pub hide_block_particles: bool,
    /// Mouse Tweaks-style drags in the inventory and storage containers.
    pub mouse_tweaks: bool,
    /// With them, the wheel over a slot moves its items one at a time.
    pub mouse_tweaks_wheel: bool,
    /// Sort buttons on the inventory and chest-like containers.
    pub sort: bool,
    /// A vanilla key name: sorts the part under the cursor.
    pub sort_key: String,
    /// A new chat line slides in from the left while it fades in (`Chat::layout`).
    pub chat_animation: bool,
    /// The indicator bar at the left of a chat line (on by default, as vanilla).
    pub chat_indicator: bool,
    /// No AI: every AI feature hidden and off (`wisp_core::no_ai`; the launcher writes it too).
    pub no_ai: bool,
    /// Agents may control the game the player starts: it opens its control socket for
    /// wisp-ctl and MCP clients (off by default; an agent's own launch always opens it).
    pub agent_control: bool,
    /// F3+R and F3+E start/stop a repro recording and write its bundle (off by
    /// default: a recording copies the world).
    pub repro_keys: bool,
    /// "Playing Wisp" on the player's Discord profile (`discord_presence`; on by default).
    pub discord_presence: bool,
    /// Another controller can join P1's world (`splitscreen`, off by default).
    pub splitscreen: bool,
    /// Two players in one window: 0 auto (side by side when wider than tall), 1 side by side,
    /// 2 top and bottom (`splitscreenTwo`).
    pub splitscreen_two: u8,
    /// Three players on a screen: 0 one wide on top, 1 one tall on the left, 2 side by side
    /// (`splitscreenThree`).
    pub splitscreen_three: u8,
    /// Splitscreen: each player's name in the corner of their view (`splitscreenNames`).
    pub splitscreen_names: bool,
    /// The wheel over a cycle button in the settings changes it (`CycleButton.mouseScrolled`,
    /// on by default as vanilla); off, the wheel only scrolls the list.
    pub wheel_cycles_settings: bool,
    /// The built-in music tracks the Music page turned off (sound ids): they
    /// leave every pool they play in (`musicOff`, empty by default: vanilla's
    /// random selection).
    pub music_off: Vec<String>,
    /// The Music page: the Music... button on Music & Sounds, playing a
    /// built-in track and leaving the off ones out (`musicPage`, off by
    /// default: vanilla plays exactly as before).
    pub music_page: bool,
    /// Cosmetics (`wisp_cosmetics`, off unless enabled), the lines `wisp_cosmetics::prefs`
    /// shares with the launcher's Wardrobe: Show my cosmetics (the account's, sent to the service;
    /// on by default), how much of other players' to show (all by default), and their auras and
    /// trails (off by default).
    pub cosmetics_mine: bool,
    pub cosmetics_others: wisp_cosmetics::prefs::Others,
    pub cosmetics_auras: bool,
    /// Other Wisp players near you see your emotes (`emotesShared`, on by default; needs the
    /// cosmetics service).
    pub emotes_shared: bool,
    /// 3D skin layers (`threeDSkinLayers`, Options → Skin Customization): each
    /// painted texel of a player's outer layer drawn as a slab
    /// (`wisp_client::mobs::skin_layers`).
    pub three_d_skin_layers: bool,
    /// The client modules' switches, by [`MODULES`] index.
    pub modules: [bool; MODULE_COUNT],
    /// The HUD editor: where the information panel and Armor Status sit, as fractions of the
    /// screen (`None`: their corner), their scale, text colour (`None`: each line's own) and
    /// background opacity in percent.
    pub hud_info_pos: Option<(f32, f32)>,
    pub hud_armor_pos: Option<(f32, f32)>,
    pub hud_scale: f32,
    pub hud_color: Option<u32>,
    pub hud_background: u8,
    /// The Wisp Menu's settings of each feature, by `<feature>.<setting>`
    /// (`opt.<feature>.<setting>` lines, `features`).
    pub options: BTreeMap<String, String>,
}
impl Default for Extras {
    fn default() -> Self {
        Self {
            pack_browser: false,
            menu_style: MenuStyle::Wisp,
            apple_skin: false,
            smart_f3: false,
            shulker_preview: false,
            armor_status: false,
            mod_menu: false,
            fast_items: false,
            hitboxes: false,
            wisp_hud: false,
            fullbright: false,
            dynamic_lights: false,
            zoom: false,
            zoom_key: "key.keyboard.z".into(),
            zoom_level: 4,
            zoom_smooth: true,
            zoom_sensitivity: true,
            lod_zoom_detail: false,
            fps: false,
            fps_corner: Corner::TopLeft,
            fps_lows: false,
            keystrokes: false,
            keystrokes_corner: Corner::TopLeft,
            keystrokes_cps: true,
            moved: Vec::new(),
            minimap: false,
            minimap_corner: Corner::TopRight,
            minimap_size: 96,
            minimap_round: false,
            minimap_zoom: 1.0,
            minimap_rotate: false,
            auto_reconnect: false,
            ui_sound_reserve: false,
            own_name_tag: false,
            hide_block_particles: false,
            mouse_tweaks: false,
            mouse_tweaks_wheel: true,
            sort: false,
            sort_key: "key.keyboard.unknown".into(),
            chat_animation: false,
            chat_indicator: true,
            no_ai: false,
            agent_control: false,
            repro_keys: false,
            discord_presence: true,
            splitscreen: false,
            splitscreen_two: 0,
            splitscreen_three: 0,
            splitscreen_names: true,
            wheel_cycles_settings: true,
            music_off: Vec::new(),
            music_page: false,
            cosmetics_mine: true,
            cosmetics_others: wisp_cosmetics::prefs::Others::Shown,
            cosmetics_auras: false,
            emotes_shared: true,
            three_d_skin_layers: false,
            modules: [false; MODULE_COUNT],
            hud_info_pos: None,
            hud_armor_pos: None,
            hud_scale: 1.0,
            hud_color: None,
            hud_background: 47,
            options: BTreeMap::new(),
        }
    }
}
fn bool_text(v: bool) -> &'static str {
    if v { "true" } else { "false" }
}
impl Extras {
    pub fn load(dir: &Path) -> Self {
        fs::read_to_string(dir.join(FILE))
            .map(|t| Self::parse(&t))
            .unwrap_or_default()
    }
    pub fn parse(text: &str) -> Self {
        let mut e = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            let value = value.trim();
            let flag = |d: bool| match value {
                "true" => true,
                "false" => false,
                _ => d,
            };
            match key.trim() {
                "packBrowser" => e.pack_browser = flag(e.pack_browser),
                "apple_skin" => e.apple_skin = flag(e.apple_skin),
                "smart_f3" => e.smart_f3 = flag(e.smart_f3),
                "shulker_preview" => e.shulker_preview = flag(e.shulker_preview),
                "armor_status" => e.armor_status = flag(e.armor_status),
                "mod_menu" => e.mod_menu = flag(e.mod_menu),
                "fast_items" => e.fast_items = flag(e.fast_items),
                "hitboxes" => e.hitboxes = flag(e.hitboxes),
                "wisp_hud" => e.wisp_hud = flag(e.wisp_hud),
                "fullbright" => e.fullbright = flag(e.fullbright),
                "dynamicLights" => e.dynamic_lights = flag(e.dynamic_lights),
                "zoom" => e.zoom = flag(e.zoom),
                "zoomKey" if value.starts_with("key.") => e.zoom_key = value.to_owned(),
                "zoomLevel" => {
                    if let Ok(v) = value.parse::<u8>() {
                        e.zoom_level = v.clamp(2, 10);
                    }
                }
                "zoomSmooth" => e.zoom_smooth = flag(e.zoom_smooth),
                "zoomSensitivity" => e.zoom_sensitivity = flag(e.zoom_sensitivity),
                "lodZoomDetail" => e.lod_zoom_detail = flag(e.lod_zoom_detail),
                "fps" => e.fps = flag(e.fps),
                "fpsCorner" => e.fps_corner = Corner::parse(value, e.fps_corner),
                "fpsLows" => e.fps_lows = flag(e.fps_lows),
                "keystrokes" => e.keystrokes = flag(e.keystrokes),
                "keystrokesCorner" => {
                    e.keystrokes_corner = Corner::parse(value, e.keystrokes_corner)
                }
                "keystrokesCps" => e.keystrokes_cps = flag(e.keystrokes_cps),
                "movedToMods" => {
                    e.moved = value
                        .split(',')
                        .map(str::trim)
                        .filter(|id| !id.is_empty())
                        .map(str::to_owned)
                        .collect()
                }
                "minimap" => e.minimap = flag(e.minimap),
                "minimapCorner" => e.minimap_corner = Corner::parse(value, e.minimap_corner),
                "minimapSize" => {
                    if let Some(&(v, _)) = MINIMAP_SIZES.iter().find(|s| s.0.to_string() == value) {
                        e.minimap_size = v;
                    }
                }
                "minimapShape" => e.minimap_round = value == "round",
                "minimapZoom" => {
                    if let Some(&z) = MINIMAP_ZOOMS.iter().find(|z| z.to_string() == value) {
                        e.minimap_zoom = z;
                    }
                }
                "minimapRotate" => e.minimap_rotate = flag(e.minimap_rotate),
                "autoReconnect" => e.auto_reconnect = flag(e.auto_reconnect),
                "uiSoundReserve" => e.ui_sound_reserve = flag(e.ui_sound_reserve),
                "ownNameTag" => e.own_name_tag = flag(e.own_name_tag),
                "hideBlockParticles" => e.hide_block_particles = flag(e.hide_block_particles),
                "mouseTweaks" => e.mouse_tweaks = flag(e.mouse_tweaks),
                "mouseTweaksWheel" => e.mouse_tweaks_wheel = flag(e.mouse_tweaks_wheel),
                "sort" => e.sort = flag(e.sort),
                "sortKey" if value.starts_with("key.") => e.sort_key = value.to_owned(),
                "chatAnimation" => e.chat_animation = flag(e.chat_animation),
                "chatIndicator" => e.chat_indicator = flag(e.chat_indicator),
                wisp_core::no_ai::KEY => e.no_ai = flag(e.no_ai),
                "agentControl" => e.agent_control = flag(e.agent_control),
                "reproKeys" => e.repro_keys = flag(e.repro_keys),
                "discordPresence" => e.discord_presence = flag(e.discord_presence),
                "menuStyle" => e.menu_style = MenuStyle::from_name(value).unwrap_or(e.menu_style),
                // 0.22.0 wrote the Minecraft look as a switch.
                "vanillaMenus" if flag(false) => e.menu_style = MenuStyle::Minecraft,
                "splitscreen" => e.splitscreen = flag(e.splitscreen),
                "splitscreenTwo" => e.splitscreen_two = value.parse().unwrap_or(0).min(2),
                "splitscreenThree" => e.splitscreen_three = value.parse().unwrap_or(0).min(2),
                "splitscreenNames" => e.splitscreen_names = flag(e.splitscreen_names),
                "wheelCyclesSettings" => e.wheel_cycles_settings = flag(e.wheel_cycles_settings),
                "musicOff" => {
                    e.music_off = value
                        .split(',')
                        .map(str::trim)
                        .filter(|id| !id.is_empty())
                        .map(str::to_owned)
                        .collect()
                }
                "musicPage" => e.music_page = flag(e.music_page),
                "cosmeticsMine" => e.cosmetics_mine = flag(e.cosmetics_mine),
                "cosmeticsOthers" => {
                    e.cosmetics_others =
                        wisp_cosmetics::prefs::Others::parse(value).unwrap_or(e.cosmetics_others)
                }
                "cosmeticsAuras" => e.cosmetics_auras = flag(e.cosmetics_auras),
                "emotesShared" => e.emotes_shared = flag(e.emotes_shared),
                SKIN_LAYERS_KEY => e.three_d_skin_layers = flag(e.three_d_skin_layers),
                "hudInfoPos" => e.hud_info_pos = parse_pos(value),
                "hudArmorPos" => e.hud_armor_pos = parse_pos(value),
                "hudScale" => {
                    if let Some(&s) = HUD_SCALES.iter().find(|s| s.to_string() == value) {
                        e.hud_scale = s;
                    }
                }
                "hudColor" => {
                    e.hud_color = u32::from_str_radix(value, 16)
                        .ok()
                        .filter(|c| HUD_COLORS.iter().any(|(k, _)| *k == Some(*c)));
                }
                "hudBackground" => {
                    if let Ok(v) = value.parse::<u8>()
                        && HUD_BACKGROUNDS.contains(&v)
                    {
                        e.hud_background = v;
                    }
                }
                other if other.starts_with("opt.") => {
                    e.options
                        .insert(other["opt.".len()..].to_owned(), value.to_owned());
                }
                other => {
                    if let Some(i) = module_index(other) {
                        e.modules[i] = flag(e.modules[i]);
                    }
                }
            }
        }
        e
    }
    /// Whether the client module `key` is on (false for an unknown key).
    pub fn module(&self, key: &str) -> bool {
        module_index(key).is_some_and(|i| self.modules[i])
    }
    pub fn serialize(&self) -> String {
        let mut text = self.serialize_fields();
        for (m, on) in MODULES.iter().zip(self.modules) {
            text.push_str(&format!("{}:{}\n", m.key, bool_text(on)));
        }
        text.push_str(&format!(
            "hudInfoPos:{}\nhudArmorPos:{}\nhudScale:{}\nhudColor:{}\nhudBackground:{}\n",
            pos_text(self.hud_info_pos),
            pos_text(self.hud_armor_pos),
            self.hud_scale,
            self.hud_color
                .map_or_else(|| "default".to_owned(), |c| format!("{c:06x}")),
            self.hud_background,
        ));
        for (k, v) in &self.options {
            text.push_str(&format!(
                "opt.{k}:{v}
"
            ));
        }
        text
    }
    fn serialize_fields(&self) -> String {
        format!(
            "apple_skin:{}\nsmart_f3:{}\nshulker_preview:{}\narmor_status:{}\nmod_menu:{}\nfast_items:{}\nhitboxes:{}\nwisp_hud:{}\npackBrowser:{}\nfullbright:{}\ndynamicLights:{}\nzoom:{}\nzoomKey:{}\nzoomLevel:{}\nzoomSmooth:{}\nzoomSensitivity:{}\nlodZoomDetail:{}\nfps:{}\nfpsCorner:{}\nfpsLows:{}\nkeystrokes:{}\nkeystrokesCorner:{}\nkeystrokesCps:{}\nmovedToMods:{}\nminimap:{}\nminimapCorner:{}\nminimapSize:{}\nminimapShape:{}\nminimapZoom:{}\nminimapRotate:{}\nautoReconnect:{}\nuiSoundReserve:{}\nownNameTag:{}\nhideBlockParticles:{}\nmouseTweaks:{}\nmouseTweaksWheel:{}\nsort:{}\nsortKey:{}\nchatAnimation:{}\nchatIndicator:{}\n{}:{}\nagentControl:{}\nreproKeys:{}\ndiscordPresence:{}\nsplitscreen:{}\nsplitscreenTwo:{}\nsplitscreenThree:{}\nsplitscreenNames:{}\nwheelCyclesSettings:{}\nmusicOff:{}\nmusicPage:{}\ncosmeticsMine:{}\ncosmeticsOthers:{}\ncosmeticsAuras:{}\nemotesShared:{}\nmenuStyle:{}\n{}:{}\n",
            bool_text(self.apple_skin),
            bool_text(self.smart_f3),
            bool_text(self.shulker_preview),
            bool_text(self.armor_status),
            bool_text(self.mod_menu),
            bool_text(self.fast_items),
            bool_text(self.hitboxes),
            bool_text(self.wisp_hud),
            bool_text(self.pack_browser),
            bool_text(self.fullbright),
            bool_text(self.dynamic_lights),
            bool_text(self.zoom),
            self.zoom_key,
            self.zoom_level,
            bool_text(self.zoom_smooth),
            bool_text(self.zoom_sensitivity),
            bool_text(self.lod_zoom_detail),
            bool_text(self.fps),
            self.fps_corner.name(),
            bool_text(self.fps_lows),
            bool_text(self.keystrokes),
            self.keystrokes_corner.name(),
            bool_text(self.keystrokes_cps),
            self.moved.join(","),
            bool_text(self.minimap),
            self.minimap_corner.name(),
            self.minimap_size,
            if self.minimap_round {
                "round"
            } else {
                "square"
            },
            self.minimap_zoom,
            bool_text(self.minimap_rotate),
            bool_text(self.auto_reconnect),
            bool_text(self.ui_sound_reserve),
            bool_text(self.own_name_tag),
            bool_text(self.hide_block_particles),
            bool_text(self.mouse_tweaks),
            bool_text(self.mouse_tweaks_wheel),
            bool_text(self.sort),
            self.sort_key,
            bool_text(self.chat_animation),
            bool_text(self.chat_indicator),
            wisp_core::no_ai::KEY,
            bool_text(self.no_ai),
            bool_text(self.agent_control),
            bool_text(self.repro_keys),
            bool_text(self.discord_presence),
            bool_text(self.splitscreen),
            self.splitscreen_two,
            self.splitscreen_three,
            bool_text(self.splitscreen_names),
            bool_text(self.wheel_cycles_settings),
            self.music_off.join(","),
            bool_text(self.music_page),
            bool_text(self.cosmetics_mine),
            self.cosmetics_others.name(),
            bool_text(self.cosmetics_auras),
            bool_text(self.emotes_shared),
            self.menu_style.name(),
            SKIN_LAYERS_KEY,
            bool_text(self.three_d_skin_layers),
        )
    }
    /// Adopts the settings `options.txt` held before they moved here, while
    /// this file (`own`) has no line of its own: 3D skin layers was an
    /// `options.txt` line. Vanilla's `Options.save` drops lines it doesn't
    /// know, so it is read there once, the first start after the update.
    pub fn read_old_options(&mut self, own: &str, options_txt: &str) {
        fn line(text: &str) -> Option<&str> {
            text.lines().find_map(|l| {
                l.split_once(':')
                    .filter(|(key, _)| *key == SKIN_LAYERS_KEY)
                    .map(|(_, value)| value)
            })
        }
        if line(own).is_none()
            && let Some(value) = line(options_txt)
        {
            self.three_d_skin_layers = value == "true";
        }
    }
    /// Binds the extra key `name` (`SORT_KEY`); false for
    /// another name (a vanilla mapping).
    pub fn set_key(&mut self, name: &str, value: String) -> bool {
        match name {
            SORT_KEY => self.sort_key = value,
            _ => return false,
        }
        true
    }
    /// Written only once something differs from the defaults, so a vanilla
    /// setup gains no file.
    pub fn save(&self, dir: &Path) {
        let path = dir.join(FILE);
        if *self == Self::default() && !path.exists() {
            return;
        }
        let _ = fs::write(path, self.serialize());
    }
}

/// The field-of-view modifier target `Camera.tickFov` eases toward: vanilla's
/// (`getFieldOfViewModifier`) divided by a mod's zoom (`native_zoom`). A
/// zoom of 1 leaves it as is.
pub fn fov_target(vanilla: f32, zoom: f32) -> f32 {
    if zoom == 1.0 { vanilla } else { vanilla / zoom }
}
/// Frame times over the last few seconds: frames per second, the minimum
/// and the 1% low, recomputed twice a second.
pub struct FpsCounter {
    /// (end time in seconds, frame milliseconds), oldest first.
    frames: VecDeque<(f64, f32)>,
    shown: FpsReading,
    computed_at: f64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FpsReading {
    pub fps: u32,
    pub min: u32,
    pub low: u32,
}
/// Seconds the minimum and 1% low look back.
const LOW_WINDOW: f64 = 5.0;
impl Default for FpsCounter {
    fn default() -> Self {
        Self {
            frames: VecDeque::new(),
            shown: FpsReading::default(),
            computed_at: f64::NEG_INFINITY,
        }
    }
}
impl FpsCounter {
    /// A frame that ended at `now` (seconds) and took `ms`.
    pub fn record(&mut self, now: f64, ms: f32) {
        self.frames.push_back((now, ms));
        while self
            .frames
            .front()
            .is_some_and(|&(t, _)| now - t > LOW_WINDOW)
        {
            self.frames.pop_front();
        }
        if now - self.computed_at >= 0.5 {
            self.computed_at = now;
            self.shown = self.compute(now);
        }
    }
    fn compute(&self, now: f64) -> FpsReading {
        let fps = self.frames.iter().filter(|&&(t, _)| now - t < 1.0).count() as u32;
        let mut times: Vec<f32> = self.frames.iter().map(|f| f.1).collect();
        if times.is_empty() {
            return FpsReading::default();
        }
        times.sort_by(|a, b| b.total_cmp(a));
        let to_fps = |ms: f32| (1000.0 / ms.max(0.001)).round() as u32;
        // The 1% low: the frame rate of the 99th percentile frame time.
        let low = times[(times.len() - 1) / 100];
        FpsReading {
            fps,
            min: to_fps(times[0]),
            low: to_fps(low),
        }
    }
    pub fn reading(&self) -> FpsReading {
        self.shown
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// Clicks of one button in the last second.
#[derive(Default)]
pub struct Cps {
    clicks: VecDeque<f64>,
}
impl Cps {
    pub fn click(&mut self, now: f64) {
        self.clicks.push_back(now);
        self.forget(now);
    }
    fn forget(&mut self, now: f64) {
        while self.clicks.front().is_some_and(|&t| now - t >= 1.0) {
            self.clicks.pop_front();
        }
    }
    /// The clicks in the last second, without forgetting the older ones.
    pub fn recent(&self, now: f64) -> usize {
        self.clicks.iter().filter(|&&t| now - t < 1.0).count()
    }
    pub fn per_second(&mut self, now: f64) -> usize {
        self.forget(now);
        self.clicks.len()
    }
}
/// Two players sharing a window (`splitscreen_two`): halves this way.
pub const SPLIT_TWO: [&str; 3] = ["Auto", "Side by side", "Top and bottom"];
/// Three players sharing a window (`splitscreen_three`).
pub const SPLIT_THREE: [&str; 3] = ["One wide on top", "One tall on the left", "Side by side"];

/// How the title screen and Wisp's own screens look (Wisp Settings › Menu style).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuStyle {
    /// Wisp's home screen.
    #[default]
    Wisp,
    /// Wisp's home screen and Wisp Menu with snow, fairy lights, a Santa hat and red accents.
    Christmas,
    /// Minecraft's own title screen and panorama.
    Minecraft,
}
impl MenuStyle {
    pub fn name(self) -> &'static str {
        match self {
            MenuStyle::Wisp => "wisp",
            MenuStyle::Christmas => "christmas",
            MenuStyle::Minecraft => "minecraft",
        }
    }
    pub fn from_name(name: &str) -> Option<Self> {
        [MenuStyle::Wisp, MenuStyle::Christmas, MenuStyle::Minecraft]
            .into_iter()
            .find(|m| m.name() == name)
    }
    /// The next style a click on the button picks.
    pub fn next(self) -> Self {
        match self {
            MenuStyle::Wisp => MenuStyle::Christmas,
            MenuStyle::Christmas => MenuStyle::Minecraft,
            MenuStyle::Minecraft => MenuStyle::Wisp,
        }
    }
}

/// The settings the Extras page shows, one per row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Fps,
    AppleSkin,
    SmartF3,
    ShulkerPreview,
    ArmorStatus,
    ModMenu,
    FastItems,
    Hitboxes,
    WispHud,
    Fullbright,
    DynamicLights,
    OwnNameTag,
    HideBlockParticles,
    AutoReconnect,
    UiSoundReserve,
    /// The Music... page on Music & Sounds (`Music page`).
    MusicPage,
    MouseTweaks,
    MouseTweaksWheel,
    Sort,
    SortKey,
    /// A new chat line slides in and fades in (`Chat::layout`).
    ChatAnimation,
    /// The coloured bar at the left of a chat line.
    ChatIndicator,
    /// Not on the Extras page: Wisp Settings shows No AI, its AI Agent page Agent Control.
    NoAi,
    AgentControl,
    /// On the Wisp Settings page.
    DiscordPresence,
    /// On the Wisp Settings page: Wisp's home screen or Minecraft's title screen.
    MenuStyle,
    /// On the AI Agent page, next to Agent Control: the F3 recording shortcuts.
    ReproKeys,
    /// On the Splitscreen settings page.
    Splitscreen,
    WheelCyclesSettings,
    /// The Select Resource Packs screen's Add button (Modrinth).
    PackBrowser,
    /// Shown only while cosmetics are enabled (`wisp_cosmetics::enabled`).
    CosmeticsMine,
    CosmeticsOthers,
    CosmeticsAuras,
    /// A client module's switch, by [`MODULES`] index.
    Module(u8),
    /// "Edit HUD...": opens the HUD editor over the world.
    HudEditor,
}
/// The Extras page: headers (language keys) and items.
pub fn rows() -> Vec<Result<Item, &'static str>> {
    use Item::*;
    let mut rows = vec![
        Err("wisp.header.features"),
        Ok(HudEditor),
        Ok(Fps),
        Ok(AppleSkin),
        Ok(SmartF3),
        Ok(ShulkerPreview),
        Ok(ArmorStatus),
        Ok(ModMenu),
        Ok(FastItems),
        Ok(Hitboxes),
        Ok(WispHud),
        Err("wisp.extras.header.lighting"),
        Ok(Fullbright),
        Ok(DynamicLights),
        Err("wisp.extras.header.third_person"),
        Ok(OwnNameTag),
        Err("wisp.extras.header.particles"),
        Ok(HideBlockParticles),
        Err("wisp.extras.header.inventory"),
        Ok(MouseTweaks),
        Ok(MouseTweaksWheel),
        Ok(Sort),
        Ok(SortKey),
        Err("wisp.extras.header.chat"),
        Ok(ChatAnimation),
        Ok(ChatIndicator),
        Err("wisp.extras.header.multiplayer"),
        Ok(AutoReconnect),
        Err("wisp.extras.header.sound"),
        Ok(UiSoundReserve),
        Ok(MusicPage),
        Err("wisp.extras.header.menus"),
        Ok(WheelCyclesSettings),
        Ok(PackBrowser),
    ];

    if wisp_cosmetics::enabled() {
        rows.extend([
            Err("wisp.extras.header.cosmetics"),
            Ok(CosmeticsMine),
            Ok(CosmeticsOthers),
            Ok(CosmeticsAuras),
        ]);
    }
    rows
}
impl Item {
    /// The language key of the caption (`wisp.*`, assets/wisp/lang).
    pub fn caption_key(self) -> &'static str {
        match self {
            Item::Fps => "wisp.fps",
            Item::AppleSkin => "wisp.apple_skin",
            Item::SmartF3 => "wisp.smart_f3",
            Item::ShulkerPreview => "wisp.shulker_preview",
            Item::ArmorStatus => "wisp.armor_status",
            Item::ModMenu => "wisp.mod_menu",
            Item::FastItems => "wisp.fast_items",
            Item::Hitboxes => "wisp.hitboxes",
            Item::WispHud => "wisp.wisp_hud",
            Item::Fullbright => "wisp.extras.fullbright",
            Item::DynamicLights => "wisp.extras.dynamic_lights",
            Item::OwnNameTag => "wisp.extras.own_name_tag",
            Item::HideBlockParticles => "wisp.extras.hide_block_particles",
            Item::AutoReconnect => "wisp.extras.auto_reconnect",
            Item::UiSoundReserve => "wisp.extras.ui_sound_reserve",
            Item::MusicPage => "wisp.extras.music_page",
            Item::MouseTweaks => "wisp.extras.mouse_tweaks",
            Item::MouseTweaksWheel => "wisp.extras.mouse_tweaks_wheel",
            Item::Sort => "wisp.extras.sort",
            Item::SortKey => "wisp.extras.sort_key",
            Item::NoAi => "wisp.extras.no_ai",
            Item::AgentControl => "wisp.extras.agent_control",
            Item::ReproKeys => "wisp.extras.repro_keys",
            Item::DiscordPresence => "wisp.extras.discord_presence",
            Item::MenuStyle => "wisp.extras.menu_style",
            Item::Splitscreen => "wisp.extras.splitscreen",
            Item::ChatAnimation => "wisp.extras.chat_animation",
            Item::ChatIndicator => "wisp.extras.chat_indicator",
            Item::WheelCyclesSettings => "wisp.extras.wheel_cycles_settings",
            Item::PackBrowser => "wisp.extras.pack_browser",
            Item::CosmeticsMine => "wisp.extras.cosmetics_mine",
            Item::CosmeticsOthers => "wisp.extras.cosmetics_others",
            Item::CosmeticsAuras => "wisp.extras.cosmetics_auras",
            Item::Module(i) => MODULES[i as usize].caption_key,
            Item::HudEditor => "wisp.extras.hud_editor",
        }
    }
    /// The language key of the description shown as the row's tooltip.
    pub fn description_key(self) -> &'static str {
        match self {
            Item::Fps => "wisp.fps.tooltip",
            Item::AppleSkin => "wisp.apple_skin.tooltip",
            Item::SmartF3 => "wisp.smart_f3.tooltip",
            Item::ShulkerPreview => "wisp.shulker_preview.tooltip",
            Item::ArmorStatus => "wisp.armor_status.tooltip",
            Item::ModMenu => "wisp.mod_menu.tooltip",
            Item::FastItems => "wisp.fast_items.tooltip",
            Item::Hitboxes => "wisp.hitboxes.tooltip",
            Item::WispHud => "wisp.wisp_hud.tooltip",
            Item::Fullbright => "wisp.extras.fullbright.tooltip",
            Item::DynamicLights => "wisp.extras.dynamic_lights.tooltip",
            Item::OwnNameTag => "wisp.extras.own_name_tag.tooltip",
            Item::HideBlockParticles => "wisp.extras.hide_block_particles.tooltip",
            Item::AutoReconnect => "wisp.extras.auto_reconnect.tooltip",
            Item::UiSoundReserve => "wisp.extras.ui_sound_reserve.tooltip",
            Item::MusicPage => "wisp.extras.music_page.tooltip",
            Item::MouseTweaks => "wisp.extras.mouse_tweaks.tooltip",
            Item::MouseTweaksWheel => "wisp.extras.mouse_tweaks_wheel.tooltip",
            Item::Sort => "wisp.extras.sort.tooltip",
            Item::SortKey => "wisp.extras.sort_key.tooltip",
            Item::NoAi => "wisp.extras.no_ai.tooltip",
            Item::AgentControl => "wisp.extras.agent_control.tooltip",
            Item::ReproKeys => "wisp.extras.repro_keys.tooltip",
            Item::DiscordPresence => "wisp.extras.discord_presence.tooltip",
            Item::MenuStyle => "wisp.extras.menu_style.tooltip",
            Item::Splitscreen => "wisp.extras.splitscreen.tooltip",
            Item::ChatAnimation => "wisp.extras.chat_animation.tooltip",
            Item::ChatIndicator => "wisp.extras.chat_indicator.tooltip",
            Item::WheelCyclesSettings => "wisp.extras.wheel_cycles_settings.tooltip",
            Item::PackBrowser => "wisp.extras.pack_browser.tooltip",
            Item::CosmeticsMine => "wisp.extras.cosmetics_mine.tooltip",
            Item::CosmeticsOthers => "wisp.extras.cosmetics_others.tooltip",
            Item::CosmeticsAuras => "wisp.extras.cosmetics_auras.tooltip",
            Item::Module(i) => MODULES[i as usize].description_key,
            Item::HudEditor => "wisp.extras.hud_editor.tooltip",
        }
    }
    /// The caption in the current language (English when the key is missing).
    pub fn caption_text(self) -> String {
        crate::lang::get_or(self.caption_key(), self.caption())
    }
    /// The description in the current language (English when the key is missing).
    pub fn description_text(self) -> String {
        crate::lang::get_or(self.description_key(), self.description())
    }
    /// The English caption: the fallback of [`Item::caption_text`], and the text of
    /// `wisp.extras.*` in en_us.json.
    pub fn caption(self) -> &'static str {
        match self {
            Item::Fps => "FPS Counter",
            Item::AppleSkin => "Apple Skin",
            Item::SmartF3 => "SmartF3",
            Item::ShulkerPreview => "Shulker Preview",
            Item::ArmorStatus => "Armor Status",
            Item::ModMenu => "Mod Menu",
            Item::FastItems => "Fast Items",
            Item::Hitboxes => "Hitbox",
            Item::WispHud => "Wisp HUD",
            Item::Fullbright => "Fullbright",
            Item::DynamicLights => "Dynamic lights",
            Item::OwnNameTag => "Own name tag",
            Item::HideBlockParticles => "Hide block-break particles",
            Item::AutoReconnect => "Auto-reconnect",
            Item::UiSoundReserve => "Keep channels for UI sounds",
            Item::MusicPage => "Music page",
            Item::MouseTweaks => "Mouse Tweaks controls",
            Item::MouseTweaksWheel => "Scroll wheel moves items",
            Item::Sort => "Sort buttons",
            Item::SortKey => "Sort key",
            Item::ChatAnimation => "Smooth chat",
            Item::ChatIndicator => "Message indicator",
            Item::NoAi => "No AI",
            Item::AgentControl => "Agent Control",
            Item::ReproKeys => "Recording shortcuts",
            Item::DiscordPresence => "Discord Rich Presence",
            Item::MenuStyle => "Menu style",
            Item::Splitscreen => "Splitscreen",
            Item::WheelCyclesSettings => "Scroll wheel changes settings",
            Item::PackBrowser => "Resource pack browser",
            Item::CosmeticsMine => "My cosmetics",
            Item::CosmeticsOthers => "Other players' cosmetics",
            Item::CosmeticsAuras => "Others' auras and trails",
            Item::Module(i) => MODULES[i as usize].caption,
            Item::HudEditor => "Wisp Menu",
        }
    }
    /// The switch this setting belongs to: it does nothing while that is off.
    pub fn parent(self) -> Option<Item> {
        use Item::*;
        Some(match self {
            UiSoundReserve => return None,
            MouseTweaksWheel => MouseTweaks,
            SortKey => Sort,
            ChatIndicator => ChatAnimation,
            Fps | AppleSkin | SmartF3 | ShulkerPreview | ArmorStatus | ModMenu | FastItems
            | Hitboxes | WispHud | Fullbright | DynamicLights | OwnNameTag | HideBlockParticles
            | MouseTweaks | Sort | AutoReconnect | NoAi | AgentControl | ReproKeys
            | DiscordPresence | MenuStyle | Splitscreen | ChatAnimation | WheelCyclesSettings
            | MusicPage | PackBrowser | CosmeticsMine | CosmeticsOthers | CosmeticsAuras
            | Module(_) | HudEditor => {
                return None;
            }
        })
    }
    /// The English description: the fallback of [`Item::description_text`].
    pub fn description(self) -> &'static str {
        match self {
            Item::Fps => "Show frame rate and frame-time lows.",
            Item::AppleSkin => "Show hunger, saturation and held food restoration.",
            Item::SmartF3 => "Use a compact debug panel with coordinates and frame rate.",
            Item::ShulkerPreview => "Show a read-only contents grid in shulker box tooltips.",
            Item::ArmorStatus => "Show equipped armor and remaining durability.",
            Item::ModMenu => "Right Shift opens the built-in client features menu.",
            Item::FastItems => "Draw one model per dropped stack to reduce rendering work.",
            Item::Hitboxes => "Show entity hitboxes without opening the debug overlay.",
            Item::WispHud => "Use optional sunset-accented glass HUD panels.",
            Item::Fullbright => "Show blocks and entities at full light, even in dark areas.",
            Item::DynamicLights => {
                "Torches and other light sources held, dropped or on fire light the blocks around them."
            }
            Item::OwnNameTag => {
                "Shows your name above your head in third person, as other players see it. Hidden when the server hides your team's names or you're invisible."
            }
            Item::HideBlockParticles => {
                "Hides the debris particles that burst from a broken block and crumble off the one you mine. Other particles stay."
            }
            Item::AutoReconnect => {
                "Rejoins a server after a lost connection or a restart, never after a kick or ban."
            }
            Item::UiSoundReserve => {
                "Sounds in the world leave 16 of the 247 sound channels free, so a flood of them (a big explosion) can't silence menu clicks."
            }
            Item::MusicPage => {
                "Music & Sounds gets a Music... page: play any built-in track now, or turn one off so the game stops picking it. Nothing changes until you turn a track off."
            }
            Item::MouseTweaks => {
                "Right-drag places one per slot, left-drag gathers the held item, Shift + left-drag moves every slot."
            }
            Item::MouseTweaksWheel => {
                "Down sends one item of the slot to the other side, up brings one back."
            }
            Item::Sort => {
                "Sorts the inventory, chests, barrels, ender chests and shulker boxes in creative tab order, merging stacks."
            }
            Item::SortKey => {
                "Sorts the part under the cursor. Click, then press a key; Escape unbinds it."
            }
            Item::ChatAnimation => {
                "A new chat line slides in from the left while it fades in, instead of appearing whole."
            }
            Item::ChatIndicator => "The coloured bar at the left of a chat line.",
            Item::NoAi => {
                "Hides and turns off every AI feature: agent control, wisp-ctl and the MCP servers. The launcher's switch too."
            }
            Item::MenuStyle => {
                "Wisp: the home screen with your skin and your own backgrounds. Wisp Christmas: the same with snow, fairy lights and a Santa hat, in the Wisp Menu too. Minecraft: the classic title screen with the panorama. The buttons do the same in every style."
            }
            Item::DiscordPresence => {
                "Shows Playing Wisp on your Discord profile while Discord runs: menus, single player or multiplayer, the dimension and the time played. Never a world's name or a server's address."
            }
            Item::Splitscreen => {
                "In a world, another controller can join as a new player: press A when it asks, then pick a profile and where to play."
            }
            Item::AgentControl => {
                "Your own AI agent can play this game through wisp-ctl or an MCP client, on this computer only."
            }
            Item::ReproKeys => {
                "F3+R starts or stops a repro recording and F3+E writes its bundle. Off by default: a recording copies the world."
            }
            Item::CosmeticsMine => {
                "Hidden: every Wisp player sees you without your cosmetics, you included. The same switch as the launcher's Wardrobe."
            }
            Item::CosmeticsOthers => {
                "What other Wisp players wear: everything, only their name tag styles, or nothing. Hidden, the game never asks what they wear."
            }
            Item::CosmeticsAuras => "Auras and trails other players wear. Off by default.",
            Item::Module(i) => MODULES[i as usize].description,
            Item::HudEditor => {
                "Every HUD widget and module with its settings, and the HUD editor. Right Shift opens it in a world."
            }
            Item::WheelCyclesSettings => {
                "The scroll wheel over a button in the settings changes its value, as in vanilla. Off, the wheel only scrolls the list."
            }
            Item::PackBrowser => {
                "Select Resource Packs gets an Add button that searches Modrinth and installs a pack into your packs folder. Off, the game never contacts Modrinth."
            }
        }
    }
    /// The frame-time cost the main switch of an extra shows.
    pub fn cost(self) -> Option<crate::graphics_style::Cost> {
        use crate::graphics_style::Cost;
        match self {
            Item::Fullbright => Some(Cost::None),
            Item::UiSoundReserve => Some(Cost::None),
            Item::MusicPage => Some(Cost::None),
            Item::DynamicLights => Some(Cost::Low),
            Item::ChatAnimation => Some(Cost::None),
            Item::OwnNameTag
            | Item::HideBlockParticles
            | Item::AutoReconnect
            | Item::MouseTweaks
            | Item::Sort
            | Item::Splitscreen
            | Item::WheelCyclesSettings
            | Item::PackBrowser
            | Item::MenuStyle
            | Item::Module(_) => Some(Cost::None),
            Item::CosmeticsMine | Item::CosmeticsOthers | Item::CosmeticsAuras => Some(Cost::Low),
            _ => None,
        }
    }
    /// On/off items and their value.
    pub fn switch(self, e: &Extras) -> Option<bool> {
        Some(match self {
            Item::Fps => e.fps,
            Item::AppleSkin => e.apple_skin,
            Item::SmartF3 => e.smart_f3,
            Item::ShulkerPreview => e.shulker_preview,
            Item::ArmorStatus => e.armor_status,
            Item::ModMenu => e.mod_menu,
            Item::FastItems => e.fast_items,
            Item::Hitboxes => e.hitboxes,
            Item::WispHud => e.wisp_hud,
            Item::Fullbright => e.fullbright,
            Item::DynamicLights => e.dynamic_lights,
            Item::OwnNameTag => e.own_name_tag,
            Item::HideBlockParticles => e.hide_block_particles,
            Item::AutoReconnect => e.auto_reconnect,
            Item::UiSoundReserve => e.ui_sound_reserve,
            Item::MusicPage => e.music_page,
            Item::MouseTweaks => e.mouse_tweaks,
            Item::MouseTweaksWheel => e.mouse_tweaks_wheel,
            Item::Sort => e.sort,
            Item::ChatAnimation => e.chat_animation,
            Item::ChatIndicator => e.chat_indicator,
            Item::NoAi => e.no_ai,
            Item::AgentControl => e.agent_control,
            Item::ReproKeys => e.repro_keys,
            Item::DiscordPresence => e.discord_presence,
            Item::Splitscreen => e.splitscreen,
            Item::WheelCyclesSettings => e.wheel_cycles_settings,
            Item::PackBrowser => e.pack_browser,
            Item::CosmeticsAuras => e.cosmetics_auras,
            Item::Module(i) => e.modules[i as usize],
            _ => return None,
        })
    }
    /// The value of the other items, as their button shows it.
    pub fn value(self, e: &Extras) -> String {
        match self {
            Item::SortKey => crate::keybinds::display_name(&e.sort_key).plain(),
            Item::CosmeticsMine => match e.cosmetics_mine {
                true => crate::lang::get_or("wisp.extras.cosmetics.shown", "Shown"),
                false => crate::lang::get_or("wisp.extras.cosmetics.hidden", "Hidden"),
            },
            Item::CosmeticsOthers => {
                use wisp_cosmetics::prefs::Others;
                match e.cosmetics_others {
                    Others::Shown => crate::lang::get_or("wisp.extras.cosmetics.shown", "Shown"),
                    Others::NameTags => {
                        crate::lang::get_or("wisp.extras.cosmetics.name_tags", "Name tags only")
                    }
                    Others::Hidden => crate::lang::get_or("wisp.extras.cosmetics.hidden", "Hidden"),
                }
            }
            Item::HudEditor => crate::lang::get_or("wisp.extras.hud_editor.open", "Open..."),
            Item::MenuStyle => match e.menu_style {
                MenuStyle::Wisp => crate::lang::get_or("wisp.extras.menu_style.wisp", "Coconut"),
                MenuStyle::Christmas => {
                    crate::lang::get_or("wisp.extras.menu_style.christmas", "Coconut Christmas")
                }
                MenuStyle::Minecraft => {
                    crate::lang::get_or("wisp.extras.menu_style.minecraft", "Minecraft")
                }
            },
            other => match other.switch(e) {
                Some(true) => crate::lang::get_or("On", "On"),
                _ => crate::lang::get_or("Off", "Off"),
            },
        }
    }
    /// A click (`back` for the right button: it turns the three-way cosmetics button the other
    /// way; every other item left is a switch, so both flip it). The sort key binds instead.
    pub fn cycle(self, e: &mut Extras, back: bool) {
        match self {
            Item::Fps => e.fps = !e.fps,
            Item::AppleSkin => e.apple_skin = !e.apple_skin,
            Item::SmartF3 => e.smart_f3 = !e.smart_f3,
            Item::ShulkerPreview => e.shulker_preview = !e.shulker_preview,
            Item::ArmorStatus => e.armor_status = !e.armor_status,
            Item::ModMenu => e.mod_menu = !e.mod_menu,
            Item::FastItems => e.fast_items = !e.fast_items,
            Item::Hitboxes => e.hitboxes = !e.hitboxes,
            Item::WispHud => e.wisp_hud = !e.wisp_hud,
            Item::Fullbright => e.fullbright = !e.fullbright,
            Item::DynamicLights => e.dynamic_lights = !e.dynamic_lights,
            Item::OwnNameTag => e.own_name_tag = !e.own_name_tag,
            Item::HideBlockParticles => e.hide_block_particles = !e.hide_block_particles,
            Item::AutoReconnect => e.auto_reconnect = !e.auto_reconnect,
            Item::UiSoundReserve => e.ui_sound_reserve = !e.ui_sound_reserve,
            Item::MusicPage => e.music_page = !e.music_page,
            Item::MouseTweaks => e.mouse_tweaks = !e.mouse_tweaks,
            Item::MouseTweaksWheel => e.mouse_tweaks_wheel = !e.mouse_tweaks_wheel,
            Item::Sort => e.sort = !e.sort,
            Item::ChatAnimation => e.chat_animation = !e.chat_animation,
            Item::ChatIndicator => e.chat_indicator = !e.chat_indicator,
            Item::NoAi => e.no_ai = !e.no_ai,
            Item::AgentControl => e.agent_control = !e.agent_control,
            Item::ReproKeys => e.repro_keys = !e.repro_keys,
            Item::DiscordPresence => e.discord_presence = !e.discord_presence,
            Item::MenuStyle => {
                let m = e.menu_style;
                e.menu_style = if back { m.next().next() } else { m.next() };
            }
            Item::Splitscreen => e.splitscreen = !e.splitscreen,
            Item::WheelCyclesSettings => e.wheel_cycles_settings = !e.wheel_cycles_settings,
            Item::PackBrowser => e.pack_browser = !e.pack_browser,
            Item::CosmeticsMine => e.cosmetics_mine = !e.cosmetics_mine,
            Item::CosmeticsOthers => {
                let o = e.cosmetics_others;
                e.cosmetics_others = if back { o.next().next() } else { o.next() };
            }
            Item::CosmeticsAuras => e.cosmetics_auras = !e.cosmetics_auras,
            Item::Module(i) => e.modules[i as usize] = !e.modules[i as usize],
            Item::HudEditor => {}
            Item::SortKey => {}
        }
    }
    /// The key name the options screen waits on for a key item.
    pub fn key_name(self) -> Option<&'static str> {
        match self {
            Item::SortKey => Some(SORT_KEY),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wisp_features_survive_save_and_independent_switches() {
        let mut extras = Extras::default();
        let items = [
            Item::Fps,
            Item::AppleSkin,
            Item::MouseTweaks,
            Item::SmartF3,
            Item::ShulkerPreview,
            Item::ArmorStatus,
            Item::ModMenu,
            Item::FastItems,
            Item::Hitboxes,
            Item::WispHud,
        ];
        for item in items {
            item.cycle(&mut extras, false);
        }
        assert_eq!(Extras::parse(&extras.serialize()), extras);
        // Turning off one feature must not change the other persisted preferences.
        Item::SmartF3.cycle(&mut extras, false);
        let restored = Extras::parse(&extras.serialize());
        assert!(!restored.smart_f3);
        assert!(restored.apple_skin && restored.shulker_preview && restored.wisp_hud);
        assert!(!restored.fullbright);
    }

    #[test]
    fn client_modules_are_off_by_default_and_survive_save() {
        let mut e = Extras::default();
        assert!(MODULES.iter().all(|m| !e.module(m.key)));
        // Keys are unique: each is one line of the file.
        for (i, m) in MODULES.iter().enumerate() {
            assert_eq!(module_index(m.key), Some(i), "{}", m.key);
        }
        let ping = module_index("hud_ping").unwrap();
        Item::Module(ping as u8).cycle(&mut e, false);
        assert!(e.module("hud_ping") && !e.module("hud_cps"));
        assert_eq!(Item::Module(ping as u8).switch(&e), Some(true));
        let restored = Extras::parse(&e.serialize());
        assert_eq!(restored, e);
        // The HUD editor's layout survives too; values it never offers fall back.
        e.hud_info_pos = Some((0.25, 0.5));
        e.hud_scale = 1.5;
        e.hud_color = Some(0xFF_D75E);
        e.hud_background = 75;
        assert_eq!(Extras::parse(&e.serialize()), e);
        let odd = Extras::parse(
            "hudScale:3
hudColor:123456
hudBackground:33
hudInfoPos:x",
        );
        assert_eq!(
            (
                odd.hud_scale,
                odd.hud_color,
                odd.hud_background,
                odd.hud_info_pos
            ),
            (1.0, None, 47, None)
        );
        // Every module has a tile in the Wisp Menu (Right Shift), where the modules moved from
        // the Extras page.
        for m in MODULES {
            assert!(features::feature(m.key).is_some(), "{} has no tile", m.key);
        }
    }

    #[test]
    fn other_players_cosmetics_cycle_three_ways_and_read_the_old_switch() {
        use wisp_cosmetics::prefs::Others;
        let mut e = Extras::default();
        assert_eq!(
            (e.cosmetics_others, e.cosmetics_auras, e.cosmetics_mine),
            (Others::Shown, false, true)
        );
        Item::CosmeticsOthers.cycle(&mut e, false);
        assert_eq!(e.cosmetics_others, Others::NameTags);
        Item::CosmeticsOthers.cycle(&mut e, false);
        assert_eq!(e.cosmetics_others, Others::Hidden);
        // The right button goes back.
        Item::CosmeticsOthers.cycle(&mut e, true);
        assert_eq!(e.cosmetics_others, Others::NameTags);
        assert_eq!(Extras::parse(&e.serialize()), e);
        // The launcher's Wardrobe writes the same lines.
        assert_eq!(
            wisp_cosmetics::prefs::Prefs::parse(&e.serialize()).others,
            Others::NameTags
        );
        // Before this, the line was on or off.
        assert_eq!(
            Extras::parse("cosmeticsOthers:false").cosmetics_others,
            Others::Hidden
        );
    }

    #[test]
    fn menu_style_cycles_wisp_christmas_minecraft() {
        let mut e = Extras::default();
        assert_eq!(e.menu_style, MenuStyle::Wisp);
        assert_eq!(Item::MenuStyle.value(&e), "Coconut");
        Item::MenuStyle.cycle(&mut e, false);
        assert_eq!(e.menu_style, MenuStyle::Christmas);
        assert_eq!(Item::MenuStyle.value(&e), "Wisp Christmas");
        assert_eq!(Extras::parse(&e.serialize()), e);
        Item::MenuStyle.cycle(&mut e, false);
        assert_eq!(e.menu_style, MenuStyle::Minecraft);
        assert_eq!(Extras::parse(&e.serialize()), e);
        Item::MenuStyle.cycle(&mut e, false);
        assert_eq!(e.menu_style, MenuStyle::Wisp);
        // The right button goes back.
        Item::MenuStyle.cycle(&mut e, true);
        assert_eq!(e.menu_style, MenuStyle::Minecraft);
        // 0.22.0's switch still reads.
        let old = Extras::parse("vanillaMenus:true\n");
        assert_eq!(old.menu_style, MenuStyle::Minecraft);
        assert_eq!(
            Extras::parse("vanillaMenus:false\n").menu_style,
            MenuStyle::Wisp
        );
    }

    #[test]
    fn everything_is_off_by_default_and_round_trips() {
        let d = Extras::default();
        assert!(!d.fullbright && !d.dynamic_lights);
        assert!(!d.zoom && !d.fps && !d.keystrokes && !d.minimap && !d.auto_reconnect);
        assert!(!d.mouse_tweaks && !d.sort && !d.own_name_tag && !d.ui_sound_reserve);
        assert!(!d.hide_block_particles);
        assert!(!d.music_page && d.music_off.is_empty());
        assert!(d.discord_presence && d.wheel_cycles_settings);
        assert_eq!(Extras::parse(""), d);
        assert_eq!(Extras::parse(&d.serialize()), d);
        let mut e = d.clone();
        Item::Fullbright.cycle(&mut e, false);
        assert_eq!(Item::Fullbright.switch(&e), Some(true));
        Item::DynamicLights.cycle(&mut e, false);
        assert_eq!(Item::DynamicLights.switch(&e), Some(true));
        assert_eq!(Extras::parse(&e.serialize()), e);
        e.zoom = true;
        e.zoom_key = "key.keyboard.c".into();
        e.zoom_level = 6;
        e.fps_corner = Corner::BottomRight;
        e.keystrokes = true;
        e.keystrokes_cps = false;
        e.moved = vec!["fps_overlay".into(), "keystrokes".into()];
        e.minimap = true;
        e.minimap_size = 128;
        e.minimap_round = true;
        e.minimap_zoom = 0.5;
        e.minimap_rotate = true;
        e.minimap_corner = Corner::BottomLeft;
        e.auto_reconnect = true;
        Item::OwnNameTag.cycle(&mut e, false);
        assert_eq!(Item::OwnNameTag.switch(&e), Some(true));
        assert_eq!(Item::HideBlockParticles.switch(&e), Some(false));
        Item::HideBlockParticles.cycle(&mut e, false);
        assert!(e.hide_block_particles);
        assert_eq!(Item::HideBlockParticles.switch(&e), Some(true));
        let only = Extras::parse("hideBlockParticles:true\n");
        assert!(only.hide_block_particles && !only.own_name_tag);
        e.mouse_tweaks = true;
        e.mouse_tweaks_wheel = false;
        e.sort = true;
        e.sort_key = "key.keyboard.r".into();
        e.chat_animation = true;
        e.chat_indicator = false;
        e.discord_presence = false;
        assert!(!e.splitscreen);
        Item::Splitscreen.cycle(&mut e, false);
        assert_eq!(Item::Splitscreen.switch(&e), Some(true));
        Item::WheelCyclesSettings.cycle(&mut e, false);
        assert_eq!(Item::WheelCyclesSettings.switch(&e), Some(false));
        e.music_off = vec![
            "minecraft:music/game/calm1".into(),
            "minecraft:music.menu".into(),
        ];
        assert!(!e.music_page);
        Item::MusicPage.cycle(&mut e, false);
        assert_eq!(Item::MusicPage.switch(&e), Some(true));
        assert_eq!(Extras::parse(&e.serialize()), e);
    }

    #[test]
    fn bad_lines_keep_defaults() {
        let e = Extras::parse("zoom:maybe\nzoomLevel:99\nfpsCorner:middle\nzoomKey:z\nnoise");
        assert!(!e.zoom);
        assert_eq!(e.zoom_level, 10);
        assert_eq!(e.fps_corner, Corner::TopLeft);
        assert_eq!(e.zoom_key, "key.keyboard.z");
    }

    #[test]
    fn a_mods_zoom_eases_like_the_spyglass() {
        // Camera.tickFov halves the distance to the target each tick.
        let mut camera = crate::camera::Camera::default();
        camera.tick(None, 1.0);
        for _ in 0..30 {
            camera.tick(None, 1.0);
        }
        let target = fov_target(1.0, 4.0);
        camera.tick(None, target);
        let first = camera.calculate_fov(1.0, 70, 1.0, None, Default::default(), false);
        assert!((first - 70.0 * 0.625).abs() < 1e-3, "{first}");
        for _ in 0..30 {
            camera.tick(None, target);
        }
        let settled = camera.calculate_fov(1.0, 70, 1.0, None, Default::default(), false);
        assert!((settled - 70.0 / 4.0).abs() < 1e-3, "{settled}");
        // Deeper than the 0.1 floor stops there, as vanilla clamps.
        for _ in 0..30 {
            camera.tick(None, fov_target(1.0, 20.0));
        }
        let floor = camera.calculate_fov(1.0, 70, 1.0, None, Default::default(), false);
        assert!((floor - 7.0).abs() < 1e-3, "{floor}");
    }

    #[test]
    fn fps_counter_reports_rate_minimum_and_low() {
        let mut c = FpsCounter::default();
        let mut t = 0.0;
        // Two seconds at 100 fps with one 50 ms hitch.
        for i in 0..200 {
            let ms = if i == 150 { 50.0 } else { 10.0 };
            t += f64::from(ms) / 1000.0;
            c.record(t, ms);
        }
        c.computed_at = f64::NEG_INFINITY;
        c.record(t + 0.01, 10.0);
        let r = c.reading();
        assert!((95..=101).contains(&r.fps), "{r:?}");
        assert_eq!(r.min, 20);
        assert_eq!(r.low, 100, "one frame in 200 is under the 1% mark");
        // Hitches beyond 1% of frames pull the 1% low down.
        let mut c = FpsCounter::default();
        let mut t = 0.0;
        for i in 0..100 {
            let ms = if i % 25 == 0 { 40.0 } else { 10.0 };
            t += f64::from(ms) / 1000.0;
            c.record(t, ms);
        }
        c.computed_at = f64::NEG_INFINITY;
        c.record(t, 10.0);
        assert_eq!(c.reading().low, 25);
    }

    #[test]
    fn old_frames_leave_the_window() {
        let mut c = FpsCounter::default();
        c.record(0.0, 100.0);
        for i in 1..=700 {
            c.record(f64::from(i) / 100.0, 10.0);
        }
        assert_eq!(c.reading().min, 100, "the 100 ms frame is 7 s old");
    }

    #[test]
    fn cps_counts_the_last_second() {
        let mut cps = Cps::default();
        for i in 0..10 {
            cps.click(f64::from(i) * 0.1);
        }
        assert_eq!(cps.per_second(0.95), 10);
        assert_eq!(cps.per_second(1.25), 7);
        assert_eq!(cps.per_second(3.0), 0);
    }

    #[test]
    fn items_cycle_through_their_values() {
        let mut e = Extras::default();
        Item::Sort.cycle(&mut e, true);
        assert_eq!(Item::Sort.value(&e), "On");
        // The minimap's old keys still parse, for the move to its mod.
        assert_eq!(
            Extras::parse("minimapSize:7\nminimapZoom:3").minimap_zoom,
            1.0
        );
        for item in rows().into_iter().flatten() {
            assert!(!item.caption().is_empty() && !item.description().is_empty());
        }
    }
}
