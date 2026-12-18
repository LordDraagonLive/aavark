mod data;
mod delegation;
mod report;
mod timing;
use data::{Galaxy, fixture};
use timing::{summarize, timed};

fn main() {
    let mut samples = Vec::new();
    for _ in 0..5 {
        let (rows, elapsed) = timed(|| fixture(100_000));
        samples.push(elapsed);
        assert!(
            rows.chunks_exact(2)
                .all(|pair| pair[0].galaxy == Galaxy::Garden
                    && pair[1].galaxy == Galaxy::Studio
                    && pair[0].group == pair[1].group
                    && pair[0].source == pair[1].source
                    && pair[0].units != pair[1].units)
        );
    }
    summarize("fixture_generation", &samples);
    let rows = fixture(100_000);
    for galaxy in [Galaxy::Garden, Galaxy::Studio] {
        report::exercise(&rows, galaxy);
    }
    delegation::exercise();
}
