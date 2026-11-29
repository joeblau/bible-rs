use scripture_core::prelude::*;

entities!(
    Accuses,
    Adversaries,
    Ahava,
    AltarOfGodInJerusalem,
    AncestralTowns,
    AppointJudgesAndTeachTheLaw,
    Artaxerxes,
    Assembly,
    CarryOutCovenant,
    Completed,
    ConfessionOfCommunalGuilt,
    Congregation,
    ConstructionFunds,
    Cyrus,
    CyrusDecree,
    Darius,
    DeclineHelpFrom,
    Dedicated,
    DedicationOffering,
    Discouraged,
    Encourages,
    Examined,
    ExcludedFromPriesthood,
    Ezra,
    EzrasCaravan,
    FamilyHeads,
    FindAtEcbatana,
    FormerTemple,
    FoundationLaid,
    FreewillOfferings,
    GathersAround,
    GenealogicalRegister,
    God,
    GoldAndSilverItems,
    Haggai,
    ImplicatedPriests,
    InMourning,
    InquiryRepresentatives,
    Jerusalem,
    JerusalemTemple,
    Jeshua,
    Leads,
    LetterOfAuthorization,
    Levites,
    MaleGoatsForIsrael,
    MarriagesUnderInquiry,
    Mithredath,
    Neighbors,
    ObservingFeastOfBooths,
    ObservingPassover,
    OfferHelpTo,
    Officials,
    OlderWitnesses,
    PeopleOfJudahAndBenjamin,
    PersianOfficials,
    PledgedSeparation,
    PriestlyCustodians,
    PriestsOfUnverifiedAncestry,
    ProposesCovenantTo,
    ProvincialTreasury,
    Questions,
    RebuildTempleInJerusalem,
    RebuildingOfferings,
    RecallsMercyFrom,
    RecordedIn,
    Recruits,
    Rehum,
    RepentantAssembly,
    ReportIntermarriageTo,
    RequestsArchiveSearchFrom,
    Resumed,
    ReturningExiles,
    SafeJourney,
    ScribeOfTheLaw,
    SecondTemple,
    Servants,
    Shecaniah,
    Sheshbazzar,
    SilverGoldAndVessels,
    Singers,
    StopRebuildingCity,
    SupportJerusalemTempleWork,
    SuspendedUntilDarius,
    Tattenai,
    TempleBuilders,
    TempleConstructionOverseers,
    TempleOfficials,
    TempleVessels,
    TempleWork,
    TremblingInRain,
    Zechariah,
    Zerubbabel
);

pub fn chapter_1(w: &mut World) {
    w.command(Cyrus, RebuildTempleInJerusalem);
    w.give(Neighbors, ReturningExiles, FreewillOfferings);
    w.give(Mithredath, Sheshbazzar, TempleVessels);
    w.count(TempleVessels, GoldAndSilverItems, 5_400);
    w.move_to(Sheshbazzar, Jerusalem);
}

pub fn chapter_2(w: &mut World) {
    w.link(Zerubbabel, Leads, ReturningExiles);
    w.count(ReturningExiles, Congregation, 42_360);
    w.count(ReturningExiles, Servants, 7_337);
    w.count(ReturningExiles, Singers, 200);
    if !w.related(
        PriestsOfUnverifiedAncestry,
        RecordedIn,
        GenealogicalRegister,
    ) {
        w.mark(PriestsOfUnverifiedAncestry, ExcludedFromPriesthood);
    }
    w.give(FamilyHeads, JerusalemTemple, RebuildingOfferings);
    w.move_to(ReturningExiles, AncestralTowns);
}

pub fn chapter_3(w: &mut World) {
    w.move_to(ReturningExiles, Jerusalem);
    w.create(Jeshua, AltarOfGodInJerusalem);
    w.mark(ReturningExiles, ObservingFeastOfBooths);
    w.appoint(Zerubbabel, Levites, TempleConstructionOverseers);
    w.mark(SecondTemple, FoundationLaid);
    w.praise(ReturningExiles, God);
    w.lament(OlderWitnesses, FormerTemple);
}

pub fn chapter_4(w: &mut World) {
    w.link(Adversaries, OfferHelpTo, Zerubbabel);
    w.link(ReturningExiles, DeclineHelpFrom, Adversaries);
    w.mark(TempleBuilders, Discouraged);
    w.link(Rehum, Accuses, Jerusalem);
    w.command(Artaxerxes, StopRebuildingCity);
    w.mark(TempleWork, SuspendedUntilDarius);
}

pub fn chapter_5(w: &mut World) {
    w.link(Haggai, Encourages, TempleBuilders);
    w.link(Zechariah, Encourages, TempleBuilders);
    w.unmark(TempleWork, SuspendedUntilDarius);
    w.mark(TempleWork, Resumed);
    w.link(Tattenai, Questions, TempleBuilders);
    w.link(Tattenai, RequestsArchiveSearchFrom, Darius);
}

pub fn chapter_6(w: &mut World) {
    w.link(PersianOfficials, FindAtEcbatana, CyrusDecree);
    w.command(Darius, SupportJerusalemTempleWork);
    w.give(ProvincialTreasury, TempleBuilders, ConstructionFunds);
    w.mark(SecondTemple, Completed);
    w.mark(SecondTemple, Dedicated);
    w.count(DedicationOffering, MaleGoatsForIsrael, 12);
    w.mark(ReturningExiles, ObservingPassover);
}

pub fn chapter_7(w: &mut World) {
    w.mark(Ezra, ScribeOfTheLaw);
    w.give(Artaxerxes, Ezra, LetterOfAuthorization);
    w.move_to(Ezra, Jerusalem);
    w.command(Artaxerxes, AppointJudgesAndTeachTheLaw);
    w.praise(Ezra, God);
}

pub fn chapter_8(w: &mut World) {
    w.move_to(EzrasCaravan, Ahava);
    w.link(Ezra, Recruits, Levites);
    w.pray(Ezra, SafeJourney);
    w.give(Ezra, PriestlyCustodians, SilverGoldAndVessels);
    w.move_to(EzrasCaravan, Jerusalem);
    w.give(PriestlyCustodians, TempleOfficials, SilverGoldAndVessels);
}

pub fn chapter_9(w: &mut World) {
    w.link(Officials, ReportIntermarriageTo, Ezra);
    w.mark(Ezra, InMourning);
    w.link(RepentantAssembly, GathersAround, Ezra);
    w.pray(Ezra, ConfessionOfCommunalGuilt);
    w.link(Ezra, RecallsMercyFrom, God);
}

pub fn chapter_10(w: &mut World) {
    w.link(Shecaniah, ProposesCovenantTo, Ezra);
    w.promise(Assembly, CarryOutCovenant);
    w.move_to(PeopleOfJudahAndBenjamin, Jerusalem);
    w.mark(Assembly, TremblingInRain);
    w.appoint(Assembly, FamilyHeads, InquiryRepresentatives);
    w.mark(MarriagesUnderInquiry, Examined);
    w.mark(ImplicatedPriests, PledgedSeparation);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suspended_temple_work_resumes_and_reaches_completion() {
        let mut world = World::default();
        chapter_4(&mut world);
        assert!(world.has(TempleWork, SuspendedUntilDarius));
        chapter_5(&mut world);
        assert!(!world.has(TempleWork, SuspendedUntilDarius));
        assert!(world.has(TempleWork, Resumed));
        chapter_6(&mut world);
        assert!(world.possesses(TempleBuilders, ConstructionFunds));
        assert!(world.has(SecondTemple, Completed));
    }
}
