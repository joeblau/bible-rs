use scripture_core::prelude::*;

entities!(
    AcknowledgesGod,
    AcquireWisdom,
    Agur,
    AidNeighborPromptly,
    AiringOpinions,
    Anger,
    Angry,
    AnimalCare,
    Ant,
    Ants,
    AvoidAdultery,
    AvoidBoastingAboutTomorrow,
    AvoidGloatingOverEnemies,
    AvoidGreedAtRulersTable,
    AvoidHastyVows,
    AvoidImitatingFollyInReply,
    BePatient,
    Begins,
    BoldLion,
    BreachedCity,
    Bread,
    Bribe,
    Brings,
    Builds,
    Burning,
    Buys,
    Calms,
    CapableWoman,
    Characterizes,
    CherishesWisdom,
    Children,
    CityGates,
    ComparedTo,
    ConcealedSins,
    ConfessionAndRenunciation,
    Consequences,
    Copy,
    Counsel,
    Covers,
    Creates,
    DailyPortion,
    Darkness,
    DefendPoor,
    DeferredHope,
    DelightsIn,
    DependsOn,
    Diligence,
    Directed,
    Directs,
    Discerning,
    Discord,
    Discretion,
    DishonestMeasures,
    DivineDeliverance,
    Drunkenness,
    DryBreadWithPeace,
    EachOther,
    Enemy,
    EscapeRecklessSurety,
    Establishes,
    ExposeFoolsPresumption,
    Faces,
    Fall,
    FalseBalance,
    FalseWitness,
    Father,
    FearOfGod,
    FearOfPeople,
    FeastingWithStrife,
    FeedHungryEnemy,
    Fidelity,
    Field,
    Fire,
    Follows,
    Folly,
    Fool,
    FountainOfLife,
    FreedomFromFalsehood,
    Friend,
    Friends,
    FriendsWounds,
    Fuels,
    FulfilledDesire,
    Generosity,
    GentleAnswer,
    Gives,
    God,
    GodsName,
    GodsPurpose,
    GoodName,
    Gossip,
    GrowingDaylight,
    GuardHeart,
    Guards,
    HarshWord,
    HatedThings,
    Hatred,
    Healing,
    HearBothSides,
    HearPoor,
    Hearer,
    Heart,
    HeedCorrection,
    HeedParents,
    Helps,
    HezekiahsMen,
    HingedDoor,
    HonestWeights,
    HouseOfWisdom,
    Household,
    HumanPlans,
    Humanity,
    Hungry,
    Illustrates,
    InAdversity,
    Influences,
    Invites,
    Jewels,
    JudgeFairly,
    JustKing,
    Justice,
    JusticeAndRighteousness,
    KingsHeart,
    KnowConditionOfFlocks,
    Knowledge,
    Land,
    LeadsTo,
    LearnFromAnt,
    LeaveFolly,
    LemuelsMother,
    LendingToGod,
    LifeAndDeath,
    ListenToCounsel,
    Listener,
    Locusts,
    Loss,
    Love,
    Loves,
    Mercy,
    Mockery,
    Model,
    Models,
    Mountains,
    NaiveYouth,
    NamedItems,
    NeglectedVineyard,
    Neighbor,
    Obstruct,
    Offend,
    Offends,
    Offenses,
    OrderWithoutKing,
    OutOfFuel,
    Outlasts,
    OwedPayment,
    Path,
    PayWithoutDelay,
    People,
    Perverts,
    Pillars,
    PityForPoor,
    Plan,
    Plans,
    Please,
    Poor,
    PovertyFromSloth,
    Precedes,
    PreferInstructionToSilver,
    PreferSelfControlToConquest,
    Preparation,
    PreparedHorse,
    PreserveBoundaryStones,
    Pride,
    Prosperity,
    ProverbsOfSolomon,
    Quarrels,
    RashlyGainedWealth,
    RecklessSpeech,
    Refreshment,
    RefuseEnticement,
    RefuseEnvy,
    RejoiceInSpouse,
    RepeatedRejectionOfCorrection,
    RescueThoseInDanger,
    RestrainSpeech,
    RestrainWords,
    ReverenceForGod,
    RichAndPoor,
    Riches,
    Righteous,
    RighteousPath,
    RockBadgers,
    Ruin,
    Sacrifice,
    SafeShelter,
    Seduction,
    Seductress,
    SeekCounsel,
    SeekManyCounselors,
    SeekWisdomAsTreasure,
    Seeker,
    Sharpen,
    Sheol,
    Show,
    Sickens,
    Simple,
    Sluggard,
    Snare,
    Solomon,
    SpeakForVoiceless,
    Speaker,
    Steps,
    Stirs,
    StreetCorner,
    Strengthens,
    Strife,
    StrongTower,
    Surpass,
    Surpasses,
    TearsDown,
    TendsToward,
    TheirCourse,
    Thirsty,
    Tongue,
    TrainChild,
    TreasureInstruction,
    TreeOfLife,
    TrustGod,
    UncontrolledSpirit,
    Unfaithfulness,
    UsesGentleAnswer,
    WalkWithWiseCompanions,
    Water,
    Wealth,
    WelcomeCorrection,
    WickedPath,
    Wine,
    Wisdom,
    WiseCounsel,
    WiseSpeech,
    WiseTeachers,
    WiseWoman,
    Wounds,
    Wrath,
    YieldPlaceAtCourt
);

