use scripture_core::prelude::*;

entities!(
    Abdon,
    Abducted,
    AbimelechSonOfGideon,
    AlliedWith,
    AltarToGod,
    Ammonites,
    Amorites,
    AngelOfGod,
    AnsweredRiddle,
    AppalledAtGibeah,
    Assaulted,
    BaalsAltar,
    Barak,
    BarleyLoafOverturningTent,
    BecomesSnareTo,
    BenjaminTerritory,
    BenjaminiteCities,
    BenjaminiteSurvivors,
    Benjaminites,
    Bethel,
    BirthOfNaziriteDeliverer,
    Blessed,
    Blesses,
    Bochim,
    Burned,
    Captured,
    CapturedByHouseOfJoseph,
    Collapsed,
    CommanderAgainstSisera,
    CommemorationForJephthahsDaughter,
    ConfineToHillCountry,
    CovenantRebuke,
    DagonTemple,
    DaniteScouts,
    Danites,
    DaysEachYear,
    DeathOfEachJudge,
    DeathOfSisera,
    Deborah,
    Defeated,
    DefeatedByGilead,
    Delilah,
    DeliveranceAfterConfession,
    DelivererOfIsrael,
    DeliverersOfIsrael,
    Delivers,
    Destroyed,
    DirectionAfterJoshuasDeath,
    DryOnWetGround,
    DwellIn,
    Eglon,
    Ehud,
    EhudsDeliverance,
    Elon,
    EphraimiteLevite,
    Ephraimites,
    Establish,
    FableOfTreesAndBramble,
    FatherOf,
    Fleece,
    FreedFromBonds,
    Gaza,
    Gibeah,
    GibeahOffenders,
    Gideon,
    GideonsArmy,
    GideonsHousehold,
    GileadElders,
    GivenInMarriageTo,
    God,
    GodShallRuleIsrael,
    GoldenEphod,
    Greets,
    GrowingAgain,
    GuidanceInCivilWar,
    HeadOfGilead,
    HisVow,
    HoneyAndLionRiddle,
    HouseholdPriest,
    Ibzan,
    Imprisoned,
    InFlight,
    InitialMen,
    Israel,
    JabeshGileadWomen,
    JabinsOppression,
    Jael,
    Jair,
    Jebusites,
    Jephthah,
    JephthahsDaughter,
    Jerusalem,
    JonathanSonOfGershom,
    JothamSonOfGideon,
    Judahites,
    Judges,
    King,
    Laish,
    LaterGeneration,
    Lehi,
    LevitesConcubine,
    Loves,
    Manoah,
    ManoahsWife,
    Men,
    MenRemaining,
    MicahOfEphraim,
    MicahsImage,
    MicahsMother,
    MidianiteDreamer,
    MidianiteOppression,
    Midianites,
    Mizpah,
    MonthsOfLament,
    MotherOf,
    MountTabor,
    OffersPeaceTo,
    OldManOfGibeah,
    Ophrah,
    Oppress,
    Othniel,
    OthnielsDeliverance,
    PhilistineCrops,
    PhilistineOppression,
    Poses,
    PriestAtDan,
    Rebuilt,
    RefuseSurrenderOf,
    RelapsesAfter,
    RenamedDan,
    ResponsibleFor,
    ReturnedSilver,
    RockOfRimmon,
    Samson,
    SamsonsCompanion,
    SamsonsHair,
    SeeksMarriageWith,
    Serves,
    ServingBaals,
    ServingForeignGods,
    Shamgar,
    Shechem,
    Shechemites,
    Shelters,
    Shorn,
    ShrineAtDan,
    SilverShekels,
    Silversmith,
    Simeonites,
    Sisera,
    SiserasArmy,
    SpiritOfGod,
    Stirs,
    StrengthOnceMore,
    Strong,
    ThreatenedLossOfBenjamin,
    Timnah,
    TimniteWoman,
    Tola,
    TornDown,
    VotiveOfferingUponVictory,
    WanderingLevite,
    WaterAfterVictory,
    WaterAtEnHakkore,
    WeddingCompanions,
    WetOnDryGround,
    WithoutKing,
    WomenOfShiloh,
    WomenTaken,
    Years,
    YearsJudging,
    YearsOfRest,
    YearsOfRule,
    Zalmunna,
    Zebah
);

