use scripture_core::prelude::*;

entities!(
    Adam,
    FatherOf,
    Seth,
    Enosh,
    Noah,
    Shem,
    Ham,
    Japheth,
    Abraham,
    Isaac,
    Ishmael,
    Esau,
    Israel,
    Judah,
    Perez,
    Hezron,
    Boaz,
    Obed,
    Jesse,
    David,
    Amnon,
    Solomon,
    Rehoboam,
    Abijah,
    Josiah,
    Jehoiakim,
    Jeconiah,
    Jabez,
    BlessingAndWiderTerritory,
    PetitionGranted,
    Simeon,
    Nemuel,
    SimeoniteSettlers,
    MountSeir,
    Men,
    Firstborn,
    Reuben,
    JosephsSons,
    Received,
    Birthright,
    Produced,
    Ruler,
    EasternTribes,
    HelpAgainstHagrites,
    Victorious,
    AssyrianExile,
    Levi,
    Gershon,
    Kohath,
    Merari,
    Amram,
    Aaron,
    Moses,
    Heman,
    TempleSinger,
    Aaronites,
    HebronPasturelands,
    Issachar,
    Tola,
    Puah,
    Ephraim,
    LossOfSons,
    BeriahSonOfEphraim,
    Sheerah,
    UpperBethHoron,
    LowerBethHoron,
    Benjamin,
    Bela,
    Ner,
    Kish,
    Saul,
    Jonathan,
    MeribBaal,
    Micah,
    ReturnedExiles,
    Jerusalem,
    KorahiteGatekeepers,
    Guarded,
    TempleThresholds,
    LeviteSingers,
    Served,
    Temple,
    ChosenGatekeepers,
    MountGilboa,
    BonesOfSaul,
    JabeshGilead,
    PeopleOfJabesh,
    DaysFasting,
    God,
    KingshipOfIsrael,
    EldersOfIsrael,
    Hebron,
    KingOfIsrael,
    Joab,
    CommanderOfArmy,
    DavidsMightyWarriors,
    Supported,
    BenjamiteArchers,
    Ziklag,
    Amasai,
    PledgedAllegiance,
    WarriorsOfManasseh,
    TribalDelegations,
    DaysFeasting,
    ArkOfCovenant,
    ThreshingFloorOfChidon,
    Uzzah,
    Afraid,
    HouseOfObedEdom,
    MonthsWithObedEdom,
    HouseholdOfObedEdom,
    Blessed,
    Hiram,
    Cedar,
    HiramsWorkers,
    DavidsPalace,
    GuidanceAgainstPhilistines,
    Philistines,
    DefeatedAtBaalPerazim,
    ValleyOfRephaim,
    Renowned,
    TentForArk,
    ConsecrateArkBearers,
    Levites,
    Consecrated,
    Carried,
    Michal,
    Despised,
    CakesAndBread,
    Asaph,
    ChiefMusician,
    Zadok,
    Gibeon,
    Nathan,
    Delivered,
    PromiseToDavid,
    EnduringHouseOfDavid,
    DavidsSon,
    WillBuild,
    BlessDavidsHouse,
    Gath,
    UnderDavidsRule,
    Moab,
    PaidTributeTo,
    Tou,
    PreciousVessels,
    DedicatedTreasures,
    JehoshaphatSonOfAhilud,
    Recorder,
    Nahash,
    SentCondolencesTo,
    Hanun,
    DavidsEnvoys,
    Humiliated,
    Jericho,
    Ammonites,
    Defeated,
    HadadezersVassals,
    MadePeaceWith,
    Rabbah,
    Captured,
    KingOfRabbah,
    AmmoniteRoyalCrown,
    Lahmi,
    GiantsOfGath,
    Satan,
    Incited,
    CountIsrael,
    MenOfTheCensus,
    Repentant,
    PlagueDeaths,
    Ornan,
    GoldPayment,
    AltarOnThreshingFloor,
    Plague,
    Ended,
    Stockpiled,
    TempleMaterials,
    TempleBuilder,
    ObserveLawOfMoses,
    AssistSolomon,
    MenThirtyAndOlder,
    TempleSupervisors,
    OfficersAndJudges,
    Gatekeepers,
    Musicians,
    Organized,
    PriestlyDivisions,
    SonsOfEleazar,
    SonsOfIthamar,
    HouseOfJehoiarib,
    HouseOfJedaiah,
    HouseOfHarim,
    HouseOfSeorim,
    HouseOfMalchijah,
    HouseOfMijamin,
    HouseOfHakkoz,
    HouseOfAbijah,
    HouseOfJeshua,
    HouseOfShecaniah,
    HouseOfEliashib,
    HouseOfJakim,
    HouseOfHuppah,
    HouseOfJeshebeab,
    HouseOfBilgah,
    HouseOfImmer,
    HouseOfHezir,
    HouseOfAphses,
    HouseOfPethahiah,
    HouseOfJehezekel,
    HouseOfJachin,
    HouseOfGamul,
    HouseOfDelaiah,
    HouseOfMaaziah,
    OrderOfService,
    SonsOfAsaph,
    TempleMusicians,
    SonsOfHeman,
    SonsOfJeduthun,
    TrainedSingers,
    ServiceDivisions,
    AssignedBy,
    Lots,
    EastGate,
    EntrustedTo,
    Shelemiah,
    NorthGate,
    ZechariahSonOfShelemiah,
    SouthGate,
    ObedEdom,
    Shelomith,
    Supervised,
    RoyalArmy,
    MonthlyDivisions,
    MonthlyDivision,
    Soldiers,
    Jashobeam,
    Led,
    FirstDivision,
    Azmaveth,
    RoyalTreasuries,
    Commanded,
    LeadersOfIsrael,
    Chose,
    TemplePlans,
    ServeGodWholeheartedly,
    BuildTemple,
    TempleTreasury,
    PersonalGoldAndSilver,
    FreewillOfferings,
    GiveSolomonUndividedHeart,
    YearsAsKing
);

