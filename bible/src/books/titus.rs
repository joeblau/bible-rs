use scripture_core::prelude::*;

entities!(
    AppointEldersInEveryTown,
    AvoidUnprofitableDisputes,
    BeAnExampleOfGoodWorks,
    BeGentleTowardEveryone,
    Crete,
    ElderQualifications,
    GraceTrainsBelieversToLiveUprightly,
    InstructionsForADivisivePerson,
    JesusFormsAPeopleEagerForGoodWorks,
    MeetMeInNicopolis,
    Paul,
    RefuteThoseWhoDistortTheTeaching,
    SalvationThroughMercyAndRenewal,
    SupplyZenasAndApollos,
    TeachSoundDoctrine,
    Titus,
    WarningsBeforeSeparation,
);

pub fn chapter_1(w: &mut World) {
    w.move_to(Titus, Crete);
    w.command(Paul, AppointEldersInEveryTown);
    w.teach(Paul, ElderQualifications);
    w.command(Paul, RefuteThoseWhoDistortTheTeaching);
}

pub fn chapter_2(w: &mut World) {
    w.command(Paul, TeachSoundDoctrine);
    w.command(Paul, BeAnExampleOfGoodWorks);
    w.teach(Paul, GraceTrainsBelieversToLiveUprightly);
    w.teach(Paul, JesusFormsAPeopleEagerForGoodWorks);
}

pub fn chapter_3(w: &mut World) {
    w.command(Paul, BeGentleTowardEveryone);
    w.teach(Paul, SalvationThroughMercyAndRenewal);
    w.command(Paul, AvoidUnprofitableDisputes);
    w.count(InstructionsForADivisivePerson, WarningsBeforeSeparation, 2);
    w.command(Paul, MeetMeInNicopolis);
    w.command(Paul, SupplyZenasAndApollos);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titus_receives_a_limit_of_two_warnings_before_separation() {
        let mut world = World::default();
        chapter_3(&mut world);
        assert_eq!(
            world.quantity(InstructionsForADivisivePerson, WarningsBeforeSeparation),
            Some(2)
        );
    }
}
