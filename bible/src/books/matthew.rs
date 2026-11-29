use scripture_core::prelude::*;

entities!(
    Abraham,
    AfflictedBoy,
    Andrew,
    AngelAnnouncingJesusBirth,
    Anointed,
    AppearedTo,
    Arrested,
    AuthorityOverUncleanSpirits,
    BaptizeAndTeach,
    Baptized,
    Barabbas,
    BasketsOfLeftovers,
    Beatitudes,
    BelovedSonOf,
    Bethlehem,
    Betrayed,
    BleedingWoman,
    Blessed,
    BlessedBread,
    Blindness,
    Bread,
    Buried,
    CaesareaPhilippiRegion,
    Calm,
    Calmed,
    CanaaniteWomansDaughter,
    Capernaum,
    CapernaumParalytic,
    CenturionsServant,
    ChiefPriests,
    Children,
    ComingOfTheSonOfMan,
    Commended,
    ConfessedAsMessiah,
    CostOfDiscipleship,
    Crowd,
    Cup,
    David,
    DavidCallsMessiahLord,
    DaysOfFasting,
    DefilementFromTheHeart,
    Delivered,
    DemonPossession,
    DenialsOfJesus,
    DescendedFrom,
    DestructionOfTheTemple,
    DifficultyOfRichEnteringKingdom,
    Disciples,
    Egypt,
    ElevenDisciples,
    Elijah,
    Empty,
    EntrustedTalents,
    ExamineYourOwnFaults,
    Expelled,
    FamilyWhoDoGodsWill,
    FathersWill,
    Fever,
    FigTree,
    Fish,
    Follows,
    ForgiveOthers,
    Forgiven,
    Frankincense,
    FulfillmentOfTheLaw,
    GalileeMountain,
    Gethsemane,
    GiveFreely,
    GiveInSecret,
    GoToLostSheepOfIsrael,
    God,
    Gold,
    Golgotha,
    GreatnessThroughHumility,
    GreatnessThroughService,
    Grieved,
    Hemorrhage,
    HiddenTreasureAndPearl,
    HighMountain,
    HumbleYourselves,
    Hungry,
    Imprisoned,
    JamesSonOfZebedee,
    JerichoRoad,
    Jerusalem,
    JerusalemsRefusal,
    Jesus,
    JohnSonOfZebedee,
    JohnTheBaptist,
    JohnTheBaptistsDisciples,
    JordanRiver,
    JosephOfArimathea,
    JosephOfNazareth,
    JosephsTomb,
    JudasIscariot,
    JudeaBeyondJordan,
    JudeanWilderness,
    JusticeMercyAndFaithfulness,
    KeepWatch,
    KeysOfTheKingdom,
    KingdomDividedAgainstItself,
    KingdomOfHeavenAtHand,
    KnowTeachersByTheirFruit,
    LaborersInTheVineyard,
    LeavenOfThePhariseesAndSadducees,
    Leprosy,
    Loaves,
    LordsPrayer,
    LoveGod,
    LoveYourEnemies,
    LoveYourNeighbor,
    Magi,
    MakeDisciplesOfAllNations,
    ManWithLeprosy,
    ManWithWitheredHand,
    MarriageAndDivorce,
    MarriedTo,
    Mary,
    MaryMagdalene,
    Matthew,
    Members,
    MenFed,
    MercyOnTheSabbath,
    Moses,
    MotherOf,
    MountOfOlives,
    Mountainside,
    MustardSeedAndLeaven,
    Myrrh,
    NamedChild,
    NarrowGate,
    Nazareth,
    OtherMary,
    ParableOfTheLostSheep,
    ParableOfTheNet,
    ParableOfTheSower,
    ParableOfTheTenantFarmers,
    ParableOfTheTwoSons,
    ParableOfTheUnforgivingServant,
    ParableOfTheWeddingBanquet,
    ParableOfTheWeeds,
    Paralysis,
    PayTempleTaxWithCoinFromFish,
    Peter,
    PetersMotherInLaw,
    Pharisees,
    PlottedAgainst,
    PrayForHarvestWorkers,
    PresenceUntilEndOfAge,
    Questioned,
    Raised,
    ReconcileWithYourBrother,
    RejectedInHometown,
    Released,
    RepeatedForgiveness,
    Repentance,
    Rescued,
    ResistedTemptation,
    RestForTheBurdened,
    ResurrectionAfterSuffering,
    ResurrectionOfTheDead,
    RichYoungMan,
    RulersDaughter,
    SaltAndLight,
    Satisfied,
    SeaOfGalilee,
    Sealed,
    SeekReconciliation,
    SeekTheKingdomFirst,
    SellPossessionsAndGiveToPoor,
    Sent,
    ServingTheLeast,
    SheepAndGoats,
    SignOfJonah,
    SignsOfComingTrouble,
    SilverCoins,
    SpiritDescendingLikeDove,
    SpokeWith,
    Stormy,
    TakeUpYourCross,
    TaxesAndGodsClaims,
    Temple,
    TempleCurtain,
    TempleTraders,
    TenBridesmaids,
    Torn,
    Transfigured,
    TreasureInHeaven,
    TreatOthersAsYouWishToBeTreated,
    TwelveApostles,
    TwoBlindMen,
    TwoMenAmongTombs,
    TwoMenOutsideJericho,
    UnrepentantCities,
    WalkingOnWater,
    WarningToFlee,
    WelcomingJesus,
    Wilderness,
    WiseAndFoolishBuilders,
    Withered,
    WitheredHand,
    WoesAgainstHypocrisy,
    WomanAtBethany,
);

