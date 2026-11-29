use scripture_core::prelude::*;

entities!(
    AbelBethMaacah,
    Abner,
    AbnersTomb,
    Absalom,
    AbsalomsArmy,
    AcceptsCounselOf,
    AcrossJordan,
    AdministeringJustice,
    AfflictedByPlague,
    Ahithophel,
    AltarAtAraunahsThreshingFloor,
    AmalekiteMessenger,
    Amasa,
    Ammonites,
    Amnon,
    ArameanKings,
    Araunah,
    ArkOfCovenant,
    ArmyCommander,
    Asahel,
    AssaultedByAmnon,
    AtWar,
    AttributesBloodguiltTo,
    AwardsEstateTo,
    Baanah,
    Barzillai,
    Bathsheba,
    Besieged,
    Blessed,
    BonesOfSaul,
    Captured,
    CauseOfFamine,
    Childless,
    CityGate,
    ConfessesSin,
    ConfoundAhithophelsCounsel,
    ConvincedOfDavidsInnocence,
    CountThePeople,
    CovenantsWith,
    Curses,
    CushiteMessenger,
    David,
    DavidsEnvoys,
    DavidsMightyMen,
    DedicatedSilverAndGold,
    Defeated,
    DefeatedAtBaalPerazim,
    Delivers,
    DeliversMessageTo,
    DesiresToBuild,
    DispleasedWithDavid,
    DisputesWith,
    DivideEstateBetweenMephiboshethAndZiba,
    EatsAtTableOf,
    EldersOfIsrael,
    EnduringHouseOfDavid,
    EstablishThePromisedHouse,
    ForgivenessForCensus,
    Geshur,
    GiftsOfMetal,
    Gilgal,
    God,
    GodIsRockAndShield,
    GrowingStronger,
    Guards,
    GuidanceAfterSaulsDeath,
    Hadadezer,
    Hanun,
    HatesAmnon,
    HeadOfIshBosheth,
    Hebron,
    Heeds,
    Hiram,
    HouseOfAbsalom,
    HouseOfDavid,
    HouseOfObedEdom,
    HouseOfSaul,
    HousesOfSaulAndDavid,
    Humiliated,
    Hushai,
    InRebellion,
    InRetreat,
    InfantSonOfDavidAndBathsheba,
    Informs,
    IshBosheth,
    Israel,
    Jedidiah,
    Jericho,
    Jerusalem,
    Joab,
    Jonathan,
    Judah,
    JustRulerFearsGod,
    KingOfIsrael,
    KingOfJudah,
    Land,
    ListedWarriors,
    Mahanaim,
    MakePeaceWith,
    Marries,
    MenCountedByJoab,
    Mephibosheth,
    Michal,
    Moab,
    MonthsWithObedEdom,
    MotherOf,
    MountOfOlives,
    NamesChild,
    Nathan,
    NegotiatesWith,
    ParableOfTheEweLamb,
    Pardoned,
    Petitions,
    Philistines,
    PledgesSupportTo,
    PrayerAnswered,
    PregnantByDavid,
    ProclaimedKing,
    ProfessingLoyaltyTo,
    Provisions,
    PurchaseSilver,
    Rabbah,
    Rebukes,
    Receives,
    Rechab,
    RechabAndBaanah,
    RejectsCounselOf,
    RelinquishesClaimTo,
    RemainsOfIshBosheth,
    RemainsOfSaulsDescendants,
    Rizpah,
    Saul,
    SaulsBracelet,
    SaulsCrown,
    SaulsEstate,
    SendsBuildersTo,
    SendsCondolencesTo,
    ShebaSonOfBichri,
    Shimei,
    Solomon,
    SongOfTheBow,
    SpareAbsalom,
    Spared,
    TakesRefugeIn,
    Tamar,
    Temple,
    TempleBuiltByDavidsSon,
    TendsEstateOf,
    ThreeMightyMen,
    Toi,
    TributaryToDavid,
    Uriah,
    Uzzah,
    WaterFromBethlehem,
    WifeOf,
    WinsLoyaltyOf,
    WiseWomanOfAbel,
    WomanOfTekoa,
    YearsAsKing,
    YearsInGeshur,
    YearsOfFamine,
    YearsWithoutSeeingKing,
    Zela,
    Ziba,
    Ziklag
);

pub fn chapter_1(w: &mut World) {
    w.move_to(AmalekiteMessenger, Ziklag);
    w.give(AmalekiteMessenger, David, SaulsCrown);
    w.give(AmalekiteMessenger, David, SaulsBracelet);
    w.lament(David, Saul);
    w.lament(David, Jonathan);
    w.teach(David, SongOfTheBow);
}

