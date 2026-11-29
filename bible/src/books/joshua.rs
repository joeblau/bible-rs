use scripture_core::prelude::*;

entities!(
    Aaronites,
    Achan,
    Achsah,
    AdvancedInAge,
    AgeAtDeath,
    AgeAtHebronGrant,
    Ai,
    AllotmentReceived,
    AltarOnMountEbal,
    ArkBearingPriests,
    Asherites,
    Assembles,
    BearingScarletCord,
    BeforeGod,
    Benjaminites,
    Bezer,
    BlessingsAndCurses,
    Burned,
    Caleb,
    CanaanitesOfGezer,
    Captured,
    Ceased,
    ChooseWhomToServe,
    Circumcised,
    CitiesWithPasture,
    CityOfRefuge,
    ClearForestedHillCountry,
    ClingToGod,
    CommanderOfGodsArmy,
    Conceals,
    Confessed,
    CovenantAtShechem,
    CovenantBreachEndangersPossession,
    CrossJordan,
    Danites,
    DaughtersOfZelophehad,
    DaysUntilCrossing,
    Defeated,
    DefeatedAtAi,
    DefeatedByJoshua,
    DefeatedEastOfJordanBy,
    Destroyed,
    DevotedGoods,
    DivideWesternLandByLot,
    Divisions,
    Dry,
    DwellIn,
    EasternManassites,
    EasternTribes,
    EatingCanaanProduce,
    Eleazar,
    EligibleFor,
    Encounters,
    EphraimAllotment,
    Ephraimites,
    ExplanationOfDefeat,
    Fallen,
    FulfilledPromisesOfLand,
    Gadites,
    Gershonites,
    Gezer,
    Gibeon,
    Gibeonites,
    Gilgal,
    God,
    Golan,
    HaveInheritanceIn,
    Hazor,
    Hebron,
    Investigates,
    Israel,
    Issacharites,
    JabinOfHazor,
    Jebusites,
    Jericho,
    JerichoSpies,
    JerichoWalls,
    Jerusalem,
    Jordan,
    JordanBed,
    JordanMemorial,
    JordanWitnessAltar,
    Josephites,
    JosephsBones,
    Joshua,
    JoshuasCamp,
    JudahAllotment,
    Judahites,
    KedeshInGalilee,
    KeepLawOfMoses,
    Land,
    LandBetweenJudahAndJoseph,
    LandDivision,
    LandSurvey,
    LargerAllotment,
    Levites,
    LiesWithin,
    LowerSprings,
    MakesTreatyWith,
    Manna,
    MarriedTo,
    MemorialOfDryCrossing,
    Merarites,
    Moon,
    Moses,
    Naphtalites,
    NorthernCoalition,
    ObservingPassover,
    Og,
    OtherKohathites,
    Othniel,
    OutsideIsraelsCamp,
    Oversees,
    Phinehas,
    PledgeSupportTo,
    PledgesServiceTo,
    Portions,
    PosingAsDistantTravelers,
    PrepareProvisions,
    PresenceWithJoshua,
    ProtectionForRahabsHousehold,
    Rahab,
    RahabsHousehold,
    RahabsWindow,
    RamothGilead,
    ReadsToIsrael,
    Receive,
    ReceivesTerritoryIn,
    ReconciledWithEasternTribes,
    RefugeCities,
    RemainingTribes,
    Renews,
    Request,
    RequestsHelpFrom,
    ResidentForeigners,
    RestFromWar,
    RestOnEverySide,
    Reubenites,
    SeventhDayCircuits,
    ShareInManasseh,
    Shechem,
    ShelterAccidentalKillerUntilTrial,
    Shelters,
    Shiloh,
    Sihon,
    SimeonAllotment,
    Simeonites,
    SingleCircuitDays,
    SouthernAllotment,
    SouthernCoalition,
    Spared,
    SparedByOath,
    SpiesSent,
    StoneOfWitness,
    Stones,
    StoodStillOverAijalon,
    StoodStillOverGibeon,
    SubjectToForcedLabor,
    Sun,
    SunAndMoonStandStill,
    SurveyRemainingLand,
    TentOfMeeting,
    TimnathSerah,
    Transjordan,
    UnallottedTribes,
    UpperSprings,
    UpstreamWatersHalted,
    VictoriousAtAi,
    WestBankOfJordan,
    WesternKings,
    WesternManassites,
    WesternTribes,
    WildernessBornIsraelites,
    WitnessBetweenTribes,
    WoodcuttersAndWaterCarriers,
    Zebulunites
);

