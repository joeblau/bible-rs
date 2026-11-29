use scripture_core::prelude::*;

entities!(
    AccidentalKillerMayFleeToRefuge,
    AgeAtDeath,
    AllottedTo,
    AnswerAmenToCovenantCurses,
    AppointImpartialJudges,
    AppointmentOfImpartialJudges,
    AscendNeboToSeeLand,
    Asherites,
    AssignedTo,
    BeFaithfulInMarriage,
    Benjaminites,
    Betrothal,
    Bezer,
    BlessGodAfterEating,
    Blesses,
    Blessing,
    BlessingsForObedience,
    BookOfTheLaw,
    BringFirstfruitsToPriest,
    BringOfferingsToChosenPlace,
    BuildAltarOnMountEbal,
    BuildParapetAroundRoof,
    BuryExecutedPersonBeforeNight,
    Canaan,
    CelebratedAt,
    ChooseLifeAndLoveGod,
    ChoseToStay,
    CircumciseYourHeart,
    CityOfRefuge,
    CommandmentNearInMouthAndHeart,
    CompletedSixYears,
    ConfessionOfAncestryAndDeliverance,
    CovenantFaithfulnessToThoseWhoLoveHim,
    CovenantInMoab,
    CrossingOfZered,
    Curse,
    CursesForDisobedience,
    Danites,
    DaysMourningMoses,
    DaysOfIntercession,
    DebtRelease,
    DeclareThirdYearTitheDistribution,
    DefeatOfOg,
    DefeatOfSihon,
    DepartureFromHoreb,
    DesignatedFor,
    DistinguishCleanAndUncleanFood,
    DoNotCovet,
    DoNotMurder,
    DoNotMuzzleThreshingOx,
    DoNotSteal,
    EasternTribes,
    EatTithesAtChosenPlace,
    EldersAnswerForUnsolvedDeath,
    ElectionFromLoveAndOath,
    Enters,
    EntrustedWith,
    Exile,
    Fear,
    FeastOfBooths,
    FeastOfWeeks,
    FilledWithWisdom,
    FirstbornInheritance,
    Foreigners,
    Free,
    FruitfulHarvest,
    Fruitfulness,
    FutureGenerations,
    Gadites,
    GiveGenerouslyToThePoor,
    GiveTrueWitness,
    God,
    GodIsOne,
    GodsChosenPlace,
    Golan,
    GoldenCalfRebellion,
    GraveInMoab,
    GuardAgainstSecretIdolatry,
    HandPickingPermittedInNeighborsField,
    HarvestGleanings,
    HebrewServant,
    HonorFirstbornInheritance,
    HonorGodsName,
    HonorParents,
    HonorVoluntaryVows,
    IncludedIn,
    InscribeLawOnPlasteredStones,
    InvestigateReportsOfApostasy,
    Israel,
    IsraelRequestedMediatorAtHoreb,
    Issacharites,
    JeshurunsProsperityAndRebellion,
    Josephites,
    Joshua,
    Judahites,
    KeepCampClean,
    KeepingCovenant,
    KingMustCopyAndReadLaw,
    KingMustLimitHorsesWivesAndWealth,
    LandGivenForGodsOath,
    LawsConcerningMarriageAccusations,
    LeaveGleaningsForVulnerable,
    LeaveMotherBirdWhenTakingYoung,
    LevirateMarriageObligation,
    Levites,
    LevitesSetApartToCarryArk,
    LeviticalPriests,
    LocalTithe,
    LoveGodWithHeartSoulAndStrength,
    LoveTheForeigner,
    MannaTaughtDependenceOnGod,
    MinimumWitnesses,
    Moses,
    MosesIntercededForIsrael,
    MountEbal,
    MountGerizim,
    MountNebo,
    Naphtalites,
    ObserveSabbath,
    OfferPeaceToDistantCities,
    Orphans,
    Passover,
    PayDayLaborerBySunset,
    PermissionToCrossJordan,
    Permits,
    PlaceLawBesideArk,
    PlainsOfMoab,
    PledgesObedienceTo,
    PreserveBoundaryMarkers,
    PreserveFruitTreesDuringSiege,
    PreserveMillstonesFromSeizure,
    PriestsShareInOfferings,
    Promised,
    ProphetLikeMoses,
    ProvideForLevites,
    ProvidesFor,
    PublicLawReading,
    RamothGilead,
    ReferDifficultCasesToPriestsAndJudge,
    RefrainFromConsumingBlood,
    RefusalToEnterAtKadesh,
    RefuseBribes,
    RegatheringUponReturn,
    RejectCanaaniteGods,
    RejectCarvedImages,
    RejectDivination,
    RejectEnticementsToIdolatry,
    RejectingCovenant,
    ReleaseDebtsOfFellowIsraelites,
    RememberAmaleksTreatmentOfTheWeary,
    RememberRevelationAtHoreb,
    RememberSourceOfWealth,
    ReplacementTabletsKeptInArk,
    ReservedFor,
    RespectEdomMoabAndAmmonBorders,
    ReturnFromArmy,
    ReturnFromExile,
    ReturnStrayingLivestock,
    ReturnedToGod,
    Reubenites,
    RevealedThingsBelongToIsraelAndChildren,
    SeasonalRainForFaithfulness,
    Sees,
    SetApartAccessibleRefugeCities,
    Shares,
    ShelterEscapedSlave,
    SignsDoNotAuthorizeWorshipOfOtherGods,
    Simeonites,
    SongOfMoses,
    SuccessorToMoses,
    SupplyFreedServantsFromFlockAndHarvest,
    TeachChildrenAtHomeAndOnTheRoad,
    TeachChildrenGodsCommands,
    TeachIsraelSongAsWitness,
    TeachingTheLaw,
    TestPropheticPredictions,
    Transjordan,
    UndedicatedHouse,
    UneatenVineyard,
    UseHonestWeightsAndMeasures,
    ValidAccusation,
    ViewLandFromPisgahAndCommissionJoshua,
    WarnedOf,
    Widows,
    WildernessJourneyToZered,
    WorshipGodAlone,
    WriteCommandsOnDoorpostsAndGates,
    Years,
    YearsBetweenCollections,
    YearsBetweenReadings,
    YearsBetweenReleases,
    YearsInWilderness,
    Zebulunites
);

