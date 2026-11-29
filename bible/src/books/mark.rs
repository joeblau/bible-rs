use scripture_core::prelude::*;

entities!(
    AfflictedBoy,
    Afraid,
    Andrew,
    Anointed,
    AppearedTo,
    Arrested,
    AuthorityOverUncleanSpirits,
    BaptismOfRepentance,
    Baptized,
    Barabbas,
    Bartimaeus,
    BasketsOfLeftovers,
    BeAtPeaceWithOneAnother,
    Bearers,
    Bethsaida,
    Betrayed,
    BleedingWoman,
    Blessed,
    BlessedBread,
    BlindManAtBethsaida,
    Blindness,
    Bread,
    Buried,
    Calm,
    Calmed,
    Capernaum,
    CapernaumParalytic,
    Centurion,
    ChiefPriests,
    Children,
    ClearSight,
    CoinsContributed,
    ComingOfTheSonOfMan,
    ComingPersecution,
    Commended,
    ConfessedAsMessiah,
    ConfessedAsSonOfGod,
    ConspiredWith,
    CopperCoins,
    Crowd,
    Cup,
    Cursed,
    DavidCallsMessiahLord,
    DaysInWilderness,
    Deafness,
    Decapolis,
    DefilementFromTheHeart,
    DemonPossession,
    DenialsOfJesus,
    DestructionOfTheTemple,
    Disciples,
    ElevenDisciples,
    Elijah,
    Empty,
    Expelled,
    FaithAndPrayer,
    FamilyWhoDoGodsWill,
    FathersWill,
    Fever,
    FigTree,
    FigTreeAsSign,
    Fish,
    Fled,
    Follows,
    ForgiveWhenYouPray,
    Forgiven,
    Galilee,
    Gennesaret,
    GeraseneMan,
    GeraseneRegion,
    Gethsemane,
    Golgotha,
    Gospel,
    GreatnessThroughService,
    Grieved,
    Heaven,
    Hemorrhage,
    Herodians,
    HumanTraditionAndGodsCommand,
    JairusDaughter,
    JamesSonOfZebedee,
    JerichoRoad,
    Jerusalem,
    Jesus,
    JohnSonOfZebedee,
    JohnTheBaptist,
    JordanRiver,
    JosephOfArimathea,
    JudasIscariot,
    KeepWatch,
    KingdomDividedAgainstItself,
    LaidHandsOn,
    LampOnAStand,
    LeavenOfPhariseesAndHerod,
    Leprosy,
    LeviSonOfAlphaeus,
    Loaves,
    LoveGod,
    LoveYourNeighbor,
    ManInDecapolis,
    ManWithLeprosy,
    ManWithWitheredHand,
    MarriageAndDivorce,
    MaryMagdalene,
    MaryMotherOfJames,
    MaryMotherOfJoses,
    Members,
    MenFed,
    MissionPartySize,
    Moses,
    MountOfOlives,
    NewWineAndOldWineskins,
    ParableOfTheMustardSeed,
    ParableOfTheSower,
    ParableOfTheTenantFarmers,
    Paralysis,
    PartialSight,
    PeopleFed,
    Peter,
    PetersMotherInLaw,
    Pharisees,
    PilateCourt,
    PlottedWith,
    PoorWidow,
    Preachers,
    ProclaimGospelToAllCreation,
    Proclaimed,
    ProclaimedDeedsOf,
    QuestionedAuthorityOf,
    Raised,
    RejectedInHometown,
    Released,
    ReportedResurrectionTo,
    ResurrectionAfterSuffering,
    ResurrectionOfTheDead,
    RichMan,
    RockCutTomb,
    SabbathMadeForPeople,
    Salome,
    SawBurialOf,
    SeaOfGalilee,
    SeedGrowingInSecret,
    SellPossessionsAndGiveToPoor,
    Sent,
    SpeechImpediment,
    SpokeWith,
    Stormy,
    SyrophoenicianWomansDaughter,
    TakeUpYourCross,
    TaxesAndGodsClaims,
    TempleCurtain,
    TempleTraders,
    TempleTreasury,
    Torn,
    Transfigured,
    TwelveApostles,
    TyreRegion,
    UncleanSpirit,
    WalkingOnWater,
    WelcomeChildren,
    WelcomingJesus,
    Wilderness,
    Withered,
    WitheredHand,
    WitnessedTransfigurationOf,
    WomanAtBethany,
    WomenAtTomb,
    YearsWithHemorrhage,
);

pub fn chapter_1(w: &mut World) {
    w.move_to(JohnTheBaptist, JordanRiver);
    w.teach(JohnTheBaptist, BaptismOfRepentance);
    w.link(JohnTheBaptist, Baptized, Jesus);
    w.move_to(Jesus, Wilderness);
    w.count(Jesus, DaysInWilderness, 40);
    w.move_to(Jesus, Galilee);
    for person in [Peter, Andrew, JamesSonOfZebedee, JohnSonOfZebedee] {
        w.link(person, Follows, Jesus);
    }
    w.mark(PetersMotherInLaw, Fever);
    w.heal(Jesus, PetersMotherInLaw, Fever);
    w.mark(ManWithLeprosy, Leprosy);
    w.heal(Jesus, ManWithLeprosy, Leprosy);
}

