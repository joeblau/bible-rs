use scripture_core::prelude::*;

entities!(
    AffirmsLoveFor,
    BlemishedAnimals,
    BookOfRemembrance,
    Breaks,
    BringFullTitheIntoStorehouse,
    ComesInOracleTo,
    CovenantWithLevi,
    DayBurningLikeAnOven,
    God,
    GuardYourSpiritAndKeepFaith,
    HealingForThoseWhoFearHisName,
    Includes,
    Israel,
    Judah,
    LifeAndPeace,
    Malachi,
    MarriageCovenant,
    MessengerOfCovenant,
    Offer,
    PollutedOfferings,
    Priests,
    PriestsMustHonorHisName,
    RecordedIn,
    Rejects,
    RememberLawOfMoses,
    SendingOfElijahToReconcileFamilies,
    SendingOfMessenger,
    Temple,
    ThoseWhoFearGod
);

pub fn chapter_1(w: &mut World) {
    w.link(God, AffirmsLoveFor, Israel);
    w.link(Priests, Offer, BlemishedAnimals);
    w.link(God, Rejects, PollutedOfferings);
}

pub fn chapter_2(w: &mut World) {
    w.command(God, PriestsMustHonorHisName);
    w.link(CovenantWithLevi, Includes, LifeAndPeace);
    w.link(Judah, Breaks, MarriageCovenant);
    w.command(Malachi, GuardYourSpiritAndKeepFaith);
}

pub fn chapter_3(w: &mut World) {
    w.promise(God, SendingOfMessenger);
    w.link(MessengerOfCovenant, ComesInOracleTo, Temple);
    w.command(God, BringFullTitheIntoStorehouse);
    w.link(ThoseWhoFearGod, RecordedIn, BookOfRemembrance);
}

pub fn chapter_4(w: &mut World) {
    w.promise(God, DayBurningLikeAnOven);
    w.promise(God, HealingForThoseWhoFearHisName);
    w.command(God, RememberLawOfMoses);
    w.promise(God, SendingOfElijahToReconcileFamilies);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malachi_closes_with_the_law_of_moses_and_the_promise_of_elijah() {
        let mut world = World::default();
        chapter_4(&mut world);

        assert!(world.expressed(God, Expression::Command, RememberLawOfMoses));
        assert!(world.expressed(God, Expression::Promise, SendingOfElijahToReconcileFamilies));
    }
}
