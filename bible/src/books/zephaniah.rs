use scripture_core::prelude::*;

entities!(
    Ammon,
    Assyria,
    BeSilentBeforeGod,
    Cush,
    Desolation,
    Faces,
    FacesJudgmentFrom,
    GatheringOfTheOutcast,
    God,
    Jerusalem,
    JosiahsReign,
    Judah,
    JudgmentForBaalWorship,
    Moab,
    Nations,
    Nineveh,
    Philistia,
    PromisesPureSpeechTo,
    ProphesiesDuring,
    Rebellious,
    RejoicingOverRestoredZion,
    RichesCannotDeliverOnDayOfWrath,
    SeekJusticeAndHumility,
    Zephaniah
);

pub fn chapter_1(w: &mut World) {
    w.link(Zephaniah, ProphesiesDuring, JosiahsReign);
    w.link(Judah, Faces, JudgmentForBaalWorship);
    w.command(Zephaniah, BeSilentBeforeGod);
    w.teach(Zephaniah, RichesCannotDeliverOnDayOfWrath);
}

pub fn chapter_2(w: &mut World) {
    w.command(Zephaniah, SeekJusticeAndHumility);
    for nation in [Philistia, Moab, Ammon, Cush, Assyria] {
        w.link(nation, FacesJudgmentFrom, God);
    }
    w.link(Nineveh, Faces, Desolation);
}

pub fn chapter_3(w: &mut World) {
    w.mark(Jerusalem, Rebellious);
    w.link(God, PromisesPureSpeechTo, Nations);
    w.promise(God, GatheringOfTheOutcast);
    w.promise(God, RejoicingOverRestoredZion);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn god_promises_to_gather_the_outcasts_and_rejoice_over_zion() {
        let mut world = World::default();
        chapter_3(&mut world);

        assert!(world.has(Jerusalem, Rebellious));
        assert!(world.expressed(God, Expression::Promise, GatheringOfTheOutcast));
        assert!(world.expressed(God, Expression::Promise, RejoicingOverRestoredZion));
    }
}
