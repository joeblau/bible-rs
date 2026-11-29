use scripture_core::prelude::*;

entities!(
    AbandonedByBaasha,
    Abiathar,
    AbijahSonOfJeroboam,
    Abijam,
    Adonijah,
    Ahab,
    AhaziahOfIsrael,
    Ahijah,
    AlliesWith,
    Anathoth,
    AngelOfGod,
    AnointSolomon,
    AnswerBeforeIsrael,
    Aphek,
    AppealsTo,
    Arameans,
    ArkOfCovenant,
    ArmyCommander,
    Asa,
    AwardsCustodyTo,
    AwedBySolomonsWisdom,
    Baal,
    Baasha,
    Bathsheba,
    Beersheba,
    BenHadad,
    Benaiah,
    BesiegedByAram,
    Bethel,
    BethelAltar,
    Blesses,
    BoazPillar,
    BreadAndMeat,
    BreadAndWater,
    BreaksAllianceWith,
    BronzeSea,
    BrookCherith,
    CastsMantleOver,
    CedarAndCypress,
    ChildsMother,
    ClaimsThrone,
    CommissionHazaelJehuAndElisha,
    Completed,
    Concubines,
    ConsecrationOfTemple,
    ConsequencesOfAbandoningCovenant,
    ConsumedByFire,
    CovenantsWith,
    Dan,
    David,
    DavidsDedicatedTreasures,
    DaysAsKing,
    DaysOfJourneyToHoreb,
    Dedicated,
    DefeatedAtAphek,
    DefeatedBeforeSamaria,
    Deferred,
    DeposedAsQueenMother,
    DiscernmentToJudge,
    DisobeyedCommand,
    DistrictGovernors,
    DivisionOfSolomonsKingdom,
    Drought,
    Egypt,
    Elah,
    Elders,
    Elijah,
    Elisha,
    EndCampaignAgainstBrothers,
    EndOfJeroboamsHouse,
    FalselyAccused,
    FilledWithGlory,
    FirstNorthernCalf,
    FleetAtEzionGeber,
    FlourJar,
    Follows,
    Gibeon,
    Gihon,
    God,
    GodAfterTempleDedication,
    GodInADream,
    GoldSpicesAndStones,
    HealingForJeroboam,
    HearThosePrayingTowardTemple,
    HeartTurnedToOtherGods,
    HeightInCubits,
    Hiram,
    HiramOfTyre,
    Horeb,
    Humbled,
    Imprisoned,
    InRebellion,
    Israel,
    IsraelWithoutAShepherd,
    Jachin,
    JehoramOfJudah,
    Jehoshaphat,
    Jeroboam,
    JeroboamsHand,
    JeroboamsWife,
    Jerusalem,
    JerusalemTemple,
    Jezebel,
    Joab,
    JudgmentOnAhabsHouse,
    JudgmentOnBethelAltar,
    KeepGodsWays,
    KingOfIsrael,
    KingshipEstablished,
    Land,
    LengthInCubits,
    LeviedLaborers,
    LivingChild,
    LivingSecurely,
    Maacah,
    ManOfGodFromJudah,
    Marries,
    Micaiah,
    MostHolyPlace,
    MotherOf,
    MountCarmel,
    Naboth,
    NabothsVineyard,
    NadabKingOfIsrael,
    Nations,
    NorthernTribes,
    Obadiah,
    Offering,
    OilJug,
    OldProphetOfBethel,
    Omri,
    OphirGold,
    PiecesOfAhijahsCloak,
    PleadsForLifeOf,
    Plundered,
    Prepared,
    Priest,
    Prophet,
    ProphetsHidden,
    ProphetsOfGod,
    Protects,
    Proverbs,
    Provision,
    QueenOfSheba,
    RainReturns,
    Ramah,
    RamothGilead,
    Ravens,
    Rebukes,
    RefusesVineyardTo,
    Rehoboam,
    RejectsCounselOf,
    Released,
    RestoredAltar,
    ReturnOfWidowsSon,
    RoyalPalace,
    RoyalWives,
    Samaria,
    SecondNorthernCalf,
    SeekWisdomOf,
    Sheba,
    ShebaGold,
    Shechem,
    Shemaiah,
    Shiloh,
    Shimei,
    Shishak,
    Solomon,
    SolomonsCourt,
    SonOfZarephathWidow,
    Songs,
    SparedOnConditionOfLoyalty,
    Split,
    StonesForTribesOfIsrael,
    Succeeds,
    Supports,
    SustainedDuringDrought,
    Talents,
    TalentsReceived,
    TempleAndPalaceTreasure,
    TempleStones,
    TempleTreasury,
    TestsWisdomOf,
    TwentyCitiesInGalilee,
    TwoGoldenCalves,
    WheatAndOil,
    WidthInCubits,
    Wisdom,
    Withered,
    Worships,
    YearsOfConstruction,
    Zadok,
    Zarephath,
    Zimri
);

