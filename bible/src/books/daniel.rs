use scripture_core::prelude::*;

entities!(
    Abednego,
    Administrator,
    Aided,
    AncientOfDaysInCourt,
    AwakeningOfSleepersInDust,
    AzariahOfJudah,
    Babylon,
    BabylonianKingdom,
    Belshazzar,
    BelshazzarsFeast,
    Belteshazzar,
    BlessedWait,
    ConflictBetweenNorthAndSouth,
    Daniel,
    DanielsDailyPrayers,
    DanielsMourning,
    DanielsPropheticSevens,
    DanielsRestAndInheritance,
    DanielsVision,
    DariusTheMede,
    Days,
    DrivenFromHumanCompany,
    EverlastingDominion,
    Fasting,
    FieryFurnace,
    FiguresSeenInFurnace,
    ForgivenessForIsrael,
    FourBeastsFromSea,
    FourHornsReplacingBrokenHorn,
    FourJudeanYouths,
    FourthFigure,
    Gabriel,
    Goat,
    GoatWithGreatHorn,
    God,
    GoldenImage,
    GreatTreeCutToStump,
    Greece,
    HananiahOfJudah,
    HandWritingOnWall,
    HealthyAfterTrial,
    HeavenlyInterpreter,
    HeavenlyMessenger,
    HeavenlyMessengersDelay,
    HelpFromGod,
    HumanKingdoms,
    Instructed,
    Interpreted,
    IntervalFromRemovalOfOffering,
    JeremiahsDesolationOfJerusalem,
    KingWillReachHisEnd,
    KingdomNumberedAndWeighed,
    KingsMysteryByNight,
    Lions,
    LionsDen,
    ManClothedInLinen,
    MediaAndPersia,
    Meshach,
    Michael,
    MichaelWillArise,
    Mishael,
    MouthsShut,
    Nebuchadnezzar,
    OneLikeSonOfMan,
    Outlasts,
    OutsideLionsDen,
    People,
    PlainOfDura,
    Prayers,
    Ram,
    RamWithUnequalHorns,
    ReasonReturned,
    Received,
    Receives,
    RefusedImageWorship,
    Renamed,
    Represents,
    RestorationOfJerusalem,
    RevelationOfKingsDream,
    RoyalPrayerBan,
    RulerOfBabylonProvince,
    SaintsWillReceiveKingdom,
    SanctuaryWillBeProfaned,
    SealTheBookUntilEnd,
    Sevens,
    Shadrach,
    ShowMercyToThePoor,
    SonOfMan,
    StatueOfFourMetals,
    StoneKingdom,
    Strengthened,
    TempleVessels,
    TheWiseWillInstructMany,
    ThirdRulerOfKingdom,
    TigrisRiver,
    TreeRepresentsTheKing,
    UnderstandingOfVisions,
    Unharmed,
    UnharmedByFire,
    VegetableAndWaterTrial,
    Weeks,
    Witnessed,
    Years,
);

pub fn chapter_1(w: &mut World) {
    w.move_to(Daniel, Babylon);
    w.link(Daniel, Renamed, Belteshazzar);
    w.link(HananiahOfJudah, Renamed, Shadrach);
    w.link(Mishael, Renamed, Meshach);
    w.link(AzariahOfJudah, Renamed, Abednego);
    w.count(VegetableAndWaterTrial, Days, 10);
    w.mark(FourJudeanYouths, HealthyAfterTrial);
    w.give(God, Daniel, UnderstandingOfVisions);
}

pub fn chapter_2(w: &mut World) {
    w.vision(Nebuchadnezzar, StatueOfFourMetals);
    w.pray(Daniel, RevelationOfKingsDream);
    w.vision(Daniel, KingsMysteryByNight);
    w.praise(Daniel, God);
    w.link(StoneKingdom, Outlasts, HumanKingdoms);
    w.appoint(Nebuchadnezzar, Daniel, RulerOfBabylonProvince);
}

pub fn chapter_3(w: &mut World) {
    w.create(Nebuchadnezzar, GoldenImage);
    w.move_to(GoldenImage, PlainOfDura);
    let companions = [Shadrach, Meshach, Abednego];
    for companion in companions {
        w.mark(companion, RefusedImageWorship);
        w.move_to(companion, FieryFurnace);
    }
    w.count(FiguresSeenInFurnace, People, 4);
    w.link(Nebuchadnezzar, Witnessed, FourthFigure);
    for companion in companions {
        w.move_to(companion, PlainOfDura);
        w.mark(companion, UnharmedByFire);
    }
    w.praise(Nebuchadnezzar, God);
}