pub fn chapter_1(w: &mut World) {
    w.pray(Israel, DirectionAfterJoshuasDeath);
    w.link(Judahites, AlliedWith, Simeonites);
    w.mark(Bethel, CapturedByHouseOfJoseph);
    w.link(Jebusites, DwellIn, Jerusalem);
    w.link(Amorites, ConfineToHillCountry, Danites);
}

pub fn chapter_2(w: &mut World) {
    w.move_to(AngelOfGod, Bochim);
    w.lament(Israel, CovenantRebuke);
    w.mark(LaterGeneration, ServingBaals);
    w.appoint(God, Judges, DeliverersOfIsrael);
    w.link(Israel, RelapsesAfter, DeathOfEachJudge);
}

pub fn chapter_3(w: &mut World) {
    w.appoint(God, Othniel, DelivererOfIsrael);
    w.count(OthnielsDeliverance, YearsOfRest, 40);
    w.appoint(God, Ehud, DelivererOfIsrael);
    w.die(Eglon);
    w.count(EhudsDeliverance, YearsOfRest, 80);
    w.link(Shamgar, Delivers, Israel);
}

pub fn chapter_4(w: &mut World) {
    w.appoint(Deborah, Barak, CommanderAgainstSisera);
    w.count(JabinsOppression, Years, 20);
    w.move_to(Barak, MountTabor);
    w.mark(SiserasArmy, Defeated);
    w.link(Jael, ResponsibleFor, DeathOfSisera);
    w.die(Sisera);
}

pub fn chapter_5(w: &mut World) {
    w.praise(Deborah, God);
    w.praise(Barak, God);
    w.link(Deborah, Blesses, Jael);
    w.count(Israel, YearsOfRest, 40);
}

pub fn chapter_6(w: &mut World) {
    w.count(MidianiteOppression, Years, 7);
    w.appoint(God, Gideon, DelivererOfIsrael);
    w.mark(BaalsAltar, TornDown);
    w.create(Gideon, AltarToGod);
    w.mark(Fleece, WetOnDryGround);
    w.unmark(Fleece, WetOnDryGround);
    w.mark(Fleece, DryOnWetGround);
}

pub fn chapter_7(w: &mut World) {
    w.count(GideonsArmy, InitialMen, 32_000);
    w.count(GideonsArmy, MenRemaining, 300);
    w.vision(MidianiteDreamer, BarleyLoafOverturningTent);
    w.praise(Gideon, God);
    w.mark(Midianites, InFlight);
}

pub fn chapter_8(w: &mut World) {
    w.mark(Zebah, Captured);
    w.mark(Zalmunna, Captured);
    w.teach(Gideon, GodShallRuleIsrael);
    w.create(Gideon, GoldenEphod);
    w.move_to(GoldenEphod, Ophrah);
    w.link(GoldenEphod, BecomesSnareTo, GideonsHousehold);
    w.count(Israel, YearsOfRest, 40);
    w.die(Gideon);
}

pub fn chapter_9(w: &mut World) {
    w.appoint(Shechemites, AbimelechSonOfGideon, King);
    w.teach(JothamSonOfGideon, FableOfTreesAndBramble);
    w.count(AbimelechSonOfGideon, YearsOfRule, 3);
    w.mark(Shechem, Destroyed);
    w.die(AbimelechSonOfGideon);
}

pub fn chapter_10(w: &mut World) {
    w.count(Tola, YearsJudging, 23);
    w.count(Jair, YearsJudging, 22);
    w.link(Ammonites, Oppress, Israel);
    w.pray(Israel, DeliveranceAfterConfession);
    w.unmark(Israel, ServingForeignGods);
    w.link(Israel, Serves, God);
}

pub fn chapter_11(w: &mut World) {
    w.appoint(GileadElders, Jephthah, HeadOfGilead);
    w.promise(Jephthah, VotiveOfferingUponVictory);
    w.mark(Ammonites, Defeated);
    w.link(JephthahsDaughter, Greets, Jephthah);
    w.lament(Jephthah, HisVow);
    w.count(JephthahsDaughter, MonthsOfLament, 2);
    w.count(CommemorationForJephthahsDaughter, DaysEachYear, 4);
}

