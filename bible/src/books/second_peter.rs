use scripture_core::prelude::*;

entities!(
    BalaamWasRebukedByHisDonkey,
    BrotherlyAffection,
    ConfirmYourCalling,
    Delivered,
    Faith,
    FalseTeachersWillExploitBelievers,
    God,
    Godliness,
    GodsPatienceAllowsRepentance,
    GrowInGraceAndKnowledge,
    JesusMajesty,
    Knowledge,
    Lot,
    Love,
    NewHeavensAndANewEarth,
    Perseverance,
    Peter,
    ProphetsSpokeByTheHolySpirit,
    ScoffersQuestionThePromiseOfHisComing,
    SelfControl,
    SupplementFaithWithVirtueAndKnowledge,
    SupplementedBy,
    ThoseWhoPromiseFalseFreedomAreEnslaved,
    Virtue,
    Witnessed,
);

pub fn chapter_1(w: &mut World) {
    w.command(Peter, SupplementFaithWithVirtueAndKnowledge);
    w.link(Faith, SupplementedBy, Virtue);
    w.link(Virtue, SupplementedBy, Knowledge);
    w.link(Knowledge, SupplementedBy, SelfControl);
    w.link(SelfControl, SupplementedBy, Perseverance);
    w.link(Perseverance, SupplementedBy, Godliness);
    w.link(Godliness, SupplementedBy, BrotherlyAffection);
    w.link(BrotherlyAffection, SupplementedBy, Love);
    w.command(Peter, ConfirmYourCalling);
    w.link(Peter, Witnessed, JesusMajesty);
    w.teach(Peter, ProphetsSpokeByTheHolySpirit);
}

pub fn chapter_2(w: &mut World) {
    w.teach(Peter, FalseTeachersWillExploitBelievers);
    w.link(God, Delivered, Lot);
    w.teach(Peter, BalaamWasRebukedByHisDonkey);
    w.teach(Peter, ThoseWhoPromiseFalseFreedomAreEnslaved);
}

pub fn chapter_3(w: &mut World) {
    w.teach(Peter, ScoffersQuestionThePromiseOfHisComing);
    w.teach(Peter, GodsPatienceAllowsRepentance);
    w.promise(God, NewHeavensAndANewEarth);
    w.command(Peter, GrowInGraceAndKnowledge);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peter_links_faith_to_love_through_the_virtues() {
        let mut world = World::default();
        chapter_1(&mut world);
        let virtues = [
            Faith,
            Virtue,
            Knowledge,
            SelfControl,
            Perseverance,
            Godliness,
            BrotherlyAffection,
            Love,
        ];
        for pair in virtues.windows(2) {
            assert!(
                world.related(pair[0], SupplementedBy, pair[1]),
                "{:?} should be supplemented by {:?}",
                pair[0],
                pair[1]
            );
        }
    }
}