pub fn chapter_1(w: &mut World) {
    w.mark(Adonijah, ClaimsThrone);
    w.link(Joab, Supports, Adonijah);
    w.link(Bathsheba, AppealsTo, David);
    w.command(David, AnointSolomon);
    w.move_to(Solomon, Gihon);
    w.appoint(Zadok, Solomon, KingOfIsrael);
    w.mark(Adonijah, SparedOnConditionOfLoyalty);
}

pub fn chapter_2(w: &mut World) {
    w.command(David, KeepGodsWays);
    w.die(David);
    w.die(Adonijah);
    w.move_to(Abiathar, Anathoth);
    w.die(Joab);
    w.appoint(Solomon, Benaiah, ArmyCommander);
    w.appoint(Solomon, Zadok, Priest);
    w.die(Shimei);
    w.mark(Solomon, KingshipEstablished);
}

pub fn chapter_3(w: &mut World) {
    w.move_to(Solomon, Gibeon);
    w.vision(Solomon, GodInADream);
    w.pray(Solomon, DiscernmentToJudge);
    w.give(God, Solomon, Wisdom);
    w.link(ChildsMother, PleadsForLifeOf, LivingChild);
    if w.related(ChildsMother, PleadsForLifeOf, LivingChild) {
        w.link(Solomon, AwardsCustodyTo, ChildsMother);
        w.link(ChildsMother, MotherOf, LivingChild);
    }
    w.mark(Israel, AwedBySolomonsWisdom);
}

pub fn chapter_4(w: &mut World) {
    w.count(Solomon, DistrictGovernors, 12);
    w.link(DistrictGovernors, Provision, SolomonsCourt);
    w.mark(Israel, LivingSecurely);
    w.count(Solomon, Proverbs, 3_000);
    w.count(Solomon, Songs, 1_005);
    w.link(Nations, SeekWisdomOf, Solomon);
}

pub fn chapter_5(w: &mut World) {
    w.give(Hiram, Solomon, CedarAndCypress);
    w.give(Solomon, Hiram, WheatAndOil);
    w.link(Solomon, CovenantsWith, Hiram);
    w.count(Israel, LeviedLaborers, 30_000);
    w.mark(TempleStones, Prepared);
}

pub fn chapter_6(w: &mut World) {
    w.create(Solomon, JerusalemTemple);
    w.count(JerusalemTemple, LengthInCubits, 60);
    w.count(JerusalemTemple, WidthInCubits, 20);
    w.count(JerusalemTemple, HeightInCubits, 30);
    w.count(JerusalemTemple, YearsOfConstruction, 7);
    w.mark(JerusalemTemple, Completed);
}

pub fn chapter_7(w: &mut World) {
    w.create(Solomon, RoyalPalace);
    w.count(RoyalPalace, YearsOfConstruction, 13);
    w.create(HiramOfTyre, Jachin);
    w.create(HiramOfTyre, BoazPillar);
    w.create(HiramOfTyre, BronzeSea);
    w.move_to(DavidsDedicatedTreasures, TempleTreasury);
}

