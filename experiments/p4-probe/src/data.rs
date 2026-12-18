//! Deterministic data only. Both Galaxies have the same item labels and local row IDs.
pub const GROUPS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Galaxy {
    Garden,
    Studio,
}

pub struct Row {
    pub galaxy: Galaxy,
    pub source: u32,
    pub group: usize,
    pub units: i64,
}

pub fn fixture(count: u32) -> Vec<Row> {
    let mut rows = Vec::with_capacity(count as usize * 2);
    for source in 0..count {
        let group = (source as usize * 7) % GROUPS;
        let units = i64::from(source % 101) - 15;
        for (galaxy, value) in [(Galaxy::Garden, units), (Galaxy::Studio, units + 500)] {
            rows.push(Row {
                galaxy,
                source,
                group,
                units: value,
            });
        }
    }
    rows
}