pub fn chapter_2(w: &mut World) {
    w.move_to(Jesus, Capernaum);
    w.count(CapernaumParalytic, Bearers, 4);
    w.mark(CapernaumParalytic, Forgiven);
    w.mark(CapernaumParalytic, Paralysis);
    w.heal(Jesus, CapernaumParalytic, Paralysis);
    w.link(LeviSonOfAlphaeus, Follows, Jesus);
    w.teach(Jesus, NewWineAndOldWineskins);
    w.teach(Jesus, SabbathMadeForPeople);
}

pub fn chapter_3(w: &mut World) {
    w.mark(ManWithWitheredHand, WitheredHand);
    w.heal(Jesus, ManWithWitheredHand, WitheredHand);
    w.link(Pharisees, PlottedWith, Herodians);
    w.count(TwelveApostles, Members, 12);
    w.appoint(Jesus, TwelveApostles, Preachers);
    w.give(Jesus, TwelveApostles, AuthorityOverUncleanSpirits);
    w.teach(Jesus, KingdomDividedAgainstItself);
    w.teach(Jesus, FamilyWhoDoGodsWill);
}

pub fn chapter_4(w: &mut World) {
    w.teach(Jesus, ParableOfTheSower);
    w.teach(Jesus, LampOnAStand);
    w.teach(Jesus, SeedGrowingInSecret);
    w.teach(Jesus, ParableOfTheMustardSeed);
    w.mark(SeaOfGalilee, Stormy);
    w.link(Jesus, Calmed, SeaOfGalilee);
    w.unmark(SeaOfGalilee, Stormy);
    w.mark(SeaOfGalilee, Calm);
}

pub fn chapter_5(w: &mut World) {
    w.move_to(Jesus, GeraseneRegion);
    w.mark(GeraseneMan, DemonPossession);
    w.heal(Jesus, GeraseneMan, DemonPossession);
    w.move_to(GeraseneMan, Decapolis);
    w.link(GeraseneMan, ProclaimedDeedsOf, Jesus);
    w.count(BleedingWoman, YearsWithHemorrhage, 12);
    w.mark(BleedingWoman, Hemorrhage);
    w.heal(Jesus, BleedingWoman, Hemorrhage);
    w.die(JairusDaughter);
    w.restore(JairusDaughter);
    w.link(Jesus, Raised, JairusDaughter);
}

pub fn chapter_6(w: &mut World) {
    w.mark(Jesus, RejectedInHometown);
    w.link(Jesus, Sent, TwelveApostles);
    w.count(TwelveApostles, MissionPartySize, 2);
    w.die(JohnTheBaptist);
    w.count(Disciples, Loaves, 5);
    w.count(Disciples, Fish, 2);
    w.give(Jesus, Disciples, BlessedBread);
    w.give(Disciples, Crowd, BlessedBread);
    w.count(Crowd, MenFed, 5000);
    w.count(Disciples, BasketsOfLeftovers, 12);
    w.mark(Jesus, WalkingOnWater);
    w.move_to(Jesus, Gennesaret);
}

pub fn chapter_7(w: &mut World) {
    w.teach(Jesus, HumanTraditionAndGodsCommand);
    w.teach(Jesus, DefilementFromTheHeart);
    w.move_to(Jesus, TyreRegion);
    w.mark(SyrophoenicianWomansDaughter, DemonPossession);
    w.heal(Jesus, SyrophoenicianWomansDaughter, DemonPossession);
    w.move_to(Jesus, Decapolis);
    w.mark(ManInDecapolis, Deafness);
    w.mark(ManInDecapolis, SpeechImpediment);
    w.heal(Jesus, ManInDecapolis, Deafness);
    w.heal(Jesus, ManInDecapolis, SpeechImpediment);
}

pub fn chapter_8(w: &mut World) {
    w.count(Disciples, Loaves, 7);
    w.give(Jesus, Disciples, BlessedBread);
    w.give(Disciples, Crowd, BlessedBread);
    w.count(Crowd, PeopleFed, 4000);
    w.count(Disciples, BasketsOfLeftovers, 7);
    w.teach(Jesus, LeavenOfPhariseesAndHerod);
    w.move_to(Jesus, Bethsaida);
    w.mark(BlindManAtBethsaida, Blindness);
    w.link(Jesus, LaidHandsOn, BlindManAtBethsaida);
    w.unmark(BlindManAtBethsaida, Blindness);
    w.mark(BlindManAtBethsaida, PartialSight);
    w.link(Jesus, LaidHandsOn, BlindManAtBethsaida);
    w.heal(Jesus, BlindManAtBethsaida, PartialSight);
    w.mark(BlindManAtBethsaida, ClearSight);
    w.link(Peter, ConfessedAsMessiah, Jesus);
    w.command(Jesus, TakeUpYourCross);
}

