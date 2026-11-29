use scripture_core::prelude::*;

entities!(
    Abaddon,
    Abyss,
    Addresses,
    AngelAnnouncingBabylonsFall,
    AngelWithAnEternalGospel,
    AngelWithAnOpenScroll,
    AngelWithKeyToAbyss,
    AngelsOfSevenChurches,
    Announces,
    ApproximateMinutes,
    ArkInsideHeavenlyTemple,
    Armageddon,
    Authority,
    BabylonInTheVision,
    BeastFromEarth,
    BeastFromSea,
    BeastWorship,
    BeastsKingdom,
    BitterStomach,
    BlackHorse,
    Bound,
    BowlsPoured,
    BowlsUponEarthSeaRiversAndSun,
    BringHealingTo,
    BurningMassFallingIntoSea,
    ComeLordJesus,
    ComeOutOfBabylon,
    CommissionedToMeasureTheTemple,
    CommissionedToProphesyAgain,
    CompanionsOfTheLamb,
    CrownOfLifeForTheFaithful,
    Darkened,
    DaysOfNourishment,
    DaysOfProphecy,
    DeadInTheVision,
    Death,
    Deceives,
    DoorBeforePhiladelphia,
    DriedUp,
    DwellsAmong,
    Earth,
    Eats,
    EldersAroundThrone,
    Ephesus,
    Euphrates,
    FallOfBabylon,
    Fallen,
    FalseProphet,
    FellowshipWithThoseWhoOpenTheDoor,
    FifthSeal,
    FilledWithSmoke,
    FinalPlagues,
    FirstSeal,
    FlowsFrom,
    FormerOrder,
    Foundations,
    FourAngelsHoldingTheWinds,
    FourAngelsReleasedAtEuphrates,
    FourthSeal,
    FruitCropsPerYear,
    Gates,
    GatherAt,
    God,
    GoldenBowls,
    GreatCity,
    GreatEarthquakeAndHail,
    GreatRedDragon,
    GreatWhiteThrone,
    Hades,
    HailAndFireUponEarth,
    HarvestOfGrapes,
    HarvestOfTheEarth,
    Heads,
    Heaven,
    HeavenlyMultitude,
    HeavenlySilence,
    HeavenlyTemple,
    HeavenlyThrone,
    HeavenlyVoice,
    HoldFastUntilHisComing,
    Horns,
    Humanity,
    Illuminates,
    IncenseWithThePrayersOfTheSaints,
    InterpretingAngel,
    Jesus,
    John,
    JudgedAccordingTo,
    KeepProphecyUnsealed,
    KingsOfTheEarth,
    LakeOfFire,
    Lamb,
    LambOnMountZion,
    LambStandingThoughSlain,
    LambWillOvercomeTheKings,
    LambsBride,
    Lampstands,
    Laodicea,
    LayCrownsBefore,
    LeavesOfTreeOfLife,
    LittleScroll,
    LivingCreature,
    LivingCreatures,
    LocustTorment,
    LocustsFromTheAbyss,
    LossOfBabylonsWealth,
    LossOfTradeWithBabylon,
    ManyWaters,
    MarkOfTheBeast,
    Merchants,
    MichaelAndHisAngels,
    MightyAngel,
    MillstoneCastIntoSea,
    Months,
    MonthsOfAuthority,
    MountedHost,
    MultitudeFromEveryNation,
    Nations,
    NewHeavenAndNewEarth,
    NewJerusalem,
    NewJerusalemDescending,
    NumberInVision,
    NumberOfItsName,
    Open,
    Opens,
    Oppose,
    PaleHorse,
    PassedAway,
    Patmos,
    PeoplesAndNations,
    Pergamum,
    Philadelphia,
    PourOutTheSevenBowls,
    PromotesWorshipOf,
    ReadyForTheWedding,
    RecordsOfDeeds,
    RedHorse,
    RepentOfCompromise,
    RepentOfLukewarmness,
    Represent,
    Represents,
    RequiredFor,
    ReturnSoon,
    ReturnToFirstLove,
    RiderOnWhiteHorse,
    RiverOfLife,
    RuledBy,
    Sardis,
    ScarletBeast,
    Seafarers,
    SealTheSevenThunders,
    SealedOnForeheads,
    SealedScroll,
    SealedServants,
    Seals,
    SealsOpened,
    SecondAngel,
    SecondSeal,
    ServantsOfGod,
    SevenAngelsWithFinalPlagues,
    SevenChurches,
    SevenPlagueAngels,
    SevenTrumpetAngels,
    SeventhSeal,
    Shelters,
    Shepherds,
    Silent,
    SixthSeal,
    SkyAndEarthShaken,
    Smyrna,
    SonOfManAmongLampstands,
    SoulsUnderTheAltar,
    Stars,
    Survivors,
    SweetInTheMouth,
    Takes,
    TempleVoice,
    TenHorns,
    TenKings,
    ThirdAngel,
    ThirdOfDaylight,
    ThirdSeal,
    ThroneOfGod,
    ThroneOfGodAndTheLamb,
    ThronesAndFirstResurrection,
    Thyatira,
    TradeInTheVision,
    TreeOfLife,
    TrumpetsSounded,
    TwoWitnesses,
    Unrepentant,
    VictorsBesideTheGlassySea,
    WakeAndStrengthenWhatRemains,
    WarnsAgainst,
    Weeping,
    WhiteHorse,
    Wilderness,
    WomanClothedWithTheSun,
    WomanOnScarletBeast,
    WomansChild,
    WomansRefuge,
    WormwoodFallingOnRivers,
    WorshipGod,
    WriteToTheSevenChurches,
    WritesTo,
    YearsBound,
);