pub fn chapter_1(w: &mut World) {
    w.teach(Solomon, ReverenceForGod);
    w.link(ReverenceForGod, Begins, Knowledge);
    w.command(Father, RefuseEnticement);
    w.move_to(Wisdom, CityGates);
    w.teach(Wisdom, HeedCorrection);
}

pub fn chapter_2(w: &mut World) {
    w.command(Father, SeekWisdomAsTreasure);
    w.link(God, Gives, Wisdom);
    w.link(Discretion, Guards, Seeker);
    if w.has(Seeker, CherishesWisdom) {
        w.mark(Seeker, Discerning);
    }
}

pub fn chapter_3(w: &mut World) {
    w.command(Father, TrustGod);
    w.command(Father, AidNeighborPromptly);
    if w.has(Neighbor, OwedPayment) {
        w.teach(Hearer, PayWithoutDelay);
    }
    w.link(Wisdom, Surpasses, Jewels);
    if w.has(Seeker, AcknowledgesGod) {
        w.mark(Path, Directed);
    }
}

pub fn chapter_4(w: &mut World) {
    w.teach(Father, AcquireWisdom);
    w.command(Father, GuardHeart);
    w.link(RighteousPath, ComparedTo, GrowingDaylight);
    w.link(WickedPath, ComparedTo, Darkness);
}

pub fn chapter_5(w: &mut World) {
    w.command(Father, AvoidAdultery);
    w.teach(Father, RejoiceInSpouse);
    w.link(Unfaithfulness, LeadsTo, Ruin);
}

pub fn chapter_6(w: &mut World) {
    w.link(Ant, Models, Diligence);
    w.teach(Father, LearnFromAnt);
    w.command(Father, EscapeRecklessSurety);
    w.count(HatedThings, NamedItems, 7);
    w.link(FalseWitness, Stirs, Discord);
}

pub fn chapter_7(w: &mut World) {
    w.move_to(NaiveYouth, StreetCorner);
    w.link(NaiveYouth, Follows, Seductress);
    w.command(Father, TreasureInstruction);
    w.link(Seduction, LeadsTo, Sheol);
}

pub fn chapter_8(w: &mut World) {
    w.move_to(Wisdom, CityGates);
    w.link(Wisdom, Precedes, Mountains);
    w.link(Wisdom, DelightsIn, Humanity);
    w.teach(Wisdom, PreferInstructionToSilver);
}

pub fn chapter_9(w: &mut World) {
    w.create(Wisdom, HouseOfWisdom);
    w.count(HouseOfWisdom, Pillars, 7);
    w.link(Wisdom, Invites, Simple);
    w.link(Folly, Invites, Simple);
    w.teach(Wisdom, LeaveFolly);
}

pub fn chapter_10(w: &mut World) {
    w.link(Diligence, LeadsTo, Wealth);
    w.link(Hatred, Stirs, Strife);
    w.link(Love, Covers, Offenses);
    w.teach(Solomon, RestrainSpeech);
}

pub fn chapter_11(w: &mut World) {
    w.link(FalseBalance, Offends, God);
    w.link(HonestWeights, Please, God);
    w.link(Generosity, LeadsTo, Refreshment);
    w.teach(Solomon, SeekManyCounselors);
}

pub fn chapter_12(w: &mut World) {
    w.link(AnimalCare, Characterizes, Righteous);
    w.link(RecklessSpeech, Wounds, Neighbor);
    w.link(WiseSpeech, Brings, Healing);
    w.teach(Solomon, WelcomeCorrection);
}

pub fn chapter_13(w: &mut World) {
    w.link(DeferredHope, Sickens, Heart);
    w.link(FulfilledDesire, ComparedTo, TreeOfLife);
    w.teach(Solomon, WalkWithWiseCompanions);
    w.link(RashlyGainedWealth, TendsToward, Loss);
}

pub fn chapter_14(w: &mut World) {
    w.link(WiseWoman, Builds, Household);
    w.link(Folly, TearsDown, Household);
    w.link(FearOfGod, ComparedTo, FountainOfLife);
    w.teach(Solomon, BePatient);
}

pub fn chapter_15(w: &mut World) {
    w.link(GentleAnswer, Calms, Wrath);
    w.link(HarshWord, Stirs, Anger);
    if w.has(Speaker, UsesGentleAnswer) {
        w.unmark(Listener, Angry);
    }
    w.link(Counsel, Establishes, Plans);
}

pub fn chapter_16(w: &mut World) {
    w.link(People, Plan, TheirCourse);
    w.link(God, Directs, Steps);
    w.link(Pride, Precedes, Fall);
    w.teach(Solomon, PreferSelfControlToConquest);
}