pub fn chapter_12(w: &mut World) {
    w.mark(Ephraimites, DefeatedByGilead);
    for (judge, years) in [(Jephthah, 6), (Ibzan, 7), (Elon, 10), (Abdon, 8)] {
        w.count(judge, YearsJudging, years);
        w.die(judge);
    }
}

pub fn chapter_13(w: &mut World) {
    w.count(PhilistineOppression, Years, 40);
    w.promise(AngelOfGod, BirthOfNaziriteDeliverer);
    w.link(ManoahsWife, MotherOf, Samson);
    w.link(Manoah, FatherOf, Samson);
    w.mark(Samson, Blessed);
    w.link(SpiritOfGod, Stirs, Samson);
}

pub fn chapter_14(w: &mut World) {
    w.move_to(Samson, Timnah);
    w.link(Samson, SeeksMarriageWith, TimniteWoman);
    w.link(Samson, Poses, HoneyAndLionRiddle);
    w.count(WeddingCompanions, Men, 30);
    w.mark(WeddingCompanions, AnsweredRiddle);
    w.link(TimniteWoman, GivenInMarriageTo, SamsonsCompanion);
}

pub fn chapter_15(w: &mut World) {
    w.mark(PhilistineCrops, Burned);
    w.move_to(Samson, Lehi);
    w.mark(Samson, FreedFromBonds);
    w.pray(Samson, WaterAfterVictory);
    w.give(God, Samson, WaterAtEnHakkore);
    w.count(Samson, YearsJudging, 20);
}

pub fn chapter_16(w: &mut World) {
    w.link(Samson, Loves, Delilah);
    w.mark(Samson, Shorn);
    w.unmark(Samson, Strong);
    w.mark(Samson, Imprisoned);
    w.move_to(Samson, Gaza);
    w.mark(SamsonsHair, GrowingAgain);
    w.pray(Samson, StrengthOnceMore);
    w.mark(DagonTemple, Collapsed);
    w.die(Samson);
}

pub fn chapter_17(w: &mut World) {
    w.give(MicahOfEphraim, MicahsMother, ReturnedSilver);
    w.count(ReturnedSilver, SilverShekels, 1_100);
    w.create(Silversmith, MicahsImage);
    w.appoint(MicahOfEphraim, WanderingLevite, HouseholdPriest);
}

pub fn chapter_18(w: &mut World) {
    w.move_to(DaniteScouts, Laish);
    w.move_to(MicahsImage, Laish);
    w.mark(Laish, RenamedDan);
    w.link(Danites, Establish, ShrineAtDan);
    w.appoint(Danites, JonathanSonOfGershom, PriestAtDan);
}

pub fn chapter_19(w: &mut World) {
    w.move_to(EphraimiteLevite, Gibeah);
    w.move_to(LevitesConcubine, Gibeah);
    w.link(OldManOfGibeah, Shelters, EphraimiteLevite);
    w.mark(LevitesConcubine, Assaulted);
    w.die(LevitesConcubine);
    w.mark(Israel, AppalledAtGibeah);
}

pub fn chapter_20(w: &mut World) {
    w.move_to(Israel, Mizpah);
    w.link(Benjaminites, RefuseSurrenderOf, GibeahOffenders);
    w.pray(Israel, GuidanceInCivilWar);
    w.mark(Gibeah, Destroyed);
    w.move_to(BenjaminiteSurvivors, RockOfRimmon);
    w.count(BenjaminiteSurvivors, Men, 600);
}

pub fn chapter_21(w: &mut World) {
    w.lament(Israel, ThreatenedLossOfBenjamin);
    w.link(Israel, OffersPeaceTo, BenjaminiteSurvivors);
    w.count(JabeshGileadWomen, WomenTaken, 400);
    w.mark(WomenOfShiloh, Abducted);
    w.move_to(BenjaminiteSurvivors, BenjaminTerritory);
    w.mark(BenjaminiteCities, Rebuilt);
    w.mark(Israel, WithoutKing);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gideons_company_is_reduced_before_midian_flees() {
        let mut world = World::default();
        chapter_7(&mut world);
        assert_eq!(world.quantity(GideonsArmy, InitialMen), Some(32_000));
        assert_eq!(world.quantity(GideonsArmy, MenRemaining), Some(300));
        assert!(world.has(Midianites, InFlight));
    }
}
