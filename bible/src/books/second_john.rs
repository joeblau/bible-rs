use scripture_core::prelude::*;

entities!(
    Addresses,
    Elder,
    ElectLadyAndHerChildren,
    HopesToVisit,
    LoveOneAnother,
    RefuseHospitalityToDeceivers,
    RejoicingAtChildrenWalkingInTruth,
    WalkInTheCommandments,
);

pub fn chapter_1(w: &mut World) {
    w.link(Elder, Addresses, ElectLadyAndHerChildren);
    w.mark(Elder, RejoicingAtChildrenWalkingInTruth);
    w.command(Elder, LoveOneAnother);
    w.command(Elder, WalkInTheCommandments);
    w.command(Elder, RefuseHospitalityToDeceivers);
    w.link(Elder, HopesToVisit, ElectLadyAndHerChildren);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_elder_addresses_the_family_he_hopes_to_visit() {
        let mut world = World::default();
        chapter_1(&mut world);
        assert!(world.related(Elder, Addresses, ElectLadyAndHerChildren));
        assert!(world.related(Elder, HopesToVisit, ElectLadyAndHerChildren));
        assert!(world.has(Elder, RejoicingAtChildrenWalkingInTruth));
    }
}
