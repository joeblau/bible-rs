use scripture_core::prelude::*;

entities!(
    Satan,
    ChallengedMotivesOf,
    SpareJobHimself,
    Job,
    Uz,
    Upright,
    Sons,
    Daughters,
    Sheep,
    Camels,
    YokeOfOxen,
    Donkeys,
    JobsHerds,
    Lost,
    JobsFirstChildren,
    LossOfChildren,
    God,
    SpareJobsLife,
    CoveredWithSores,
    Eliphaz,
    JobsSide,
    Bildad,
    Zophar,
    JobsFriends,
    DaysSittingInSilence,
    DayOfHisBirth,
    LostRest,
    LongedFor,
    QuietOfTheGrave,
    Answered,
    MisfortuneFollowsWrongdoing,
    SpiritInTheNight,
    MortalsCannotSurpassGodInPurity,
    SeekHelpFromGod,
    AcceptDivineCorrection,
    RestorationThroughDiscipline,
    GriefHeavierThanSand,
    EndMySuffering,
    ComparedFriendsTo,
    FailingStreams,
    ShowMeMyError,
    SleeplessNights,
    LifeIsLikeAWeaversShuttle,
    GiveMeRespite,
    PardonMyWrong,
    GodDoesNotPervertJustice,
    LearnFromFormerGenerations,
    ComparedGodlessHopeTo,
    SpidersWeb,
    GodsPowerOverCreation,
    NoArbiterBetweenManAndGod,
    HearingBeforeGod,
    ExplainMyCondemnation,
    Recalled,
    BeingFashionedByGod,
    BriefReliefBeforeDeath,
    WisdomBeyondHumanSearching,
    TurnFromWrongdoing,
    SafetyAfterRepentance,
    Friends,
    AnimalsWitnessToGodsHand,
    GodHumblesRulersAndCounselors,
    Rejected,
    FriendsDefenseOfGod,
    PreparedToPresentHisCase,
    WithdrawYourHand,
    IdentifyMyOffenses,
    HumanLifeBriefAsFlower,
    Contrasted,
    HumanMortalityWithSproutingTree,
    RememberMeBeyondTheGrave,
    AccusedOfEmptySpeech,
    WickedLiveInDread,
    CalledFriends,
    MiserableComforters,
    AssaultsAndMockery,
    AppealedTo,
    WitnessInHeaven,
    NearnessOfGrave,
    StandSuretyForMe,
    VanishingHope,
    LightOfWickedGoesOut,
    WickedLeaveNoPosterity,
    AlienationFromFamily,
    ShowMePity,
    Affirmed,
    LivingRedeemer,
    HopedToSee,
    TriumphOfWickedIsBrief,
    ExploitedWealthWillBeLost,
    ListenBeforeAnswering,
    Challenged,
    ZopharsClaimOfBriefProsperity,
    WickedMayLiveToOldAge,
    ProsperousAndBitterBothDie,
    Accused,
    Alleged,
    NeglectOfWidowsAndHungry,
    ReconciliationThroughReturnToGod,
    CannotFindGod,
    Desired,
    ComparedTrialTo,
    RefiningGold,
    JusticeDelayedForOppressed,
    Described,
    DisplacementOfPoor,
    WickedActingInDarkness,
    GodsDominionBringsAwe,
    NoMortalPureBeforeGod,
    Questioned,
    HelpGivenByBildad,
    GodSuspendsEarth,
    KnownDeedsOnlyFringeOfGodsWays,
    MaintainIntegrity,
    WickedCannotKeepTheirGain,
    Refused,
    FriendsVerdict,
    WisdomPoem,
    ComparedSearchFor,
    WisdomAndMining,
    WealthCannotPurchaseWisdom,
    GodKnowsWayToWisdom,
    WisdomInReverenceAndAvoidingEvil,
    RespectedSeatAtCityGate,
    AidToWidowsAndOrphans,
    FormerFellowshipWithGod,
    MockeryByYoungerMen,
    UnansweredCry,
    ComparedMusicTo,
    Mourning,
    Pledged,
    IntegrityOfGaze,
    Denied,
    WithholdingHelpFromPoor,
    TrustInGold,
    Sought,
    SignedIndictment,
    DefenseConcluded,
    Silent,
    Elihu,
    AngryAtJobAndFriends,
    DeferredTo,
    Elders,
    WisdomIsMoreThanAge,
    HearMyWords,
    DreamsCanWarnAgainstPride,
    SufferingCanTurnSomeoneFromDestruction,
    IntercedingMediator,
    GodCannotDoWrong,
    GodShowsNoPreferenceForPrinces,
    AccusedOfRebellion,
    HumanActionsAffectNeighbors,
    HumanActionsDoNotIncreaseGodsPower,
    GodRejectsEmptyCries,
    AfflictionMayOpenEars,
    AttendToCorrection,
    IllustratedGodsGreatnessWith,
    RainClouds,
    ThunderAndSnow,
    ConsiderGodsWonders,
    HumansCannotDirectClouds,
    SpokeFrom,
    Whirlwind,
    QuestionedJobAbout,
    EarthsFoundations,
    BoundariesOfSea,
    FeedingRavens,
    BirthOfMountainGoats,
    FreedomOfWildDonkey,
    StrengthOfHorse,
    FlightOfHawk,
    SilentBeforeGod,
    ChallengedJobOn,
    AdministeringJustice,
    StrengthOfBehemoth,
    TamingLeviathan,
    PowerOfLeviathan,
    SovereigntyOverAllCreation,
    Repentant,
    OfferSacrificesForFriends,
    BullsOffered,
    RamsOffered,
    MercyForFriends,
    FortunesRestored,
    Jemimah,
    Inheritance,
    Keziah,
    KerenHappuch,
    SubsequentYears
);

