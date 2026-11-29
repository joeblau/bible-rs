use scripture_core::prelude::*;

entities!(
    AbsenceOfMercyAndKnowledge,
    AbundantFruit,
    Altars,
    Angel,
    Assyria,
    AssyriaCannotHealEphraim,
    AttributesHarvestTo,
    Baal,
    BarleyPayment,
    BecomesInPromise,
    Bethel,
    BreakUpFallowGround,
    BreakingCovenant,
    CalfIdol,
    Calls,
    Consults,
    DewOnIsrael,
    DoorOfHope,
    DrawsWithLove,
    Egypt,
    Ephraim,
    ExileAmongNations,
    Faces,
    FailureToReturnToGod,
    ForgetsInPlenty,
    God,
    Gomer,
    GrapesInWilderness,
    HealingOfFaithlessness,
    Hosea,
    Israel,
    IsraelMustCeaseRejoicingAtHarvest,
    IsraelOfOld,
    IsraelOutOfEgypt,
    IsraelWillSeekGodAndDavidItsKing,
    Jacob,
    JezreelSonOfHosea,
    JudahMustAvoidGilgalAndBethAven,
    KeepMercyAndJustice,
    King,
    KnowledgeOfGodOverBurntOfferings,
    LikensRestorationTo,
    LoAmmi,
    LoRuhamah,
    LossOfFestivalsInExile,
    MakesCovenantWith,
    MarriedTo,
    MercyOverSacrifice,
    MetGodAt,
    Mizpah,
    MorningMist,
    MotherOf,
    Multiplies,
    OnlyGodSavesIsrael,
    OtherLovers,
    Priests,
    Pursues,
    Reaps,
    RejectingKnowledge,
    RemainFaithful,
    RenewalOfBetrothal,
    RenounceAssyrianHelpAndIdols,
    Resembles,
    ReturnOfChildrenFromExile,
    ReturnToGod,
    ReturnWithWordsOfRepentance,
    ReunionOfJudahAndIsrael,
    Samaria,
    SeeksAidFrom,
    SeeksAllianceWith,
    Seller,
    Serves,
    ShekelsOfSilverPaid,
    SnareAt,
    SowRighteousnessAndSeekGod,
    SowingWind,
    SpreadingVine,
    TeachesToWalk,
    TrustsIn,
    UnturnedCake,
    ValleyOfAchor,
    Whirlwind,
    WithdrawalUntilIsraelSeeksHim,
    WoodenIdols,
    Worships,
    WrestledWith
);

pub fn chapter_1(w: &mut World) {
    w.link(Hosea, MarriedTo, Gomer);
    for child in [JezreelSonOfHosea, LoRuhamah, LoAmmi] {
        w.link(Gomer, MotherOf, child);
    }
    w.promise(God, ReunionOfJudahAndIsrael);
}

pub fn chapter_2(w: &mut World) {
    w.link(Israel, Pursues, OtherLovers);
    w.link(Israel, AttributesHarvestTo, Baal);
    w.promise(God, RenewalOfBetrothal);
    w.link(ValleyOfAchor, BecomesInPromise, DoorOfHope);
}

pub fn chapter_3(w: &mut World) {
    w.count(Hosea, ShekelsOfSilverPaid, 15);
    w.give(Hosea, Seller, BarleyPayment);
    w.command(Hosea, RemainFaithful);
    w.teach(Hosea, IsraelWillSeekGodAndDavidItsKing);
}

pub fn chapter_4(w: &mut World) {
    w.lament(Hosea, AbsenceOfMercyAndKnowledge);
    w.mark(Priests, RejectingKnowledge);
    w.link(Israel, Consults, WoodenIdols);
    w.command(Hosea, JudahMustAvoidGilgalAndBethAven);
}

pub fn chapter_5(w: &mut World) {
    w.link(Priests, SnareAt, Mizpah);
    w.link(Ephraim, SeeksAidFrom, Assyria);
    w.teach(Hosea, AssyriaCannotHealEphraim);
    w.promise(God, WithdrawalUntilIsraelSeeksHim);
}

pub fn chapter_6(w: &mut World) {
    w.command(Hosea, ReturnToGod);
    w.link(Ephraim, Resembles, MorningMist);
    w.teach(God, MercyOverSacrifice);
    w.teach(God, KnowledgeOfGodOverBurntOfferings);
}

pub fn chapter_7(w: &mut World) {
    w.link(Ephraim, Resembles, UnturnedCake);
    for nation in [Egypt, Assyria] {
        w.link(Ephraim, SeeksAidFrom, nation);
    }
    w.lament(Hosea, FailureToReturnToGod);
}

pub fn chapter_8(w: &mut World) {
    w.mark(Israel, BreakingCovenant);
    w.link(Samaria, Worships, CalfIdol);
    w.link(SowingWind, Reaps, Whirlwind);
    w.link(Ephraim, SeeksAllianceWith, Assyria);
}

pub fn chapter_9(w: &mut World) {
    w.command(Hosea, IsraelMustCeaseRejoicingAtHarvest);
    w.lament(Hosea, LossOfFestivalsInExile);
    w.link(IsraelOfOld, Resembles, GrapesInWilderness);
    w.link(Ephraim, Faces, ExileAmongNations);
}

pub fn chapter_10(w: &mut World) {
    w.link(Israel, Resembles, SpreadingVine);
    w.link(AbundantFruit, Multiplies, Altars);
    w.teach(Hosea, BreakUpFallowGround);
    w.command(Hosea, SowRighteousnessAndSeekGod);
}

pub fn chapter_11(w: &mut World) {
    w.link(God, Calls, IsraelOutOfEgypt);
    w.link(God, TeachesToWalk, Ephraim);
    w.link(God, DrawsWithLove, Israel);
    w.promise(God, ReturnOfChildrenFromExile);
}

pub fn chapter_12(w: &mut World) {
    w.link(Ephraim, MakesCovenantWith, Assyria);
    w.link(Jacob, WrestledWith, Angel);
    w.link(Jacob, MetGodAt, Bethel);
    w.command(Hosea, KeepMercyAndJustice);
}

pub fn chapter_13(w: &mut World) {
    w.link(Ephraim, Serves, Baal);
    w.link(Israel, ForgetsInPlenty, God);
    w.link(Israel, TrustsIn, King);
    w.teach(Hosea, OnlyGodSavesIsrael);
}

pub fn chapter_14(w: &mut World) {
    w.command(Hosea, ReturnWithWordsOfRepentance);
    w.command(Hosea, RenounceAssyrianHelpAndIdols);
    w.promise(God, HealingOfFaithlessness);
    w.link(God, LikensRestorationTo, DewOnIsrael);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosea_pays_in_silver_and_barley() {
        let mut world = World::default();
        chapter_3(&mut world);

        assert_eq!(world.quantity(Hosea, ShekelsOfSilverPaid), Some(15));
        assert!(world.possesses(Seller, BarleyPayment));
    }
}
