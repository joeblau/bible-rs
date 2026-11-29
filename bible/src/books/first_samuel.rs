use scripture_core::prelude::*;

entities!(
    Abiathar,
    Abigail,
    AbijahSonOfSamuel,
    AbinadabSonOfSaul,
    Abner,
    Achish,
    AcknowledgesFutureKingshipOf,
    Afflicted,
    Agag,
    Ahimelech,
    AhinoamOfJezreel,
    Anointed,
    AnswerGodWhenCalled,
    Aphek,
    ArkOfCovenant,
    Ashdod,
    Baals,
    Besieged,
    BestLivestock,
    BethShemesh,
    Bethlehem,
    BirthOfASon,
    Blesses,
    BonesOfSaul,
    Burned,
    BurntOffering,
    Calls,
    Captive,
    Captured,
    CaveOfAdullam,
    ChangedHeart,
    ConsecratedBread,
    Consults,
    ConvictedByThunderAndRain,
    Corrupt,
    CostOfMonarchy,
    CovenantsWith,
    Dagon,
    David,
    DavidsCamp,
    DavidsParents,
    DaysOfFasting,
    DedicationOfHerSon,
    DeliveranceFromPhilistines,
    Delivered,
    Eats,
    Ebenezer,
    Ekron,
    EldersOfIsrael,
    EldersOfJudah,
    Eli,
    Encourages,
    Endor,
    Engedi,
    EqualSharesForGuardAndFighter,
    Faces,
    FallenBeforeArk,
    FamiliesOfZiklag,
    FastUntilEvening,
    FeigningMadness,
    Fleeing,
    Followers,
    Gath,
    Geba,
    Gibeah,
    Gilgal,
    God,
    GodsDeliverances,
    Goliath,
    GoliathsSword,
    GuidanceAtKeilah,
    GuidanceInPursuit,
    GuiltOffering,
    Hannah,
    HeedThePeople,
    HelpsEscape,
    HillOfHachilah,
    Home,
    Honey,
    Hophni,
    HouseOfDavid,
    Ichabod,
    IdentifiesToSamuel,
    InDisarray,
    InquiresAbout,
    IntentOnDavidsDeath,
    IntercedesFor,
    Israel,
    IsraeliteArmy,
    IsraeliteCamp,
    JabeshGilead,
    JealousOfDavid,
    Jezreel,
    JoelSonOfSamuel,
    Jonathan,
    Judge,
    Judges,
    JudgmentOnHouseOfEli,
    Keilah,
    King,
    KingOfIsrael,
    KingshipRenewed,
    KiriathJearim,
    LinenRobe,
    LostDonkeys,
    LoyaltyToDavid,
    MalchiShua,
    Marries,
    MediumOfEndor,
    MenAtBesor,
    MenContinuing,
    MenGuardingBaggage,
    Michal,
    Mizpah,
    Moab,
    MonthsInPhilistineTerritory,
    MonthsWithArk,
    MotherOf,
    MountGilboa,
    Nabal,
    NabalHousehold,
    Naioth,
    NamesHerSon,
    Nob,
    ObedienceAboveSacrifice,
    PeopleOfJabeshGilead,
    PetitionFor,
    PhilistineArmy,
    PhilistineCommanders,
    PhilistineOutpost,
    Philistines,
    PhinehasSonOfEli,
    PlaysHarpFor,
    PreservationOfSaulsFamily,
    PressedByPhilistines,
    PriestsOfNob,
    Prophesying,
    ProtectionForAbiathar,
    Provisions,
    Ramah,
    Rebukes,
    RecognizesAsProphet,
    Recovered,
    RefusesSuppliesTo,
    Reject,
    RejectedAsKing,
    Relieved,
    Rescues,
    ReservedPortion,
    RestsOn,
    Robe,
    Samuel,
    SamuelsTown,
    Saul,
    SaulsCourt,
    SaulsDynastyWillEnd,
    SearchesFor,
    SendDavidBack,
    SendsMessengersTo,
    ServeGodWholeheartedly,
    Serves,
    Shiloh,
    Shunem,
    Slain,
    SonsOfSamuel,
    Spared,
    SparedByDavid,
    SparedBySaul,
    SpiritOfGod,
    Spoils,
    StrongholdsOfEngedi,
    Successful,
    Terrified,
    Trusts,
    ValleyOfElah,
    Warns,
    WelfareOfIsrael,
    WifeOfPhinehas,
    WildernessOfZiph,
    Worships,
    Ziklag
);

pub fn chapter_1(w: &mut World) {
    w.move_to(Hannah, Shiloh);
    w.pray(Hannah, BirthOfASon);
    w.promise(Hannah, DedicationOfHerSon);
    w.link(Hannah, MotherOf, Samuel);
    w.move_to(Samuel, Shiloh);
    w.link(Samuel, Serves, God);
}

pub fn chapter_2(w: &mut World) {
    w.praise(Hannah, God);
    w.link(Samuel, Serves, Eli);
    w.give(Hannah, Samuel, LinenRobe);
    w.mark(Hophni, Corrupt);
    w.mark(PhinehasSonOfEli, Corrupt);
    w.promise(God, JudgmentOnHouseOfEli);
}

