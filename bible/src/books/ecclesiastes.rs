use scripture_core::prelude::*;

entities!(
    AppetiteOutlastsLabor,
    Birth,
    Brings,
    CalmnessBeforeAngryRuler,
    Companion,
    ConsiderAdversity,
    ContrastedWith,
    DeadFlies,
    Death,
    DelayedSentence,
    Delivers,
    Dissatisfaction,
    Drives,
    Dust,
    EachActivityHasItsTime,
    Earth,
    Emboldens,
    EnjoyBreadAndWine,
    EnjoyOnesPortion,
    EnjoyWorkAsGift,
    Enjoys,
    Envy,
    Epilogist,
    EternityInHumanHearts,
    EveryDeed,
    Examines,
    Fallen,
    FearGodAndKeepCommandments,
    FellowTraveler,
    FineOil,
    FlowInto,
    Forgotten,
    FulfillVows,
    Gardens,
    God,
    GodsWorkExceedsHumanInquiry,
    Hinders,
    Honor,
    HouseOfMourning,
    Idleness,
    Increases,
    Instructs,
    ItsCourse,
    Judges,
    KeepKingsCommand,
    Knowledge,
    Laughter,
    Lifts,
    ListenUponEnteringGodsHouse,
    Living,
    LoveOfSilver,
    Outweighs,
    PatienceOverPride,
    Peace,
    Perfume,
    Places,
    Pleasure,
    Pools,
    PoorWiseMan,
    Possesses,
    Qoheleth,
    RejoiceInYouth,
    RememberCreatorInYouth,
    Reputation,
    ReturnsTo,
    RichMan,
    RichMansWealth,
    Righteous,
    Rivers,
    Roof,
    Sea,
    ShareMortalityWith,
    SharePortionsWidely,
    SmallCity,
    SmallFolly,
    Sorrow,
    SowMorningAndEvening,
    Sowing,
    Spirit,
    Spoil,
    Stranger,
    Surpasses,
    TearsOfOppressed,
    Toil,
    ToilIsFleeting,
    ToilLeftToSuccessor,
    TwoWorkersShareReward,
    UnableToEnjoyWealth,
    Unfilled,
    War,
    Weakens,
    Wealth,
    Weeping,
    Wicked,
    Wind,
    WindWatching,
    Wrongdoers
);

pub fn chapter_1(w: &mut World) {
    w.link(Rivers, FlowInto, Sea);
    w.mark(Sea, Unfilled);
    w.link(Wind, ReturnsTo, ItsCourse);
    w.teach(Qoheleth, ToilIsFleeting);
    w.link(Knowledge, Increases, Sorrow);
}

pub fn chapter_2(w: &mut World) {
    w.create(Qoheleth, Gardens);
    w.create(Qoheleth, Pools);
    w.link(Qoheleth, Examines, Pleasure);
    w.lament(Qoheleth, ToilLeftToSuccessor);
    w.teach(Qoheleth, EnjoyWorkAsGift);
}

pub fn chapter_3(w: &mut World) {
    w.link(Birth, ContrastedWith, Death);
    w.link(Weeping, ContrastedWith, Laughter);
    w.link(War, ContrastedWith, Peace);
    w.teach(Qoheleth, EachActivityHasItsTime);
    w.link(God, Places, EternityInHumanHearts);
}

pub fn chapter_4(w: &mut World) {
    w.lament(Qoheleth, TearsOfOppressed);
    w.link(Envy, Drives, Toil);
    w.teach(Qoheleth, TwoWorkersShareReward);
    if w.has(Companion, Fallen) {
        w.link(FellowTraveler, Lifts, Companion);
    }
}

pub fn chapter_5(w: &mut World) {
    w.command(Qoheleth, ListenUponEnteringGodsHouse);
    w.command(Qoheleth, FulfillVows);
    w.link(LoveOfSilver, Brings, Dissatisfaction);
    w.teach(Qoheleth, EnjoyOnesPortion);
}

pub fn chapter_6(w: &mut World) {
    w.link(RichMan, Possesses, Wealth);
    w.mark(RichMan, UnableToEnjoyWealth);
    w.link(Stranger, Enjoys, RichMansWealth);
    w.teach(Qoheleth, AppetiteOutlastsLabor);
}

pub fn chapter_7(w: &mut World) {
    w.link(Reputation, Surpasses, FineOil);
    w.link(HouseOfMourning, Instructs, Living);
    w.teach(Qoheleth, ConsiderAdversity);
    w.teach(Qoheleth, PatienceOverPride);
}

pub fn chapter_8(w: &mut World) {
    w.command(Qoheleth, KeepKingsCommand);
    w.lament(Qoheleth, DelayedSentence);
    w.link(DelayedSentence, Emboldens, Wrongdoers);
    w.teach(Qoheleth, GodsWorkExceedsHumanInquiry);
}

pub fn chapter_9(w: &mut World) {
    w.link(Righteous, ShareMortalityWith, Wicked);
    w.command(Qoheleth, EnjoyBreadAndWine);
    w.link(PoorWiseMan, Delivers, SmallCity);
    w.mark(PoorWiseMan, Forgotten);
}

pub fn chapter_10(w: &mut World) {
    w.link(DeadFlies, Spoil, Perfume);
    w.link(SmallFolly, Outweighs, Honor);
    w.teach(Qoheleth, CalmnessBeforeAngryRuler);
    w.link(Idleness, Weakens, Roof);
}

pub fn chapter_11(w: &mut World) {
    w.teach(Qoheleth, SharePortionsWidely);
    w.link(WindWatching, Hinders, Sowing);
    w.command(Qoheleth, SowMorningAndEvening);
    w.teach(Qoheleth, RejoiceInYouth);
}

pub fn chapter_12(w: &mut World) {
    w.command(Qoheleth, RememberCreatorInYouth);
    w.link(Dust, ReturnsTo, Earth);
    w.link(Spirit, ReturnsTo, God);
    w.teach(Epilogist, FearGodAndKeepCommandments);
    w.link(God, Judges, EveryDeed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fellow_traveler_lifts_a_fallen_companion() {
        let mut world = World::default();
        chapter_4(&mut world);
        assert!(!world.related(FellowTraveler, Lifts, Companion));

        world.mark(Companion, Fallen);
        chapter_4(&mut world);
        assert!(world.related(FellowTraveler, Lifts, Companion));
    }
}
