use scripture_core::prelude::*;

entities!(
    Nehemiah,
    Susa,
    Hanani,
    ReportedRuinsTo,
    JerusalemWall,
    Breached,
    JerusalemGates,
    Burned,
    RuinOfJerusalem,
    FavorBeforeKing,
    ServedAsCupbearerTo,
    Artaxerxes,
    LettersOfPassage,
    LetterForTimber,
    Jerusalem,
    Inspected,
    Builders,
    PledgedToRebuild,
    Eliashib,
    SheepGate,
    Consecrated,
    SonsOfHassenaah,
    FishGate,
    DaughtersOfShallum,
    Repaired,
    PeopleOfZanoah,
    ValleyGate,
    Shallun,
    FountainGate,
    Sanballat,
    Mocked,
    ProtectionFromEnemies,
    HalfHeight,
    JerusalemGuard,
    WatchOverBuilders,
    AtWork,
    JudeanFamilies,
    LossOfFieldsAndHomes,
    ReturnMortgagedLand,
    JudeanCreditors,
    RestorePropertyAndCancelInterest,
    Waived,
    GovernorsAllowance,
    RememberServiceToPeople,
    Summoned,
    InvitationsToOno,
    RefusedSummons,
    StrengthToFinishWork,
    DaysToComplete,
    Completed,
    DoorsInstalled,
    ChargeOfJerusalem,
    Hananiah,
    Consulted,
    RegisterOfFirstReturnees,
    FirstReturnees,
    Assembly,
    WaterGateSquare,
    Ezra,
    LawOfMoses,
    Levites,
    MeaningOfLaw,
    ThoseWithoutFood,
    FestivalPortions,
    Booths,
    CelebratingFeastOfBooths,
    Israel,
    Fasting,
    Confessed,
    AncestralSins,
    God,
    HistoryOfDeliveranceAndRebellion,
    WrittenCovenant,
    Sealed,
    CovenantSigners,
    ObserveSabbath,
    ReleaseDebtsInSeventhYear,
    SupportTemple,
    BringFirstfruitsAndTithes,
    LeadersOfJudah,
    SettlementByLot,
    JerusalemShares,
    OtherCityShares,
    ChosenSettlers,
    JerusalemGatekeepers,
    Men,
    Volunteers,
    Blessed,
    Purified,
    DedicationProcession,
    ThanksgivingChoirs,
    FirstChoir,
    WaterGate,
    SecondChoir,
    GateOfGuard,
    Temple,
    Dedicated,
    TobiahsGoods,
    EvictedFromTemple,
    TempleStorerooms,
    Cleansed,
    Judah,
    Tithes,
    CloseGatesDuringSabbath,
    UpholdMarriageCovenant,
    RememberMeForGood
);

pub fn chapter_1(w: &mut World) {
    w.move_to(Nehemiah, Susa);
    w.link(Hanani, ReportedRuinsTo, Nehemiah);
    w.mark(JerusalemWall, Breached);
    w.mark(JerusalemGates, Burned);
    w.lament(Nehemiah, RuinOfJerusalem);
    w.pray(Nehemiah, FavorBeforeKing);
    w.link(Nehemiah, ServedAsCupbearerTo, Artaxerxes);
}

pub fn chapter_2(w: &mut World) {
    w.give(Artaxerxes, Nehemiah, LettersOfPassage);
    w.give(Artaxerxes, Nehemiah, LetterForTimber);
    w.move_to(Nehemiah, Jerusalem);
    w.link(Nehemiah, Inspected, JerusalemWall);
    w.link(Builders, PledgedToRebuild, JerusalemWall);
}

pub fn chapter_3(w: &mut World) {
    w.create(Eliashib, SheepGate);
    w.mark(SheepGate, Consecrated);
    w.create(SonsOfHassenaah, FishGate);
    w.link(DaughtersOfShallum, Repaired, JerusalemWall);
    w.link(PeopleOfZanoah, Repaired, ValleyGate);
    w.link(Shallun, Repaired, FountainGate);
}

pub fn chapter_4(w: &mut World) {
    w.link(Sanballat, Mocked, Builders);
    w.pray(Nehemiah, ProtectionFromEnemies);
    w.mark(JerusalemWall, HalfHeight);
    w.appoint(Nehemiah, JerusalemGuard, WatchOverBuilders);
    w.mark(Builders, AtWork);
}

