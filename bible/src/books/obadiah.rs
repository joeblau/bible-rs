use scripture_core::prelude::*;

entities!(
    BlocksFugitivesAt,
    Crossroads,
    DeedsReturnUponTheDoer,
    DeliveranceOnZion,
    Edom,
    GloatsOver,
    God,
    JerusalemsFall,
    MountainStrongholds,
    Obadiah,
    TrustsIn
);

pub fn chapter_1(w: &mut World) {
    w.link(Edom, TrustsIn, MountainStrongholds);
    w.link(Edom, GloatsOver, JerusalemsFall);
    w.link(Edom, BlocksFugitivesAt, Crossroads);
    w.teach(Obadiah, DeedsReturnUponTheDoer);
    w.promise(God, DeliveranceOnZion);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edom_blocks_the_fugitives_and_zion_receives_a_promise_of_deliverance() {
        let mut world = World::default();
        chapter_1(&mut world);

        assert!(world.related(Edom, GloatsOver, JerusalemsFall));
        assert!(world.related(Edom, BlocksFugitivesAt, Crossroads));
        assert!(world.expressed(God, Expression::Promise, DeliveranceOnZion));
    }
}