const ORIGINAL_HERDS: [(Entity, i64); 4] = [
    (Sheep, 7_000),
    (Camels, 3_000),
    (YokeOfOxen, 500),
    (Donkeys, 500),
];

pub fn chapter_1(w: &mut World) {
    w.move_to(Job, Uz);
    w.mark(Job, Upright);
    w.count(Job, Sons, 7);
    w.count(Job, Daughters, 3);
    for (kind, size) in ORIGINAL_HERDS {
        w.count(Job, kind, size);
    }
    w.link(Satan, ChallengedMotivesOf, Job);
    w.command(God, SpareJobHimself);
    for (kind, _) in ORIGINAL_HERDS {
        w.count(Job, kind, 0);
    }
    w.mark(JobsHerds, Lost);
    w.die(JobsFirstChildren);
    w.count(Job, Sons, 0);
    w.count(Job, Daughters, 0);
    w.lament(Job, LossOfChildren);
    w.praise(Job, God);
}

pub fn chapter_2(w: &mut World) {
    w.command(God, SpareJobsLife);
    w.mark(Job, CoveredWithSores);
    w.move_to(Eliphaz, JobsSide);
    w.move_to(Bildad, JobsSide);
    w.move_to(Zophar, JobsSide);
    w.count(JobsFriends, DaysSittingInSilence, 7);
}

pub fn chapter_3(w: &mut World) {
    w.lament(Job, DayOfHisBirth);
    w.lament(Job, LostRest);
    w.link(Job, LongedFor, QuietOfTheGrave);
}

pub fn chapter_4(w: &mut World) {
    w.link(Eliphaz, Answered, Job);
    w.teach(Eliphaz, MisfortuneFollowsWrongdoing);
    w.vision(Eliphaz, SpiritInTheNight);
    w.teach(Eliphaz, MortalsCannotSurpassGodInPurity);
}

pub fn chapter_5(w: &mut World) {
    w.teach(Eliphaz, SeekHelpFromGod);
    w.teach(Eliphaz, AcceptDivineCorrection);
    w.promise(Eliphaz, RestorationThroughDiscipline);
}

pub fn chapter_6(w: &mut World) {
    w.lament(Job, GriefHeavierThanSand);
    w.pray(Job, EndMySuffering);
    w.link(Job, ComparedFriendsTo, FailingStreams);
    w.command(Job, ShowMeMyError);
}

pub fn chapter_7(w: &mut World) {
    w.lament(Job, SleeplessNights);
    w.teach(Job, LifeIsLikeAWeaversShuttle);
    w.pray(Job, GiveMeRespite);
    w.pray(Job, PardonMyWrong);
}

pub fn chapter_8(w: &mut World) {
    w.link(Bildad, Answered, Job);
    w.teach(Bildad, GodDoesNotPervertJustice);
    w.teach(Bildad, LearnFromFormerGenerations);
    w.link(Bildad, ComparedGodlessHopeTo, SpidersWeb);
}

pub fn chapter_9(w: &mut World) {
    w.teach(Job, GodsPowerOverCreation);
    w.lament(Job, NoArbiterBetweenManAndGod);
    w.link(Job, LongedFor, HearingBeforeGod);
}

pub fn chapter_10(w: &mut World) {
    w.pray(Job, ExplainMyCondemnation);
    w.link(Job, Recalled, BeingFashionedByGod);
    w.pray(Job, BriefReliefBeforeDeath);
}

pub fn chapter_11(w: &mut World) {
    w.link(Zophar, Answered, Job);
    w.teach(Zophar, WisdomBeyondHumanSearching);
    w.teach(Zophar, TurnFromWrongdoing);
    w.promise(Zophar, SafetyAfterRepentance);
}