pub fn chapter_2(w: &mut World) {
    w.pray(David, GuidanceAfterSaulsDeath);
    w.move_to(David, Hebron);
    w.appoint(Judah, David, KingOfJudah);
    w.move_to(IshBosheth, Mahanaim);
    w.appoint(Abner, IshBosheth, KingOfIsrael);
    w.die(Asahel);
    w.mark(HousesOfSaulAndDavid, AtWar);
}

pub fn chapter_3(w: &mut World) {
    w.mark(HouseOfDavid, GrowingStronger);
    w.link(Abner, PledgesSupportTo, David);
    w.move_to(Michal, Hebron);
    w.die(Abner);
    w.lament(David, Abner);
    w.mark(Israel, ConvincedOfDavidsInnocence);
}

pub fn chapter_4(w: &mut World) {
    w.die(IshBosheth);
    w.give(RechabAndBaanah, David, HeadOfIshBosheth);
    w.die(Rechab);
    w.die(Baanah);
    w.move_to(RemainsOfIshBosheth, AbnersTomb);
}

pub fn chapter_5(w: &mut World) {
    w.appoint(EldersOfIsrael, David, KingOfIsrael);
    w.count(David, YearsAsKing, 40);
    w.move_to(David, Jerusalem);
    w.link(Hiram, SendsBuildersTo, David);
    w.mark(Philistines, DefeatedAtBaalPerazim);
}

pub fn chapter_6(w: &mut World) {
    w.die(Uzzah);
    w.move_to(ArkOfCovenant, HouseOfObedEdom);
    w.count(ArkOfCovenant, MonthsWithObedEdom, 3);
    w.mark(HouseOfObedEdom, Blessed);
    w.move_to(ArkOfCovenant, Jerusalem);
    w.praise(David, God);
    w.mark(Michal, Childless);
}

pub fn chapter_7(w: &mut World) {
    w.link(David, DesiresToBuild, Temple);
    w.link(Nathan, DeliversMessageTo, David);
    w.promise(God, EnduringHouseOfDavid);
    w.promise(God, TempleBuiltByDavidsSon);
    w.pray(David, EstablishThePromisedHouse);
}

pub fn chapter_8(w: &mut World) {
    w.mark(Moab, TributaryToDavid);
    w.mark(Hadadezer, Defeated);
    w.give(Toi, David, GiftsOfMetal);
    w.give(David, God, DedicatedSilverAndGold);
    w.appoint(David, Joab, ArmyCommander);
    w.mark(David, AdministeringJustice);
}

pub fn chapter_9(w: &mut World) {
    w.move_to(Mephibosheth, Jerusalem);
    w.give(David, Mephibosheth, SaulsEstate);
    w.link(Ziba, TendsEstateOf, Mephibosheth);
    w.link(Mephibosheth, EatsAtTableOf, David);
}

pub fn chapter_10(w: &mut World) {
    w.link(David, SendsCondolencesTo, Hanun);
    w.mark(DavidsEnvoys, Humiliated);
    w.move_to(DavidsEnvoys, Jericho);
    w.mark(Ammonites, InRetreat);
    w.link(ArameanKings, MakePeaceWith, Israel);
}

pub fn chapter_11(w: &mut World) {
    w.move_to(Joab, Rabbah);
    w.link(Bathsheba, WifeOf, Uriah);
    w.mark(Bathsheba, PregnantByDavid);
    w.move_to(Uriah, Jerusalem);
    w.die(Uriah);
    w.lament(Bathsheba, Uriah);
    w.link(Bathsheba, Marries, David);
    w.mark(God, DispleasedWithDavid);
}

pub fn chapter_12(w: &mut World) {
    w.teach(Nathan, ParableOfTheEweLamb);
    w.mark(David, ConfessesSin);
    w.die(InfantSonOfDavidAndBathsheba);
    w.link(Bathsheba, MotherOf, Solomon);
    w.link(Nathan, NamesChild, Jedidiah);
    w.move_to(David, Rabbah);
    w.mark(Rabbah, Captured);
}

pub fn chapter_13(w: &mut World) {
    w.mark(Tamar, AssaultedByAmnon);
    w.move_to(Tamar, HouseOfAbsalom);
    w.mark(Absalom, HatesAmnon);
    w.die(Amnon);
    w.move_to(Absalom, Geshur);
    w.count(Absalom, YearsInGeshur, 3);
}

pub fn chapter_14(w: &mut World) {
    w.link(WomanOfTekoa, Petitions, David);
    w.move_to(Absalom, Jerusalem);
    w.count(Absalom, YearsWithoutSeeingKing, 2);
    w.link(David, Receives, Absalom);
}