pub fn chapter_1(w: &mut World) {
    w.command(God, CrossJordan);
    w.promise(God, PresenceWithJoshua);
    w.command(Joshua, PrepareProvisions);
    w.count(Israel, DaysUntilCrossing, 3);
    w.link(EasternTribes, PledgeSupportTo, Joshua);
}

pub fn chapter_2(w: &mut World) {
    w.count(JerichoSpies, SpiesSent, 2);
    w.move_to(JerichoSpies, Jericho);
    w.link(Rahab, Shelters, JerichoSpies);
    w.promise(JerichoSpies, ProtectionForRahabsHousehold);
    w.mark(RahabsWindow, BearingScarletCord);
    w.move_to(JerichoSpies, JoshuasCamp);
}

pub fn chapter_3(w: &mut World) {
    w.move_to(ArkBearingPriests, Jordan);
    w.mark(Jordan, UpstreamWatersHalted);
    w.mark(JordanBed, Dry);
    if w.has(JordanBed, Dry) {
        w.move_to(Israel, WestBankOfJordan);
    }
}

pub fn chapter_4(w: &mut World) {
    w.count(JordanMemorial, Stones, 12);
    w.move_to(JordanMemorial, Gilgal);
    w.move_to(ArkBearingPriests, WestBankOfJordan);
    w.unmark(Jordan, UpstreamWatersHalted);
    w.unmark(JordanBed, Dry);
    w.teach(Joshua, MemorialOfDryCrossing);
}

pub fn chapter_5(w: &mut World) {
    w.move_to(Israel, Gilgal);
    w.mark(WildernessBornIsraelites, Circumcised);
    w.mark(Israel, ObservingPassover);
    w.mark(Israel, EatingCanaanProduce);
    if w.has(Israel, EatingCanaanProduce) {
        w.mark(Manna, Ceased);
    }
    w.link(Joshua, Encounters, CommanderOfGodsArmy);
}

pub fn chapter_6(w: &mut World) {
    w.move_to(Israel, Jericho);
    w.count(Jericho, SingleCircuitDays, 6);
    w.count(Jericho, SeventhDayCircuits, 7);
    w.mark(JerichoWalls, Fallen);
    w.move_to(RahabsHousehold, OutsideIsraelsCamp);
    w.mark(Rahab, Spared);
    w.mark(Jericho, Destroyed);
}

pub fn chapter_7(w: &mut World) {
    w.link(Achan, Conceals, DevotedGoods);
    w.mark(Israel, DefeatedAtAi);
    w.pray(Joshua, ExplanationOfDefeat);
    w.mark(Achan, Confessed);
    w.move_to(DevotedGoods, BeforeGod);
    w.die(Achan);
}

pub fn chapter_8(w: &mut World) {
    w.mark(Ai, Captured);
    w.mark(Israel, VictoriousAtAi);
    w.create(Joshua, AltarOnMountEbal);
    w.link(Joshua, ReadsToIsrael, BlessingsAndCurses);
}

pub fn chapter_9(w: &mut World) {
    w.mark(Gibeonites, PosingAsDistantTravelers);
    w.link(Joshua, MakesTreatyWith, Gibeonites);
    w.mark(Gibeonites, SparedByOath);
    w.appoint(Joshua, Gibeonites, WoodcuttersAndWaterCarriers);
}

pub fn chapter_10(w: &mut World) {
    w.link(Gibeon, RequestsHelpFrom, Joshua);
    w.move_to(Joshua, Gibeon);
    w.pray(Joshua, SunAndMoonStandStill);
    w.mark(Sun, StoodStillOverGibeon);
    w.mark(Moon, StoodStillOverAijalon);
    w.mark(SouthernCoalition, Defeated);
    w.move_to(Israel, Gilgal);
}

pub fn chapter_11(w: &mut World) {
    w.link(JabinOfHazor, Assembles, NorthernCoalition);
    w.mark(NorthernCoalition, Defeated);
    w.mark(Hazor, Burned);
    w.mark(Land, RestFromWar);
}

pub fn chapter_12(w: &mut World) {
    for king in [Sihon, Og] {
        w.link(king, DefeatedEastOfJordanBy, Moses);
    }
    w.count(WesternKings, DefeatedByJoshua, 31);
}

pub fn chapter_13(w: &mut World) {
    w.mark(Joshua, AdvancedInAge);
    w.command(God, DivideWesternLandByLot);
    for tribe in [Reubenites, Gadites, EasternManassites] {
        w.link(tribe, ReceivesTerritoryIn, Transjordan);
    }
    w.link(Levites, HaveInheritanceIn, God);
}

