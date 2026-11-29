use scripture_core::prelude::*;

entities!(
    AboundingLoveAndDiscernment,
    Advances,
    Believers,
    BringRequestsWithThanksgiving,
    CitizenshipIn,
    ContentmentAmidNeedAndPlenty,
    CountsAsLoss,
    Delivers,
    DescendsFrom,
    EmboldenedToSpeak,
    Epaphroditus,
    Exalts,
    FellowBelievers,
    FormerPrivileges,
    God,
    Gospel,
    GraceForPhilippians,
    GravelyIll,
    Heaven,
    HeavenlyCalling,
    HopesToSend,
    Imprisoned,
    Jesus,
    LiveWorthyOfTheGospel,
    MaterialSupport,
    ObedientToDeath,
    Paul,
    PaulsImprisonment,
    Philippians,
    PhilippiansGift,
    PressesToward,
    ReconcileEuodiaAndSyntyche,
    Recovered,
    RighteousnessThroughFaith,
    SendsBack,
    Servant,
    TakesFormOf,
    Timothy,
    TribeOfBenjamin,
    ValueOthersAboveYourselves
);

pub fn chapter_1(w: &mut World) {
    w.pray(Paul, AboundingLoveAndDiscernment);
    w.mark(Paul, Imprisoned);
    w.link(PaulsImprisonment, Advances, Gospel);
    w.mark(FellowBelievers, EmboldenedToSpeak);
    w.command(Paul, LiveWorthyOfTheGospel);
}

pub fn chapter_2(w: &mut World) {
    w.command(Paul, ValueOthersAboveYourselves);
    w.link(Jesus, TakesFormOf, Servant);
    w.mark(Jesus, ObedientToDeath);
    w.link(God, Exalts, Jesus);
    w.link(Paul, HopesToSend, Timothy);
    w.mark(Epaphroditus, GravelyIll);
    w.unmark(Epaphroditus, GravelyIll);
    w.mark(Epaphroditus, Recovered);
    w.link(Paul, SendsBack, Epaphroditus);
}

pub fn chapter_3(w: &mut World) {
    w.link(Paul, DescendsFrom, TribeOfBenjamin);
    w.link(Paul, CountsAsLoss, FormerPrivileges);
    w.teach(Paul, RighteousnessThroughFaith);
    w.link(Paul, PressesToward, HeavenlyCalling);
    w.link(Believers, CitizenshipIn, Heaven);
}

pub fn chapter_4(w: &mut World) {
    w.command(Paul, ReconcileEuodiaAndSyntyche);
    w.command(Paul, BringRequestsWithThanksgiving);
    w.teach(Paul, ContentmentAmidNeedAndPlenty);
    w.give(Philippians, Paul, MaterialSupport);
    w.link(Epaphroditus, Delivers, PhilippiansGift);
    w.pray(Paul, GraceForPhilippians);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epaphroditus_recovers_and_paul_sends_him_home() {
        let mut world = World::default();
        chapter_2(&mut world);

        assert!(
            world
                .events()
                .contains(&Event::Marked(Epaphroditus, GravelyIll))
        );
        assert!(!world.has(Epaphroditus, GravelyIll));
        assert!(world.has(Epaphroditus, Recovered));
        assert!(world.related(Paul, SendsBack, Epaphroditus));
    }
}
