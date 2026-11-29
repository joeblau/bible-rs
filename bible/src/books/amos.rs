use scripture_core::prelude::*;

entities!(
    AmaziahPriestOfBethel,
    Ammon,
    Amos,
    Averted,
    BasketOfSummerFruit,
    Bethel,
    Broke,
    ComparedTo,
    Complacent,
    ConsumingFire,
    CovenantOfBrotherhood,
    Damascus,
    DivineLaw,
    DroughtAndBlight,
    Edom,
    EmptyFestivals,
    Exile,
    Exploit,
    Face,
    Faces,
    FallOfVirginIsrael,
    Falsify,
    FamineOfHearingGodsWords,
    Gaza,
    God,
    GrainInSieve,
    HerdsAt,
    Israel,
    JosephsRuin,
    Judah,
    JudgmentOnAltars,
    LeadersInZion,
    LeaveBethel,
    LetJusticeFlow,
    LocustSwarm,
    LordBesideAltar,
    Merchants,
    Moab,
    OppressionOfRighteousAndNeedy,
    OppressorsOfSamaria,
    PairOfSandals,
    PersistsDespite,
    PlumbLine,
    Plunder,
    Poor,
    PrepareToMeetGod,
    ProphetsHearGodsCounsel,
    ReceivesOracleOfJudgmentFrom,
    Rejects,
    RestorationOfDavidsFallenShelter,
    ReturnAndReplantingOfIsrael,
    Samaria,
    SeekGoodAndEstablishJustice,
    SentBy,
    SpareJacob,
    StoresUp,
    Tekoa,
    ThoseAtEase,
    TradesPoorFor,
    Tyre,
    Unmourned,
    Weights
);

pub fn chapter_1(w: &mut World) {
    w.link(Amos, HerdsAt, Tekoa);
    for nation in [Damascus, Gaza, Tyre, Edom, Ammon] {
        w.link(nation, ReceivesOracleOfJudgmentFrom, God);
    }
    w.link(Tyre, Broke, CovenantOfBrotherhood);
}

pub fn chapter_2(w: &mut World) {
    w.link(Moab, ReceivesOracleOfJudgmentFrom, God);
    w.link(Judah, Rejects, DivineLaw);
    w.link(Israel, TradesPoorFor, PairOfSandals);
    w.lament(Amos, OppressionOfRighteousAndNeedy);
}

pub fn chapter_3(w: &mut World) {
    w.teach(Amos, ProphetsHearGodsCounsel);
    w.link(Samaria, StoresUp, Plunder);
    w.link(Bethel, Faces, JudgmentOnAltars);
}

pub fn chapter_4(w: &mut World) {
    w.link(OppressorsOfSamaria, Exploit, Poor);
    w.link(Israel, PersistsDespite, DroughtAndBlight);
    w.command(Amos, PrepareToMeetGod);
}

pub fn chapter_5(w: &mut World) {
    w.lament(Amos, FallOfVirginIsrael);
    w.command(Amos, SeekGoodAndEstablishJustice);
    w.link(God, Rejects, EmptyFestivals);
    w.command(God, LetJusticeFlow);
}

pub fn chapter_6(w: &mut World) {
    w.mark(LeadersInZion, Complacent);
    w.mark(JosephsRuin, Unmourned);
    w.link(ThoseAtEase, Face, Exile);
}

pub fn chapter_7(w: &mut World) {
    for judgment in [LocustSwarm, ConsumingFire] {
        w.vision(Amos, judgment);
        w.pray(Amos, SpareJacob);
        w.mark(judgment, Averted);
    }
    w.vision(Amos, PlumbLine);
    w.command(AmaziahPriestOfBethel, LeaveBethel);
    w.link(Amos, SentBy, God);
}

pub fn chapter_8(w: &mut World) {
    w.vision(Amos, BasketOfSummerFruit);
    w.link(Merchants, Falsify, Weights);
    w.promise(God, FamineOfHearingGodsWords);
}

pub fn chapter_9(w: &mut World) {
    w.vision(Amos, LordBesideAltar);
    w.link(Israel, ComparedTo, GrainInSieve);
    w.promise(God, RestorationOfDavidsFallenShelter);
    w.promise(God, ReturnAndReplantingOfIsrael);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intercession_averts_the_locust_and_fire_judgments() {
        let mut world = World::default();
        chapter_7(&mut world);

        for judgment in [LocustSwarm, ConsumingFire] {
            assert!(world.expressed(Amos, Expression::Vision, judgment));
            assert!(world.has(judgment, Averted));
        }
        assert!(world.expressed(Amos, Expression::Vision, PlumbLine));
        assert!(!world.has(PlumbLine, Averted));
    }
}