pub fn chapter_12(w: &mut World) {
    w.link(Job, Answered, Friends);
    w.teach(Job, AnimalsWitnessToGodsHand);
    w.teach(Job, GodHumblesRulersAndCounselors);
}

pub fn chapter_13(w: &mut World) {
    w.link(Job, Rejected, FriendsDefenseOfGod);
    w.mark(Job, PreparedToPresentHisCase);
    w.pray(Job, WithdrawYourHand);
    w.pray(Job, IdentifyMyOffenses);
}

pub fn chapter_14(w: &mut World) {
    w.teach(Job, HumanLifeBriefAsFlower);
    w.link(Job, Contrasted, HumanMortalityWithSproutingTree);
    w.pray(Job, RememberMeBeyondTheGrave);
}

pub fn chapter_15(w: &mut World) {
    w.link(Eliphaz, Answered, Job);
    w.link(Eliphaz, AccusedOfEmptySpeech, Job);
    w.teach(Eliphaz, WickedLiveInDread);
}

pub fn chapter_16(w: &mut World) {
    w.link(Job, CalledFriends, MiserableComforters);
    w.lament(Job, AssaultsAndMockery);
    w.link(Job, AppealedTo, WitnessInHeaven);
}

pub fn chapter_17(w: &mut World) {
    w.lament(Job, NearnessOfGrave);
    w.pray(Job, StandSuretyForMe);
    w.lament(Job, VanishingHope);
}

pub fn chapter_18(w: &mut World) {
    w.link(Bildad, Answered, Job);
    w.teach(Bildad, LightOfWickedGoesOut);
    w.teach(Bildad, WickedLeaveNoPosterity);
}

pub fn chapter_19(w: &mut World) {
    w.lament(Job, AlienationFromFamily);
    w.command(Job, ShowMePity);
    w.link(Job, Affirmed, LivingRedeemer);
    w.link(Job, HopedToSee, God);
}

pub fn chapter_20(w: &mut World) {
    w.link(Zophar, Answered, Job);
    w.teach(Zophar, TriumphOfWickedIsBrief);
    w.teach(Zophar, ExploitedWealthWillBeLost);
}

pub fn chapter_21(w: &mut World) {
    w.command(Job, ListenBeforeAnswering);
    w.link(Job, Challenged, ZopharsClaimOfBriefProsperity);
    w.teach(Job, WickedMayLiveToOldAge);
    w.teach(Job, ProsperousAndBitterBothDie);
}

pub fn chapter_22(w: &mut World) {
    w.link(Eliphaz, Accused, Job);
    w.link(Eliphaz, Alleged, NeglectOfWidowsAndHungry);
    w.teach(Eliphaz, ReconciliationThroughReturnToGod);
}

pub fn chapter_23(w: &mut World) {
    w.lament(Job, CannotFindGod);
    w.link(Job, Desired, HearingBeforeGod);
    w.link(Job, ComparedTrialTo, RefiningGold);
}

pub fn chapter_24(w: &mut World) {
    w.lament(Job, JusticeDelayedForOppressed);
    w.link(Job, Described, DisplacementOfPoor);
    w.link(Job, Described, WickedActingInDarkness);
}

pub fn chapter_25(w: &mut World) {
    w.link(Bildad, Answered, Job);
    w.teach(Bildad, GodsDominionBringsAwe);
    w.teach(Bildad, NoMortalPureBeforeGod);
}

pub fn chapter_26(w: &mut World) {
    w.link(Job, Questioned, HelpGivenByBildad);
    w.teach(Job, GodSuspendsEarth);
    w.teach(Job, KnownDeedsOnlyFringeOfGodsWays);
}

pub fn chapter_27(w: &mut World) {
    w.promise(Job, MaintainIntegrity);
    w.teach(Job, WickedCannotKeepTheirGain);
    w.link(Job, Refused, FriendsVerdict);
}

pub fn chapter_28(w: &mut World) {
    w.link(WisdomPoem, ComparedSearchFor, WisdomAndMining);
    w.teach(WisdomPoem, WealthCannotPurchaseWisdom);
    w.teach(WisdomPoem, GodKnowsWayToWisdom);
    w.teach(WisdomPoem, WisdomInReverenceAndAvoidingEvil);
}

pub fn chapter_29(w: &mut World) {
    w.link(Job, Recalled, RespectedSeatAtCityGate);
    w.link(Job, Recalled, AidToWidowsAndOrphans);
    w.lament(Job, FormerFellowshipWithGod);
}

pub fn chapter_30(w: &mut World) {
    w.lament(Job, MockeryByYoungerMen);
    w.lament(Job, UnansweredCry);
    w.link(Job, ComparedMusicTo, Mourning);
}