pub fn chapter_5(w: &mut World) {
    w.lament(JudeanFamilies, LossOfFieldsAndHomes);
    w.command(Nehemiah, ReturnMortgagedLand);
    w.promise(JudeanCreditors, RestorePropertyAndCancelInterest);
    w.link(Nehemiah, Waived, GovernorsAllowance);
    w.pray(Nehemiah, RememberServiceToPeople);
}

pub fn chapter_6(w: &mut World) {
    w.link(Sanballat, Summoned, Nehemiah);
    w.count(Sanballat, InvitationsToOno, 4);
    w.mark(Nehemiah, RefusedSummons);
    w.pray(Nehemiah, StrengthToFinishWork);
    w.count(JerusalemWall, DaysToComplete, 52);
    w.unmark(JerusalemWall, Breached);
    w.mark(JerusalemWall, Completed);
}

pub fn chapter_7(w: &mut World) {
    w.mark(JerusalemGates, DoorsInstalled);
    w.appoint(Nehemiah, Hanani, ChargeOfJerusalem);
    w.appoint(Nehemiah, Hananiah, ChargeOfJerusalem);
    w.link(Nehemiah, Consulted, RegisterOfFirstReturnees);
    w.count(FirstReturnees, Assembly, 42360);
}

pub fn chapter_8(w: &mut World) {
    w.move_to(Assembly, WaterGateSquare);
    w.teach(Ezra, LawOfMoses);
    w.teach(Levites, MeaningOfLaw);
    w.give(Assembly, ThoseWithoutFood, FestivalPortions);
    w.create(Assembly, Booths);
    w.mark(Assembly, CelebratingFeastOfBooths);
}

pub fn chapter_9(w: &mut World) {
    w.mark(Israel, Fasting);
    w.link(Israel, Confessed, AncestralSins);
    w.praise(Levites, God);
    w.teach(Levites, HistoryOfDeliveranceAndRebellion);
    w.create(Israel, WrittenCovenant);
}

pub fn chapter_10(w: &mut World) {
    w.link(Nehemiah, Sealed, WrittenCovenant);
    w.promise(CovenantSigners, ObserveSabbath);
    w.promise(CovenantSigners, ReleaseDebtsInSeventhYear);
    w.promise(CovenantSigners, SupportTemple);
    w.promise(CovenantSigners, BringFirstfruitsAndTithes);
}

pub fn chapter_11(w: &mut World) {
    w.move_to(LeadersOfJudah, Jerusalem);
    w.count(SettlementByLot, JerusalemShares, 1);
    w.count(SettlementByLot, OtherCityShares, 9);
    w.move_to(ChosenSettlers, Jerusalem);
    w.count(JerusalemGatekeepers, Men, 172);
    w.mark(Volunteers, Blessed);
}

pub fn chapter_12(w: &mut World) {
    w.move_to(Levites, Jerusalem);
    w.mark(JerusalemWall, Purified);
    w.count(DedicationProcession, ThanksgivingChoirs, 2);
    w.move_to(FirstChoir, WaterGate);
    w.move_to(SecondChoir, GateOfGuard);
    w.move_to(FirstChoir, Temple);
    w.move_to(SecondChoir, Temple);
    w.praise(ThanksgivingChoirs, God);
    w.mark(JerusalemWall, Dedicated);
}

pub fn chapter_13(w: &mut World) {
    w.move_to(Nehemiah, Jerusalem);
    w.mark(TobiahsGoods, EvictedFromTemple);
    w.mark(TempleStorerooms, Cleansed);
    w.give(Judah, Levites, Tithes);
    w.command(Nehemiah, CloseGatesDuringSabbath);
    w.command(Nehemiah, UpholdMarriageCovenant);
    w.pray(Nehemiah, RememberMeForGood);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jerusalems_breached_wall_is_repaired_in_fifty_two_days() {
        let mut world = World::default();
        chapter_1(&mut world);
        assert!(world.has(JerusalemWall, Breached));
        chapter_6(&mut world);
        assert!(!world.has(JerusalemWall, Breached));
        assert!(world.has(JerusalemWall, Completed));
        assert_eq!(world.quantity(JerusalemWall, DaysToComplete), Some(52));
    }
}