pub fn chapter_17(w: &mut World) {
    w.link(DryBreadWithPeace, Surpasses, FeastingWithStrife);
    w.link(Friend, Loves, InAdversity);
    w.link(Bribe, Perverts, Justice);
    w.teach(Solomon, RestrainWords);
}

pub fn chapter_18(w: &mut World) {
    w.link(Fool, DelightsIn, AiringOpinions);
    w.link(GodsName, ComparedTo, StrongTower);
    w.link(Tongue, Influences, LifeAndDeath);
    w.teach(Solomon, HearBothSides);
}

pub fn chapter_19(w: &mut World) {
    w.link(PityForPoor, ComparedTo, LendingToGod);
    w.link(FalseWitness, Faces, Consequences);
    w.teach(Solomon, ListenToCounsel);
    w.link(GodsPurpose, Outlasts, HumanPlans);
}

pub fn chapter_20(w: &mut World) {
    w.link(DishonestMeasures, Offend, God);
    w.link(Wine, LeadsTo, Mockery);
    w.command(Solomon, AvoidHastyVows);
    w.teach(Solomon, SeekCounsel);
}

pub fn chapter_21(w: &mut World) {
    w.link(JusticeAndRighteousness, Surpass, Sacrifice);
    w.link(God, Directs, KingsHeart);
    w.teach(Solomon, HearPoor);
    w.link(PreparedHorse, DependsOn, DivineDeliverance);
}

pub fn chapter_22(w: &mut World) {
    w.link(GoodName, Surpasses, Riches);
    w.link(God, Creates, RichAndPoor);
    w.teach(Solomon, TrainChild);
    w.command(WiseTeachers, PreserveBoundaryStones);
}

pub fn chapter_23(w: &mut World) {
    w.command(WiseTeachers, AvoidGreedAtRulersTable);
    w.command(WiseTeachers, HeedParents);
    w.teach(WiseTeachers, RefuseEnvy);
    w.link(Drunkenness, Brings, Wounds);
}

pub fn chapter_24(w: &mut World) {
    w.link(WiseCounsel, Strengthens, Plans);
    w.command(WiseTeachers, RescueThoseInDanger);
    w.command(WiseTeachers, AvoidGloatingOverEnemies);
    w.link(NeglectedVineyard, Illustrates, PovertyFromSloth);
}

pub fn chapter_25(w: &mut World) {
    w.link(HezekiahsMen, Copy, ProverbsOfSolomon);
    w.teach(Solomon, YieldPlaceAtCourt);
    w.command(Solomon, FeedHungryEnemy);
    if w.has(Enemy, Hungry) {
        w.give(Hearer, Enemy, Bread);
    }
    if w.has(Enemy, Thirsty) {
        w.give(Hearer, Enemy, Water);
    }
    w.link(UncontrolledSpirit, ComparedTo, BreachedCity);
}

pub fn chapter_26(w: &mut World) {
    w.teach(Solomon, AvoidImitatingFollyInReply);
    w.teach(Solomon, ExposeFoolsPresumption);
    w.link(Gossip, Fuels, Quarrels);
    if w.has(Fire, OutOfFuel) {
        w.unmark(Fire, Burning);
    }
    w.link(Sluggard, ComparedTo, HingedDoor);
}

pub fn chapter_27(w: &mut World) {
    w.command(Solomon, AvoidBoastingAboutTomorrow);
    w.link(FriendsWounds, Show, Fidelity);
    w.link(Friends, Sharpen, EachOther);
    w.command(Solomon, KnowConditionOfFlocks);
}

pub fn chapter_28(w: &mut World) {
    w.link(ConfessionAndRenunciation, LeadsTo, Mercy);
    w.link(ConcealedSins, Obstruct, Prosperity);
    w.teach(Solomon, DefendPoor);
    w.link(Righteous, ComparedTo, BoldLion);
}

pub fn chapter_29(w: &mut World) {
    w.link(RepeatedRejectionOfCorrection, LeadsTo, Ruin);
    w.link(FearOfPeople, ComparedTo, Snare);
    w.link(JustKing, Establishes, Land);
    w.teach(Solomon, TrustGod);
}

pub fn chapter_30(w: &mut World) {
    w.pray(Agur, DailyPortion);
    w.pray(Agur, FreedomFromFalsehood);
    w.link(Ants, Model, Preparation);
    w.link(RockBadgers, Model, SafeShelter);
    w.link(Locusts, Model, OrderWithoutKing);
}

pub fn chapter_31(w: &mut World) {
    w.teach(LemuelsMother, SpeakForVoiceless);
    w.command(LemuelsMother, JudgeFairly);
    w.link(CapableWoman, Buys, Field);
    w.link(CapableWoman, Helps, Poor);
    w.praise(Children, CapableWoman);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bread_and_water_depend_on_the_enemys_respective_needs() {
        for (hungry, thirsty) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut world = World::default();
            if hungry {
                world.mark(Enemy, Hungry);
            }
            if thirsty {
                world.mark(Enemy, Thirsty);
            }

            chapter_25(&mut world);
            assert_eq!(world.possesses(Enemy, Bread), hungry);
            assert_eq!(world.possesses(Enemy, Water), thirsty);
        }
    }
}
