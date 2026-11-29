use scripture_core::prelude::*;

entities!(
    EarnYourOwnLiving,
    EnduringPersecution,
    God,
    HoldToReceivedTeaching,
    IdleBrother,
    JesusOverthrowsTheLawlessOne,
    Paul,
    PersevereInDoingGood,
    RebellionPrecedesTheDay,
    ReliefAtTheRevelationOfJesus,
    ResistFalseReportsOfTheDayOfTheLord,
    SpreadOfTheWord,
    Thessalonians,
    UnwillingToWork,
    WarnAnIdleBrother,
    WithholdFoodFromTheUnwillingWorker,
    WorkedForHisBread,
    WorthyResponseToGodsCalling,
);

pub fn chapter_1(w: &mut World) {
    w.mark(Thessalonians, EnduringPersecution);
    w.praise(Paul, God);
    w.teach(Paul, ReliefAtTheRevelationOfJesus);
    w.pray(Paul, WorthyResponseToGodsCalling);
}

pub fn chapter_2(w: &mut World) {
    w.command(Paul, ResistFalseReportsOfTheDayOfTheLord);
    w.teach(Paul, RebellionPrecedesTheDay);
    w.teach(Paul, JesusOverthrowsTheLawlessOne);
    w.command(Paul, HoldToReceivedTeaching);
}

pub fn chapter_3(w: &mut World) {
    w.pray(Paul, SpreadOfTheWord);
    w.mark(Paul, WorkedForHisBread);
    w.command(Paul, EarnYourOwnLiving);
    if w.has(IdleBrother, UnwillingToWork) {
        w.command(Paul, WithholdFoodFromTheUnwillingWorker);
    }
    w.command(Paul, WarnAnIdleBrother);
    w.command(Paul, PersevereInDoingGood);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_food_command_depends_on_unwillingness_to_work() {
        let mut world = World::default();
        chapter_3(&mut world);
        assert!(!world.expressed(
            Paul,
            Expression::Command,
            WithholdFoodFromTheUnwillingWorker
        ));

        world.mark(IdleBrother, UnwillingToWork);
        chapter_3(&mut world);
        assert!(world.expressed(
            Paul,
            Expression::Command,
            WithholdFoodFromTheUnwillingWorker
        ));
    }
}
