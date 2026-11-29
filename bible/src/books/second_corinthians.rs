use scripture_core::prelude::*;

entities!(
    AfflictedApostles,
    AfflictedByThorn,
    Apostles,
    ApostlesWithReconciliation,
    ApostolicAuthority,
    AppealsBy,
    AvoidUnequalYoking,
    BeReconciledToGod,
    Believers,
    BoastWithinGivenBounds,
    BoastsIn,
    BountifulHarvest,
    BountifulSowing,
    BringThoughtsIntoObedience,
    BrothersAhead,
    BuildingUp,
    CanComfort,
    CarriedIn,
    ChristsGentleness,
    ComfortedBelievers,
    Comforts,
    ComparedTo,
    CompleteTheGift,
    CorinthianCollection,
    CorinthianRestoration,
    Corinthians,
    CorinthiansResponse,
    DamascusInABasket,
    DangerFromFalseApostles,
    EarthenVessels,
    EarthlyTent,
    Endured,
    Entrusts,
    EquityThroughSharing,
    EscapedFrom,
    EternalGlory,
    ExamineYourFaith,
    Explains,
    FellowshipOfHolySpirit,
    ForgiveAndComfortTheDisciplinedPerson,
    FragranceOfChrist,
    FutureLife,
    GenerousAmidPoverty,
    GiveFreely,
    GivingAccordingToMeans,
    God,
    GodlySorrow,
    GodsPromises,
    GospelTreasure,
    GraceSufficientInWeakness,
    Guarantees,
    Hardships,
    HolySpirit,
    HumanHearts,
    IntendedFor,
    JudgmentSeatOfChrist,
    LeadsTo,
    LetterOfChrist,
    LivingGod,
    Macedonia,
    MacedonianChurches,
    ManInChrist,
    MortalBody,
    NewCovenantMinistry,
    NewCreationInChrist,
    OpenYourHearts,
    OthersInDistress,
    Oversees,
    Paul,
    Persecuted,
    Persevering,
    Plans,
    PostponedVisit,
    Produces,
    ReceiveGraceFruitfully,
    RejoicingOverCorinth,
    ReliefForSaints,
    RemovalOfThorn,
    Removes,
    RenounceDeception,
    Repentance,
    RequestsForThornsRemoval,
    SeekPeace,
    Sends,
    Tears,
    TempleOf,
    TemporaryAffliction,
    ThanksgivingToGod,
    ThirdHeaven,
    ThirdVisitToCorinth,
    TimesBeatenWithRods,
    TimesShipwrecked,
    Titus,
    Troas,
    TurningToTheLord,
    Veil,
    Weakness,
    WritesOn,
    WroteWith,
    Yields
);

pub fn chapter_1(w: &mut World) {
    w.praise(Paul, God);
    w.link(God, Comforts, AfflictedApostles);
    w.link(ComfortedBelievers, CanComfort, OthersInDistress);
    w.link(Paul, Explains, PostponedVisit);
    w.link(HolySpirit, Guarantees, GodsPromises);
}

pub fn chapter_2(w: &mut World) {
    w.link(Paul, WroteWith, Tears);
    w.command(Paul, ForgiveAndComfortTheDisciplinedPerson);
    w.move_to(Paul, Troas);
    w.move_to(Paul, Macedonia);
    w.link(Apostles, ComparedTo, FragranceOfChrist);
}

pub fn chapter_3(w: &mut World) {
    w.link(Corinthians, ComparedTo, LetterOfChrist);
    w.link(HolySpirit, WritesOn, HumanHearts);
    w.teach(Paul, NewCovenantMinistry);
    w.link(TurningToTheLord, Removes, Veil);
}

pub fn chapter_4(w: &mut World) {
    w.command(Paul, RenounceDeception);
    w.link(GospelTreasure, CarriedIn, EarthenVessels);
    w.mark(Apostles, Persecuted);
    w.mark(Apostles, Persevering);
    w.link(TemporaryAffliction, LeadsTo, EternalGlory);
}

pub fn chapter_5(w: &mut World) {
    w.link(MortalBody, ComparedTo, EarthlyTent);
    w.link(HolySpirit, Guarantees, FutureLife);
    w.teach(Paul, JudgmentSeatOfChrist);
    w.teach(Paul, NewCreationInChrist);
    w.link(God, Entrusts, ApostlesWithReconciliation);
    w.command(Paul, BeReconciledToGod);
}

pub fn chapter_6(w: &mut World) {
    w.command(Paul, ReceiveGraceFruitfully);
    w.link(Apostles, Endured, Hardships);
    w.command(Paul, OpenYourHearts);
    w.command(Paul, AvoidUnequalYoking);
    w.link(Believers, TempleOf, LivingGod);
}

pub fn chapter_7(w: &mut World) {
    w.move_to(Titus, Macedonia);
    w.link(Titus, Comforts, Paul);
    w.link(CorinthiansResponse, Comforts, Titus);
    w.link(GodlySorrow, Produces, Repentance);
    w.mark(Paul, RejoicingOverCorinth);
}

pub fn chapter_8(w: &mut World) {
    w.mark(MacedonianChurches, GenerousAmidPoverty);
    w.link(Titus, Oversees, CorinthianCollection);
    w.command(Paul, CompleteTheGift);
    w.teach(Paul, GivingAccordingToMeans);
    w.teach(Paul, EquityThroughSharing);
}

pub fn chapter_9(w: &mut World) {
    w.link(Paul, Sends, BrothersAhead);
    w.command(Paul, GiveFreely);
    w.link(BountifulSowing, Yields, BountifulHarvest);
    w.link(ReliefForSaints, Produces, ThanksgivingToGod);
    w.praise(Paul, God);
}

pub fn chapter_10(w: &mut World) {
    w.link(Paul, AppealsBy, ChristsGentleness);
    w.command(Paul, BringThoughtsIntoObedience);
    w.link(ApostolicAuthority, IntendedFor, BuildingUp);
    w.teach(Paul, BoastWithinGivenBounds);
}

pub fn chapter_11(w: &mut World) {
    w.lament(Paul, DangerFromFalseApostles);
    w.count(Paul, TimesShipwrecked, 3);
    w.count(Paul, TimesBeatenWithRods, 3);
    w.link(Paul, EscapedFrom, DamascusInABasket);
    w.link(Paul, BoastsIn, Weakness);
}

pub fn chapter_12(w: &mut World) {
    w.vision(ManInChrist, ThirdHeaven);
    w.mark(Paul, AfflictedByThorn);
    w.count(Paul, RequestsForThornsRemoval, 3);
    w.pray(Paul, RemovalOfThorn);
    w.teach(Paul, GraceSufficientInWeakness);
    w.link(Paul, Plans, ThirdVisitToCorinth);
}

pub fn chapter_13(w: &mut World) {
    w.link(Paul, Plans, ThirdVisitToCorinth);
    w.command(Paul, ExamineYourFaith);
    w.pray(Paul, CorinthianRestoration);
    w.command(Paul, SeekPeace);
    w.pray(Paul, FellowshipOfHolySpirit);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paul_still_has_the_thorn_after_three_pleas_for_relief() {
        let mut world = World::default();
        chapter_12(&mut world);

        assert_eq!(world.quantity(Paul, RequestsForThornsRemoval), Some(3));
        assert!(world.expressed(Paul, Expression::Prayer, RemovalOfThorn));
        assert!(world.has(Paul, AfflictedByThorn));
        assert!(world.expressed(Paul, Expression::Teaching, GraceSufficientInWeakness));
    }
}
