use scripture_core::prelude::*;

entities!(
    AbrahamicPromise,
    AbrahamsFaith,
    Accompanies,
    AdoptedChildren,
    Arabia,
    Barnabas,
    BearOneAnothersBurdens,
    Believers,
    BoastsIn,
    Cephas,
    CephasAtAntioch,
    ChildrenOfPromise,
    Church,
    CreditedAs,
    CrossOfJesus,
    Damascus,
    DaysWithCephas,
    DoGoodToAll,
    EternalLife,
    Faith,
    FormerlyPersecuted,
    Freedom,
    FruitOf,
    GentileMission,
    God,
    GuardianUntilChrist,
    Hagar,
    HolySpirit,
    Inheritance,
    James,
    Jerusalem,
    JerusalemAbove,
    John,
    JustificationByFaith,
    Law,
    Love,
    NewCreation,
    Paul,
    Rebukes,
    Receive,
    ReceivesGospelThrough,
    Recognizes,
    RejectDifferentGospels,
    Represents,
    RestoreOthersGently,
    ReturnToBondage,
    RevelationOfJesus,
    Righteousness,
    SelfControl,
    ServeOneAnother,
    ServesAs,
    Share,
    SinaiCovenant,
    SowingToTheSpirit,
    SpiritOfHisSon,
    SpiritReceivedByFaith,
    StandFirmInFreedom,
    Titus,
    Uncircumcised,
    WalkByTheSpirit,
    WorksThrough,
    Yields
);

pub fn chapter_1(w: &mut World) {
    w.command(Paul, RejectDifferentGospels);
    w.link(Paul, FormerlyPersecuted, Church);
    w.link(Paul, ReceivesGospelThrough, RevelationOfJesus);
    w.move_to(Paul, Arabia);
    w.move_to(Paul, Damascus);
    w.move_to(Paul, Jerusalem);
    w.count(Paul, DaysWithCephas, 15);
}

pub fn chapter_2(w: &mut World) {
    w.move_to(Paul, Jerusalem);
    w.link(Barnabas, Accompanies, Paul);
    w.link(Titus, Accompanies, Paul);
    w.mark(Titus, Uncircumcised);
    w.link(James, Recognizes, GentileMission);
    w.link(Cephas, Recognizes, GentileMission);
    w.link(John, Recognizes, GentileMission);
    w.link(Paul, Rebukes, CephasAtAntioch);
    w.teach(Paul, JustificationByFaith);
}

pub fn chapter_3(w: &mut World) {
    w.teach(Paul, SpiritReceivedByFaith);
    w.link(AbrahamsFaith, CreditedAs, Righteousness);
    w.link(Law, ServesAs, GuardianUntilChrist);
    w.link(Believers, Share, AbrahamicPromise);
}

pub fn chapter_4(w: &mut World) {
    w.give(God, Believers, SpiritOfHisSon);
    w.link(AdoptedChildren, Receive, Inheritance);
    w.lament(Paul, ReturnToBondage);
    w.link(Hagar, Represents, SinaiCovenant);
    w.link(JerusalemAbove, Represents, Freedom);
    w.teach(Paul, ChildrenOfPromise);
}

pub fn chapter_5(w: &mut World) {
    w.command(Paul, StandFirmInFreedom);
    w.link(Faith, WorksThrough, Love);
    w.command(Paul, ServeOneAnother);
    w.command(Paul, WalkByTheSpirit);
    w.link(Love, FruitOf, HolySpirit);
    w.link(SelfControl, FruitOf, HolySpirit);
}

pub fn chapter_6(w: &mut World) {
    w.command(Paul, RestoreOthersGently);
    w.command(Paul, BearOneAnothersBurdens);
    w.link(SowingToTheSpirit, Yields, EternalLife);
    w.command(Paul, DoGoodToAll);
    w.link(Paul, BoastsIn, CrossOfJesus);
    w.teach(Paul, NewCreation);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adopted_children_receive_the_spirit_and_an_inheritance() {
        let mut world = World::default();
        chapter_4(&mut world);

        assert!(world.possesses(Believers, SpiritOfHisSon));
        assert!(world.related(AdoptedChildren, Receive, Inheritance));
    }
}
