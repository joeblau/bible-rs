use scripture_core::prelude::*;

entities!(
    Angry,
    CastLotsFor,
    CompassionForNinevehAndItsAnimals,
    DaysInFish,
    DaysUntilAnnouncedJudgment,
    DeliveranceFromTheDeep,
    DryLand,
    EastOfNineveh,
    Fasting,
    God,
    GreatFish,
    Jonah,
    Joppa,
    Nineveh,
    ProclaimAgainstNineveh,
    Sailors,
    Sea,
    ShadePlant,
    Shelters,
    ShipBoundForTarshish,
    Spared,
    Stormy,
    TurningFromViolence,
    Withered
);

pub fn chapter_1(w: &mut World) {
    w.command(God, ProclaimAgainstNineveh);
    w.move_to(Jonah, Joppa);
    w.move_to(Jonah, ShipBoundForTarshish);
    w.mark(Sea, Stormy);
    w.link(Sailors, CastLotsFor, Jonah);
    w.move_to(Jonah, Sea);
    w.unmark(Sea, Stormy);
    w.move_to(Jonah, GreatFish);
    w.count(Jonah, DaysInFish, 3);
}

pub fn chapter_2(w: &mut World) {
    w.move_to(Jonah, GreatFish);
    w.pray(Jonah, DeliveranceFromTheDeep);
    w.praise(Jonah, God);
    w.move_to(Jonah, DryLand);
}

pub fn chapter_3(w: &mut World) {
    w.command(God, ProclaimAgainstNineveh);
    w.move_to(Jonah, Nineveh);
    w.count(Nineveh, DaysUntilAnnouncedJudgment, 40);
    w.mark(Nineveh, Fasting);
    w.mark(Nineveh, TurningFromViolence);
    if w.has(Nineveh, TurningFromViolence) {
        w.mark(Nineveh, Spared);
    }
}

pub fn chapter_4(w: &mut World) {
    w.mark(Jonah, Angry);
    w.move_to(Jonah, EastOfNineveh);
    w.create(God, ShadePlant);
    w.link(ShadePlant, Shelters, Jonah);
    w.mark(ShadePlant, Withered);
    w.unlink(ShadePlant, Shelters, Jonah);
    w.teach(God, CompassionForNinevehAndItsAnimals);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jonah_reaches_nineveh_after_his_deliverance_and_the_city_is_spared() {
        let mut world = World::default();
        chapter_1(&mut world);
        assert!(world.located(Jonah, GreatFish));
        chapter_2(&mut world);
        assert!(world.located(Jonah, DryLand));
        chapter_3(&mut world);
        assert!(world.located(Jonah, Nineveh));
        assert_eq!(
            world.quantity(Nineveh, DaysUntilAnnouncedJudgment),
            Some(40)
        );
        assert!(world.has(Nineveh, Spared));
    }
}
