//! Ten further scenes for each group.

pub(crate) mod ascii_solids;
pub(crate) mod more_3d;
pub(crate) mod more_characters;
pub(crate) mod more_shapes_nature;
pub(crate) mod more_tunnels_abstract;
pub(crate) mod more_games;
pub(crate) mod word_art;
pub(crate) mod word_art_a;
pub(crate) mod word_art_b;
pub(crate) mod word_art_c;
pub(crate) mod word_art_d;
pub(crate) mod word_art_g;
pub(crate) mod more_yours_two;
pub(crate) mod word_art_e;
pub(crate) mod word_art_f;
pub(crate) mod more_yours;
pub(crate) mod more_information;
pub(crate) mod more_information_two;
pub(crate) mod more_games_generative;
pub(crate) mod more_generative;
pub(crate) mod more_nature;
pub(crate) mod more_shapes;
pub(crate) mod more_tunnels;
pub(crate) mod characters;
pub(crate) mod games;
pub(crate) mod nature;
pub(crate) mod shapes;
pub(crate) mod patterns;
pub(crate) mod information;
pub(crate) mod yours;
pub(crate) mod classics;
pub(crate) mod generative;
mod space;
pub(crate) mod solid;
pub(crate) mod tunnels;

#[cfg(test)]
mod tests {
    use super::{classics, games, patterns, shapes, solid};

    #[test]
    fn the_rules_are_kept() {
        // Tiles slide up together, and one made by joining does not join again.
        assert_eq!(games::merge([2, 2, 2, 2]), [4, 4, 0, 0]);
        assert_eq!(games::merge([0, 4, 0, 4]), [8, 0, 0, 0]);
        assert_eq!(games::merge([4, 4, 8, 0]), [8, 8, 0, 0]);
        // A Hilbert curve visits every cell once, one step at a time.
        let cells: Vec<_> = (0..64).map(|d| shapes::hilbert_point(8, d)).collect();
        assert_eq!(cells.iter().collect::<std::collections::HashSet<_>>().len(), 64);
        assert!(cells.windows(2).all(|p| p[0].0.abs_diff(p[1].0) + p[0].1.abs_diff(p[1].1) == 1));
        // Rule 90 lights a cell when exactly one of its neighbours was lit.
        assert_eq!(patterns::automaton(&[false, false, true, false, false], 90), [false, true, false, true, false]);
        // The tower never has a larger disc moved onto a smaller one.
        for n in 0..63 {
            let (now, next) = (solid::tower(6, n), solid::tower(6, n + 1));
            let moved: Vec<_> = (0..6).filter(|&k| now[k] != next[k]).collect();
            assert_eq!(moved.len(), 1);
            let k = moved[0];
            assert!((0..k).all(|s| now[s] != now[k] && now[s] != next[k]));
        }
        assert_eq!(solid::tower(6, 63), [2; 6]);
        // The last try has eight queens of which none attacks another.
        let last = classics::queens_tries().pop().unwrap();
        for (r, &c) in last.iter().enumerate() {
            assert!(last.iter().enumerate().all(|(s, &d)| r == s || (c != d && c.abs_diff(d) != r.abs_diff(s))));
        }
        // A die shows one to six spots.
        assert!((1..=6).all(|v| solid::pips(v).len() == v as usize));
        // Circles of the gasket touch but never overlap.
        let circles = classics::gasket();
        for (i, a) in circles.iter().enumerate() {
            for b in &circles[..i] {
                let apart = (a[1] / a[0] - b[1] / b[0]).hypot(a[2] / a[0] - b[2] / b[0]);
                assert!(apart > 1.0 / a[0] + 1.0 / b[0] - 1e-3, "{a:?} {b:?}");
            }
        }
    }
}
