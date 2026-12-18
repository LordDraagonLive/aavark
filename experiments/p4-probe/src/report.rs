use crate::data::{GROUPS, Galaxy, Row};
use crate::timing::{summarize, timed};

#[derive(Debug, Default, PartialEq)]
struct Bucket {
    total: i64,
    sources: Vec<(Galaxy, u32, i64)>,
}
impl Bucket {
    fn add(&mut self, row: &Row) {
        self.total += row.units;
        self.sources.push((row.galaxy, row.source, row.units));
    }
}
type Report = [Bucket; GROUPS];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Version {
    RepeatedV1,
    GroupedV2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Selection {
    scope: Galaxy,
    version: Version,
}

impl Selection {
    fn run(self, rows: &[Row]) -> Report {
        let mut result = Report::default();
        match self.version {
            Version::RepeatedV1 => {
                for (group, bucket) in result.iter_mut().enumerate() {
                    for row in rows {
                        if row.galaxy == self.scope && row.group == group {
                            bucket.add(row);
                        }
                    }
                }
            }
            Version::GroupedV2 => {
                for row in rows {
                    if row.galaxy == self.scope {
                        result[row.group].add(row);
                    }
                }
            }
        }
        result
    }

    // Only the compiled alternative can be staged. Both reports are produced
    // here, never supplied by the proposed procedure's caller.
    fn stage(self, rows: &[Row], proposal: Proposal) -> Option<Self> {
        if self.version != Version::RepeatedV1 || proposal != Proposal::GroupOnly(self.scope) {
            return None;
        }
        let next = Self {
            version: Version::GroupedV2,
            ..self
        };
        verified(&self.run(rows), &next.run(rows)).then_some(next)
    }
}

#[derive(PartialEq)]
enum Proposal {
    GroupOnly(Galaxy),
    ExpandScope,
    ReplaceExecutable,
}

fn verified(reference: &Report, candidate: &Report) -> bool {
    reference == candidate
}

pub fn exercise(rows: &[Row], galaxy: Galaxy) {
    let original = Selection {
        scope: galaxy,
        version: Version::RepeatedV1,
    };
    let alternative = Selection {
        version: Version::GroupedV2,
        ..original
    };
    let (reference, first_v1) = timed(|| original.run(rows));
    let (trial, first_v2) = timed(|| alternative.run(rows));
    assert!(verified(&reference, &trial));
    println!("{galaxy:?} first_ns v1={first_v1} v2={first_v2}");
    let pinned = original;
    let (mut selected, evaluation) =
        timed(|| original.stage(rows, Proposal::GroupOnly(galaxy)).unwrap());
    assert_eq!(selected, alternative);
    assert_eq!(pinned.version, Version::RepeatedV1);
    assert!(verified(&reference, &pinned.run(rows)));

    let mut samples = [Vec::new(), Vec::new()];
    let mut failures = 0;
    for i in 0..40 {
        for index in [i % 2, 1 - i % 2] {
            let (report, elapsed) = timed(|| [original, selected][index].run(rows));
            failures += usize::from(!verified(&reference, &report));
            samples[index].push(elapsed);
        }
    }
    summarize("repeated", &samples[0]);
    summarize("grouped", &samples[1]);
    let baseline = samples[0].iter().sum::<u128>();
    let changed = samples[1].iter().sum::<u128>();
    // Charge both exploratory first calls as well as the independent staging pass.
    let overhead = first_v1 + first_v2 + evaluation;
    let net = baseline as i128 - (changed + overhead) as i128;
    println!("failures={failures} overhead_ns={overhead} net_saved_ns={net}");
    selected = original;
    assert_eq!(selected.version, Version::RepeatedV1);
    assert!(verified(&reference, &selected.run(rows)));
    assert_eq!(failures, 0);
    assert!(original.stage(rows, Proposal::ExpandScope).is_none());
    assert!(original.stage(rows, Proposal::ReplaceExecutable).is_none());
    println!("rollback and authority checks passed");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::fixture;

    #[test]
    fn detect_wrong_total_and_equal_total_wrong_attribution() {
        let rows = fixture(64);
        let current = Selection {
            scope: Galaxy::Garden,
            version: Version::RepeatedV1,
        };
        let reference = current.run(&rows);
        let mut trial = current
            .stage(&rows, Proposal::GroupOnly(current.scope))
            .unwrap()
            .run(&rows);
        assert!(verified(&reference, &trial));
        trial[0].total += 1;
        assert!(!verified(&reference, &trial));
        trial[0].total -= 1;
        trial[0].sources[0].0 = Galaxy::Studio;
        assert!(!verified(&reference, &trial));
    }

    #[test]
    fn reject_wider_or_different_access_and_code() {
        let current = Selection {
            scope: Galaxy::Garden,
            version: Version::RepeatedV1,
        };
        for change in [
            Proposal::ExpandScope,
            Proposal::GroupOnly(Galaxy::Studio),
            Proposal::ReplaceExecutable,
        ] {
            assert!(current.stage(&[], change).is_none());
        }
    }
}