pub fn chapter_15(w: &mut World) {
    w.link(Absalom, WinsLoyaltyOf, Israel);
    w.move_to(Absalom, Hebron);
    w.mark(Absalom, ProclaimedKing);
    w.move_to(David, MountOfOlives);
    w.move_to(ArkOfCovenant, Jerusalem);
    w.pray(David, ConfoundAhithophelsCounsel);
    w.move_to(Hushai, Jerusalem);
}

pub fn chapter_16(w: &mut World) {
    w.give(Ziba, David, Provisions);
    w.give(Mephibosheth, Ziba, SaulsEstate);
    w.link(David, AwardsEstateTo, Ziba);
    w.link(Shimei, Curses, David);
    w.move_to(Absalom, Jerusalem);
    w.link(Hushai, ProfessingLoyaltyTo, Absalom);
    w.link(Absalom, Heeds, Ahithophel);
}

pub fn chapter_17(w: &mut World) {
    w.link(Absalom, AcceptsCounselOf, Hushai);
    w.link(Absalom, RejectsCounselOf, Ahithophel);
    w.move_to(David, AcrossJordan);
    w.die(Ahithophel);
    w.move_to(David, Mahanaim);
    w.give(Barzillai, David, Provisions);
}

pub fn chapter_18(w: &mut World) {
    w.command(David, SpareAbsalom);
    w.mark(AbsalomsArmy, Defeated);
    w.die(Absalom);
    w.link(CushiteMessenger, Informs, David);
    w.lament(David, Absalom);
}

pub fn chapter_19(w: &mut World) {
    w.link(Joab, Rebukes, David);
    w.move_to(David, CityGate);
    w.move_to(David, Gilgal);
    w.mark(Shimei, Pardoned);
    w.command(David, DivideEstateBetweenMephiboshethAndZiba);
    w.link(Mephibosheth, RelinquishesClaimTo, SaulsEstate);
    w.link(Israel, DisputesWith, Judah);
}

pub fn chapter_20(w: &mut World) {
    w.mark(ShebaSonOfBichri, InRebellion);
    w.die(Amasa);
    w.move_to(ShebaSonOfBichri, AbelBethMaacah);
    w.mark(AbelBethMaacah, Besieged);
    w.link(WiseWomanOfAbel, NegotiatesWith, Joab);
    w.die(ShebaSonOfBichri);
    w.unmark(AbelBethMaacah, Besieged);
}

pub fn chapter_21(w: &mut World) {
    w.count(Israel, YearsOfFamine, 3);
    w.pray(David, CauseOfFamine);
    w.link(God, AttributesBloodguiltTo, HouseOfSaul);
    w.mark(Mephibosheth, Spared);
    w.link(Rizpah, Guards, RemainsOfSaulsDescendants);
    w.move_to(BonesOfSaul, Zela);
    w.mark(Land, PrayerAnswered);
}

pub fn chapter_22(w: &mut World) {
    w.praise(David, God);
    w.link(David, TakesRefugeIn, God);
    w.link(God, Delivers, David);
    w.teach(David, GodIsRockAndShield);
}

pub fn chapter_23(w: &mut World) {
    w.teach(David, JustRulerFearsGod);
    w.link(God, CovenantsWith, David);
    w.give(ThreeMightyMen, David, WaterFromBethlehem);
    w.give(David, God, WaterFromBethlehem);
    w.count(DavidsMightyMen, ListedWarriors, 37);
}

pub fn chapter_24(w: &mut World) {
    w.command(David, CountThePeople);
    w.count(Israel, MenCountedByJoab, 800_000);
    w.count(Judah, MenCountedByJoab, 500_000);
    w.pray(David, ForgivenessForCensus);
    w.mark(Israel, AfflictedByPlague);
    w.give(David, Araunah, PurchaseSilver);
    w.create(David, AltarAtAraunahsThreshingFloor);
    w.unmark(Israel, AfflictedByPlague);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn david_rules_judah_at_hebron_before_becoming_king_of_israel() {
        let mut world = World::default();
        chapter_2(&mut world);
        assert_eq!(world.appointed_by(David, KingOfJudah), Some(Judah));
        assert_eq!(world.appointed_by(David, KingOfIsrael), None);
        assert!(world.located(David, Hebron));
        chapter_5(&mut world);
        assert_eq!(
            world.appointed_by(David, KingOfIsrael),
            Some(EldersOfIsrael)
        );
        assert!(world.located(David, Jerusalem));
    }
}
