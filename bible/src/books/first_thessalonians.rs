use scripture_core::prelude::*;

entities!(
    AvoidSexualImmorality,
    BringsNewsOf,
    Comforted,
    DayOfTheLordComesUnexpectedly,
    DeadInChristRiseFirst,
    EncourageGrievingBelievers,
    God,
    Idols,
    Imitate,
    IncreaseInLove,
    Jesus,
    LivingAndRaisedBelieversMeetTheLord,
    MistreatedAtPhilippi,
    Paul,
    PreventedFromReturning,
    ReceivedTheMessage,
    ReturnToThessalonica,
    SanctificationOfThessalonians,
    SeparationFromThessalonica,
    Serve,
    SharesWith,
    StayAlert,
    SupportTheWeak,
    TestProphecy,
    ThessalonianFaith,
    Thessalonians,
    Thessalonica,
    Timothy,
    WaitingForJesus,
    WorkWithYourHands,
);

pub fn chapter_1(w: &mut World) {
    w.praise(Paul, God);
    w.link(Thessalonians, Imitate, Jesus);
    w.unlink(Thessalonians, Serve, Idols);
    w.link(Thessalonians, Serve, God);
    w.mark(Thessalonians, WaitingForJesus);
}

pub fn chapter_2(w: &mut World) {
    w.mark(Paul, MistreatedAtPhilippi);
    w.link(Paul, SharesWith, Thessalonians);
    w.mark(Thessalonians, ReceivedTheMessage);
    w.lament(Paul, SeparationFromThessalonica);
    w.mark(Paul, PreventedFromReturning);
}

pub fn chapter_3(w: &mut World) {
    w.move_to(Timothy, Thessalonica);
    w.link(Timothy, BringsNewsOf, ThessalonianFaith);
    w.mark(Paul, Comforted);
    w.pray(Paul, ReturnToThessalonica);
    w.pray(Paul, IncreaseInLove);
}

pub fn chapter_4(w: &mut World) {
    w.command(Paul, AvoidSexualImmorality);
    w.command(Paul, WorkWithYourHands);
    w.teach(Paul, DeadInChristRiseFirst);
    w.teach(Paul, LivingAndRaisedBelieversMeetTheLord);
    w.command(Paul, EncourageGrievingBelievers);
}

pub fn chapter_5(w: &mut World) {
    w.teach(Paul, DayOfTheLordComesUnexpectedly);
    w.command(Paul, StayAlert);
    w.command(Paul, SupportTheWeak);
    w.command(Paul, TestProphecy);
    w.pray(Paul, SanctificationOfThessalonians);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_thessalonians_turn_from_idols_to_serve_god() {
        let mut world = World::default();
        world.link(Thessalonians, Serve, Idols);
        chapter_1(&mut world);

        assert!(!world.related(Thessalonians, Serve, Idols));
        assert!(world.related(Thessalonians, Serve, God));
        assert!(world.has(Thessalonians, WaitingForJesus));
    }
}
