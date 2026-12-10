//! Pure-Rust XP orb merge math, clustering, & bounds checking for Clumps.

/// Maximum signed value `ExperienceOrb` persists in vanilla/Horizon saves (`i16::MAX`).
pub const MAX_ORB_VALUE: i64 = 32_767;

/// Lightweight snapshot of an XP orb for clustering.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrbSnapshot {
    pub id: u32,
    pub position: [f64; 3],
    pub value: i32,
    pub count: u32,
}

/// Planned merge of one or more absorbed orbs into a single keeper orb.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClumpPlan {
    pub keeper_id: u32,
    pub new_value: i32,
    pub absorbed_ids: Vec<u32>,
}

/// Decide whether two orbs can be clumped without overflowing `MAX_ORB_VALUE`.
pub fn can_clump_values(into_value: i32, from_value: i32) -> bool {
    into_value > 0
        && from_value > 0
        && (into_value as i64) + (from_value as i64) <= MAX_ORB_VALUE
}

/// Compute the combined XP value when merging `from` (`from_value * from_count`)
/// into `into` (`into_value * into_count`), returning `None` if either orb has
/// non-positive value/count or if the sum exceeds `MAX_ORB_VALUE`.
pub fn merged_xp_value(
    into_value: i32,
    into_count: u32,
    from_value: i32,
    from_count: u32,
) -> Option<i32> {
    if into_value <= 0 || from_value <= 0 || into_count == 0 || from_count == 0 {
        return None;
    }
    let into_total = (into_value as i64).checked_mul(into_count as i64)?;
    let from_total = (from_value as i64).checked_mul(from_count as i64)?;
    let total = into_total.checked_add(from_total)?;
    if total <= MAX_ORB_VALUE {
        Some(total as i32)
    } else {
        None
    }
}

/// Group nearby orbs within `radius` blocks into [`ClumpPlan`]s.
pub fn plan_clumps(orbs: &[OrbSnapshot], radius: f64) -> Vec<ClumpPlan> {
    let radius_sq = radius * radius;
    let mut used = vec![false; orbs.len()];
    let mut plans = Vec::new();

    for i in 0..orbs.len() {
        if used[i] || orbs[i].value <= 0 || orbs[i].count == 0 {
            continue;
        }
        let Some(mut total) = (orbs[i].value as i64).checked_mul(orbs[i].count as i64) else {
            continue;
        };
        if total <= 0 || total > MAX_ORB_VALUE {
            continue;
        }
        used[i] = true;
        let mut absorbed = Vec::new();

        for j in (i + 1)..orbs.len() {
            if used[j] || orbs[j].value <= 0 || orbs[j].count == 0 {
                continue;
            }
            let dx = orbs[j].position[0] - orbs[i].position[0];
            let dy = orbs[j].position[1] - orbs[i].position[1];
            let dz = orbs[j].position[2] - orbs[i].position[2];
            if dx * dx + dy * dy + dz * dz > radius_sq {
                continue;
            }
            let Some(other_total) = (orbs[j].value as i64).checked_mul(orbs[j].count as i64) else {
                continue;
            };
            if other_total > 0 && total + other_total <= MAX_ORB_VALUE {
                total += other_total;
                used[j] = true;
                absorbed.push(orbs[j].id);
            }
        }

        if !absorbed.is_empty() {
            plans.push(ClumpPlan {
                keeper_id: orbs[i].id,
                new_value: total as i32,
                absorbed_ids: absorbed,
            });
        }
    }

    plans
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clumps_different_positive_values() {
        assert!(can_clump_values(3, 7));
        assert_eq!(merged_xp_value(3, 1, 7, 1), Some(10));
        assert_eq!(merged_xp_value(5, 3, 2, 4), Some(23));
    }

    #[test]
    fn refuses_overflow_past_i16_max() {
        assert!(!can_clump_values(32_700, 100));
        assert_eq!(merged_xp_value(32_700, 1, 100, 1), None);
        assert_eq!(merged_xp_value(10_000, 3, 5_000, 1), None);
    }

    #[test]
    fn refuses_zero_or_negative_orbs() {
        assert!(!can_clump_values(0, 5));
        assert!(!can_clump_values(5, -1));
        assert_eq!(merged_xp_value(5, 0, 5, 1), None);
        assert_eq!(merged_xp_value(-3, 1, 5, 1), None);
    }

    #[test]
    fn plan_clumps_merges_nearby_orbs_into_one() {
        let orbs = [
            OrbSnapshot { id: 1, position: [0.0, 64.0, 0.0], value: 5, count: 1 },
            OrbSnapshot { id: 2, position: [1.5, 64.0, 1.0], value: 12, count: 2 },
            OrbSnapshot { id: 3, position: [10.0, 64.0, 0.0], value: 7, count: 1 },
        ];
        let plans = plan_clumps(&orbs, 4.0);
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].keeper_id, 1);
        assert_eq!(plans[0].new_value, 29);
        assert_eq!(plans[0].absorbed_ids, vec![2]);
    }
}
