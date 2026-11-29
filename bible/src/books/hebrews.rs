use scripture_core::prelude::*;

entities!(
    Abel,
    Abraham,
    AdvanceTowardMaturity,
    Anchors,
    ApproachTheThroneOfGrace,
    Ark,
    AttendToTheMessage,
    AvoidHardeningYourHearts,
    BelieversApproachMountZion,
    BelieversReceiveAnUnshakableKingdom,
    BetterSacrifice,
    Blesses,
    BlessingForAbraham,
    BuildsByFaith,
    ChoosesAfflictionWith,
    ChristEnteredTheSanctuaryOnce,
    ChristIsSonOverGodsHouse,
    ChristMediatesTheNewCovenant,
    ChristWillAppearAgainForSalvation,
    ContinueMeetingTogether,
    Creation,
    DisciplineCanYieldRighteousness,
    DrawNearInFaith,
    EarthlySanctuaryReflectsTheHeavenlyPattern,
    EncourageOneAnotherDaily,
    EndureWithConfidence,
    EnthronedAtRightHandOf,
    EquippingOfTheCommunity,
    FaithGivesAssuranceOfThingsHopedFor,
    God,
    GodHasSpokenThroughTheSon,
    HeavenlySanctuary,
    HebrewsWriter,
    HighPriestEntersInnerTentYearly,
    HighPriestsRepresentThePeople,
    HonorMarriage,
    Hope,
    Israel,
    Jesus,
    JesusFreesThoseEnslavedByFearOfDeath,
    JesusHasEnteredBehindTheCurtain,
    JesusHelpsThoseUnderTrial,
    JesusHoldsAnEnduringPriesthood,
    JesusIntercedesForThoseWhoApproachGod,
    JesusLearnedObedienceThroughSuffering,
    LookToJesus,
    MatureBelieversDiscernGoodAndEvil,
    Melchizedek,
    MinistersIn,
    Moses,
    MosesServedInGodsHouse,
    NewCovenantOffersForgiveness,
    NewCovenantWritesGodsLawOnHearts,
    Noah,
    OffersByFaith,
    OneOfferingSanctifies,
    PriestInOrderOf,
    PromisedLand,
    Released,
    RememberPrisoners,
    RepeatedSacrificesCannotRemoveSins,
    RunWithEndurance,
    SabbathRestRemains,
    SetsOutByFaith,
    ShareWhatYouHave,
    SharedHumanFleshAndBlood,
    ShowHospitalityToStrangers,
    SonSurpassesAngels,
    Soul,
    StriveToEnterGodsRest,
    Timothy,
    TitheOfSpoils,
    Upholds,
    WarningAboutFallingAway,
    WitnessesAwaitTheFulfillmentTogether,
    WordDiscernsThoughtsAndIntentions,
);

pub fn chapter_1(w: &mut World) {
    w.teach(HebrewsWriter, GodHasSpokenThroughTheSon);
    w.link(Jesus, Upholds, Creation);
    w.link(Jesus, EnthronedAtRightHandOf, God);
    w.teach(HebrewsWriter, SonSurpassesAngels);
}

pub fn chapter_2(w: &mut World) {
    w.command(HebrewsWriter, AttendToTheMessage);
    w.mark(Jesus, SharedHumanFleshAndBlood);
    w.teach(HebrewsWriter, JesusFreesThoseEnslavedByFearOfDeath);
    w.teach(HebrewsWriter, JesusHelpsThoseUnderTrial);
}

pub fn chapter_3(w: &mut World) {
    w.teach(HebrewsWriter, MosesServedInGodsHouse);
    w.teach(HebrewsWriter, ChristIsSonOverGodsHouse);
    w.command(HebrewsWriter, AvoidHardeningYourHearts);
    w.command(HebrewsWriter, EncourageOneAnotherDaily);
}

pub fn chapter_4(w: &mut World) {
    w.teach(HebrewsWriter, SabbathRestRemains);
    w.command(HebrewsWriter, StriveToEnterGodsRest);
    w.teach(HebrewsWriter, WordDiscernsThoughtsAndIntentions);
    w.command(HebrewsWriter, ApproachTheThroneOfGrace);
}