pub fn chapter_1(w: &mut World) {
    w.link(Adam, FatherOf, Seth);
    w.link(Seth, FatherOf, Enosh);
    w.link(Noah, FatherOf, Shem);
    w.link(Noah, FatherOf, Ham);
    w.link(Noah, FatherOf, Japheth);
    w.link(Abraham, FatherOf, Isaac);
    w.link(Abraham, FatherOf, Ishmael);
    w.link(Isaac, FatherOf, Esau);
    w.link(Isaac, FatherOf, Israel);
}

pub fn chapter_2(w: &mut World) {
    w.link(Israel, FatherOf, Judah);
    w.link(Judah, FatherOf, Perez);
    w.link(Perez, FatherOf, Hezron);
    w.link(Boaz, FatherOf, Obed);
    w.link(Obed, FatherOf, Jesse);
    w.link(Jesse, FatherOf, David);
}

pub fn chapter_3(w: &mut World) {
    w.link(David, FatherOf, Amnon);
    w.link(David, FatherOf, Solomon);
    w.link(Solomon, FatherOf, Rehoboam);
    w.link(Rehoboam, FatherOf, Abijah);
    w.link(Josiah, FatherOf, Jehoiakim);
    w.link(Jehoiakim, FatherOf, Jeconiah);
}

pub fn chapter_4(w: &mut World) {
    w.pray(Jabez, BlessingAndWiderTerritory);
    w.mark(Jabez, PetitionGranted);
    w.link(Simeon, FatherOf, Nemuel);
    w.move_to(SimeoniteSettlers, MountSeir);
    w.count(SimeoniteSettlers, Men, 500);
}

pub fn chapter_5(w: &mut World) {
    w.link(Israel, Firstborn, Reuben);
    w.link(JosephsSons, Received, Birthright);
    w.link(Judah, Produced, Ruler);
    w.pray(EasternTribes, HelpAgainstHagrites);
    w.mark(EasternTribes, Victorious);
    w.move_to(EasternTribes, AssyrianExile);
}

pub fn chapter_6(w: &mut World) {
    w.link(Levi, FatherOf, Gershon);
    w.link(Levi, FatherOf, Kohath);
    w.link(Levi, FatherOf, Merari);
    w.link(Amram, FatherOf, Aaron);
    w.link(Amram, FatherOf, Moses);
    w.appoint(David, Heman, TempleSinger);
    w.give(Israel, Aaronites, HebronPasturelands);
}

pub fn chapter_7(w: &mut World) {
    w.link(Issachar, FatherOf, Tola);
    w.link(Issachar, FatherOf, Puah);
    w.lament(Ephraim, LossOfSons);
    w.link(Ephraim, FatherOf, BeriahSonOfEphraim);
    w.create(Sheerah, UpperBethHoron);
    w.create(Sheerah, LowerBethHoron);
}

pub fn chapter_8(w: &mut World) {
    w.link(Benjamin, FatherOf, Bela);
    w.link(Ner, FatherOf, Kish);
    w.link(Kish, FatherOf, Saul);
    w.link(Saul, FatherOf, Jonathan);
    w.link(Jonathan, FatherOf, MeribBaal);
    w.link(MeribBaal, FatherOf, Micah);
}