pub fn chapter_9(w: &mut World) {
    w.mark(Jesus, Transfigured);
    for person in [Moses, Elijah] {
        w.link(person, SpokeWith, Jesus);
    }
    for person in [Peter, JamesSonOfZebedee, JohnSonOfZebedee] {
        w.link(person, WitnessedTransfigurationOf, Jesus);
    }
    w.mark(AfflictedBoy, UncleanSpirit);
    w.heal(Jesus, AfflictedBoy, UncleanSpirit);
    w.teach(Jesus, GreatnessThroughService);
    w.command(Jesus, WelcomeChildren);
    w.command(Jesus, BeAtPeaceWithOneAnother);
}

pub fn chapter_10(w: &mut World) {
    w.teach(Jesus, MarriageAndDivorce);
    w.link(Jesus, Blessed, Children);
    w.command(Jesus, SellPossessionsAndGiveToPoor);
    w.mark(RichMan, Grieved);
    w.promise(Jesus, ResurrectionAfterSuffering);
    w.teach(Jesus, GreatnessThroughService);
    w.move_to(Jesus, JerichoRoad);
    w.mark(Bartimaeus, Blindness);
    w.heal(Jesus, Bartimaeus, Blindness);
    w.link(Bartimaeus, Follows, Jesus);
}

pub fn chapter_11(w: &mut World) {
    w.move_to(Jesus, Jerusalem);
    w.mark(Crowd, WelcomingJesus);
    w.mark(FigTree, Cursed);
    w.link(Jesus, Expelled, TempleTraders);
    w.mark(FigTree, Withered);
    w.teach(Jesus, FaithAndPrayer);
    w.command(Jesus, ForgiveWhenYouPray);
    w.link(ChiefPriests, QuestionedAuthorityOf, Jesus);
}

pub fn chapter_12(w: &mut World) {
    w.teach(Jesus, ParableOfTheTenantFarmers);
    w.teach(Jesus, TaxesAndGodsClaims);
    w.teach(Jesus, ResurrectionOfTheDead);
    w.command(Jesus, LoveGod);
    w.command(Jesus, LoveYourNeighbor);
    w.teach(Jesus, DavidCallsMessiahLord);
    w.give(PoorWidow, TempleTreasury, CopperCoins);
    w.count(PoorWidow, CoinsContributed, 2);
    w.link(Jesus, Commended, PoorWidow);
}

pub fn chapter_13(w: &mut World) {
    w.promise(Jesus, DestructionOfTheTemple);
    w.move_to(Jesus, MountOfOlives);
    w.teach(Jesus, ComingPersecution);
    w.teach(Jesus, ComingOfTheSonOfMan);
    w.teach(Jesus, FigTreeAsSign);
    w.command(Jesus, KeepWatch);
}

pub fn chapter_14(w: &mut World) {
    w.link(WomanAtBethany, Anointed, Jesus);
    w.link(JudasIscariot, ConspiredWith, ChiefPriests);
    for gift in [Bread, Cup] {
        w.give(Jesus, Disciples, gift);
    }
    w.move_to(Jesus, Gethsemane);
    w.pray(Jesus, FathersWill);
    w.link(JudasIscariot, Betrayed, Jesus);
    w.mark(Jesus, Arrested);
    w.mark(Disciples, Fled);
    w.count(Peter, DenialsOfJesus, 3);
}

pub fn chapter_15(w: &mut World) {
    w.move_to(Jesus, PilateCourt);
    w.mark(Barabbas, Released);
    w.move_to(Jesus, Golgotha);
    w.die(Jesus);
    w.mark(TempleCurtain, Torn);
    w.link(Centurion, ConfessedAsSonOfGod, Jesus);
    w.link(JosephOfArimathea, Buried, Jesus);
    w.move_to(Jesus, RockCutTomb);
    for person in [MaryMagdalene, MaryMotherOfJoses] {
        w.link(person, SawBurialOf, Jesus);
    }
}

pub fn chapter_16(w: &mut World) {
    for person in [MaryMagdalene, MaryMotherOfJames, Salome] {
        w.move_to(person, RockCutTomb);
    }
    w.mark(RockCutTomb, Empty);
    w.restore(Jesus);
    w.mark(WomenAtTomb, Afraid);
    w.link(Jesus, AppearedTo, MaryMagdalene);
    w.link(MaryMagdalene, ReportedResurrectionTo, Disciples);
    w.link(Jesus, AppearedTo, ElevenDisciples);
    w.command(Jesus, ProclaimGospelToAllCreation);
    w.move_to(Jesus, Heaven);
    w.link(Disciples, Proclaimed, Gospel);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jesus_calms_the_storm_on_the_sea_of_galilee() {
        let mut world = World::default();
        world.mark(SeaOfGalilee, Stormy);

        chapter_4(&mut world);

        assert!(world.related(Jesus, Calmed, SeaOfGalilee));
        assert!(!world.has(SeaOfGalilee, Stormy));
        assert!(world.has(SeaOfGalilee, Calm));
    }
}