pub fn chapter_1(w: &mut World) {
    for ancestor in [Abraham, David] {
        w.link(Jesus, DescendedFrom, ancestor);
    }
    w.link(JosephOfNazareth, MarriedTo, Mary);
    w.vision(JosephOfNazareth, AngelAnnouncingJesusBirth);
    w.link(Mary, MotherOf, Jesus);
    w.link(JosephOfNazareth, NamedChild, Jesus);
}

pub fn chapter_2(w: &mut World) {
    w.move_to(Magi, Jerusalem);
    w.move_to(Magi, Bethlehem);
    for gift in [Gold, Frankincense, Myrrh] {
        w.give(Magi, Jesus, gift);
    }
    w.vision(JosephOfNazareth, WarningToFlee);
    for person in [Jesus, Mary, JosephOfNazareth] {
        w.move_to(person, Egypt);
    }
    for person in [Jesus, Mary, JosephOfNazareth] {
        w.move_to(person, Nazareth);
    }
}

pub fn chapter_3(w: &mut World) {
    w.move_to(JohnTheBaptist, JudeanWilderness);
    w.teach(JohnTheBaptist, Repentance);
    w.move_to(Jesus, JordanRiver);
    w.link(JohnTheBaptist, Baptized, Jesus);
    w.vision(Jesus, SpiritDescendingLikeDove);
    w.link(Jesus, BelovedSonOf, God);
}

pub fn chapter_4(w: &mut World) {
    w.move_to(Jesus, Wilderness);
    w.count(Jesus, DaysOfFasting, 40);
    w.mark(Jesus, ResistedTemptation);
    w.move_to(Jesus, Capernaum);
    for person in [Peter, Andrew, JamesSonOfZebedee, JohnSonOfZebedee] {
        w.link(person, Follows, Jesus);
    }
    w.teach(Jesus, KingdomOfHeavenAtHand);
}

pub fn chapter_5(w: &mut World) {
    w.move_to(Jesus, Mountainside);
    w.teach(Jesus, Beatitudes);
    w.teach(Jesus, SaltAndLight);
    w.teach(Jesus, FulfillmentOfTheLaw);
    w.command(Jesus, ReconcileWithYourBrother);
    w.command(Jesus, LoveYourEnemies);
}

