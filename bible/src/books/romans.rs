use scripture_core::prelude::*;

entities!(
    Abraham,
    Achaia,
    Adam,
    Addresses,
    Adoption,
    Aquila,
    AvoidCausingAnotherToStumble,
    AvoidThoseCausingDivisions,
    Awaits,
    Baptism,
    BaptismIntoChristsDeath,
    BearWithTheWeak,
    BearsWitnessTo,
    Believers,
    Believes,
    BlessPersecutors,
    BoastingExcluded,
    Brings,
    BurialWithJesus,
    CenchreaeChurch,
    Character,
    CharacterizedBy,
    ChildOf,
    Circumcision,
    CircumcisionOfTheHeart,
    ComesFrom,
    ComesThrough,
    Commandment,
    Commends,
    Confesses,
    ConflictWithSin,
    ContributesTo,
    CountedRighteous,
    Covenants,
    Coveting,
    Creation,
    CultivatedOliveTree,
    Death,
    DeathThroughSin,
    DescendsFrom,
    DoNotBoastOverBranches,
    ElijahsRemnant,
    EntrustedWith,
    EternalLife,
    ExchangeOfCreatorForIdols,
    Faith,
    Figures,
    Fulfills,
    GentileBelievers,
    GentileConscience,
    Gentiles,
    GentilesJoiningIsraelsPraise,
    Gives,
    God,
    GodsGift,
    GodsKingdom,
    GodsOracles,
    GodsPower,
    GoodNewsForAllWhoCall,
    GospelForJewAndGreek,
    GraftedInto,
    Hearing,
    Heart,
    Holy,
    HolySpirit,
    Hope,
    Humanity,
    ImpartialJudgment,
    InseparableLoveOfGod,
    IntercedesFor,
    Isaac,
    Israel,
    JerusalemPoor,
    Jesus,
    JesusAsLord,
    JustificationByFaith,
    JustificationOfBelievers,
    Law,
    Liberation,
    LibertyConcerningFoodAndDays,
    LifeThroughGrace,
    Macedonia,
    MadeKnownBy,
    ManyNationsFromAbraham,
    MembersOf,
    MercyAndElection,
    MercyForIsrael,
    Mouth,
    NeighborLove,
    NoCondemnationInChrist,
    OfferBodiesToGod,
    OfferYourselfToGod,
    OneBody,
    OvercomeEvilWithGood,
    Paul,
    PayTaxes,
    PeaceWithGod,
    People,
    Perseverance,
    Phoebe,
    PlansVisitTo,
    PracticeHospitality,
    PracticeWhatYouTeach,
    PrayersForSafeReceptionInJudea,
    Prisca,
    Produces,
    Promise,
    PutOnJesusChrist,
    Received,
    Redemption,
    ReleaseFromLawThroughChristsDeath,
    RenewYourMind,
    Requests,
    RespectGoverningAuthorities,
    ResurrectionOfJesus,
    Reveals,
    RighteousnessByFaith,
    RighteousnessPeaceAndJoy,
    RomanBelievers,
    SalvationOfIsrael,
    Serves,
    SignOf,
    Sin,
    Spain,
    Suffering,
    Tertius,
    TribeOfBenjamin,
    TrustedGod,
    UnbeliefInIsrael,
    UnderSin,
    VisitToRome,
    WelcomeWeakBelievers,
    WorksWith,
    WritesFor,
    Yields
);

pub fn chapter_1(w: &mut World) {
    w.link(Paul, Addresses, RomanBelievers);
    w.pray(Paul, VisitToRome);
    w.teach(Paul, GospelForJewAndGreek);
    w.link(Creation, Reveals, GodsPower);
    w.teach(Paul, ExchangeOfCreatorForIdols);
}

pub fn chapter_2(w: &mut World) {
    w.teach(Paul, ImpartialJudgment);
    w.link(GentileConscience, BearsWitnessTo, Law);
    w.teach(Paul, CircumcisionOfTheHeart);
    w.command(Paul, PracticeWhatYouTeach);
}

pub fn chapter_3(w: &mut World) {
    w.link(Israel, EntrustedWith, GodsOracles);
    w.mark(Humanity, UnderSin);
    w.teach(Paul, JustificationByFaith);
    w.link(Redemption, ComesThrough, Jesus);
    w.teach(Paul, BoastingExcluded);
}

pub fn chapter_4(w: &mut World) {
    w.mark(Abraham, TrustedGod);
    if w.has(Abraham, TrustedGod) {
        w.mark(Abraham, CountedRighteous);
    }
    w.link(Circumcision, SignOf, RighteousnessByFaith);
    w.promise(God, ManyNationsFromAbraham);
    w.teach(Paul, JustificationOfBelievers);
}

