use scripture_core::prelude::*;

entities!(
    BuildOneAnotherUpInFaith,
    ContendForTheFaith,
    DevilOverMosesBody,
    DisputesWith,
    Distort,
    God,
    Grace,
    Intruders,
    Jude,
    Michael,
    ShowMercyToDoubters
);

pub fn chapter_1(w: &mut World) {
    w.command(Jude, ContendForTheFaith);
    w.link(Intruders, Distort, Grace);
    w.link(Michael, DisputesWith, DevilOverMosesBody);
    w.command(Jude, BuildOneAnotherUpInFaith);
    w.command(Jude, ShowMercyToDoubters);
    w.praise(Jude, God);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jude_pairs_contending_for_faith_with_mercy_to_doubters() {
        let mut world = World::default();
        chapter_1(&mut world);
        assert!(world.expressed(Jude, Expression::Command, ContendForTheFaith));
        assert!(world.expressed(Jude, Expression::Command, ShowMercyToDoubters));
    }
}