pub fn chapter_1(w: &mut World) {
    w.move_to(Moses, PlainsOfMoab);
    w.teach(Moses, DepartureFromHoreb);
    w.teach(Moses, AppointmentOfImpartialJudges);
    w.teach(Moses, RefusalToEnterAtKadesh);
}

pub fn chapter_2(w: &mut World) {
    w.teach(Moses, RespectEdomMoabAndAmmonBorders);
    w.teach(Moses, CrossingOfZered);
    w.teach(Moses, DefeatOfSihon);
    w.count(WildernessJourneyToZered, Years, 38);
}

pub fn chapter_3(w: &mut World) {
    w.teach(Moses, DefeatOfOg);
    w.link(Transjordan, AllottedTo, EasternTribes);
    w.pray(Moses, PermissionToCrossJordan);
    w.command(God, ViewLandFromPisgahAndCommissionJoshua);
}

pub fn chapter_4(w: &mut World) {
    w.command(Moses, RememberRevelationAtHoreb);
    w.command(Moses, RejectCarvedImages);
    for city in [Bezer, RamothGilead, Golan] {
        w.mark(city, CityOfRefuge);
    }
}

pub fn chapter_5(w: &mut World) {
    for commandment in [
        WorshipGodAlone,
        RejectCarvedImages,
        HonorGodsName,
        ObserveSabbath,
        HonorParents,
        DoNotMurder,
        BeFaithfulInMarriage,
        DoNotSteal,
        GiveTrueWitness,
        DoNotCovet,
    ] {
        w.command(Moses, commandment);
    }
    w.teach(Moses, IsraelRequestedMediatorAtHoreb);
}

pub fn chapter_6(w: &mut World) {
    w.teach(Moses, GodIsOne);
    w.command(Moses, LoveGodWithHeartSoulAndStrength);
    w.command(Moses, TeachChildrenAtHomeAndOnTheRoad);
    w.command(Moses, WriteCommandsOnDoorpostsAndGates);
}

pub fn chapter_7(w: &mut World) {
    w.teach(Moses, ElectionFromLoveAndOath);
    w.command(Moses, RejectCanaaniteGods);
    w.promise(God, CovenantFaithfulnessToThoseWhoLoveHim);
}

pub fn chapter_8(w: &mut World) {
    w.count(Israel, YearsInWilderness, 40);
    w.teach(Moses, MannaTaughtDependenceOnGod);
    w.command(Moses, BlessGodAfterEating);
    w.command(Moses, RememberSourceOfWealth);
}

pub fn chapter_9(w: &mut World) {
    w.teach(Moses, LandGivenForGodsOath);
    w.teach(Moses, GoldenCalfRebellion);
    w.teach(Moses, MosesIntercededForIsrael);
    w.count(Moses, DaysOfIntercession, 40);
}

