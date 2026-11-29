//! The Head Glow client module's light and outline of the placed player heads near the camera
//! (`wisp_client::head_glow`; the full-bright model is `BlockEntityRenderer`'s).
use super::Game;
use glam::DVec3;
use wisp_client::{
    dynamic_light::Source,
    gizmos::Line,
    head_glow::{self, Head, REACH},
};

/// Heads outlined at most in one frame.
const MAX_OUTLINES: usize = 256;

impl Game<'_> {
    /// The placed player heads within [`REACH`] of the camera, with their block's position.
    fn glowing_heads(&self, camera: DVec3) -> impl Iterator<Item = (DVec3, Head)> + '_ {
        let blocks = self.res.block_entity_render();
        self.renderer.iter().flat_map(move |r| {
            r.visible_block_entities_in_frustum(
                self.settings.chunk_fade,
                camera,
                None,
                |_| false,
                |_| false,
            )
            .filter_map(move |((pos, state), _)| {
                let head = blocks.player_head(*state)?;
                let block = DVec3::from(pos.map(f64::from));
                let near = (block + head.center.as_dvec3()).distance_squared(camera);
                (near <= REACH * REACH).then_some((block, head))
            })
        })
    }
    /// Adds the heads' light to the frame's dynamic lights.
    pub(super) fn head_glow_lights(&self, camera: DVec3, sources: &mut Vec<Source>) {
        let Some(s) = head_glow::settings().filter(|s| s.light > 0) else {
            return;
        };
        sources.extend(self.glowing_heads(camera).map(|(block, head)| Source {
            at: block + head.center.as_dvec3(),
            level: s.light,
        }));
    }
    /// Adds the heads' outlines: depth-tested, so never seen through walls.
    pub(super) fn head_glow_lines(&self, camera: DVec3, lines: &mut Vec<Line>) {
        let Some(s) = head_glow::settings().filter(|s| s.outline && self.title.is_none()) else {
            return;
        };
        for (block, head) in self.glowing_heads(camera).take(MAX_OUTLINES) {
            lines.extend(head.edges().map(|[a, b]| Line {
                start: (block + a.as_dvec3()).to_array(),
                end: (block + b.as_dvec3()).to_array(),
                color: 0xFF00_0000 | s.color,
                width: 3.0,
            }));
        }
    }
}
