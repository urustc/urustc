//! Translation of dev/src/machine/switch_plan.cpp.
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::switch_plan_h::{CaseCluster, kNativeSwitchClusters, kNativeSwitchTargets};
use crate::compat::{BadAlloc, stable_sort, vector};

#[derive(Default)]
struct TargetHash;
impl FlatMapHash<u32> for TargetHash {
    fn hash(&self, target: &u32) -> u64 {
        *target as u64
    }
}

pub fn cluster_switch_cases(
    cases: &mut [(i64, u32)],
    clusters: &mut Vec<CaseCluster>,
    targets: &mut Vec<u32>,
    target_limit: u32,
) -> Result<(), BadAlloc> {
    stable_sort::stable_sort(cases, |a, b| a.0 < b.0);
    clusters.clear();
    targets.clear();
    let mut seen = FlatMap::<u32, u8, TargetHash>::new();
    for &(value, target) in cases.iter() {
        if !clusters.is_empty() && clusters.last().unwrap().hi == value {
            continue;
        }
        if !clusters.is_empty()
            && clusters.last().unwrap().target == target
            && clusters.last().unwrap().hi != i64::MAX
            && clusters.last().unwrap().hi + 1 == value
        {
            clusters.last_mut().unwrap().hi = value;
        } else {
            vector::push(
                clusters,
                CaseCluster {
                    lo: value,
                    hi: value,
                    target,
                },
            )?;
        }
        if targets.len() > target_limit as usize {
            continue;
        }
        if target_limit <= 8 {
            if !targets.contains(&target) {
                vector::push(targets, target)?;
            }
        } else if seen.find(&target).is_null() {
            seen.insert(&target, &1)?;
            vector::push(targets, target)?;
        }
    }
    Ok(())
}

pub fn dense_switch(
    cases: &[(i64, u32)],
    maximum_entries: u32,
    spread: u32,
    minimum_cases: u32,
) -> bool {
    if cases.is_empty() || cases.len() < minimum_cases as usize {
        return false;
    }
    let span = (cases.last().unwrap().0 as u64).wrapping_sub(cases.first().unwrap().0 as u64);
    span < maximum_entries as u64
        && span.wrapping_add(1) <= (spread as u64).wrapping_mul(cases.len() as u64)
}

pub fn native_table(cases: &[(i64, u32)], clusters: u32, targets: u32) -> bool {
    if cases.is_empty() {
        return false;
    }
    let span = (cases.last().unwrap().0 as u64).wrapping_sub(cases.first().unwrap().0 as u64);
    let many = targets > kNativeSwitchTargets
        || (clusters >= kNativeSwitchClusters && !(span < 64 && targets == 1));
    many && dense_switch(cases, 4096, 10, kNativeSwitchClusters)
}