pub fn chapter_3(w: &mut World) {
    w.link(God, Calls, Samuel);
    w.teach(Eli, AnswerGodWhenCalled);
    w.vision(Samuel, JudgmentOnHouseOfEli);
    w.link(Israel, RecognizesAsProphet, Samuel);
}

pub fn chapter_4(w: &mut World) {
    w.move_to(ArkOfCovenant, IsraeliteCamp);
    w.die(Hophni);
    w.die(PhinehasSonOfEli);
    w.mark(ArkOfCovenant, Captured);
    w.die(Eli);
    w.link(WifeOfPhinehas, NamesHerSon, Ichabod);
}

pub fn chapter_5(w: &mut World) {
    w.move_to(ArkOfCovenant, Ashdod);
    w.mark(Dagon, FallenBeforeArk);
    w.mark(Ashdod, Afflicted);
    w.move_to(ArkOfCovenant, Gath);
    w.move_to(ArkOfCovenant, Ekron);
    w.mark(Ekron, Afflicted);
}

pub fn chapter_6(w: &mut World) {
    w.count(Philistines, MonthsWithArk, 7);
    w.give(Philistines, Israel, GuiltOffering);
    w.move_to(ArkOfCovenant, BethShemesh);
    w.unmark(ArkOfCovenant, Captured);
    w.link(BethShemesh, SendsMessengersTo, KiriathJearim);
}

pub fn chapter_7(w: &mut World) {
    w.move_to(ArkOfCovenant, KiriathJearim);
    w.unlink(Israel, Worships, Baals);
    w.move_to(Israel, Mizpah);
    w.pray(Samuel, DeliveranceFromPhilistines);
    w.mark(Israel, Delivered);
    w.create(Samuel, Ebenezer);
    w.link(Samuel, Judges, Israel);
}

pub fn chapter_8(w: &mut World) {
    w.appoint(Samuel, JoelSonOfSamuel, Judge);
    w.appoint(Samuel, AbijahSonOfSamuel, Judge);
    w.mark(SonsOfSamuel, Corrupt);
    w.link(EldersOfIsrael, PetitionFor, King);
    w.teach(Samuel, CostOfMonarchy);
    w.command(God, HeedThePeople);
}

pub fn chapter_9(w: &mut World) {
    w.link(Saul, SearchesFor, LostDonkeys);
    w.move_to(Saul, SamuelsTown);
    w.link(God, IdentifiesToSamuel, Saul);
    w.give(Samuel, Saul, ReservedPortion);
}

pub fn chapter_10(w: &mut World) {
    w.mark(Saul, Anointed);
    w.give(God, Saul, ChangedHeart);
    w.mark(Saul, Prophesying);
    w.move_to(Israel, Mizpah);
    w.appoint(Israel, Saul, KingOfIsrael);
}

pub fn chapter_11(w: &mut World) {
    w.mark(JabeshGilead, Besieged);
    w.move_to(Saul, JabeshGilead);
    w.unmark(JabeshGilead, Besieged);
    w.move_to(Israel, Gilgal);
    w.mark(Saul, KingshipRenewed);
}

pub fn chapter_12(w: &mut World) {
    w.teach(Samuel, GodsDeliverances);
    w.mark(Israel, ConvictedByThunderAndRain);
    w.pray(Samuel, WelfareOfIsrael);
    w.command(Samuel, ServeGodWholeheartedly);
}

pub fn chapter_13(w: &mut World) {
    w.mark(Israel, PressedByPhilistines);
    w.move_to(Saul, Gilgal);
    w.give(Saul, God, BurntOffering);
    w.teach(Samuel, SaulsDynastyWillEnd);
    w.move_to(Jonathan, Geba);
}

pub fn chapter_14(w: &mut World) {
    w.move_to(Jonathan, PhilistineOutpost);
    w.mark(PhilistineArmy, InDisarray);
    w.command(Saul, FastUntilEvening);
    w.link(Jonathan, Eats, Honey);
    w.link(Israel, Rescues, Jonathan);
}

pub fn chapter_15(w: &mut World) {
    w.mark(Agag, SparedBySaul);
    w.mark(BestLivestock, SparedBySaul);
    w.teach(Samuel, ObedienceAboveSacrifice);
    w.mark(Saul, RejectedAsKing);
    w.die(Agag);
    w.lament(Samuel, Saul);
}

pub fn chapter_16(w: &mut World) {
    w.move_to(Samuel, Bethlehem);
    w.mark(David, Anointed);
    w.link(SpiritOfGod, RestsOn, David);
    w.move_to(David, SaulsCourt);
    w.link(David, PlaysHarpFor, Saul);
    w.mark(Saul, Relieved);
}

pub fn chapter_17(w: &mut World) {
    w.move_to(David, ValleyOfElah);
    w.link(David, Faces, Goliath);
    w.die(Goliath);
    w.mark(Philistines, Fleeing);
    w.link(Saul, InquiresAbout, David);
}

