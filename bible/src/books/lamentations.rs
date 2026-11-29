use scripture_core::prelude::*;

entities!(
    AbsentComforters,
    AfflictedSpeaker,
    AnointedKing,
    BitterSuffering,
    Captured,
    CityGates,
    Community,
    ComparedTo,
    Desolate,
    EdomWillFaceJudgment,
    ExamineYourWays,
    Exile,
    FadedGoldOfZion,
    FallOfZionsWalls,
    GodSeeMyAffliction,
    GodsDailyMercies,
    HearMyCry,
    HopeInGodsCompassion,
    HungerDuringSiege,
    Jerusalem,
    Judah,
    LostInheritance,
    Mourner,
    PourOutYourHeartForChildren,
    Recalls,
    RememberOurDisgrace,
    RestoreUsToYourself,
    Ruined,
    SilentMusicAtTheGate,
    StarvingChildren,
    Widow,
    Zion,
);

pub fn chapter_1(w: &mut World) {
    w.mark(Jerusalem, Desolate);
    w.move_to(Judah, Exile);
    w.lament(Zion, AbsentComforters);
    w.link(Zion, ComparedTo, Widow);
    w.pray(Zion, GodSeeMyAffliction);
}

pub fn chapter_2(w: &mut World) {
    w.lament(Mourner, FallOfZionsWalls);
    w.mark(CityGates, Ruined);
    w.lament(Mourner, StarvingChildren);
    w.command(Mourner, PourOutYourHeartForChildren);
}

pub fn chapter_3(w: &mut World) {
    w.lament(AfflictedSpeaker, BitterSuffering);
    w.link(AfflictedSpeaker, Recalls, GodsDailyMercies);
    w.teach(AfflictedSpeaker, HopeInGodsCompassion);
    w.command(AfflictedSpeaker, ExamineYourWays);
    w.pray(AfflictedSpeaker, HearMyCry);
}

pub fn chapter_4(w: &mut World) {
    w.lament(Mourner, FadedGoldOfZion);
    w.lament(Mourner, HungerDuringSiege);
    w.mark(AnointedKing, Captured);
    w.teach(Mourner, EdomWillFaceJudgment);
}

pub fn chapter_5(w: &mut World) {
    w.pray(Community, RememberOurDisgrace);
    w.lament(Community, LostInheritance);
    w.lament(Community, SilentMusicAtTheGate);
    w.pray(Community, RestoreUsToYourself);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_afflicted_speaker_recalls_mercy_and_prays_to_be_heard() {
        let mut world = World::default();
        chapter_3(&mut world);

        assert!(world.expressed(AfflictedSpeaker, Expression::Lament, BitterSuffering));
        assert!(world.related(AfflictedSpeaker, Recalls, GodsDailyMercies));
        assert!(world.expressed(AfflictedSpeaker, Expression::Prayer, HearMyCry));
    }
}
