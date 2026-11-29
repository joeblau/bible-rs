use scripture_core::prelude::*;

entities!(
    CannotSilence,
    Chaldeans,
    CropFailure,
    DivineMarchFromTeman,
    Exploiters,
    Face,
    God,
    Habakkuk,
    HabakkuksJoy,
    Raises,
    RememberMercyInWrath,
    RighteousLiveByFaithfulness,
    ViolenceAndParalyzedLaw,
    Watchpost,
    WhyTolerateTreacherousConquerors,
    WoesForPlunder,
    WriteTheVisionPlainly
);

pub fn chapter_1(w: &mut World) {
    w.lament(Habakkuk, ViolenceAndParalyzedLaw);
    w.link(God, Raises, Chaldeans);
    w.pray(Habakkuk, WhyTolerateTreacherousConquerors);
}

pub fn chapter_2(w: &mut World) {
    w.move_to(Habakkuk, Watchpost);
    w.command(God, WriteTheVisionPlainly);
    w.teach(God, RighteousLiveByFaithfulness);
    w.link(Exploiters, Face, WoesForPlunder);
}

pub fn chapter_3(w: &mut World) {
    w.pray(Habakkuk, RememberMercyInWrath);
    w.vision(Habakkuk, DivineMarchFromTeman);
    w.link(CropFailure, CannotSilence, HabakkuksJoy);
    w.praise(Habakkuk, God);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn habakkuk_praises_god_despite_crop_failure() {
        let mut world = World::default();
        chapter_3(&mut world);

        assert!(world.expressed(Habakkuk, Expression::Prayer, RememberMercyInWrath));
        assert!(world.related(CropFailure, CannotSilence, HabakkuksJoy));
        assert!(world.expressed(Habakkuk, Expression::Praise, God));
    }
}
