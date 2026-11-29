use scripture_core::prelude::*;

entities!(
    AChosenPeopleDeclareGodsPraises,
    Await,
    BaptismAppealsToGodThroughResurrection,
    BeHoly,
    Believers,
    CastYourAnxietiesOnGod,
    EightPeopleWereSavedThroughWater,
    ExplainYourHopeGently,
    Form,
    God,
    HonorEveryone,
    HonorWivesAsFellowHeirs,
    ImperishableInheritance,
    JesusEntrustedHimselfToTheRighteousJudge,
    JesusIsTheCornerstone,
    LeadByExample,
    LiveForGodsWill,
    LivingHopeThroughTheResurrection,
    LoveOneAnotherEarnestly,
    NoahsHousehold,
    OfferHospitalityWithoutGrumbling,
    PeopleSavedThroughWater,
    Peter,
    RepayInsultWithBlessing,
    ResistTheDevilInFaith,
    RestorationAfterSuffering,
    ShepherdWillingly,
    SpiritualHouse,
    SufferingForChristNeedNotBringShame,
    UseYourGiftsForEachOther,
);

pub fn chapter_1(w: &mut World) {
    w.praise(Peter, God);
    w.teach(Peter, LivingHopeThroughTheResurrection);
    w.link(Believers, Await, ImperishableInheritance);
    w.command(Peter, BeHoly);
    w.command(Peter, LoveOneAnotherEarnestly);
}

pub fn chapter_2(w: &mut World) {
    w.teach(Peter, JesusIsTheCornerstone);
    w.link(Believers, Form, SpiritualHouse);
    w.teach(Peter, AChosenPeopleDeclareGodsPraises);
    w.command(Peter, HonorEveryone);
    w.teach(Peter, JesusEntrustedHimselfToTheRighteousJudge);
}

pub fn chapter_3(w: &mut World) {
    w.command(Peter, HonorWivesAsFellowHeirs);
    w.command(Peter, RepayInsultWithBlessing);
    w.command(Peter, ExplainYourHopeGently);
    w.teach(Peter, EightPeopleWereSavedThroughWater);
    w.count(NoahsHousehold, PeopleSavedThroughWater, 8);
    w.teach(Peter, BaptismAppealsToGodThroughResurrection);
}

pub fn chapter_4(w: &mut World) {
    w.command(Peter, LiveForGodsWill);
    w.command(Peter, OfferHospitalityWithoutGrumbling);
    w.command(Peter, UseYourGiftsForEachOther);
    w.teach(Peter, SufferingForChristNeedNotBringShame);
}

pub fn chapter_5(w: &mut World) {
    w.command(Peter, ShepherdWillingly);
    w.command(Peter, LeadByExample);
    w.command(Peter, CastYourAnxietiesOnGod);
    w.command(Peter, ResistTheDevilInFaith);
    w.promise(God, RestorationAfterSuffering);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peter_recounts_eight_saved_from_noahs_household() {
        let mut world = World::default();
        chapter_3(&mut world);
        assert_eq!(
            world.quantity(NoahsHousehold, PeopleSavedThroughWater),
            Some(8)
        );
        assert!(world.expressed(
            Peter,
            Expression::Teaching,
            BaptismAppealsToGodThroughResurrection
        ));
    }
}
