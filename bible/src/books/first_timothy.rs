use scripture_core::prelude::*;

entities!(
    CareForWidowedRelatives,
    Church,
    ClearConscience,
    CreationReceivedWithThanksgiving,
    DeaconQualifications,
    Dignity,
    EntrustsChargeTo,
    Ephesus,
    GodlinessWithContentment,
    GoodWorksAdornWorshippers,
    GuardTheEntrustedDeposit,
    HonestSpeech,
    HonorEldersWhoTeach,
    JesusMediatesBetweenGodAndHumanity,
    LoveFromAPureHeart,
    LoveOfMoneyLeadsToHarm,
    MinimumAgeInYears,
    OverseerQualifications,
    Paul,
    PrayForAllPeople,
    PrayForRulers,
    PursueRighteousness,
    QualificationsForWidowEnrollment,
    ReadScripturePublicly,
    ReceivedMercy,
    Require,
    RequireWitnessesToAnAccusationAgainstAnElder,
    SetAnExampleForBelievers,
    StopFalseTeaching,
    TellTheRichToShare,
    TestProspectiveDeacons,
    Timothy,
    TrainInGodliness,
    Truth,
    Upholds,
    UrgesToRemainInEphesus,
    UseYourGift,
    WidowEnrollment,
);

pub fn chapter_1(w: &mut World) {
    w.move_to(Timothy, Ephesus);
    w.link(Paul, UrgesToRemainInEphesus, Timothy);
    w.command(Paul, StopFalseTeaching);
    w.teach(Paul, LoveFromAPureHeart);
    w.mark(Paul, ReceivedMercy);
    w.link(Paul, EntrustsChargeTo, Timothy);
}

pub fn chapter_2(w: &mut World) {
    w.command(Paul, PrayForAllPeople);
    w.command(Paul, PrayForRulers);
    w.teach(Paul, JesusMediatesBetweenGodAndHumanity);
    w.teach(Paul, GoodWorksAdornWorshippers);
}

pub fn chapter_3(w: &mut World) {
    w.teach(Paul, OverseerQualifications);
    w.teach(Paul, DeaconQualifications);
    w.link(DeaconQualifications, Require, Dignity);
    w.link(DeaconQualifications, Require, HonestSpeech);
    w.link(DeaconQualifications, Require, ClearConscience);
    w.command(Paul, TestProspectiveDeacons);
    w.link(Church, Upholds, Truth);
}

pub fn chapter_4(w: &mut World) {
    w.teach(Paul, CreationReceivedWithThanksgiving);
    w.command(Paul, TrainInGodliness);
    w.command(Paul, SetAnExampleForBelievers);
    w.command(Paul, ReadScripturePublicly);
    w.command(Paul, UseYourGift);
}

pub fn chapter_5(w: &mut World) {
    w.command(Paul, CareForWidowedRelatives);
    w.teach(Paul, QualificationsForWidowEnrollment);
    w.count(WidowEnrollment, MinimumAgeInYears, 60);
    w.command(Paul, HonorEldersWhoTeach);
    w.teach(Paul, RequireWitnessesToAnAccusationAgainstAnElder);
}

pub fn chapter_6(w: &mut World) {
    w.teach(Paul, GodlinessWithContentment);
    w.teach(Paul, LoveOfMoneyLeadsToHarm);
    w.command(Paul, PursueRighteousness);
    w.command(Paul, TellTheRichToShare);
    w.command(Paul, GuardTheEntrustedDeposit);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widow_enrollment_has_an_age_threshold_alongside_family_care() {
        let mut world = World::default();
        chapter_5(&mut world);
        assert_eq!(world.quantity(WidowEnrollment, MinimumAgeInYears), Some(60));
        assert!(world.expressed(Paul, Expression::Command, CareForWidowedRelatives));
    }
}