pub fn chapter_10(w: &mut World) {
    w.teach(Moses, ReplacementTabletsKeptInArk);
    w.teach(Moses, LevitesSetApartToCarryArk);
    w.command(Moses, LoveTheForeigner);
    w.command(Moses, CircumciseYourHeart);
}

pub fn chapter_11(w: &mut World) {
    w.command(Moses, TeachChildrenGodsCommands);
    w.link(MountGerizim, DesignatedFor, Blessing);
    w.link(MountEbal, DesignatedFor, Curse);
    w.promise(God, SeasonalRainForFaithfulness);
}

pub fn chapter_12(w: &mut World) {
    w.command(Moses, BringOfferingsToChosenPlace);
    w.command(Moses, ProvideForLevites);
    w.command(Moses, RefrainFromConsumingBlood);
}

pub fn chapter_13(w: &mut World) {
    w.teach(Moses, SignsDoNotAuthorizeWorshipOfOtherGods);
    w.command(Moses, RejectEnticementsToIdolatry);
    w.command(Moses, InvestigateReportsOfApostasy);
}

pub fn chapter_14(w: &mut World) {
    w.teach(Moses, DistinguishCleanAndUncleanFood);
    w.command(Moses, EatTithesAtChosenPlace);
    w.count(LocalTithe, YearsBetweenCollections, 3);
    for beneficiary in [Levites, Foreigners, Orphans, Widows] {
        w.link(LocalTithe, ProvidesFor, beneficiary);
    }
}

pub fn chapter_15(w: &mut World) {
    w.count(DebtRelease, YearsBetweenReleases, 7);
    w.command(Moses, ReleaseDebtsOfFellowIsraelites);
    w.command(Moses, GiveGenerouslyToThePoor);
    w.command(Moses, SupplyFreedServantsFromFlockAndHarvest);
    if w.has(HebrewServant, CompletedSixYears) && !w.has(HebrewServant, ChoseToStay) {
        w.mark(HebrewServant, Free);
    }
}

pub fn chapter_16(w: &mut World) {
    for feast in [Passover, FeastOfWeeks, FeastOfBooths] {
        w.link(feast, CelebratedAt, GodsChosenPlace);
    }
    w.command(Moses, AppointImpartialJudges);
    w.command(Moses, RefuseBribes);
}

pub fn chapter_17(w: &mut World) {
    w.command(Moses, ReferDifficultCasesToPriestsAndJudge);
    w.command(Moses, KingMustCopyAndReadLaw);
    w.command(Moses, KingMustLimitHorsesWivesAndWealth);
}

pub fn chapter_18(w: &mut World) {
    w.teach(Moses, PriestsShareInOfferings);
    w.command(Moses, RejectDivination);
    w.promise(God, ProphetLikeMoses);
    w.teach(Moses, TestPropheticPredictions);
}

pub fn chapter_19(w: &mut World) {
    w.command(Moses, SetApartAccessibleRefugeCities);
    w.teach(Moses, AccidentalKillerMayFleeToRefuge);
    w.command(Moses, PreserveBoundaryMarkers);
    w.count(ValidAccusation, MinimumWitnesses, 2);
}

pub fn chapter_20(w: &mut World) {
    for exemption in [UndedicatedHouse, UneatenVineyard, Betrothal, Fear] {
        w.link(exemption, Permits, ReturnFromArmy);
    }
    w.command(Moses, OfferPeaceToDistantCities);
    w.command(Moses, PreserveFruitTreesDuringSiege);
}

pub fn chapter_21(w: &mut World) {
    w.teach(Moses, EldersAnswerForUnsolvedDeath);
    w.command(Moses, HonorFirstbornInheritance);
    w.count(FirstbornInheritance, Shares, 2);
    w.command(Moses, BuryExecutedPersonBeforeNight);
}

pub fn chapter_22(w: &mut World) {
    w.command(Moses, ReturnStrayingLivestock);
    w.command(Moses, BuildParapetAroundRoof);
    w.command(Moses, LeaveMotherBirdWhenTakingYoung);
    w.teach(Moses, LawsConcerningMarriageAccusations);
}

pub fn chapter_23(w: &mut World) {
    w.command(Moses, KeepCampClean);
    w.command(Moses, ShelterEscapedSlave);
    w.command(Moses, HonorVoluntaryVows);
    w.teach(Moses, HandPickingPermittedInNeighborsField);
}

