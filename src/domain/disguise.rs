use std::collections::{BTreeMap, HashMap};

use rand::{Rng, seq::SliceRandom};

use super::game::player::PlayerId;

const MAX_SHUFFLES: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disguise {
    masks: HashMap<PlayerId, Mask>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Mask {
    shown_by_real: BTreeMap<PlayerId, PlayerId>,
    real_by_shown: BTreeMap<PlayerId, PlayerId>,
}

#[derive(Debug, Clone, Copy)]
pub struct Lens<'a>(Option<&'a Mask>);

impl Disguise {
    pub fn generate<R>(players: &[PlayerId], rng: &mut R) -> Self
    where
        R: Rng + ?Sized,
    {
        let masks = players
            .iter()
            .map(|&viewer| {
                let others: Vec<PlayerId> = players
                    .iter()
                    .copied()
                    .filter(|&other| other != viewer)
                    .collect();
                let shown = derange(&others, rng);
                (viewer, Mask::new(&others, &shown))
            })
            .collect();
        Self { masks }
    }

    pub fn lens(&self, viewer: PlayerId) -> Lens<'_> {
        Lens(self.masks.get(&viewer))
    }
}

impl Mask {
    fn new(real: &[PlayerId], shown: &[PlayerId]) -> Self {
        Self {
            shown_by_real: real.iter().copied().zip(shown.iter().copied()).collect(),
            real_by_shown: shown.iter().copied().zip(real.iter().copied()).collect(),
        }
    }
}

impl Lens<'_> {
    pub fn identity() -> Self {
        Lens(None)
    }

    pub fn is_identity(&self) -> bool {
        self.0.is_none()
    }

    pub fn show(&self, real: PlayerId) -> PlayerId {
        self.0
            .and_then(|mask| mask.shown_by_real.get(&real))
            .copied()
            .unwrap_or(real)
    }

    pub fn real(&self, shown: PlayerId) -> PlayerId {
        self.0
            .and_then(|mask| mask.real_by_shown.get(&shown))
            .copied()
            .unwrap_or(shown)
    }
}

fn derange<R>(items: &[PlayerId], rng: &mut R) -> Vec<PlayerId>
where
    R: Rng + ?Sized,
{
    let mut shuffled = items.to_vec();
    if items.len() < 2 {
        return shuffled;
    }
    for _ in 0..MAX_SHUFFLES {
        shuffled.shuffle(rng);
        if moves_everyone(items, &shuffled) {
            return shuffled;
        }
    }
    let mut rotated = items.to_vec();
    rotated.rotate_left(1);
    rotated
}

fn moves_everyone(items: &[PlayerId], shuffled: &[PlayerId]) -> bool {
    items
        .iter()
        .zip(shuffled)
        .all(|(item, moved)| item != moved)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use rand::{SeedableRng, rngs::StdRng};

    use super::*;

    fn ids(count: usize) -> Vec<PlayerId> {
        (0..count).map(|_| PlayerId::generate()).collect()
    }

    #[test]
    fn everyone_sees_themselves_and_nobody_else_under_their_real_id() {
        let players = ids(7);
        for seed in 0..100 {
            let disguise = Disguise::generate(&players, &mut StdRng::seed_from_u64(seed));
            for &viewer in &players {
                let lens = disguise.lens(viewer);
                assert_eq!(lens.show(viewer), viewer);
                let shown: BTreeSet<PlayerId> = players
                    .iter()
                    .filter(|&&other| other != viewer)
                    .map(|&other| {
                        let alias = lens.show(other);
                        assert_ne!(alias, other, "không ai giữ đúng id thật");
                        assert_ne!(alias, viewer, "không ai mang id của người xem");
                        alias
                    })
                    .collect();
                assert_eq!(shown.len(), players.len() - 1, "không trùng tên");
            }
        }
    }

    #[test]
    fn real_reverses_show() {
        let players = ids(5);
        let disguise = Disguise::generate(&players, &mut StdRng::seed_from_u64(3));
        for &viewer in &players {
            let lens = disguise.lens(viewer);
            for &other in &players {
                assert_eq!(lens.real(lens.show(other)), other);
            }
        }
    }

    #[test]
    fn viewers_get_different_disguises() {
        let players = ids(6);
        let disguise = Disguise::generate(&players, &mut StdRng::seed_from_u64(8));
        let third = players[2];
        let seen_as: BTreeSet<PlayerId> = players
            .iter()
            .filter(|&&viewer| viewer != third)
            .map(|&viewer| disguise.lens(viewer).show(third))
            .collect();
        assert!(
            seen_as.len() > 1,
            "các người xem phải có bản tráo khác nhau"
        );
    }

    #[test]
    fn unknown_viewer_and_identity_lens_change_nothing() {
        let players = ids(5);
        let disguise = Disguise::generate(&players, &mut StdRng::seed_from_u64(1));
        let outsider = PlayerId::generate();
        let lens = disguise.lens(outsider);
        assert!(lens.is_identity());
        assert_eq!(lens.show(players[0]), players[0]);
        assert!(Lens::identity().is_identity());
        assert_eq!(disguise.lens(players[0]).real(outsider), outsider);
    }

    #[test]
    fn derange_falls_back_to_rotation_and_handles_tiny_lists() {
        let items = ids(4);
        assert!(moves_everyone(
            &items,
            &derange(&items, &mut StdRng::seed_from_u64(0))
        ));
        let one = ids(1);
        assert_eq!(derange(&one, &mut StdRng::seed_from_u64(0)), one);
        let mut rotated = items.clone();
        rotated.rotate_left(1);
        assert!(moves_everyone(&items, &rotated));
    }
}
