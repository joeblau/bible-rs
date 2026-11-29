use scripture_core::prelude::*;

entities!(
    ConsecrateFast,
    ConsumedByLocusts,
    Crops,
    God,
    GrainAndWineLost,
    Israel,
    Joel,
    JudgesForScatteringHisPeople,
    Nations,
    OffersRefugeTo,
    OutpouringOfSpiritOnAllFlesh,
    ReliefFromDrought,
    RestorationOfHarvest,
    ReturnWithWholeHeart,
    SoundAlarmOnZion,
    SpringFromTemple,
    SummonedForJudgmentAt,
    ValleyOfJehoshaphat
);

pub fn chapter_1(w: &mut World) {
    w.mark(Crops, ConsumedByLocusts);
    w.lament(Joel, GrainAndWineLost);
    w.command(Joel, ConsecrateFast);
    w.pray(Joel, ReliefFromDrought);
}

pub fn chapter_2(w: &mut World) {
    w.command(Joel, SoundAlarmOnZion);
    w.command(Joel, ReturnWithWholeHeart);
    w.promise(God, RestorationOfHarvest);
    w.promise(God, OutpouringOfSpiritOnAllFlesh);
}

pub fn chapter_3(w: &mut World) {
    w.link(Nations, SummonedForJudgmentAt, ValleyOfJehoshaphat);
    w.link(God, JudgesForScatteringHisPeople, Nations);
    w.link(God, OffersRefugeTo, Israel);
    w.promise(God, SpringFromTemple);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joel_calls_for_return_and_god_promises_harvest_and_spirit() {
        let mut world = World::default();
        chapter_2(&mut world);

        assert!(world.expressed(Joel, Expression::Command, ReturnWithWholeHeart));
        assert!(world.expressed(God, Expression::Promise, RestorationOfHarvest));
        assert!(world.expressed(God, Expression::Promise, OutpouringOfSpiritOnAllFlesh));
    }
}