pub fn chapter_8(w: &mut World) {
    w.move_to(ArkOfCovenant, MostHolyPlace);
    w.mark(JerusalemTemple, FilledWithGlory);
    w.praise(Solomon, God);
    w.pray(Solomon, HearThosePrayingTowardTemple);
    w.mark(JerusalemTemple, Dedicated);
    w.link(Solomon, Blesses, Israel);
}

pub fn chapter_9(w: &mut World) {
    w.vision(Solomon, GodAfterTempleDedication);
    w.promise(God, ConsecrationOfTemple);
    w.teach(God, ConsequencesOfAbandoningCovenant);
    w.give(Solomon, Hiram, TwentyCitiesInGalilee);
    w.create(Solomon, FleetAtEzionGeber);
    w.count(OphirGold, TalentsReceived, 420);
}

pub fn chapter_10(w: &mut World) {
    w.move_to(QueenOfSheba, Jerusalem);
    w.link(QueenOfSheba, TestsWisdomOf, Solomon);
    w.praise(QueenOfSheba, God);
    w.give(QueenOfSheba, Solomon, GoldSpicesAndStones);
    w.count(ShebaGold, Talents, 120);
    w.move_to(QueenOfSheba, Sheba);
}

pub fn chapter_11(w: &mut World) {
    w.count(Solomon, RoyalWives, 700);
    w.count(Solomon, Concubines, 300);
    w.mark(Solomon, HeartTurnedToOtherGods);
    w.promise(God, DivisionOfSolomonsKingdom);
    w.count(Jeroboam, PiecesOfAhijahsCloak, 10);
    w.move_to(Jeroboam, Egypt);
    w.die(Solomon);
    w.link(Rehoboam, Succeeds, Solomon);
}

pub fn chapter_12(w: &mut World) {
    w.move_to(Rehoboam, Shechem);
    w.link(Rehoboam, RejectsCounselOf, Elders);
    w.mark(NorthernTribes, InRebellion);
    w.appoint(NorthernTribes, Jeroboam, KingOfIsrael);
    w.command(Shemaiah, EndCampaignAgainstBrothers);
    w.create(Jeroboam, TwoGoldenCalves);
    w.move_to(FirstNorthernCalf, Bethel);
    w.move_to(SecondNorthernCalf, Dan);
}

pub fn chapter_13(w: &mut World) {
    w.promise(ManOfGodFromJudah, JudgmentOnBethelAltar);
    w.mark(BethelAltar, Split);
    w.mark(JeroboamsHand, Withered);
    w.pray(ManOfGodFromJudah, HealingForJeroboam);
    w.heal(God, JeroboamsHand, Withered);
    w.mark(ManOfGodFromJudah, DisobeyedCommand);
    w.die(ManOfGodFromJudah);
    w.lament(OldProphetOfBethel, ManOfGodFromJudah);
}

pub fn chapter_14(w: &mut World) {
    w.move_to(JeroboamsWife, Shiloh);
    w.promise(Ahijah, EndOfJeroboamsHouse);
    w.die(AbijahSonOfJeroboam);
    w.die(Jeroboam);
    w.link(NadabKingOfIsrael, Succeeds, Jeroboam);
    w.move_to(Shishak, Jerusalem);
    w.mark(TempleTreasury, Plundered);
    w.link(Abijam, Succeeds, Rehoboam);
}

pub fn chapter_15(w: &mut World) {
    w.link(Asa, Succeeds, Abijam);
    w.mark(Maacah, DeposedAsQueenMother);
    w.give(Asa, BenHadad, TempleAndPalaceTreasure);
    w.link(BenHadad, BreaksAllianceWith, Baasha);
    w.mark(Ramah, AbandonedByBaasha);
    w.die(NadabKingOfIsrael);
    w.link(Baasha, Succeeds, NadabKingOfIsrael);
}