pub fn chapter_6(w: &mut World) {
    w.command(Jesus, GiveInSecret);
    w.teach(Jesus, LordsPrayer);
    w.command(Jesus, ForgiveOthers);
    w.teach(Jesus, TreasureInHeaven);
    w.command(Jesus, SeekTheKingdomFirst);
}

pub fn chapter_7(w: &mut World) {
    w.command(Jesus, ExamineYourOwnFaults);
    w.command(Jesus, TreatOthersAsYouWishToBeTreated);
    w.teach(Jesus, NarrowGate);
    w.teach(Jesus, KnowTeachersByTheirFruit);
    w.teach(Jesus, WiseAndFoolishBuilders);
}

pub fn chapter_8(w: &mut World) {
    w.mark(ManWithLeprosy, Leprosy);
    w.heal(Jesus, ManWithLeprosy, Leprosy);
    w.mark(CenturionsServant, Paralysis);
    w.heal(Jesus, CenturionsServant, Paralysis);
    w.mark(PetersMotherInLaw, Fever);
    w.heal(Jesus, PetersMotherInLaw, Fever);
    w.mark(SeaOfGalilee, Stormy);
    w.unmark(SeaOfGalilee, Stormy);
    w.mark(SeaOfGalilee, Calm);
    w.link(Jesus, Calmed, SeaOfGalilee);
    w.link(Jesus, Delivered, TwoMenAmongTombs);
}

pub fn chapter_9(w: &mut World) {
    w.mark(CapernaumParalytic, Forgiven);
    w.mark(CapernaumParalytic, Paralysis);
    w.heal(Jesus, CapernaumParalytic, Paralysis);
    w.link(Matthew, Follows, Jesus);
    w.mark(BleedingWoman, Hemorrhage);
    w.heal(Jesus, BleedingWoman, Hemorrhage);
    w.die(RulersDaughter);
    w.restore(RulersDaughter);
    w.link(Jesus, Raised, RulersDaughter);
    w.mark(TwoBlindMen, Blindness);
    w.heal(Jesus, TwoBlindMen, Blindness);
    w.command(Jesus, PrayForHarvestWorkers);
}

pub fn chapter_10(w: &mut World) {
    w.count(TwelveApostles, Members, 12);
    w.give(Jesus, TwelveApostles, AuthorityOverUncleanSpirits);
    w.link(Jesus, Sent, TwelveApostles);
    w.command(Jesus, GoToLostSheepOfIsrael);
    w.command(Jesus, GiveFreely);
    w.teach(Jesus, CostOfDiscipleship);
}

pub fn chapter_11(w: &mut World) {
    w.mark(JohnTheBaptist, Imprisoned);
    w.link(JohnTheBaptistsDisciples, Questioned, Jesus);
    w.link(Jesus, Commended, JohnTheBaptist);
    w.lament(Jesus, UnrepentantCities);
    w.promise(Jesus, RestForTheBurdened);
}

pub fn chapter_12(w: &mut World) {
    w.teach(Jesus, MercyOnTheSabbath);
    w.mark(ManWithWitheredHand, WitheredHand);
    w.heal(Jesus, ManWithWitheredHand, WitheredHand);
    w.link(Pharisees, PlottedAgainst, Jesus);
    w.teach(Jesus, KingdomDividedAgainstItself);
    w.teach(Jesus, SignOfJonah);
    w.teach(Jesus, FamilyWhoDoGodsWill);
}

pub fn chapter_13(w: &mut World) {
    w.teach(Jesus, ParableOfTheSower);
    w.teach(Jesus, ParableOfTheWeeds);
    w.teach(Jesus, MustardSeedAndLeaven);
    w.teach(Jesus, HiddenTreasureAndPearl);
    w.teach(Jesus, ParableOfTheNet);
    w.mark(Jesus, RejectedInHometown);
}