pub fn chapter_24(w: &mut World) {
    w.command(Moses, PreserveMillstonesFromSeizure);
    w.command(Moses, PayDayLaborerBySunset);
    w.command(Moses, LeaveGleaningsForVulnerable);
    for beneficiary in [Foreigners, Orphans, Widows] {
        w.link(HarvestGleanings, ReservedFor, beneficiary);
    }
}

pub fn chapter_25(w: &mut World) {
    w.command(Moses, DoNotMuzzleThreshingOx);
    w.teach(Moses, LevirateMarriageObligation);
    w.command(Moses, UseHonestWeightsAndMeasures);
    w.command(Moses, RememberAmaleksTreatmentOfTheWeary);
}

pub fn chapter_26(w: &mut World) {
    w.command(Moses, BringFirstfruitsToPriest);
    w.teach(Moses, ConfessionOfAncestryAndDeliverance);
    w.command(Moses, DeclareThirdYearTitheDistribution);
    w.link(Israel, PledgesObedienceTo, God);
}

pub fn chapter_27(w: &mut World) {
    w.command(Moses, InscribeLawOnPlasteredStones);
    w.command(Moses, BuildAltarOnMountEbal);
    for tribe in [
        Simeonites,
        Levites,
        Judahites,
        Issacharites,
        Josephites,
        Benjaminites,
    ] {
        w.link(tribe, AssignedTo, MountGerizim);
    }
    for tribe in [
        Reubenites,
        Gadites,
        Asherites,
        Zebulunites,
        Danites,
        Naphtalites,
    ] {
        w.link(tribe, AssignedTo, MountEbal);
    }
    w.command(Moses, AnswerAmenToCovenantCurses);
}

pub fn chapter_28(w: &mut World) {
    w.teach(Moses, BlessingsForObedience);
    w.teach(Moses, CursesForDisobedience);
    if w.has(Israel, KeepingCovenant) {
        w.link(Israel, Promised, FruitfulHarvest);
    }
    if w.has(Israel, RejectingCovenant) {
        w.link(Israel, WarnedOf, Exile);
    }
}

pub fn chapter_29(w: &mut World) {
    w.link(Israel, Enters, CovenantInMoab);
    w.link(FutureGenerations, IncludedIn, CovenantInMoab);
    w.command(Moses, GuardAgainstSecretIdolatry);
    w.teach(Moses, RevealedThingsBelongToIsraelAndChildren);
}

pub fn chapter_30(w: &mut World) {
    w.promise(God, RegatheringUponReturn);
    w.teach(Moses, CommandmentNearInMouthAndHeart);
    w.command(Moses, ChooseLifeAndLoveGod);
    if w.has(Israel, ReturnedToGod) {
        w.link(Israel, Promised, ReturnFromExile);
    }
}

pub fn chapter_31(w: &mut World) {
    w.appoint(Moses, Joshua, SuccessorToMoses);
    w.give(Moses, LeviticalPriests, BookOfTheLaw);
    w.count(PublicLawReading, YearsBetweenReadings, 7);
    w.command(Moses, PlaceLawBesideArk);
    w.command(God, TeachIsraelSongAsWitness);
}

pub fn chapter_32(w: &mut World) {
    w.praise(Moses, God);
    w.teach(Moses, SongOfMoses);
    w.teach(Moses, JeshurunsProsperityAndRebellion);
    w.command(God, AscendNeboToSeeLand);
}

pub fn chapter_33(w: &mut World) {
    for tribe in [
        Reubenites,
        Judahites,
        Levites,
        Benjaminites,
        Josephites,
        Zebulunites,
        Issacharites,
        Gadites,
        Danites,
        Naphtalites,
        Asherites,
    ] {
        w.link(Moses, Blesses, tribe);
    }
    w.link(Levites, EntrustedWith, TeachingTheLaw);
    w.link(Josephites, Promised, Fruitfulness);
}

pub fn chapter_34(w: &mut World) {
    w.move_to(Moses, MountNebo);
    w.link(Moses, Sees, Canaan);
    w.count(Moses, AgeAtDeath, 120);
    w.die(Moses);
    w.move_to(Moses, GraveInMoab);
    w.count(Israel, DaysMourningMoses, 30);
    w.mark(Joshua, FilledWithWisdom);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn return_from_exile_is_promised_when_israel_returns_to_god() {
        let mut world = World::default();
        chapter_30(&mut world);
        assert!(world.expressed(God, Expression::Promise, RegatheringUponReturn));
        assert!(!world.related(Israel, Promised, ReturnFromExile));
        world.mark(Israel, ReturnedToGod);
        chapter_30(&mut world);
        assert!(world.related(Israel, Promised, ReturnFromExile));
    }
}
