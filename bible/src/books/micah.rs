use scripture_core::prelude::*;

entities!(
    Accept,
    Bethlehem,
    Bribes,
    CallsAsWitnesses,
    CastsSinsInto,
    DaughterOfZion,
    DewFromGod,
    Divination,
    DoJustice,
    ExileInBabylon,
    Faces,
    FamilyInheritances,
    GatheringOfJacobsRemnant,
    GatheringOfTheLameAndDisplaced,
    God,
    Jerusalem,
    Judges,
    JudgmentOnSamariaAndJerusalem,
    LandGrabbers,
    LikenedTo,
    LoveMercy,
    Micah,
    Mountains,
    Nations,
    Opposes,
    PlowingLikeAField,
    PromisedBirthplaceOf,
    Prophets,
    RemnantOfJacob,
    Ruin,
    RulerOfIsrael,
    Samaria,
    SeaDepths,
    SeekInstructionAt,
    Seize,
    Sell,
    ShepherdRulerAndPeace,
    ShepherdYourPeople,
    VanishingOfTheFaithful,
    WaitsFor,
    WalkHumblyWithGod,
    WeaponsTurnedIntoFarmTools,
    WoundReachingJudah,
    Zion
);

pub fn chapter_1(w: &mut World) {
    w.vision(Micah, JudgmentOnSamariaAndJerusalem);
    w.lament(Micah, WoundReachingJudah);
    w.link(Samaria, Faces, Ruin);
}

pub fn chapter_2(w: &mut World) {
    w.link(LandGrabbers, Seize, FamilyInheritances);
    w.link(God, Opposes, LandGrabbers);
    w.promise(God, GatheringOfJacobsRemnant);
}

pub fn chapter_3(w: &mut World) {
    w.link(Judges, Accept, Bribes);
    w.link(Prophets, Sell, Divination);
    w.link(Jerusalem, Faces, PlowingLikeAField);
}

pub fn chapter_4(w: &mut World) {
    w.link(Nations, SeekInstructionAt, Zion);
    w.promise(God, WeaponsTurnedIntoFarmTools);
    w.promise(God, GatheringOfTheLameAndDisplaced);
    w.link(DaughterOfZion, Faces, ExileInBabylon);
}

pub fn chapter_5(w: &mut World) {
    w.link(Bethlehem, PromisedBirthplaceOf, RulerOfIsrael);
    w.promise(God, ShepherdRulerAndPeace);
    w.link(RemnantOfJacob, LikenedTo, DewFromGod);
}

pub fn chapter_6(w: &mut World) {
    w.link(God, CallsAsWitnesses, Mountains);
    w.teach(Micah, DoJustice);
    w.teach(Micah, LoveMercy);
    w.teach(Micah, WalkHumblyWithGod);
}

pub fn chapter_7(w: &mut World) {
    w.lament(Micah, VanishingOfTheFaithful);
    w.link(Micah, WaitsFor, God);
    w.pray(Micah, ShepherdYourPeople);
    w.praise(Micah, God);
    w.link(God, CastsSinsInto, SeaDepths);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zion_becomes_a_place_of_instruction_with_a_promise_of_peace() {
        let mut world = World::default();
        chapter_4(&mut world);

        assert!(world.related(Nations, SeekInstructionAt, Zion));
        assert!(world.expressed(God, Expression::Promise, WeaponsTurnedIntoFarmTools));
        assert!(world.expressed(God, Expression::Promise, GatheringOfTheLameAndDisplaced));
    }
}