pub fn chapter_14(w: &mut World) {
    w.die(JohnTheBaptist);
    w.mark(Crowd, Hungry);
    w.count(Disciples, Loaves, 5);
    w.count(Disciples, Fish, 2);
    w.give(Jesus, Disciples, BlessedBread);
    w.give(Disciples, Crowd, BlessedBread);
    w.give(Jesus, Disciples, Fish);
    w.give(Disciples, Crowd, Fish);
    w.unmark(Crowd, Hungry);
    w.mark(Crowd, Satisfied);
    w.count(Crowd, MenFed, 5000);
    w.count(Disciples, BasketsOfLeftovers, 12);
    w.mark(Jesus, WalkingOnWater);
    w.link(Jesus, Rescued, Peter);
}

pub fn chapter_15(w: &mut World) {
    w.teach(Jesus, DefilementFromTheHeart);
    w.mark(CanaaniteWomansDaughter, DemonPossession);
    w.heal(Jesus, CanaaniteWomansDaughter, DemonPossession);
    w.mark(Crowd, Hungry);
    w.count(Disciples, Loaves, 7);
    w.give(Jesus, Disciples, BlessedBread);
    w.give(Disciples, Crowd, BlessedBread);
    w.give(Jesus, Disciples, Fish);
    w.give(Disciples, Crowd, Fish);
    w.unmark(Crowd, Hungry);
    w.mark(Crowd, Satisfied);
    w.count(Crowd, MenFed, 4000);
    w.count(Disciples, BasketsOfLeftovers, 7);
}

pub fn chapter_16(w: &mut World) {
    w.teach(Jesus, LeavenOfThePhariseesAndSadducees);
    w.move_to(Jesus, CaesareaPhilippiRegion);
    w.link(Peter, ConfessedAsMessiah, Jesus);
    w.promise(Jesus, KeysOfTheKingdom);
    w.promise(Jesus, ResurrectionAfterSuffering);
    w.command(Jesus, TakeUpYourCross);
}

pub fn chapter_17(w: &mut World) {
    for person in [Jesus, Peter, JamesSonOfZebedee, JohnSonOfZebedee] {
        w.move_to(person, HighMountain);
    }
    w.mark(Jesus, Transfigured);
    for person in [Moses, Elijah] {
        w.link(person, SpokeWith, Jesus);
    }
    w.mark(AfflictedBoy, DemonPossession);
    w.heal(Jesus, AfflictedBoy, DemonPossession);
    w.promise(Jesus, ResurrectionAfterSuffering);
    w.command(Jesus, PayTempleTaxWithCoinFromFish);
}

pub fn chapter_18(w: &mut World) {
    w.teach(Jesus, GreatnessThroughHumility);
    w.teach(Jesus, ParableOfTheLostSheep);
    w.command(Jesus, SeekReconciliation);
    w.teach(Jesus, RepeatedForgiveness);
    w.teach(Jesus, ParableOfTheUnforgivingServant);
}

pub fn chapter_19(w: &mut World) {
    w.move_to(Jesus, JudeaBeyondJordan);
    w.teach(Jesus, MarriageAndDivorce);
    w.link(Jesus, Blessed, Children);
    w.command(Jesus, SellPossessionsAndGiveToPoor);
    w.mark(RichYoungMan, Grieved);
    w.teach(Jesus, DifficultyOfRichEnteringKingdom);
}

pub fn chapter_20(w: &mut World) {
    w.teach(Jesus, LaborersInTheVineyard);
    w.promise(Jesus, ResurrectionAfterSuffering);
    w.teach(Jesus, GreatnessThroughService);
    w.move_to(Jesus, JerichoRoad);
    w.mark(TwoMenOutsideJericho, Blindness);
    w.heal(Jesus, TwoMenOutsideJericho, Blindness);
    w.link(TwoMenOutsideJericho, Follows, Jesus);
}

