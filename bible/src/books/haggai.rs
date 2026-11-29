use scripture_core::prelude::*;

entities!(
    BlessingFromThisDay,
    ComparedInPromiseTo,
    ConsiderYourWays,
    ContactWithHolinessDoesNotConsecrateOtherFood,
    God,
    GreaterGloryForThisHouse,
    Haggai,
    JoshuaSonOfJehozadak,
    LiesIn,
    RebuildTemple,
    RemnantOfJudah,
    Ruins,
    SignetRing,
    TakeCourageAndWork,
    Temple,
    WorkingOnTemple,
    Zerubbabel
);

pub fn chapter_1(w: &mut World) {
    w.link(Temple, LiesIn, Ruins);
    w.command(Haggai, ConsiderYourWays);
    w.command(God, RebuildTemple);
    for worker in [Zerubbabel, JoshuaSonOfJehozadak, RemnantOfJudah] {
        w.mark(worker, WorkingOnTemple);
    }
}

pub fn chapter_2(w: &mut World) {
    w.command(God, TakeCourageAndWork);
    w.promise(God, GreaterGloryForThisHouse);
    w.teach(Haggai, ContactWithHolinessDoesNotConsecrateOtherFood);
    w.promise(God, BlessingFromThisDay);
    w.link(Zerubbabel, ComparedInPromiseTo, SignetRing);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaders_and_remnant_take_up_the_temple_work() {
        let mut world = World::default();
        chapter_1(&mut world);

        assert!(world.expressed(God, Expression::Command, RebuildTemple));
        for worker in [Zerubbabel, JoshuaSonOfJehozadak, RemnantOfJudah] {
            assert!(world.has(worker, WorkingOnTemple));
        }
    }
}
