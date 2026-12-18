//! Ticket 0051: the engine at low sample rates. Below `MIN_RATE` it
//! passes audio through; at and above, the voices' floor clears the
//! analysis's lag and a tick.

use charm::analysis::Analysis;
use charm::engine::{CharmEngine, MIN_RATE, TICK};
use charm::flock::FLOOR;
use silkscreen::bridge::Engine;

fn signal(len: usize) -> Vec<f32> {
    let mut seed = 7u32;
    (0..len)
        .map(|n| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = (seed >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
            // Bursts, so the analysis has onsets to find.
            if (n / 300) % 3 == 0 {
                noise
            } else {
                0.01 * noise
            }
        })
        .collect()
}

/// Process `len` samples in blocks of `block`, in stereo and mono; return
/// the stereo output.
fn run(rate: f32, len: usize, block: usize) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let mut e = CharmEngine::new(rate);
    e.reset();
    let (mut l, mut r) = (
        signal(len),
        signal(len).iter().rev().copied().collect::<Vec<_>>(),
    );
    for (cl, cr) in l.chunks_mut(block).zip(r.chunks_mut(block)) {
        e.process(&mut [cl, cr]);
    }
    let mut m = signal(len);
    for c in m.chunks_mut(block) {
        e.process(&mut [c]);
    }
    (l, r, m)
}

#[test]
fn the_two_assertions_hold_from_the_threshold_up() {
    // The same arithmetic as `CharmEngine::new`'s assertions.
    let holds = |rate: f32| {
        let analysis = Analysis::new(rate, 100.0);
        let max_lag = analysis.lag() + TICK + 1;
        let floor_clears = ((FLOOR * f64::from(rate)) as usize) > max_lag + 1;
        let fits = max_lag < (((FLOOR + 2.0) * f64::from(rate)).ceil() as usize + TICK);
        (floor_clears, fits)
    };
    assert!(!holds(MIN_RATE - 0.25).0, "MIN_RATE is not the lowest");
    let mut rate = MIN_RATE;
    while rate < 400_000.0 {
        assert_eq!(holds(rate), (true, true), "at {rate} Hz");
        rate += 0.37;
    }
}

#[test]
fn it_builds_and_runs_without_panic_at_low_rates() {
    let rates = [
        1234.5677,
        MIN_RATE - 0.01,
        MIN_RATE,
        MIN_RATE + 0.01,
        0.0,
        1.0,
        16.0,
        100.0,
        8000.0,
        11_025.0,
        f32::NAN,
        -44_100.0,
    ];
    for rate in rates {
        for block in [1, 32, 33, 512] {
            let (l, r, m) = run(rate, 6000, block);
            for v in l.iter().chain(&r).chain(&m) {
                assert!(v.is_finite(), "at {rate} Hz, block {block}");
            }
        }
    }
}

#[test]
fn below_the_threshold_the_audio_passes_through_dry() {
    for rate in [1234.5677, 8000.0, MIN_RATE - 0.01] {
        let (l, r, m) = run(rate, 5000, 77);
        assert_eq!(l, signal(5000), "at {rate} Hz");
        assert_eq!(r, signal(5000).iter().rev().copied().collect::<Vec<_>>());
        assert_eq!(m, signal(5000));
    }
    // And at the threshold it does something.
    let (l, ..) = run(MIN_RATE, 5000, 77);
    assert_ne!(l, signal(5000));
}

#[test]
fn a_dry_engine_still_reports_no_latency_and_resets() {
    let mut e = CharmEngine::new(1234.5677);
    assert_eq!(CharmEngine::LATENCY, 0);
    e.reset();
    let mut x = [0.5f32; 64];
    e.process(&mut [&mut x]);
    assert!(x.iter().all(|&v| v == 0.5));
    e.frame(&mut |_| {});
}
