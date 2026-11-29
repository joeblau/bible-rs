use scripture_core::prelude::*;

entities!(
    AccomplishmentThroughSpirit,
    Accuser,
    Accuses,
    Ancestors,
    AngelOfGod,
    AskGodForRain,
    AsksAbout,
    BethelDelegation,
    BranchWillBuildTemple,
    Broken,
    CalledToObserve,
    CarriedInVisionTo,
    Carries,
    ChildrenWillPlayInJerusalem,
    CleanGarments,
    ComingOfTheBranch,
    CrownJoshuaSonOfJehozadak,
    CurseOnThievesAndPerjurers,
    DayOfGodOnMountOfOlives,
    DefenseOfJerusalem,
    Donkey,
    DwellingAmongZionsPeople,
    FalseShepherds,
    FastingForSelfMissesItsPurpose,
    FastsBecomingFeasts,
    FeastOfBooths,
    FifthMonthFast,
    FleeFromBabylon,
    Flock,
    FlockEmployers,
    FlyingScroll,
    FountainForCleansing,
    FourChariotsBetweenBronzeMountains,
    FourHornsAndFourCraftsmen,
    GatheringFromEgyptAndAssyria,
    God,
    HeavyStone,
    HorsemenAmongMyrtles,
    HouseOfDavid,
    HouseOfGod,
    HumbleKing,
    Jerusalem,
    JoshuaBeforeTheAngel,
    JoshuaSonOfJehozadak,
    KingshipOverAllEarth,
    LampstandAndTwoOliveTrees,
    LeadAstray,
    LeadsInOracleTo,
    LikenedTo,
    LivingWatersFromJerusalem,
    ManWithMeasuringLine,
    MeasuringBasket,
    MercyForJerusalem,
    MournsInOracle,
    PeaceForNations,
    PiercedOne,
    Potter,
    Prophets,
    RebuildingOfJerusalem,
    Rebukes,
    ReceivesInVision,
    RefinementOfSurvivingThird,
    RefusedToHear,
    ReleaseOfPrisonersFromWaterlessPit,
    RemovalOfIdolsAndFalseProphets,
    Represent,
    ReturnToMe,
    ReturnToZion,
    RidesInOracle,
    ScatteredSheep,
    ShepherdingFlockForSlaughter,
    Shinar,
    ShowMercyAndProtectVulnerable,
    SpeakTruthAndJudgeFairly,
    SpiritOfGraceAndSupplication,
    StaffFavor,
    StaffUnion,
    StrengtheningOfJudahAndJoseph,
    StruckShepherd,
    SurvivingNations,
    ThirtyPiecesOfSilver,
    TwoAnointedOnes,
    TwoOliveTrees,
    WallOfFireAroundJerusalem,
    WomanInMeasuringBasket,
    Zechariah,
    ZerubbabelWillFinishTemple
);

pub fn chapter_1(w: &mut World) {
    w.command(God, ReturnToMe);
    w.vision(Zechariah, HorsemenAmongMyrtles);
    w.pray(AngelOfGod, MercyForJerusalem);
    w.promise(God, RebuildingOfJerusalem);
    w.vision(Zechariah, FourHornsAndFourCraftsmen);
}

pub fn chapter_2(w: &mut World) {
    w.vision(Zechariah, ManWithMeasuringLine);
    w.promise(God, WallOfFireAroundJerusalem);
    w.command(Zechariah, FleeFromBabylon);
    w.promise(God, DwellingAmongZionsPeople);
}

pub fn chapter_3(w: &mut World) {
    w.vision(Zechariah, JoshuaBeforeTheAngel);
    w.link(Accuser, Accuses, JoshuaSonOfJehozadak);
    w.link(God, Rebukes, Accuser);
    w.link(JoshuaSonOfJehozadak, ReceivesInVision, CleanGarments);
    w.promise(God, ComingOfTheBranch);
}

pub fn chapter_4(w: &mut World) {
    w.vision(Zechariah, LampstandAndTwoOliveTrees);
    w.teach(God, AccomplishmentThroughSpirit);
    w.promise(God, ZerubbabelWillFinishTemple);
    w.link(TwoOliveTrees, Represent, TwoAnointedOnes);
}

pub fn chapter_5(w: &mut World) {
    w.vision(Zechariah, FlyingScroll);
    w.link(FlyingScroll, Carries, CurseOnThievesAndPerjurers);
    w.vision(Zechariah, WomanInMeasuringBasket);
    w.link(MeasuringBasket, CarriedInVisionTo, Shinar);
}

pub fn chapter_6(w: &mut World) {
    w.vision(Zechariah, FourChariotsBetweenBronzeMountains);
    w.command(God, CrownJoshuaSonOfJehozadak);
    w.promise(God, BranchWillBuildTemple);
}

pub fn chapter_7(w: &mut World) {
    w.link(BethelDelegation, AsksAbout, FifthMonthFast);
    w.teach(God, FastingForSelfMissesItsPurpose);
    w.command(God, ShowMercyAndProtectVulnerable);
    w.link(Ancestors, RefusedToHear, Prophets);
}

pub fn chapter_8(w: &mut World) {
    w.promise(God, ReturnToZion);
    w.promise(God, ChildrenWillPlayInJerusalem);
    w.command(God, SpeakTruthAndJudgeFairly);
    w.promise(God, FastsBecomingFeasts);
}

pub fn chapter_9(w: &mut World) {
    w.link(HumbleKing, RidesInOracle, Donkey);
    w.promise(God, PeaceForNations);
    w.promise(God, ReleaseOfPrisonersFromWaterlessPit);
}

pub fn chapter_10(w: &mut World) {
    w.command(Zechariah, AskGodForRain);
    w.link(FalseShepherds, LeadAstray, Flock);
    w.promise(God, StrengtheningOfJudahAndJoseph);
    w.promise(God, GatheringFromEgyptAndAssyria);
}

pub fn chapter_11(w: &mut World) {
    w.mark(Zechariah, ShepherdingFlockForSlaughter);
    w.mark(StaffFavor, Broken);
    w.give(FlockEmployers, Zechariah, ThirtyPiecesOfSilver);
    w.give(Zechariah, Potter, ThirtyPiecesOfSilver);
    w.move_to(ThirtyPiecesOfSilver, HouseOfGod);
    w.mark(StaffUnion, Broken);
}

pub fn chapter_12(w: &mut World) {
    w.link(Jerusalem, LikenedTo, HeavyStone);
    w.promise(God, DefenseOfJerusalem);
    w.promise(God, SpiritOfGraceAndSupplication);
    w.link(HouseOfDavid, MournsInOracle, PiercedOne);
}

pub fn chapter_13(w: &mut World) {
    w.promise(God, FountainForCleansing);
    w.promise(God, RemovalOfIdolsAndFalseProphets);
    w.link(StruckShepherd, LeadsInOracleTo, ScatteredSheep);
    w.promise(God, RefinementOfSurvivingThird);
}

pub fn chapter_14(w: &mut World) {
    w.vision(Zechariah, DayOfGodOnMountOfOlives);
    w.promise(God, LivingWatersFromJerusalem);
    w.promise(God, KingshipOverAllEarth);
    w.link(SurvivingNations, CalledToObserve, FeastOfBooths);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_olive_trees_represent_the_anointed_ones() {
        let mut world = World::default();
        chapter_4(&mut world);

        assert!(world.expressed(Zechariah, Expression::Vision, LampstandAndTwoOliveTrees));
        assert!(world.related(TwoOliveTrees, Represent, TwoAnointedOnes));
        assert!(world.expressed(God, Expression::Promise, ZerubbabelWillFinishTemple));
    }
}