pub fn chapter_1(w: &mut World) {
    w.move_to(John, Patmos);
    w.link(John, WritesTo, SevenChurches);
    w.vision(John, SonOfManAmongLampstands);
    w.count(Lampstands, NumberInVision, 7);
    w.count(Stars, NumberInVision, 7);
    w.link(Lampstands, Represent, SevenChurches);
    w.link(Stars, Represent, AngelsOfSevenChurches);
    w.command(Jesus, WriteToTheSevenChurches);
}

pub fn chapter_2(w: &mut World) {
    w.link(Jesus, Addresses, Ephesus);
    w.command(Jesus, ReturnToFirstLove);
    w.link(Jesus, Addresses, Smyrna);
    w.promise(Jesus, CrownOfLifeForTheFaithful);
    w.link(Jesus, Addresses, Pergamum);
    w.command(Jesus, RepentOfCompromise);
    w.link(Jesus, Addresses, Thyatira);
    w.command(Jesus, HoldFastUntilHisComing);
}

pub fn chapter_3(w: &mut World) {
    w.link(Jesus, Addresses, Sardis);
    w.command(Jesus, WakeAndStrengthenWhatRemains);
    w.link(Jesus, Addresses, Philadelphia);
    w.mark(DoorBeforePhiladelphia, Open);
    w.link(Jesus, Addresses, Laodicea);
    w.command(Jesus, RepentOfLukewarmness);
    w.promise(Jesus, FellowshipWithThoseWhoOpenTheDoor);
}

pub fn chapter_4(w: &mut World) {
    w.vision(John, HeavenlyThrone);
    w.count(EldersAroundThrone, NumberInVision, 24);
    w.count(LivingCreatures, NumberInVision, 4);
    w.praise(LivingCreatures, God);
    w.link(EldersAroundThrone, LayCrownsBefore, HeavenlyThrone);
    w.praise(EldersAroundThrone, God);
}

pub fn chapter_5(w: &mut World) {
    w.vision(John, SealedScroll);
    w.count(SealedScroll, Seals, 7);
    w.mark(John, Weeping);
    w.vision(John, LambStandingThoughSlain);
    w.link(Lamb, Takes, SealedScroll);
    w.unmark(John, Weeping);
    w.praise(EldersAroundThrone, Lamb);
    w.praise(LivingCreatures, Lamb);
}

pub fn chapter_6(w: &mut World) {
    w.link(Lamb, Opens, FirstSeal);
    w.vision(John, WhiteHorse);
    w.link(Lamb, Opens, SecondSeal);
    w.vision(John, RedHorse);
    w.link(Lamb, Opens, ThirdSeal);
    w.vision(John, BlackHorse);
    w.link(Lamb, Opens, FourthSeal);
    w.vision(John, PaleHorse);
    w.link(Lamb, Opens, FifthSeal);
    w.vision(John, SoulsUnderTheAltar);
    w.link(Lamb, Opens, SixthSeal);
    w.vision(John, SkyAndEarthShaken);
    w.count(SealedScroll, SealsOpened, 6);
}