pub fn chapter_9(w: &mut World) {
    w.move_to(ReturnedExiles, Jerusalem);
    w.link(KorahiteGatekeepers, Guarded, TempleThresholds);
    w.link(LeviteSingers, Served, Temple);
    w.count(ChosenGatekeepers, Men, 212);
}

pub fn chapter_10(w: &mut World) {
    w.move_to(Saul, MountGilboa);
    w.die(Jonathan);
    w.die(Saul);
    w.move_to(BonesOfSaul, JabeshGilead);
    w.count(PeopleOfJabesh, DaysFasting, 7);
    w.give(God, David, KingshipOfIsrael);
}

pub fn chapter_11(w: &mut World) {
    w.move_to(EldersOfIsrael, Hebron);
    w.appoint(EldersOfIsrael, David, KingOfIsrael);
    w.move_to(David, Jerusalem);
    w.appoint(David, Joab, CommanderOfArmy);
    w.link(DavidsMightyWarriors, Supported, David);
}

pub fn chapter_12(w: &mut World) {
    w.move_to(BenjamiteArchers, Ziklag);
    w.link(Amasai, PledgedAllegiance, David);
    w.link(WarriorsOfManasseh, Supported, David);
    w.move_to(TribalDelegations, Hebron);
    w.count(TribalDelegations, DaysFeasting, 3);
}

pub fn chapter_13(w: &mut World) {
    w.move_to(ArkOfCovenant, ThreshingFloorOfChidon);
    w.die(Uzzah);
    w.mark(David, Afraid);
    w.move_to(ArkOfCovenant, HouseOfObedEdom);
    w.count(ArkOfCovenant, MonthsWithObedEdom, 3);
    w.mark(HouseholdOfObedEdom, Blessed);
}

pub fn chapter_14(w: &mut World) {
    w.give(Hiram, David, Cedar);
    w.create(HiramsWorkers, DavidsPalace);
    w.pray(David, GuidanceAgainstPhilistines);
    w.mark(Philistines, DefeatedAtBaalPerazim);
    w.move_to(Philistines, ValleyOfRephaim);
    w.mark(David, Renowned);
}

pub fn chapter_15(w: &mut World) {
    w.create(David, TentForArk);
    w.command(David, ConsecrateArkBearers);
    w.mark(Levites, Consecrated);
    w.link(Levites, Carried, ArkOfCovenant);
    w.move_to(ArkOfCovenant, Jerusalem);
    w.link(Michal, Despised, David);
}

pub fn chapter_16(w: &mut World) {
    w.move_to(ArkOfCovenant, TentForArk);
    w.give(David, Israel, CakesAndBread);
    w.appoint(David, Asaph, ChiefMusician);
    w.praise(Israel, God);
    w.move_to(Zadok, Gibeon);
}

pub fn chapter_17(w: &mut World) {
    w.link(Nathan, Delivered, PromiseToDavid);
    w.promise(God, EnduringHouseOfDavid);
    w.link(DavidsSon, WillBuild, Temple);
    w.pray(David, BlessDavidsHouse);
}

pub fn chapter_18(w: &mut World) {
    w.mark(Gath, UnderDavidsRule);
    w.link(Moab, PaidTributeTo, David);
    w.give(Tou, David, PreciousVessels);
    w.give(David, God, DedicatedTreasures);
    w.appoint(David, Joab, CommanderOfArmy);
    w.appoint(David, JehoshaphatSonOfAhilud, Recorder);
}

pub fn chapter_19(w: &mut World) {
    w.die(Nahash);
    w.link(David, SentCondolencesTo, Hanun);
    w.mark(DavidsEnvoys, Humiliated);
    w.move_to(DavidsEnvoys, Jericho);
    w.mark(Ammonites, Defeated);
    w.link(HadadezersVassals, MadePeaceWith, David);
}

pub fn chapter_20(w: &mut World) {
    w.move_to(Joab, Rabbah);
    w.mark(Rabbah, Captured);
    w.give(KingOfRabbah, David, AmmoniteRoyalCrown);
    w.die(Lahmi);
    w.mark(GiantsOfGath, Defeated);
}

pub fn chapter_21(w: &mut World) {
    w.link(Satan, Incited, David);
    w.command(David, CountIsrael);
    w.count(Israel, MenOfTheCensus, 1100000);
    w.count(Judah, MenOfTheCensus, 470000);
    w.mark(David, Repentant);
    w.count(Israel, PlagueDeaths, 70000);
    w.give(David, Ornan, GoldPayment);
    w.create(David, AltarOnThreshingFloor);
    w.mark(Plague, Ended);
}