pub fn chapter_5(w: &mut World) {
    w.link(JustificationByFaith, Brings, PeaceWithGod);
    w.link(Suffering, Produces, Perseverance);
    w.link(Perseverance, Produces, Character);
    w.link(Character, Produces, Hope);
    w.link(Adam, Brings, DeathThroughSin);
    w.link(Jesus, Brings, LifeThroughGrace);
}

pub fn chapter_6(w: &mut World) {
    w.teach(Paul, BaptismIntoChristsDeath);
    w.link(Baptism, Figures, BurialWithJesus);
    w.command(Paul, OfferYourselfToGod);
    w.link(Sin, Yields, Death);
    w.link(GodsGift, Gives, EternalLife);
}

pub fn chapter_7(w: &mut World) {
    w.teach(Paul, ReleaseFromLawThroughChristsDeath);
    w.link(Coveting, MadeKnownBy, Commandment);
    w.mark(Law, Holy);
    w.lament(Paul, ConflictWithSin);
    w.praise(Paul, God);
}

pub fn chapter_8(w: &mut World) {
    w.teach(Paul, NoCondemnationInChrist);
    w.link(HolySpirit, BearsWitnessTo, Adoption);
    w.link(Creation, Awaits, Liberation);
    w.link(HolySpirit, IntercedesFor, Believers);
    w.link(Jesus, IntercedesFor, Believers);
    w.teach(Paul, InseparableLoveOfGod);
}

pub fn chapter_9(w: &mut World) {
    w.lament(Paul, UnbeliefInIsrael);
    w.link(Israel, Received, Covenants);
    w.link(Isaac, ChildOf, Promise);
    w.teach(Paul, MercyAndElection);
    w.link(Gentiles, Received, RighteousnessByFaith);
}

pub fn chapter_10(w: &mut World) {
    w.pray(Paul, SalvationOfIsrael);
    w.link(Heart, Believes, ResurrectionOfJesus);
    w.link(Mouth, Confesses, JesusAsLord);
    w.link(Faith, ComesFrom, Hearing);
    w.teach(Paul, GoodNewsForAllWhoCall);
}

pub fn chapter_11(w: &mut World) {
    w.link(Paul, DescendsFrom, TribeOfBenjamin);
    w.count(ElijahsRemnant, People, 7000);
    w.link(GentileBelievers, GraftedInto, CultivatedOliveTree);
    w.command(Paul, DoNotBoastOverBranches);
    w.teach(Paul, MercyForIsrael);
    w.praise(Paul, God);
}

pub fn chapter_12(w: &mut World) {
    w.command(Paul, OfferBodiesToGod);
    w.command(Paul, RenewYourMind);
    w.link(Believers, MembersOf, OneBody);
    w.command(Paul, PracticeHospitality);
    w.command(Paul, BlessPersecutors);
    w.command(Paul, OvercomeEvilWithGood);
}

pub fn chapter_13(w: &mut World) {
    w.command(Paul, RespectGoverningAuthorities);
    w.command(Paul, PayTaxes);
    w.link(NeighborLove, Fulfills, Law);
    w.command(Paul, PutOnJesusChrist);
}

pub fn chapter_14(w: &mut World) {
    w.command(Paul, WelcomeWeakBelievers);
    w.teach(Paul, LibertyConcerningFoodAndDays);
    w.command(Paul, AvoidCausingAnotherToStumble);
    w.link(GodsKingdom, CharacterizedBy, RighteousnessPeaceAndJoy);
}

pub fn chapter_15(w: &mut World) {
    w.command(Paul, BearWithTheWeak);
    w.teach(Paul, GentilesJoiningIsraelsPraise);
    w.link(Paul, PlansVisitTo, Spain);
    w.link(Macedonia, ContributesTo, JerusalemPoor);
    w.link(Achaia, ContributesTo, JerusalemPoor);
    w.link(Paul, Requests, PrayersForSafeReceptionInJudea);
}

pub fn chapter_16(w: &mut World) {
    w.link(Paul, Commends, Phoebe);
    w.link(Phoebe, Serves, CenchreaeChurch);
    w.link(Prisca, WorksWith, Paul);
    w.link(Aquila, WorksWith, Paul);
    w.link(Tertius, WritesFor, Paul);
    w.command(Paul, AvoidThoseCausingDivisions);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suffering_leads_through_perseverance_and_character_to_hope() {
        let mut world = World::default();
        chapter_5(&mut world);

        assert!(world.related(Suffering, Produces, Perseverance));
        assert!(world.related(Perseverance, Produces, Character));
        assert!(world.related(Character, Produces, Hope));
    }
}