pub fn chapter_16(w: &mut World) {
    w.die(Baasha);
    w.link(Elah, Succeeds, Baasha);
    w.die(Elah);
    w.count(Zimri, DaysAsKing, 7);
    w.die(Zimri);
    w.create(Omri, Samaria);
    w.link(Ahab, Succeeds, Omri);
    w.link(Ahab, Marries, Jezebel);
    w.link(Ahab, Worships, Baal);
}

pub fn chapter_17(w: &mut World) {
    w.promise(Elijah, Drought);
    w.move_to(Elijah, BrookCherith);
    w.give(Ravens, Elijah, BreadAndMeat);
    w.move_to(Elijah, Zarephath);
    w.mark(FlourJar, SustainedDuringDrought);
    w.mark(OilJug, SustainedDuringDrought);
    w.die(SonOfZarephathWidow);
    w.pray(Elijah, ReturnOfWidowsSon);
    w.restore(SonOfZarephathWidow);
}

pub fn chapter_18(w: &mut World) {
    w.link(Obadiah, Protects, ProphetsOfGod);
    w.count(Obadiah, ProphetsHidden, 100);
    w.move_to(Israel, MountCarmel);
    w.create(Elijah, RestoredAltar);
    w.count(RestoredAltar, StonesForTribesOfIsrael, 12);
    w.pray(Elijah, AnswerBeforeIsrael);
    w.mark(Offering, ConsumedByFire);
    w.praise(Israel, God);
    w.mark(Land, RainReturns);
}

pub fn chapter_19(w: &mut World) {
    w.move_to(Elijah, Beersheba);
    w.give(AngelOfGod, Elijah, BreadAndWater);
    w.count(Elijah, DaysOfJourneyToHoreb, 40);
    w.move_to(Elijah, Horeb);
    w.command(God, CommissionHazaelJehuAndElisha);
    w.link(Elijah, CastsMantleOver, Elisha);
    w.link(Elisha, Follows, Elijah);
}

pub fn chapter_20(w: &mut World) {
    w.mark(Samaria, BesiegedByAram);
    w.mark(Arameans, DefeatedBeforeSamaria);
    w.move_to(Arameans, Aphek);
    w.mark(Arameans, DefeatedAtAphek);
    w.link(Ahab, CovenantsWith, BenHadad);
    w.mark(BenHadad, Released);
    w.link(Prophet, Rebukes, Ahab);
}

pub fn chapter_21(w: &mut World) {
    w.link(Naboth, RefusesVineyardTo, Ahab);
    w.mark(Naboth, FalselyAccused);
    w.die(Naboth);
    w.move_to(Ahab, NabothsVineyard);
    w.promise(Elijah, JudgmentOnAhabsHouse);
    w.mark(Ahab, Humbled);
    w.mark(JudgmentOnAhabsHouse, Deferred);
}

pub fn chapter_22(w: &mut World) {
    w.link(Jehoshaphat, AlliesWith, Ahab);
    w.vision(Micaiah, IsraelWithoutAShepherd);
    w.mark(Micaiah, Imprisoned);
    w.move_to(Ahab, RamothGilead);
    w.die(Ahab);
    w.link(AhaziahOfIsrael, Succeeds, Ahab);
    w.link(JehoramOfJudah, Succeeds, Jehoshaphat);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elijah_prays_for_the_widows_son_between_death_and_restoration() {
        let mut world = World::default();
        chapter_17(&mut world);
        let mut events = world.events().iter();
        for expected in [
            Event::Died(SonOfZarephathWidow),
            Event::Expressed {
                speaker: Elijah,
                kind: Expression::Prayer,
                subject: ReturnOfWidowsSon,
            },
            Event::Restored(SonOfZarephathWidow),
        ] {
            assert!(
                events.any(|event| *event == expected),
                "missing or out of order: {expected:?}"
            );
        }
    }
}