pub fn chapter_21(w: &mut World) {
    w.move_to(Jesus, Jerusalem);
    w.mark(Crowd, WelcomingJesus);
    w.move_to(Jesus, Temple);
    w.link(Jesus, Expelled, TempleTraders);
    w.mark(FigTree, Withered);
    w.teach(Jesus, ParableOfTheTwoSons);
    w.teach(Jesus, ParableOfTheTenantFarmers);
}

pub fn chapter_22(w: &mut World) {
    w.teach(Jesus, ParableOfTheWeddingBanquet);
    w.teach(Jesus, TaxesAndGodsClaims);
    w.teach(Jesus, ResurrectionOfTheDead);
    w.command(Jesus, LoveGod);
    w.command(Jesus, LoveYourNeighbor);
    w.teach(Jesus, DavidCallsMessiahLord);
}

pub fn chapter_23(w: &mut World) {
    w.command(Jesus, HumbleYourselves);
    w.teach(Jesus, WoesAgainstHypocrisy);
    w.teach(Jesus, JusticeMercyAndFaithfulness);
    w.lament(Jesus, JerusalemsRefusal);
}

pub fn chapter_24(w: &mut World) {
    w.promise(Jesus, DestructionOfTheTemple);
    w.move_to(Jesus, MountOfOlives);
    w.teach(Jesus, SignsOfComingTrouble);
    w.teach(Jesus, ComingOfTheSonOfMan);
    w.command(Jesus, KeepWatch);
}

pub fn chapter_25(w: &mut World) {
    w.teach(Jesus, TenBridesmaids);
    w.teach(Jesus, EntrustedTalents);
    w.teach(Jesus, SheepAndGoats);
    w.teach(Jesus, ServingTheLeast);
}

pub fn chapter_26(w: &mut World) {
    w.link(WomanAtBethany, Anointed, Jesus);
    w.give(ChiefPriests, JudasIscariot, SilverCoins);
    w.count(JudasIscariot, SilverCoins, 30);
    for gift in [Bread, Cup] {
        w.give(Jesus, Disciples, gift);
    }
    w.move_to(Jesus, Gethsemane);
    w.pray(Jesus, FathersWill);
    w.link(JudasIscariot, Betrayed, Jesus);
    w.mark(Jesus, Arrested);
    w.count(Peter, DenialsOfJesus, 3);
}

pub fn chapter_27(w: &mut World) {
    w.give(JudasIscariot, ChiefPriests, SilverCoins);
    w.die(JudasIscariot);
    w.mark(Barabbas, Released);
    w.move_to(Jesus, Golgotha);
    w.die(Jesus);
    w.mark(TempleCurtain, Torn);
    w.link(JosephOfArimathea, Buried, Jesus);
    w.move_to(Jesus, JosephsTomb);
    w.mark(JosephsTomb, Sealed);
}

pub fn chapter_28(w: &mut World) {
    w.restore(Jesus);
    for person in [MaryMagdalene, OtherMary] {
        w.move_to(person, JosephsTomb);
    }
    w.mark(JosephsTomb, Empty);
    for person in [MaryMagdalene, OtherMary] {
        w.link(Jesus, AppearedTo, person);
    }
    for person in [Jesus, ElevenDisciples] {
        w.move_to(person, GalileeMountain);
    }
    w.command(Jesus, MakeDisciplesOfAllNations);
    w.command(Jesus, BaptizeAndTeach);
    w.promise(Jesus, PresenceUntilEndOfAge);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jesus_leaves_the_tomb_and_commissions_the_disciples() {
        let mut world = World::default();
        chapter_27(&mut world);
        assert!(world.has(Jesus, Entity("Dead")));
        assert!(world.located(Jesus, JosephsTomb));

        chapter_28(&mut world);
        assert!(!world.has(Jesus, Entity("Dead")));
        assert!(world.has(JosephsTomb, Empty));
        assert!(world.located(Jesus, GalileeMountain));
        assert!(world.expressed(Jesus, Expression::Command, MakeDisciplesOfAllNations));
    }
}
