//! Clumps: native Horizon mod on `horizon-mod-api`.
//! Merges nearby XP orbs of any value into a single orb to reduce entity lag.

mod merge;

use merge::{OrbSnapshot, can_clump_values, merged_xp_value, plan_clumps};
use mod_api::{
    ExperienceOrbCanMergeEvent, ExperienceOrbMergeEvent, Hooks, ServerHost, ServerTickEvent,
    ServerTickPhase, runtime::Flow,
};
use std::sync::atomic::{AtomicU64, Ordering};

const CLUMP_RADIUS: f64 = 4.5;
const SCAN_RANGE_XZ: f64 = 24.0;
const SCAN_RANGE_Y: f64 = 16.0;

#[derive(Default)]
struct Mod {
    tick_counter: AtomicU64,
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn experience_orb_can_merge(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut ExperienceOrbCanMergeEvent<'_>,
    ) {
        if can_clump_values(event.into_value, event.from_value) {
            event.can_merge = true;
        }
    }

    fn experience_orb_merge(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ExperienceOrbMergeEvent<'_>,
    ) -> Flow {
        let Some(total) = merged_xp_value(
            event.into_value,
            event.into_count,
            event.from_value,
            event.from_count,
        ) else {
            return Flow::Continue;
        };

        let _ = host.set_experience_orb(
            event.dimension,
            event.into,
            Some(total),
            Some(1),
            Some(0),
        );
        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        let ServerTickPhase::ServerTickEnd {
            world_running: true,
        } = event.phase
        else {
            return;
        };
        let tick = self.tick_counter.fetch_add(1, Ordering::Relaxed);
        if !tick.is_multiple_of(4) || !host.server_has_time() {
            return;
        }

        let players = host.players().server_players();
        for player in players {
            let Some(dim_id) = player.dimension(host) else {
                continue;
            };
            let dim = format!("{}:{}", dim_id.namespace(), dim_id.path());
            let Some(pos) = player.entity().position(host) else {
                continue;
            };
            let min = [
                pos[0] - SCAN_RANGE_XZ,
                pos[1] - SCAN_RANGE_Y,
                pos[2] - SCAN_RANGE_XZ,
            ];
            let max = [
                pos[0] + SCAN_RANGE_XZ,
                pos[1] + SCAN_RANGE_Y,
                pos[2] + SCAN_RANGE_XZ,
            ];
            let orbs: Vec<OrbSnapshot> = host
                .experience_orbs(&dim, min, max)
                .into_iter()
                .map(|o| OrbSnapshot {
                    id: o.id,
                    position: o.position,
                    value: o.value,
                    count: o.count,
                })
                .collect();

            for plan in plan_clumps(&orbs, CLUMP_RADIUS) {
                if host.set_experience_orb(&dim, plan.keeper_id, Some(plan.new_value), Some(1), Some(0)) {
                    for absorbed_id in plan.absorbed_ids {
                        if let Some(entity) = host.entity(absorbed_id) {
                            let _ = entity.discard(host);
                        }
                    }
                }
            }
        }
    }
}
