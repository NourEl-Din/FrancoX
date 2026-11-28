//! Composes segments into whole-text candidates and keeps the top `k`.
//! Scores add across segments; a width-`k` beam is exact for additive
//! scores. Ties keep generation order (lexicon order), so output is
//! deterministic.

use std::collections::HashSet;

use crate::decode::Segment;

pub fn top_candidates(text: &str, segments: &[Segment], k: usize) -> Vec<(String, u64)> {
    let mut beam: Vec<(String, u64)> = vec![(String::new(), 0)];
    for seg in segments {
        if seg.options.is_empty() {
            let verbatim = &text[seg.start..seg.end];
            for (t, _) in &mut beam {
                t.push_str(verbatim);
            }
            continue;
        }
        let mut next = Vec::with_capacity(beam.len() * seg.options.len());
        for (t, s) in &beam {
            for (opt, os) in &seg.options {
                next.push((format!("{t}{opt}"), s.saturating_add(*os)));
            }
        }
        // Stable sort: equal scores keep lexicon order.
        next.sort_by_key(|c| std::cmp::Reverse(c.1));
        let mut seen = HashSet::new();
        next.retain(|(t, _)| seen.insert(t.clone()));
        next.truncate(k);
        beam = next;
    }
    beam
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combines_and_orders_by_total_score() {
        let segs = vec![
            Segment {
                start: 0,
                end: 1,
                options: vec![("X".into(), 10), ("x".into(), 5)],
            },
            Segment {
                start: 1,
                end: 2,
                options: vec![],
            },
            Segment {
                start: 2,
                end: 3,
                options: vec![("Y".into(), 8), ("y".into(), 4)],
            },
        ];
        let expected: Vec<(String, u64)> =
            vec![("X Y".into(), 18), ("X y".into(), 14), ("x Y".into(), 13)];
        assert_eq!(top_candidates("a b", &segs, 3), expected);
    }

    #[test]
    fn ties_keep_generation_order() {
        let segs = vec![Segment {
            start: 0,
            end: 1,
            options: vec![("B".into(), 5), ("A".into(), 5)],
        }];
        let expected: Vec<(String, u64)> = vec![("B".into(), 5)];
        assert_eq!(top_candidates("a", &segs, 1), expected);
    }
}