pub fn chapter_7(w: &mut World) {
    w.vision(John, FourAngelsHoldingTheWinds);
    w.mark(ServantsOfGod, SealedOnForeheads);
    w.count(SealedServants, NumberInVision, 144000);
    w.vision(John, MultitudeFromEveryNation);
    w.praise(MultitudeFromEveryNation, God);
    w.link(Lamb, Shepherds, MultitudeFromEveryNation);
}

pub fn chapter_8(w: &mut World) {
    w.link(Lamb, Opens, SeventhSeal);
    w.count(SealedScroll, SealsOpened, 7);
    w.mark(Heaven, Silent);
    w.count(HeavenlySilence, ApproximateMinutes, 30);
    w.vision(John, SevenTrumpetAngels);
    w.vision(John, IncenseWithThePrayersOfTheSaints);
    w.vision(John, HailAndFireUponEarth);
    w.vision(John, BurningMassFallingIntoSea);
    w.vision(John, WormwoodFallingOnRivers);
    w.mark(ThirdOfDaylight, Darkened);
    w.count(SevenTrumpetAngels, TrumpetsSounded, 4);
}

pub fn chapter_9(w: &mut World) {
    w.vision(John, LocustsFromTheAbyss);
    w.count(LocustTorment, Months, 5);
    w.link(LocustsFromTheAbyss, RuledBy, Abaddon);
    w.vision(John, FourAngelsReleasedAtEuphrates);
    w.vision(John, MountedHost);
    w.mark(Survivors, Unrepentant);
    w.count(SevenTrumpetAngels, TrumpetsSounded, 6);
}

pub fn chapter_10(w: &mut World) {
    w.vision(John, AngelWithAnOpenScroll);
    w.command(HeavenlyVoice, SealTheSevenThunders);
    w.give(MightyAngel, John, LittleScroll);
    w.link(John, Eats, LittleScroll);
    w.mark(LittleScroll, SweetInTheMouth);
    w.mark(John, BitterStomach);
    w.mark(John, CommissionedToProphesyAgain);
}

pub fn chapter_11(w: &mut World) {
    w.mark(John, CommissionedToMeasureTheTemple);
    w.count(TwoWitnesses, DaysOfProphecy, 1260);
    w.vision(John, TwoWitnesses);
    w.die(TwoWitnesses);
    w.restore(TwoWitnesses);
    w.move_to(TwoWitnesses, Heaven);
    w.count(SevenTrumpetAngels, TrumpetsSounded, 7);
    w.praise(EldersAroundThrone, God);
    w.vision(John, ArkInsideHeavenlyTemple);
}

pub fn chapter_12(w: &mut World) {
    w.vision(John, WomanClothedWithTheSun);
    w.vision(John, GreatRedDragon);
    w.move_to(WomansChild, ThroneOfGod);
    w.move_to(WomanClothedWithTheSun, Wilderness);
    w.count(WomansRefuge, DaysOfNourishment, 1260);
    w.link(MichaelAndHisAngels, Oppose, GreatRedDragon);
    w.move_to(GreatRedDragon, Earth);
    w.link(Earth, Shelters, WomanClothedWithTheSun);
}

pub fn chapter_13(w: &mut World) {
    w.vision(John, BeastFromSea);
    w.give(GreatRedDragon, BeastFromSea, Authority);
    w.count(BeastFromSea, MonthsOfAuthority, 42);
    w.vision(John, BeastFromEarth);
    w.link(BeastFromEarth, PromotesWorshipOf, BeastFromSea);
    w.link(MarkOfTheBeast, RequiredFor, TradeInTheVision);
    w.count(BeastFromSea, NumberOfItsName, 666);
}

pub fn chapter_14(w: &mut World) {
    w.vision(John, LambOnMountZion);
    w.count(CompanionsOfTheLamb, NumberInVision, 144000);
    w.vision(John, AngelWithAnEternalGospel);
    w.link(SecondAngel, Announces, FallOfBabylon);
    w.link(ThirdAngel, WarnsAgainst, BeastWorship);
    w.vision(John, HarvestOfTheEarth);
    w.vision(John, HarvestOfGrapes);
}

pub fn chapter_15(w: &mut World) {
    w.vision(John, VictorsBesideTheGlassySea);
    w.praise(VictorsBesideTheGlassySea, God);
    w.vision(John, SevenAngelsWithFinalPlagues);
    w.count(FinalPlagues, NumberInVision, 7);
    w.give(LivingCreature, SevenPlagueAngels, GoldenBowls);
    w.mark(HeavenlyTemple, FilledWithSmoke);
}

