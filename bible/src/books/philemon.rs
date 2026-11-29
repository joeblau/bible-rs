use scripture_core::prelude::*;

entities!(
    AcceptsLiabilityFor,
    AppealsTo,
    Hosts,
    HouseChurch,
    Imprisoned,
    Onesimus,
    OwesPhilemon,
    Paul,
    Philemon,
    RegardsAsBrother,
    RepaymentOfAnyDebtOfOnesimus,
    RequestsGuestRoomFrom,
    SendsBack,
    WelcomeOnesimusAsYouWouldWelcomeMe,
);

pub fn chapter_1(w: &mut World) {
    w.mark(Paul, Imprisoned);
    w.link(Philemon, Hosts, HouseChurch);
    w.link(Paul, SendsBack, Onesimus);
    w.link(Paul, RegardsAsBrother, Onesimus);
    w.link(Paul, AppealsTo, Philemon);
    w.teach(Paul, WelcomeOnesimusAsYouWouldWelcomeMe);
    w.promise(Paul, RepaymentOfAnyDebtOfOnesimus);
    if w.has(Onesimus, OwesPhilemon) {
        w.link(Paul, AcceptsLiabilityFor, Onesimus);
    }
    w.link(Paul, RequestsGuestRoomFrom, Philemon);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paul_accepts_liability_only_when_onesimus_owes_philemon() {
        let mut world = World::default();
        chapter_1(&mut world);
        assert!(world.expressed(Paul, Expression::Promise, RepaymentOfAnyDebtOfOnesimus));
        assert!(!world.related(Paul, AcceptsLiabilityFor, Onesimus));

        world.mark(Onesimus, OwesPhilemon);
        chapter_1(&mut world);
        assert!(world.related(Paul, AcceptsLiabilityFor, Onesimus));
    }
}
