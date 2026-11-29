use scripture_core::prelude::*;

entities!(
    AbideInTheMessageReceived,
    BelieversAreGodsChildren,
    Blood,
    CainHatedHisBrother,
    ConfessesJesusComeInTheFlesh,
    ConfessingJesusComeInTheFlesh,
    ConfessionMeetsForgiveness,
    FaithOvercomesTheWorld,
    GodFirstLovedUs,
    GodIsLight,
    GuardAgainstIdols,
    Includes,
    JesusAdvocatesForBelievers,
    JesusLaidDownHisLife,
    LetterWriter,
    LifeIsInTheSon,
    LoveByHelpingThoseInNeed,
    LoveFellowBelievers,
    LoveThoseYouCanSee,
    PerfectLoveDrivesOutFear,
    RecognizesAsFromGod,
    RejectLoveOfWorldlyDesires,
    Spirit,
    SpiritBeingTested,
    TestTheSpirits,
    TestifyTo,
    WalkAsJesusWalked,
    WalkingInLightBringsFellowship,
    Water,
    WitnessCount,
    Witnesses,
    WitnessesToJesus,
    WordOfLife,
);

pub fn chapter_1(w: &mut World) {
    w.link(Witnesses, TestifyTo, WordOfLife);
    w.teach(Witnesses, GodIsLight);
    w.teach(Witnesses, WalkingInLightBringsFellowship);
    w.teach(Witnesses, ConfessionMeetsForgiveness);
}

pub fn chapter_2(w: &mut World) {
    w.teach(LetterWriter, JesusAdvocatesForBelievers);
    w.command(LetterWriter, WalkAsJesusWalked);
    w.command(LetterWriter, LoveFellowBelievers);
    w.command(LetterWriter, RejectLoveOfWorldlyDesires);
    w.command(LetterWriter, AbideInTheMessageReceived);
}

pub fn chapter_3(w: &mut World) {
    w.teach(LetterWriter, BelieversAreGodsChildren);
    w.teach(LetterWriter, CainHatedHisBrother);
    w.teach(LetterWriter, JesusLaidDownHisLife);
    w.command(LetterWriter, LoveByHelpingThoseInNeed);
}

pub fn chapter_4(w: &mut World) {
    w.command(LetterWriter, TestTheSpirits);
    if w.has(SpiritBeingTested, ConfessesJesusComeInTheFlesh) {
        w.link(LetterWriter, RecognizesAsFromGod, SpiritBeingTested);
    }
    w.teach(LetterWriter, ConfessingJesusComeInTheFlesh);
    w.teach(LetterWriter, GodFirstLovedUs);
    w.teach(LetterWriter, PerfectLoveDrivesOutFear);
    w.command(LetterWriter, LoveThoseYouCanSee);
}

pub fn chapter_5(w: &mut World) {
    w.teach(LetterWriter, FaithOvercomesTheWorld);
    w.count(WitnessesToJesus, WitnessCount, 3);
    w.link(WitnessesToJesus, Includes, Spirit);
    w.link(WitnessesToJesus, Includes, Water);
    w.link(WitnessesToJesus, Includes, Blood);
    w.teach(LetterWriter, LifeIsInTheSon);
    w.command(LetterWriter, GuardAgainstIdols);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizing_a_spirit_depends_on_its_confession() {
        let mut world = World::default();
        chapter_4(&mut world);
        assert!(!world.related(LetterWriter, RecognizesAsFromGod, SpiritBeingTested));

        world.mark(SpiritBeingTested, ConfessesJesusComeInTheFlesh);
        chapter_4(&mut world);
        assert!(world.related(LetterWriter, RecognizesAsFromGod, SpiritBeingTested));
    }
}