pub fn chapter_5(w: &mut World) {
    w.teach(HebrewsWriter, HighPriestsRepresentThePeople);
    w.link(Jesus, PriestInOrderOf, Melchizedek);
    w.teach(HebrewsWriter, JesusLearnedObedienceThroughSuffering);
    w.teach(HebrewsWriter, MatureBelieversDiscernGoodAndEvil);
}

pub fn chapter_6(w: &mut World) {
    w.command(HebrewsWriter, AdvanceTowardMaturity);
    w.teach(HebrewsWriter, WarningAboutFallingAway);
    w.promise(God, BlessingForAbraham);
    w.link(Hope, Anchors, Soul);
    w.teach(HebrewsWriter, JesusHasEnteredBehindTheCurtain);
}

pub fn chapter_7(w: &mut World) {
    w.link(Melchizedek, Blesses, Abraham);
    w.give(Abraham, Melchizedek, TitheOfSpoils);
    w.teach(HebrewsWriter, JesusHoldsAnEnduringPriesthood);
    w.teach(HebrewsWriter, JesusIntercedesForThoseWhoApproachGod);
}

pub fn chapter_8(w: &mut World) {
    w.link(Jesus, MinistersIn, HeavenlySanctuary);
    w.teach(HebrewsWriter, EarthlySanctuaryReflectsTheHeavenlyPattern);
    w.teach(HebrewsWriter, NewCovenantWritesGodsLawOnHearts);
    w.teach(HebrewsWriter, NewCovenantOffersForgiveness);
}

pub fn chapter_9(w: &mut World) {
    w.teach(HebrewsWriter, HighPriestEntersInnerTentYearly);
    w.teach(HebrewsWriter, ChristEnteredTheSanctuaryOnce);
    w.teach(HebrewsWriter, ChristMediatesTheNewCovenant);
    w.teach(HebrewsWriter, ChristWillAppearAgainForSalvation);
}

pub fn chapter_10(w: &mut World) {
    w.teach(HebrewsWriter, RepeatedSacrificesCannotRemoveSins);
    w.teach(HebrewsWriter, OneOfferingSanctifies);
    w.command(HebrewsWriter, DrawNearInFaith);
    w.command(HebrewsWriter, ContinueMeetingTogether);
    w.command(HebrewsWriter, EndureWithConfidence);
}

pub fn chapter_11(w: &mut World) {
    w.teach(HebrewsWriter, FaithGivesAssuranceOfThingsHopedFor);
    w.link(Abel, OffersByFaith, BetterSacrifice);
    w.link(Noah, BuildsByFaith, Ark);
    w.link(Abraham, SetsOutByFaith, PromisedLand);
    w.link(Moses, ChoosesAfflictionWith, Israel);
    w.teach(HebrewsWriter, WitnessesAwaitTheFulfillmentTogether);
}

pub fn chapter_12(w: &mut World) {
    w.command(HebrewsWriter, RunWithEndurance);
    w.command(HebrewsWriter, LookToJesus);
    w.teach(HebrewsWriter, DisciplineCanYieldRighteousness);
    w.teach(HebrewsWriter, BelieversApproachMountZion);
    w.teach(HebrewsWriter, BelieversReceiveAnUnshakableKingdom);
}

pub fn chapter_13(w: &mut World) {
    w.command(HebrewsWriter, ShowHospitalityToStrangers);
    w.command(HebrewsWriter, RememberPrisoners);
    w.command(HebrewsWriter, HonorMarriage);
    w.command(HebrewsWriter, ShareWhatYouHave);
    w.pray(HebrewsWriter, EquippingOfTheCommunity);
    w.mark(Timothy, Released);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn melchizedek_blesses_abraham_and_receives_the_tithe() {
        let mut world = World::default();
        chapter_7(&mut world);
        assert!(world.related(Melchizedek, Blesses, Abraham));
        assert!(world.possesses(Melchizedek, TitheOfSpoils));
    }
}
