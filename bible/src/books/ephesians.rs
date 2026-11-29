use scripture_core::prelude::*;

entities!(
    ApostlesAndProphets,
    BeFilledWithTheSpirit,
    Believers,
    BringsNewsTo,
    ChildrenObeyParents,
    ChristsLoveForChurch,
    Church,
    ComesThrough,
    ComparedTo,
    CornerstoneOf,
    EntrustedWith,
    Ephesians,
    Equip,
    Faith,
    ForgiveOneAnother,
    FoundationOf,
    GentileMission,
    GentilesAsFellowHeirs,
    God,
    GoodWorks,
    GraceByFaith,
    HeadOf,
    Helmet,
    HolySpirit,
    HouseholdOfGod,
    Jesus,
    JewsAndGentiles,
    KnowledgeOfChristsLove,
    MaritalLove,
    MastersGiveUpThreats,
    MembersOf,
    Models,
    NewLife,
    OneBody,
    ParentsAvoidProvocation,
    Paul,
    PrayForAllBelievers,
    PreserveUnity,
    PurposeOf,
    PutAwayFalsehood,
    Reconciles,
    Redemption,
    SaintsForService,
    Salvation,
    Seals,
    Shield,
    SpiritGifts,
    StrengthThroughTheSpirit,
    SubmitToOneAnother,
    Tychicus,
    WalkAsChildrenOfLight,
    WalkInLove,
    WisdomForBelievers,
    WorkAndShare
);

pub fn chapter_1(w: &mut World) {
    w.praise(Paul, God);
    w.link(Redemption, ComesThrough, Jesus);
    w.link(HolySpirit, Seals, Believers);
    w.pray(Paul, WisdomForBelievers);
    w.link(Jesus, HeadOf, Church);
}

pub fn chapter_2(w: &mut World) {
    w.link(Salvation, ComesThrough, GraceByFaith);
    w.link(GoodWorks, PurposeOf, NewLife);
    w.link(Jesus, Reconciles, JewsAndGentiles);
    w.link(ApostlesAndProphets, FoundationOf, HouseholdOfGod);
    w.link(Jesus, CornerstoneOf, HouseholdOfGod);
}

pub fn chapter_3(w: &mut World) {
    w.link(Paul, EntrustedWith, GentileMission);
    w.teach(Paul, GentilesAsFellowHeirs);
    w.pray(Paul, StrengthThroughTheSpirit);
    w.pray(Paul, KnowledgeOfChristsLove);
}

pub fn chapter_4(w: &mut World) {
    w.command(Paul, PreserveUnity);
    w.link(Believers, MembersOf, OneBody);
    w.link(SpiritGifts, Equip, SaintsForService);
    w.command(Paul, PutAwayFalsehood);
    w.command(Paul, WorkAndShare);
    w.command(Paul, ForgiveOneAnother);
}

pub fn chapter_5(w: &mut World) {
    w.command(Paul, WalkInLove);
    w.command(Paul, WalkAsChildrenOfLight);
    w.command(Paul, BeFilledWithTheSpirit);
    w.command(Paul, SubmitToOneAnother);
    w.link(ChristsLoveForChurch, Models, MaritalLove);
}

pub fn chapter_6(w: &mut World) {
    w.command(Paul, ChildrenObeyParents);
    w.command(Paul, ParentsAvoidProvocation);
    w.command(Paul, MastersGiveUpThreats);
    w.link(Faith, ComparedTo, Shield);
    w.link(Salvation, ComparedTo, Helmet);
    w.command(Paul, PrayForAllBelievers);
    w.link(Tychicus, BringsNewsTo, Ephesians);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reconciled_household_has_a_foundation_and_cornerstone() {
        let mut world = World::default();
        chapter_2(&mut world);

        assert!(world.related(Jesus, Reconciles, JewsAndGentiles));
        assert!(world.related(ApostlesAndProphets, FoundationOf, HouseholdOfGod));
        assert!(world.related(Jesus, CornerstoneOf, HouseholdOfGod));
    }
}
