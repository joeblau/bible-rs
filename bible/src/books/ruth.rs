use scripture_core::prelude::*;

entities!(
    AsksRedemptionFrom,
    BarleyHarvestBeginning,
    Bethlehem,
    BethlehemGate,
    Boaz,
    BoazsGiftToRuth,
    CaresFor,
    Chilion,
    ChoosesWorshipOf,
    David,
    DeclinedRedemption,
    EldersPresent,
    Elimelech,
    ElimelechsProperty,
    EphahsOfBarleyGleaned,
    FamilyRedeemer,
    Famine,
    FatherOf,
    FieldOfBoaz,
    GleansIn,
    God,
    HerPeopleInMoab,
    IdentifiesBoazAs,
    Jesse,
    LeftoverMeal,
    Mahlon,
    MarriedTo,
    MeasuresOfBarley,
    Moab,
    MotherOf,
    Naomi,
    NearerKinsman,
    Obed,
    Orpah,
    PledgesLoyaltyTo,
    ProtectRuthWhileGleaning,
    Redeems,
    RedemptionIfNearerRelativeDeclines,
    RoastedGrain,
    Ruth,
    ThreshingFloor,
    WitnessingElders
);

pub fn chapter_1(w: &mut World) {
    w.mark(Bethlehem, Famine);
    for person in [Elimelech, Naomi, Mahlon, Chilion] {
        w.move_to(person, Moab);
    }
    w.die(Elimelech);
    w.link(Ruth, MarriedTo, Mahlon);
    w.link(Orpah, MarriedTo, Chilion);
    w.die(Mahlon);
    w.die(Chilion);
    w.move_to(Orpah, HerPeopleInMoab);
    w.link(Ruth, PledgesLoyaltyTo, Naomi);
    w.link(Ruth, ChoosesWorshipOf, God);
    for woman in [Naomi, Ruth] {
        w.move_to(woman, Bethlehem);
    }
    w.mark(Bethlehem, BarleyHarvestBeginning);
}

pub fn chapter_2(w: &mut World) {
    w.move_to(Ruth, FieldOfBoaz);
    w.link(Ruth, GleansIn, FieldOfBoaz);
    w.command(Boaz, ProtectRuthWhileGleaning);
    w.give(Boaz, Ruth, RoastedGrain);
    w.count(Ruth, EphahsOfBarleyGleaned, 1);
    w.give(Ruth, Naomi, LeftoverMeal);
    w.link(Naomi, IdentifiesBoazAs, FamilyRedeemer);
}

pub fn chapter_3(w: &mut World) {
    w.move_to(Ruth, ThreshingFloor);
    w.link(Ruth, AsksRedemptionFrom, Boaz);
    w.promise(Boaz, RedemptionIfNearerRelativeDeclines);
    w.count(BoazsGiftToRuth, MeasuresOfBarley, 6);
    w.give(Boaz, Ruth, BoazsGiftToRuth);
    w.move_to(Ruth, Bethlehem);
}

pub fn chapter_4(w: &mut World) {
    w.move_to(Boaz, BethlehemGate);
    w.count(WitnessingElders, EldersPresent, 10);
    w.mark(NearerKinsman, DeclinedRedemption);
    if w.has(NearerKinsman, DeclinedRedemption) {
        w.link(Boaz, Redeems, ElimelechsProperty);
        w.link(Boaz, MarriedTo, Ruth);
    }
    w.link(Ruth, MotherOf, Obed);
    w.link(Boaz, FatherOf, Obed);
    w.link(Naomi, CaresFor, Obed);
    w.link(Obed, FatherOf, Jesse);
    w.link(Jesse, FatherOf, David);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boaz_fulfills_his_promise_after_the_nearer_kinsman_declines() {
        let mut world = World::default();
        chapter_3(&mut world);
        assert!(world.expressed(
            Boaz,
            Expression::Promise,
            RedemptionIfNearerRelativeDeclines
        ));
        assert!(!world.related(Boaz, Redeems, ElimelechsProperty));
        chapter_4(&mut world);
        assert!(world.has(NearerKinsman, DeclinedRedemption));
        assert!(world.related(Boaz, Redeems, ElimelechsProperty));
        assert!(world.related(Boaz, MarriedTo, Ruth));
    }
}