pub fn chapter_18(w: &mut World) {
    w.link(Jonathan, CovenantsWith, David);
    w.give(Jonathan, David, Robe);
    w.mark(Saul, JealousOfDavid);
    w.link(Michal, Marries, David);
    w.mark(David, Successful);
}

pub fn chapter_19(w: &mut World) {
    w.link(Jonathan, IntercedesFor, David);
    w.link(Michal, HelpsEscape, David);
    w.move_to(David, Ramah);
    w.move_to(Saul, Naioth);
    w.mark(Saul, Prophesying);
}

pub fn chapter_20(w: &mut World) {
    w.promise(Jonathan, LoyaltyToDavid);
    w.mark(Saul, IntentOnDavidsDeath);
    w.link(Jonathan, Warns, David);
    w.link(Jonathan, CovenantsWith, HouseOfDavid);
    w.move_to(Jonathan, Gibeah);
}

pub fn chapter_21(w: &mut World) {
    w.move_to(David, Nob);
    w.give(Ahimelech, David, ConsecratedBread);
    w.give(Ahimelech, David, GoliathsSword);
    w.move_to(David, Gath);
    w.mark(David, FeigningMadness);
}

pub fn chapter_22(w: &mut World) {
    w.move_to(David, CaveOfAdullam);
    w.count(David, Followers, 400);
    w.move_to(DavidsParents, Moab);
    w.die(Ahimelech);
    w.count(PriestsOfNob, Slain, 85);
    w.move_to(Abiathar, DavidsCamp);
    w.promise(David, ProtectionForAbiathar);
}

pub fn chapter_23(w: &mut World) {
    w.pray(David, GuidanceAtKeilah);
    w.mark(Keilah, Delivered);
    w.move_to(David, WildernessOfZiph);
    w.link(Jonathan, Encourages, David);
    w.move_to(David, StrongholdsOfEngedi);
}

pub fn chapter_24(w: &mut World) {
    w.move_to(Saul, Engedi);
    w.mark(Saul, SparedByDavid);
    w.link(Saul, AcknowledgesFutureKingshipOf, David);
    w.promise(David, PreservationOfSaulsFamily);
}

pub fn chapter_25(w: &mut World) {
    w.die(Samuel);
    w.lament(Israel, Samuel);
    w.link(Nabal, RefusesSuppliesTo, David);
    w.give(Abigail, David, Provisions);
    w.mark(NabalHousehold, Spared);
    w.die(Nabal);
    w.link(Abigail, Marries, David);
    w.link(AhinoamOfJezreel, Marries, David);
}

pub fn chapter_26(w: &mut World) {
    w.move_to(Saul, HillOfHachilah);
    w.mark(Saul, SparedByDavid);
    w.link(David, Rebukes, Abner);
    w.link(Saul, Blesses, David);
    w.move_to(Saul, Home);
}

pub fn chapter_27(w: &mut World) {
    w.move_to(David, Gath);
    w.give(Achish, David, Ziklag);
    w.move_to(David, Ziklag);
    w.count(David, MonthsInPhilistineTerritory, 16);
    w.link(Achish, Trusts, David);
}

pub fn chapter_28(w: &mut World) {
    w.move_to(Philistines, Shunem);
    w.move_to(Saul, Endor);
    w.link(Saul, Consults, MediumOfEndor);
    w.vision(MediumOfEndor, Samuel);
    w.mark(Saul, Terrified);
}

pub fn chapter_29(w: &mut World) {
    w.move_to(Philistines, Aphek);
    w.link(PhilistineCommanders, Reject, David);
    w.command(Achish, SendDavidBack);
    w.move_to(Philistines, Jezreel);
}

pub fn chapter_30(w: &mut World) {
    w.mark(Ziklag, Burned);
    w.mark(FamiliesOfZiklag, Captive);
    w.pray(David, GuidanceInPursuit);
    let company = 600;
    let exhausted = 200;
    w.count(David, MenAtBesor, company);
    w.count(David, MenGuardingBaggage, exhausted);
    w.count(David, MenContinuing, company - exhausted);
    w.unmark(FamiliesOfZiklag, Captive);
    w.mark(FamiliesOfZiklag, Recovered);
    w.teach(David, EqualSharesForGuardAndFighter);
    w.give(David, EldersOfJudah, Spoils);
}

pub fn chapter_31(w: &mut World) {
    w.move_to(IsraeliteArmy, MountGilboa);
    for son in [Jonathan, AbinadabSonOfSaul, MalchiShua] {
        w.die(son);
    }
    w.die(Saul);
    w.move_to(BonesOfSaul, JabeshGilead);
    w.count(PeopleOfJabeshGilead, DaysOfFasting, 7);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ark_returns_to_beth_shemesh_after_seven_months_in_captivity() {
        let mut world = World::default();
        chapter_4(&mut world);
        assert!(world.has(ArkOfCovenant, Captured));
        chapter_5(&mut world);
        assert!(world.located(ArkOfCovenant, Ekron));
        chapter_6(&mut world);
        assert_eq!(world.quantity(Philistines, MonthsWithArk), Some(7));
        assert!(world.located(ArkOfCovenant, BethShemesh));
        assert!(!world.has(ArkOfCovenant, Captured));
    }
}