pub fn chapter_31(w: &mut World) {
    w.link(Job, Pledged, IntegrityOfGaze);
    w.link(Job, Denied, WithholdingHelpFromPoor);
    w.link(Job, Denied, TrustInGold);
    w.link(Job, Sought, SignedIndictment);
    w.mark(Job, DefenseConcluded);
}

pub fn chapter_32(w: &mut World) {
    w.mark(JobsFriends, Silent);
    w.mark(Elihu, AngryAtJobAndFriends);
    w.link(Elihu, DeferredTo, Elders);
    w.teach(Elihu, WisdomIsMoreThanAge);
}

pub fn chapter_33(w: &mut World) {
    w.command(Elihu, HearMyWords);
    w.teach(Elihu, DreamsCanWarnAgainstPride);
    w.teach(Elihu, SufferingCanTurnSomeoneFromDestruction);
    w.link(Elihu, Described, IntercedingMediator);
}

pub fn chapter_34(w: &mut World) {
    w.teach(Elihu, GodCannotDoWrong);
    w.teach(Elihu, GodShowsNoPreferenceForPrinces);
    w.link(Elihu, AccusedOfRebellion, Job);
}

pub fn chapter_35(w: &mut World) {
    w.teach(Elihu, HumanActionsAffectNeighbors);
    w.teach(Elihu, HumanActionsDoNotIncreaseGodsPower);
    w.teach(Elihu, GodRejectsEmptyCries);
}

pub fn chapter_36(w: &mut World) {
    w.teach(Elihu, AfflictionMayOpenEars);
    w.teach(Elihu, AttendToCorrection);
    w.praise(Elihu, God);
    w.link(Elihu, IllustratedGodsGreatnessWith, RainClouds);
}

pub fn chapter_37(w: &mut World) {
    w.link(Elihu, Described, ThunderAndSnow);
    w.command(Elihu, ConsiderGodsWonders);
    w.teach(Elihu, HumansCannotDirectClouds);
}

pub fn chapter_38(w: &mut World) {
    w.link(God, Answered, Job);
    w.link(God, SpokeFrom, Whirlwind);
    w.link(God, QuestionedJobAbout, EarthsFoundations);
    w.link(God, QuestionedJobAbout, BoundariesOfSea);
    w.link(God, QuestionedJobAbout, FeedingRavens);
}

pub fn chapter_39(w: &mut World) {
    w.link(God, QuestionedJobAbout, BirthOfMountainGoats);
    w.link(God, QuestionedJobAbout, FreedomOfWildDonkey);
    w.link(God, QuestionedJobAbout, StrengthOfHorse);
    w.link(God, QuestionedJobAbout, FlightOfHawk);
}

pub fn chapter_40(w: &mut World) {
    w.mark(Job, SilentBeforeGod);
    w.link(God, ChallengedJobOn, AdministeringJustice);
    w.teach(God, StrengthOfBehemoth);
}

pub fn chapter_41(w: &mut World) {
    w.link(God, QuestionedJobAbout, TamingLeviathan);
    w.teach(God, PowerOfLeviathan);
    w.teach(God, SovereigntyOverAllCreation);
}

pub fn chapter_42(w: &mut World) {
    w.mark(Job, Repentant);
    w.command(God, OfferSacrificesForFriends);
    w.count(JobsFriends, BullsOffered, 7);
    w.count(JobsFriends, RamsOffered, 7);
    w.pray(Job, MercyForFriends);
    w.unmark(Job, CoveredWithSores);
    w.mark(Job, FortunesRestored);
    w.unmark(JobsHerds, Lost);
    for (kind, original_size) in ORIGINAL_HERDS {
        w.count(Job, kind, original_size * 2);
    }
    w.count(Job, Sons, 7);
    w.count(Job, Daughters, 3);
    w.give(Job, Jemimah, Inheritance);
    w.give(Job, Keziah, Inheritance);
    w.give(Job, KerenHappuch, Inheritance);
    w.count(Job, SubsequentYears, 140);
    w.die(Job);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jobs_lost_herds_are_restored_in_double_measure() {
        let mut world = World::default();
        chapter_1(&mut world);
        assert!(world.has(JobsHerds, Lost));
        assert_eq!(world.quantity(Job, Sheep), Some(0));

        chapter_42(&mut world);
        assert!(!world.has(JobsHerds, Lost));
        for (herd, size) in [
            (Sheep, 14_000),
            (Camels, 6_000),
            (YokeOfOxen, 1_000),
            (Donkeys, 1_000),
        ] {
            assert_eq!(world.quantity(Job, herd), Some(size), "{herd:?}");
        }
    }
}
