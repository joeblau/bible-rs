use scripture_core::prelude::*;

entities!(
    BloodshedAndDeceitOfNineveh,
    BringsReliefTo,
    ComparedWith,
    DrainingPool,
    EndOfOppression,
    Faces,
    FallOfNineveh,
    FallenThebes,
    God,
    JudahMayKeepItsFeasts,
    LikenedTo,
    Loses,
    Nahum,
    Nations,
    NewsOfNinevehsFall,
    Nineveh,
    OffersStrongholdTo,
    PlunderedTreasure,
    ThoseWhoTrust
);

pub fn chapter_1(w: &mut World) {
    w.link(God, OffersStrongholdTo, ThoseWhoTrust);
    w.link(Nineveh, Faces, EndOfOppression);
    w.command(Nahum, JudahMayKeepItsFeasts);
}

pub fn chapter_2(w: &mut World) {
    w.vision(Nahum, FallOfNineveh);
    w.link(Nineveh, LikenedTo, DrainingPool);
    w.link(Nineveh, Loses, PlunderedTreasure);
}

pub fn chapter_3(w: &mut World) {
    w.lament(Nahum, BloodshedAndDeceitOfNineveh);
    w.link(Nineveh, ComparedWith, FallenThebes);
    w.link(NewsOfNinevehsFall, BringsReliefTo, Nations);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ninevehs_fall_is_seen_as_a_draining_pool() {
        let mut world = World::default();
        chapter_2(&mut world);

        assert!(world.expressed(Nahum, Expression::Vision, FallOfNineveh));
        assert!(world.related(Nineveh, LikenedTo, DrainingPool));
        assert!(world.related(Nineveh, Loses, PlunderedTreasure));
    }
}
