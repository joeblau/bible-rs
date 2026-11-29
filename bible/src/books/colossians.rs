use scripture_core::prelude::*;

entities!(
    Accompanies,
    BringsNewsTo,
    BurialAndResurrectionInBaptism,
    Cancels,
    Church,
    ClotheYourselvesWithCompassion,
    Colossians,
    Cross,
    EncouragementAndUnity,
    Epaphras,
    ExchangeLettersWithLaodicea,
    FaithfulHouseholdRelationships,
    ForgiveOneAnother,
    HeadOf,
    ImageOf,
    InvisibleGod,
    Jesus,
    KnowledgeOfGodsWill,
    LetChristsPeaceRule,
    MastersTreatServantsJustly,
    Onesimus,
    Paul,
    PersevereInPrayer,
    PraysFor,
    Proclaims,
    PutAwayAngerAndSlander,
    ReconciliationThroughTheCross,
    RecordOfDebt,
    ResistJudgmentOverFoodAndFestivals,
    SeekWhatIsAbove,
    SpeakWithGrace,
    Taught,
    Tychicus,
    WalkInChrist
);

pub fn chapter_1(w: &mut World) {
    w.link(Epaphras, Taught, Colossians);
    w.pray(Paul, KnowledgeOfGodsWill);
    w.link(Jesus, ImageOf, InvisibleGod);
    w.link(Jesus, HeadOf, Church);
    w.teach(Paul, ReconciliationThroughTheCross);
    w.link(Paul, Proclaims, Jesus);
}

pub fn chapter_2(w: &mut World) {
    w.pray(Paul, EncouragementAndUnity);
    w.command(Paul, WalkInChrist);
    w.teach(Paul, BurialAndResurrectionInBaptism);
    w.link(Cross, Cancels, RecordOfDebt);
    w.command(Paul, ResistJudgmentOverFoodAndFestivals);
}

pub fn chapter_3(w: &mut World) {
    w.command(Paul, SeekWhatIsAbove);
    w.command(Paul, PutAwayAngerAndSlander);
    w.command(Paul, ClotheYourselvesWithCompassion);
    w.command(Paul, ForgiveOneAnother);
    w.command(Paul, LetChristsPeaceRule);
    w.teach(Paul, FaithfulHouseholdRelationships);
}

pub fn chapter_4(w: &mut World) {
    w.command(Paul, MastersTreatServantsJustly);
    w.command(Paul, PersevereInPrayer);
    w.command(Paul, SpeakWithGrace);
    w.link(Tychicus, BringsNewsTo, Colossians);
    w.link(Onesimus, Accompanies, Tychicus);
    w.link(Epaphras, PraysFor, Colossians);
    w.command(Paul, ExchangeLettersWithLaodicea);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn onesimus_accompanies_tychicus_with_news_for_colossae() {
        let mut world = World::default();
        chapter_4(&mut world);

        assert!(world.related(Onesimus, Accompanies, Tychicus));
        assert!(world.related(Tychicus, BringsNewsTo, Colossians));
    }
}