pub fn chapter_22(w: &mut World) {
    w.link(David, Stockpiled, TempleMaterials);
    w.appoint(David, Solomon, TempleBuilder);
    w.command(David, ObserveLawOfMoses);
    w.command(David, AssistSolomon);
    w.give(David, Solomon, TempleMaterials);
}

pub fn chapter_23(w: &mut World) {
    w.appoint(David, Solomon, KingOfIsrael);
    let assignments = [
        (TempleSupervisors, 24_000),
        (OfficersAndJudges, 6_000),
        (Gatekeepers, 4_000),
        (Musicians, 4_000),
    ];
    let census_total = assignments.iter().map(|(_, number)| number).sum();
    w.count(Levites, MenThirtyAndOlder, census_total);
    for (assignment, number) in assignments {
        w.count(Levites, assignment, number);
    }
}

pub fn chapter_24(w: &mut World) {
    w.link(David, Organized, PriestlyDivisions);
    w.count(SonsOfEleazar, PriestlyDivisions, 16);
    w.count(SonsOfIthamar, PriestlyDivisions, 8);
    let order_drawn_by_lot = [
        HouseOfJehoiarib,
        HouseOfJedaiah,
        HouseOfHarim,
        HouseOfSeorim,
        HouseOfMalchijah,
        HouseOfMijamin,
        HouseOfHakkoz,
        HouseOfAbijah,
        HouseOfJeshua,
        HouseOfShecaniah,
        HouseOfEliashib,
        HouseOfJakim,
        HouseOfHuppah,
        HouseOfJeshebeab,
        HouseOfBilgah,
        HouseOfImmer,
        HouseOfHezir,
        HouseOfAphses,
        HouseOfPethahiah,
        HouseOfJehezekel,
        HouseOfJachin,
        HouseOfGamul,
        HouseOfDelaiah,
        HouseOfMaaziah,
    ];
    for (position, house) in order_drawn_by_lot.into_iter().enumerate() {
        w.count(house, OrderOfService, position as i64 + 1);
    }
}

pub fn chapter_25(w: &mut World) {
    w.appoint(David, SonsOfAsaph, TempleMusicians);
    w.appoint(David, SonsOfHeman, TempleMusicians);
    w.appoint(David, SonsOfJeduthun, TempleMusicians);
    w.count(TempleMusicians, TrainedSingers, 288);
    w.count(TempleMusicians, ServiceDivisions, 24);
}

pub fn chapter_26(w: &mut World) {
    w.link(Gatekeepers, AssignedBy, Lots);
    w.link(EastGate, EntrustedTo, Shelemiah);
    w.link(NorthGate, EntrustedTo, ZechariahSonOfShelemiah);
    w.link(SouthGate, EntrustedTo, ObedEdom);
    w.link(Shelomith, Supervised, DedicatedTreasures);
}

pub fn chapter_27(w: &mut World) {
    w.count(RoyalArmy, MonthlyDivisions, 12);
    w.count(MonthlyDivision, Soldiers, 24000);
    w.link(Jashobeam, Led, FirstDivision);
    w.link(Azmaveth, Supervised, RoyalTreasuries);
    w.link(Joab, Commanded, RoyalArmy);
}

pub fn chapter_28(w: &mut World) {
    w.move_to(LeadersOfIsrael, Jerusalem);
    w.link(God, Chose, Solomon);
    w.give(David, Solomon, TemplePlans);
    w.command(David, ServeGodWholeheartedly);
    w.command(David, BuildTemple);
}

pub fn chapter_29(w: &mut World) {
    w.give(David, TempleTreasury, PersonalGoldAndSilver);
    w.give(LeadersOfIsrael, TempleTreasury, FreewillOfferings);
    w.praise(David, God);
    w.pray(David, GiveSolomonUndividedHeart);
    w.appoint(Israel, Solomon, KingOfIsrael);
    w.die(David);
    w.count(David, YearsAsKing, 40);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_priestly_rotation_runs_from_jehoiarib_to_maaziah() {
        let mut world = World::default();
        chapter_24(&mut world);
        assert_eq!(world.quantity(SonsOfEleazar, PriestlyDivisions), Some(16));
        assert_eq!(world.quantity(SonsOfIthamar, PriestlyDivisions), Some(8));
        assert_eq!(world.quantity(HouseOfJehoiarib, OrderOfService), Some(1));
        assert_eq!(world.quantity(HouseOfAbijah, OrderOfService), Some(8));
        assert_eq!(world.quantity(HouseOfMaaziah, OrderOfService), Some(24));
    }
}
