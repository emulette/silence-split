use silence_split::{Analysis, Gap, Layout, PlanConfig, ScoreFrames, SegmentConfig, plan};
use std::{num::NonZeroUsize, time::Duration};

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}
fn scored(hop: u32, runs: &[(f32, usize)]) -> Analysis {
    let scores: Vec<f32> = runs
        .iter()
        .flat_map(|(v, n)| std::iter::repeat_n(*v, *n))
        .collect();
    Analysis::from_scores(
        Layout {
            sample_rate: 1000,
            channels: 1,
        },
        scores.len() as u64 * u64::from(hop),
        ScoreFrames {
            sample_rate: 1000,
            hop,
        },
        scores,
    )
    .unwrap()
}

#[test]
fn count_drop_keeps_max_when_a_feasible_plan_exists() {
    let input = scored(10, &[(0.9, 100), (0.0, 1000), (0.9, 200)]);
    let cfg = PlanConfig::new(ms(0), ms(1000), ms(1000))
        .unwrap()
        .gap(Gap::Drop);
    let segments = SegmentConfig::default();
    let feasible = plan(&input, &segments, &cfg);
    assert_eq!(feasible.pieces.len(), 4);
    assert!(feasible.pieces.iter().all(|p| !p.too_long));
    let counted = plan(&input, &segments, &cfg.count(NonZeroUsize::new(4).unwrap()));
    assert_eq!(counted.pieces.len(), 4);
    assert!(counted.pieces.iter().all(|p| !p.too_long), "{counted:?}");
}

#[test]
fn exact_two_thirty_second_pieces_are_feasible() {
    let input = scored(10, &[(0.9, 6000)]);
    let cfg = PlanConfig::new(ms(5000), ms(30000), ms(30000))
        .unwrap()
        .count(NonZeroUsize::new(2).unwrap());
    let result = plan(&input, &SegmentConfig::default(), &cfg);
    assert_eq!(result.pieces.len(), 2);
    assert!(result.pieces.iter().all(|p| !p.too_long), "{result:?}");
    assert_eq!(result.cuts[0].previous_end, 30_000);
}

#[test]
fn padding_must_not_exclude_every_cut_around_a_short_sound() {
    let input = scored(100, &[(0.0, 50), (0.9, 1), (0.0, 50)]);
    let segments = SegmentConfig::default().padding(ms(880), ms(1130));
    let cfg = PlanConfig::new(ms(760), ms(1120), ms(1480)).unwrap();
    let result = plan(&input, &segments, &cfg);
    assert!(result.pieces.iter().all(|p| !p.too_long), "{result:?}");
}