pub fn chapter_16(w: &mut World) {
    w.command(TempleVoice, PourOutTheSevenBowls);
    w.vision(John, BowlsUponEarthSeaRiversAndSun);
    w.mark(BeastsKingdom, Darkened);
    w.mark(Euphrates, DriedUp);
    w.link(KingsOfTheEarth, GatherAt, Armageddon);
    w.count(GoldenBowls, BowlsPoured, 7);
    w.vision(John, GreatEarthquakeAndHail);
}

pub fn chapter_17(w: &mut World) {
    w.vision(John, WomanOnScarletBeast);
    w.link(WomanOnScarletBeast, Represents, GreatCity);
    w.count(ScarletBeast, Heads, 7);
    w.count(ScarletBeast, Horns, 10);
    w.link(TenHorns, Represent, TenKings);
    w.link(ManyWaters, Represent, PeoplesAndNations);
    w.teach(InterpretingAngel, LambWillOvercomeTheKings);
}

pub fn chapter_18(w: &mut World) {
    w.vision(John, AngelAnnouncingBabylonsFall);
    w.mark(BabylonInTheVision, Fallen);
    w.command(HeavenlyVoice, ComeOutOfBabylon);
    w.lament(KingsOfTheEarth, FallOfBabylon);
    w.lament(Merchants, LossOfTradeWithBabylon);
    w.lament(Seafarers, LossOfBabylonsWealth);
    w.vision(John, MillstoneCastIntoSea);
}

pub fn chapter_19(w: &mut World) {
    w.praise(HeavenlyMultitude, God);
    w.mark(LambsBride, ReadyForTheWedding);
    w.vision(John, RiderOnWhiteHorse);
    w.command(InterpretingAngel, WorshipGod);
    w.move_to(BeastFromSea, LakeOfFire);
    w.move_to(FalseProphet, LakeOfFire);
}

pub fn chapter_20(w: &mut World) {
    w.vision(John, AngelWithKeyToAbyss);
    w.move_to(GreatRedDragon, Abyss);
    w.mark(GreatRedDragon, Bound);
    w.count(GreatRedDragon, YearsBound, 1000);
    w.vision(John, ThronesAndFirstResurrection);
    w.unmark(GreatRedDragon, Bound);
    w.move_to(GreatRedDragon, Earth);
    w.link(GreatRedDragon, Deceives, Nations);
    w.move_to(GreatRedDragon, LakeOfFire);
    w.vision(John, GreatWhiteThrone);
    w.link(DeadInTheVision, JudgedAccordingTo, RecordsOfDeeds);
    w.move_to(Death, LakeOfFire);
    w.move_to(Hades, LakeOfFire);
}

pub fn chapter_21(w: &mut World) {
    w.vision(John, NewHeavenAndNewEarth);
    w.vision(John, NewJerusalemDescending);
    w.link(God, DwellsAmong, Humanity);
    w.mark(FormerOrder, PassedAway);
    w.count(NewJerusalem, Gates, 12);
    w.count(NewJerusalem, Foundations, 12);
    w.link(Lamb, Illuminates, NewJerusalem);
}

pub fn chapter_22(w: &mut World) {
    w.vision(John, RiverOfLife);
    w.link(RiverOfLife, FlowsFrom, ThroneOfGodAndTheLamb);
    w.vision(John, TreeOfLife);
    w.count(TreeOfLife, FruitCropsPerYear, 12);
    w.link(LeavesOfTreeOfLife, BringHealingTo, Nations);
    w.command(InterpretingAngel, KeepProphecyUnsealed);
    w.promise(Jesus, ReturnSoon);
    w.pray(John, ComeLordJesus);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seventh_trumpet_completes_the_sequence() {
        let mut world = World::default();
        chapter_8(&mut world);
        assert_eq!(world.quantity(SevenTrumpetAngels, TrumpetsSounded), Some(4));
        chapter_9(&mut world);
        assert_eq!(world.quantity(SevenTrumpetAngels, TrumpetsSounded), Some(6));
        chapter_11(&mut world);
        assert_eq!(world.quantity(SevenTrumpetAngels, TrumpetsSounded), Some(7));
    }
}
