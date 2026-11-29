use scripture_core::prelude::*;

entities!(
    Addresses,
    Commends,
    Demetrius,
    Diotrephes,
    Elder,
    Excludes,
    Gaius,
    HospitableToTravelingBelievers,
    ImitateWhatIsGood,
    Rejects,
    ThoseWelcomingTheBrothers,
);

pub fn chapter_1(w: &mut World) {
    w.link(Elder, Addresses, Gaius);
    w.mark(Gaius, HospitableToTravelingBelievers);
    w.link(Diotrephes, Rejects, Elder);
    w.link(Diotrephes, Excludes, ThoseWelcomingTheBrothers);
    w.command(Elder, ImitateWhatIsGood);
    w.link(Elder, Commends, Demetrius);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaius_welcomes_travelers_and_diotrephes_excludes_their_hosts() {
        let mut world = World::default();
        chapter_1(&mut world);
        assert!(world.has(Gaius, HospitableToTravelingBelievers));
        assert!(world.related(Diotrephes, Excludes, ThoseWelcomingTheBrothers));
    }
}
