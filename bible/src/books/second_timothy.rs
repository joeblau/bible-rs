use scripture_core::prelude::*;

entities!(
    BringMarkCloakAndScrolls,
    ContinueInLearnedTruth,
    CorrectOpponentsGently,
    DangersOfTheLastDays,
    Demas,
    EnduranceThroughSoldierAthleteAndFarmer,
    EntrustTeachingToFaithfulTeachers,
    Eunice,
    FamiliarWithScriptureFromChildhood,
    FinishedTheRace,
    FoundInRome,
    HandleTheWordTruthfully,
    JesusRaisedFromTheDead,
    Lois,
    Luke,
    Onesiphorus,
    Paul,
    PreachInSeasonAndOut,
    RekindleYourGift,
    RemainsWith,
    ScriptureEquipsForGoodWorks,
    SearchedFor,
    ShareInSufferingForTheGospel,
    SharesFaithWith,
    StrengthenedByTheLord,
    Thessalonica,
    Timothy,
);

pub fn chapter_1(w: &mut World) {
    w.link(Lois, SharesFaithWith, Eunice);
    w.link(Eunice, SharesFaithWith, Timothy);
    w.command(Paul, RekindleYourGift);
    w.command(Paul, ShareInSufferingForTheGospel);
    w.link(Onesiphorus, SearchedFor, Paul);
    w.mark(Paul, FoundInRome);
}

pub fn chapter_2(w: &mut World) {
    w.command(Paul, EntrustTeachingToFaithfulTeachers);
    w.teach(Paul, EnduranceThroughSoldierAthleteAndFarmer);
    w.teach(Paul, JesusRaisedFromTheDead);
    w.command(Paul, HandleTheWordTruthfully);
    w.command(Paul, CorrectOpponentsGently);
}

pub fn chapter_3(w: &mut World) {
    w.teach(Paul, DangersOfTheLastDays);
    w.mark(Timothy, FamiliarWithScriptureFromChildhood);
    w.command(Paul, ContinueInLearnedTruth);
    w.teach(Paul, ScriptureEquipsForGoodWorks);
}

pub fn chapter_4(w: &mut World) {
    w.command(Paul, PreachInSeasonAndOut);
    w.mark(Paul, FinishedTheRace);
    w.move_to(Demas, Thessalonica);
    w.link(Luke, RemainsWith, Paul);
    w.command(Paul, BringMarkCloakAndScrolls);
    w.mark(Paul, StrengthenedByTheLord);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timothys_inherited_faith_is_traced_through_lois_and_eunice() {
        let mut world = World::default();
        chapter_1(&mut world);
        assert!(world.related(Lois, SharesFaithWith, Eunice));
        assert!(world.related(Eunice, SharesFaithWith, Timothy));
    }
}
