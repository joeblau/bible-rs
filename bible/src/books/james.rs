use scripture_core::prelude::*;

entities!(
    Abraham,
    Addresses,
    AskGodForWisdom,
    BlessingAndCursingOughtNotShareOneMouth,
    CallEldersToPrayForSick,
    CareForOrphansAndWidows,
    ComparedTo,
    ConflictingDesires,
    CryOutAgainst,
    Dead,
    EffectivePrayer,
    Elijah,
    Endurance,
    Exemplifies,
    FaithExpressedInAction,
    FaithWithoutWorks,
    HumbleYourselves,
    James,
    Judged,
    LoveYourNeighborAsYourself,
    PeacefulFruitOfRighteousness,
    PlansForTomorrowDependOnGodsWill,
    Produces,
    PutTheWordIntoPractice,
    Quarrels,
    Rahab,
    RejectFavoritismTowardRich,
    RestoreAnyoneWhoWandersFromTruth,
    RichOppressors,
    ShipsRudder,
    SmallKindlingFire,
    SpringFrom,
    SubmitToGodAndResistEvil,
    TestingOfFaith,
    Tongue,
    TwelveTribesInDispersion,
    WaitPatientlyLikeFarmers,
    WisdomFromAbove,
    WithheldWages
);

pub fn chapter_1(w: &mut World) {
    w.link(James, Addresses, TwelveTribesInDispersion);
    w.link(TestingOfFaith, Produces, Endurance);
    w.command(James, AskGodForWisdom);
    w.command(James, PutTheWordIntoPractice);
    w.command(James, CareForOrphansAndWidows);
}

pub fn chapter_2(w: &mut World) {
    w.command(James, RejectFavoritismTowardRich);
    w.teach(James, LoveYourNeighborAsYourself);
    w.link(FaithWithoutWorks, Judged, Dead);
    for example in [Abraham, Rahab] {
        w.link(example, Exemplifies, FaithExpressedInAction);
    }
}

pub fn chapter_3(w: &mut World) {
    w.link(Tongue, ComparedTo, ShipsRudder);
    w.link(Tongue, ComparedTo, SmallKindlingFire);
    w.teach(James, BlessingAndCursingOughtNotShareOneMouth);
    w.link(WisdomFromAbove, Produces, PeacefulFruitOfRighteousness);
}

pub fn chapter_4(w: &mut World) {
    w.link(Quarrels, SpringFrom, ConflictingDesires);
    w.command(James, SubmitToGodAndResistEvil);
    w.command(James, HumbleYourselves);
    w.teach(James, PlansForTomorrowDependOnGodsWill);
}

pub fn chapter_5(w: &mut World) {
    w.link(WithheldWages, CryOutAgainst, RichOppressors);
    w.command(James, WaitPatientlyLikeFarmers);
    w.command(James, CallEldersToPrayForSick);
    w.link(Elijah, Exemplifies, EffectivePrayer);
    w.teach(James, RestoreAnyoneWhoWandersFromTruth);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abraham_and_rahab_exemplify_faith_expressed_in_action() {
        let mut world = World::default();
        chapter_2(&mut world);
        assert!(world.related(Abraham, Exemplifies, FaithExpressedInAction));
        assert!(world.related(Rahab, Exemplifies, FaithExpressedInAction));
        assert!(world.related(FaithWithoutWorks, Judged, Dead));
    }
}