pub fn chapter_4(w: &mut World) {
    w.vision(Nebuchadnezzar, GreatTreeCutToStump);
    w.teach(Daniel, TreeRepresentsTheKing);
    w.command(Daniel, ShowMercyToThePoor);
    w.mark(Nebuchadnezzar, DrivenFromHumanCompany);
    w.mark(Nebuchadnezzar, ReasonReturned);
    w.praise(Nebuchadnezzar, God);
    w.unmark(Nebuchadnezzar, DrivenFromHumanCompany);
}

pub fn chapter_5(w: &mut World) {
    w.move_to(TempleVessels, BelshazzarsFeast);
    w.link(Belshazzar, Witnessed, HandWritingOnWall);
    w.teach(Daniel, KingdomNumberedAndWeighed);
    w.appoint(Belshazzar, Daniel, ThirdRulerOfKingdom);
    w.die(Belshazzar);
    w.link(DariusTheMede, Received, BabylonianKingdom);
}

pub fn chapter_6(w: &mut World) {
    w.appoint(DariusTheMede, Daniel, Administrator);
    w.count(RoyalPrayerBan, Days, 30);
    w.count(DanielsDailyPrayers, Prayers, 3);
    w.pray(Daniel, HelpFromGod);
    w.move_to(Daniel, LionsDen);
    w.mark(Lions, MouthsShut);
    if w.has(Lions, MouthsShut) {
        w.mark(Daniel, Unharmed);
        w.move_to(Daniel, OutsideLionsDen);
    }
    w.praise(DariusTheMede, God);
}

pub fn chapter_7(w: &mut World) {
    w.vision(Daniel, FourBeastsFromSea);
    w.vision(Daniel, AncientOfDaysInCourt);
    w.vision(Daniel, OneLikeSonOfMan);
    w.link(SonOfMan, Receives, EverlastingDominion);
    w.teach(HeavenlyInterpreter, SaintsWillReceiveKingdom);
}

pub fn chapter_8(w: &mut World) {
    w.vision(Daniel, RamWithUnequalHorns);
    w.vision(Daniel, GoatWithGreatHorn);
    w.vision(Daniel, FourHornsReplacingBrokenHorn);
    w.link(Ram, Represents, MediaAndPersia);
    w.link(Goat, Represents, Greece);
    w.link(Gabriel, Interpreted, DanielsVision);
}

pub fn chapter_9(w: &mut World) {
    w.count(JeremiahsDesolationOfJerusalem, Years, 70);
    w.mark(Daniel, Fasting);
    w.pray(Daniel, ForgivenessForIsrael);
    w.pray(Daniel, RestorationOfJerusalem);
    w.link(Gabriel, Instructed, Daniel);
    w.count(DanielsPropheticSevens, Sevens, 70);
}

pub fn chapter_10(w: &mut World) {
    w.count(DanielsMourning, Weeks, 3);
    w.move_to(Daniel, TigrisRiver);
    w.vision(Daniel, ManClothedInLinen);
    w.count(HeavenlyMessengersDelay, Days, 21);
    w.link(Michael, Aided, HeavenlyMessenger);
    w.mark(Daniel, Strengthened);
}

pub fn chapter_11(w: &mut World) {
    w.teach(HeavenlyMessenger, ConflictBetweenNorthAndSouth);
    w.teach(HeavenlyMessenger, SanctuaryWillBeProfaned);
    w.teach(HeavenlyMessenger, TheWiseWillInstructMany);
    w.teach(HeavenlyMessenger, KingWillReachHisEnd);
}

pub fn chapter_12(w: &mut World) {
    w.teach(HeavenlyMessenger, MichaelWillArise);
    w.promise(HeavenlyMessenger, AwakeningOfSleepersInDust);
    w.command(HeavenlyMessenger, SealTheBookUntilEnd);
    w.count(IntervalFromRemovalOfOffering, Days, 1290);
    w.count(BlessedWait, Days, 1335);
    w.promise(HeavenlyMessenger, DanielsRestAndInheritance);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_king_sees_four_figures_and_all_three_companions_emerge_unharmed() {
        let mut world = World::default();
        chapter_3(&mut world);

        assert_eq!(world.quantity(FiguresSeenInFurnace, People), Some(4));
        for companion in [Shadrach, Meshach, Abednego] {
            assert!(world.located(companion, PlainOfDura));
            assert!(world.has(companion, UnharmedByFire));
        }
    }
}