pub fn chapter_14(w: &mut World) {
    w.link(Eleazar, Oversees, LandDivision);
    w.link(Joshua, Oversees, LandDivision);
    w.count(Caleb, AgeAtHebronGrant, 85);
    w.give(Joshua, Caleb, Hebron);
}

pub fn chapter_15(w: &mut World) {
    w.link(Judahites, Receive, SouthernAllotment);
    w.link(Othniel, MarriedTo, Achsah);
    w.give(Caleb, Achsah, UpperSprings);
    w.give(Caleb, Achsah, LowerSprings);
    w.link(Jebusites, DwellIn, Jerusalem);
}

pub fn chapter_16(w: &mut World) {
    w.link(Ephraimites, Receive, EphraimAllotment);
    w.link(CanaanitesOfGezer, DwellIn, Gezer);
    w.mark(CanaanitesOfGezer, SubjectToForcedLabor);
}

pub fn chapter_17(w: &mut World) {
    w.give(Joshua, DaughtersOfZelophehad, ShareInManasseh);
    w.count(WesternManassites, Portions, 10);
    w.command(Joshua, ClearForestedHillCountry);
    w.link(Josephites, Request, LargerAllotment);
}

pub fn chapter_18(w: &mut World) {
    w.move_to(TentOfMeeting, Shiloh);
    w.count(RemainingTribes, UnallottedTribes, 7);
    w.command(Joshua, SurveyRemainingLand);
    w.count(LandSurvey, Divisions, 7);
    w.link(Benjaminites, Receive, LandBetweenJudahAndJoseph);
}

pub fn chapter_19(w: &mut World) {
    for tribe in [
        Simeonites,
        Zebulunites,
        Issacharites,
        Asherites,
        Naphtalites,
        Danites,
    ] {
        w.mark(tribe, AllotmentReceived);
    }
    w.link(SimeonAllotment, LiesWithin, JudahAllotment);
    w.give(Israel, Joshua, TimnathSerah);
}

pub fn chapter_20(w: &mut World) {
    for city in [KedeshInGalilee, Shechem, Hebron, Bezer, RamothGilead, Golan] {
        w.mark(city, CityOfRefuge);
    }
    w.command(God, ShelterAccidentalKillerUntilTrial);
    w.link(ResidentForeigners, EligibleFor, RefugeCities);
}

pub fn chapter_21(w: &mut World) {
    for (clan, number) in [
        (Aaronites, 13),
        (OtherKohathites, 10),
        (Gershonites, 13),
        (Merarites, 12),
    ] {
        w.count(clan, CitiesWithPasture, number);
    }
    w.count(Levites, CitiesWithPasture, 48);
    w.mark(Israel, RestOnEverySide);
}

pub fn chapter_22(w: &mut World) {
    w.move_to(EasternTribes, Transjordan);
    w.create(EasternTribes, JordanWitnessAltar);
    w.link(Phinehas, Investigates, JordanWitnessAltar);
    w.mark(JordanWitnessAltar, WitnessBetweenTribes);
    w.mark(WesternTribes, ReconciledWithEasternTribes);
}

pub fn chapter_23(w: &mut World) {
    w.command(Joshua, KeepLawOfMoses);
    w.command(Joshua, ClingToGod);
    w.teach(Joshua, FulfilledPromisesOfLand);
    w.teach(Joshua, CovenantBreachEndangersPossession);
}

pub fn chapter_24(w: &mut World) {
    w.move_to(Israel, Shechem);
    w.command(Joshua, ChooseWhomToServe);
    w.link(Israel, PledgesServiceTo, God);
    w.link(Joshua, Renews, CovenantAtShechem);
    w.create(Joshua, StoneOfWitness);
    w.count(Joshua, AgeAtDeath, 110);
    w.die(Joshua);
    w.move_to(JosephsBones, Shechem);
    w.die(Eleazar);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_jordan_resumes_flowing_after_israel_and_the_priests_cross() {
        let mut world = World::default();
        chapter_3(&mut world);
        assert!(world.has(JordanBed, Dry));
        assert!(world.located(Israel, WestBankOfJordan));
        assert!(world.located(ArkBearingPriests, Jordan));
        chapter_4(&mut world);
        assert!(world.located(ArkBearingPriests, WestBankOfJordan));
        assert!(!world.has(JordanBed, Dry));
        assert!(!world.has(Jordan, UpstreamWatersHalted));
        assert_eq!(world.quantity(JordanMemorial, Stones), Some(12));
    }
}
