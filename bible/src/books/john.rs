use scripture_core::prelude::*;

entities!(
    AbideInMe,
    Accusers,
    AenonNearSalim,
    AffirmationsOfLove,
    Andrew,
    Annas,
    Anointed,
    AppealedForHearingFor,
    AppearedTo,
    Approached,
    Arrested,
    ArrestingParty,
    AskTheFatherInMyName,
    Barabbas,
    BarleyLoaves,
    BasketsOfLeftovers,
    BeforeAbrahamIAm,
    BelievedIn,
    BelieversToShareHisPresence,
    BelovedDisciple,
    Bethany,
    BeyondJordan,
    BlessedBread,
    Blindness,
    BoreWitnessTo,
    BoysProvisions,
    Bread,
    BreadOfLife,
    BridegroomsFriendRejoices,
    BroughtToJesus,
    BurialParty,
    Buried,
    Caiaphas,
    Cana,
    Capernaum,
    Carried,
    CastNetOnRightSide,
    CastOut,
    ChiefPriests,
    ComingOfTheAdvocate,
    ComingPersecution,
    Condemned,
    ConfessedAsHolyOne,
    ConfessedAsLordAndGod,
    ConfessedAsSonOfGod,
    Council,
    Crowd,
    DaysInTomb,
    DeathOfLazarus,
    DeclinedToArrest,
    DenialsOfJesus,
    Disciples,
    DisciplesMeetingPlace,
    Dispersed,
    Empty,
    EntrustedMaryTo,
    Ephraim,
    Expelled,
    FatherAndSonAtWork,
    FeedMySheep,
    Fever,
    FillJarsWithWater,
    FilledWithWater,
    FilledWithWine,
    Fish,
    FishCaughtInNet,
    FishCaughtOvernight,
    FishingNet,
    FollowMe,
    GalileeMountainside,
    GardenBeyondKidron,
    GardenTomb,
    GateForTheSheep,
    GlorificationOfTheSon,
    God,
    GodsLoveForTheWorld,
    Golgotha,
    GoodShepherd,
    GrainOfWheat,
    GreekVisitors,
    GriefTurnedToJoy,
    Guided,
    HatredFromTheWorld,
    HolySpirit,
    HouseOfAnnas,
    IdentifiedAs,
    IdentifiedAsLambOfGod,
    Ill,
    Incarnate,
    Infirmity,
    Invited,
    InvitedToMeetJesus,
    JacobsWell,
    Jerusalem,
    Jesus,
    JesusMustIncrease,
    JohnTheBaptist,
    JosephOfArimathea,
    JudasIscariot,
    JudgmentByWhatIsRight,
    KingdomBeyondThisWorld,
    LazarusOfBethany,
    LeaveSinBehind,
    LetTheSinlessAccuse,
    LightOfTheWorld,
    LivingWater,
    LoveInLayingDownOnesLife,
    LoveOneAnother,
    ManAtBethesda,
    ManBornBlind,
    ManyDisciples,
    MaryMagdalene,
    MaryOfBethany,
    MasterOfFeast,
    Members,
    MenFed,
    MorselOfBread,
    MyrrhAndAloes,
    NamedCephas,
    Nathanael,
    NewBirthByTheSpirit,
    Nicodemus,
    Officers,
    OneFlockUnderOneShepherd,
    OutOfWine,
    OutsideTemple,
    OutsideTomb,
    OvercomingTheWorld,
    PeaceForDisciples,
    PeopleOfSychar,
    Peter,
    PetersThreeDenials,
    Pharisees,
    Philip,
    PilateCourt,
    PlottedAgainst,
    PoolOfBethesda,
    PoolOfSiloam,
    ProtectionOfTheDisciples,
    Questioned,
    Raised,
    Recognized,
    ReportedResurrectionTo,
    RequestedReleaseOf,
    ResurrectionAndLife,
    RiversOfLivingWater,
    RoyalOfficialsHousehold,
    RoyalOfficialsSon,
    SamaritanWoman,
    Samaritans,
    SanctificationInTruth,
    SeaOfGalilee,
    SeeingTheFatherInTheSon,
    SentPrisonerTo,
    ServantsAtCana,
    SheepHearTheShepherd,
    Sighted,
    SleepingMat,
    SolomonsColonnade,
    SonOfManLiftedUp,
    SpiritWillGuideIntoTruth,
    StoneJars,
    Temple,
    TempleOfHisBody,
    TempleTraders,
    ThanksgivingToFather,
    Thomas,
    TrueVine,
    TrustInGodAndInJesus,
    TruthAndFreedom,
    TurnedBack,
    Unbroken,
    UnityOfFutureBelievers,
    UnityWithTheFather,
    VisitedAtNight,
    WalkWhileYouHaveLight,
    WalkingOnWater,
    WasWith,
    WashInPoolOfSiloam,
    WashOneAnothersFeet,
    WashedAt,
    WashedFeetOf,
    WayTruthAndLife,
    WeddingAtCana,
    WelcomingJesus,
    WentOutAtNight,
    Wine,
    WitnessOfJohnWorksFatherAndScriptures,
    WitnessOfTheAdvocate,
    Word,
    WorshipInSpiritAndTruth,
    Worshipped,
    YearsIll,
);

pub fn chapter_1(w: &mut World) {
    w.link(Word, WasWith, God);
    w.link(Word, IdentifiedAs, Jesus);
    w.mark(Word, Incarnate);
    w.link(JohnTheBaptist, BoreWitnessTo, Jesus);
    w.link(JohnTheBaptist, IdentifiedAsLambOfGod, Jesus);
    w.link(Andrew, BroughtToJesus, Peter);
    w.link(Jesus, NamedCephas, Peter);
    w.link(Philip, Invited, Nathanael);
    w.link(Nathanael, ConfessedAsSonOfGod, Jesus);
}

pub fn chapter_2(w: &mut World) {
    w.move_to(Jesus, Cana);
    w.mark(WeddingAtCana, OutOfWine);
    w.count(StoneJars, Members, 6);
    w.command(Jesus, FillJarsWithWater);
    w.mark(StoneJars, FilledWithWater);
    w.unmark(StoneJars, FilledWithWater);
    w.mark(StoneJars, FilledWithWine);
    w.give(ServantsAtCana, MasterOfFeast, Wine);
    w.unmark(WeddingAtCana, OutOfWine);
    w.link(Disciples, BelievedIn, Jesus);
    w.move_to(Jesus, Jerusalem);
    w.link(Jesus, Expelled, TempleTraders);
    w.teach(Jesus, TempleOfHisBody);
}

pub fn chapter_3(w: &mut World) {
    w.link(Nicodemus, VisitedAtNight, Jesus);
    w.teach(Jesus, NewBirthByTheSpirit);
    w.teach(Jesus, SonOfManLiftedUp);
    w.teach(Jesus, GodsLoveForTheWorld);
    w.move_to(JohnTheBaptist, AenonNearSalim);
    w.teach(JohnTheBaptist, BridegroomsFriendRejoices);
    w.teach(JohnTheBaptist, JesusMustIncrease);
}

pub fn chapter_4(w: &mut World) {
    w.move_to(Jesus, JacobsWell);
    w.teach(Jesus, LivingWater);
    w.teach(Jesus, WorshipInSpiritAndTruth);
    w.link(SamaritanWoman, InvitedToMeetJesus, PeopleOfSychar);
    w.link(Samaritans, BelievedIn, Jesus);
    w.move_to(Jesus, Cana);
    w.mark(RoyalOfficialsSon, Fever);
    w.heal(Jesus, RoyalOfficialsSon, Fever);
    w.link(RoyalOfficialsHousehold, BelievedIn, Jesus);
}

pub fn chapter_5(w: &mut World) {
    w.move_to(Jesus, PoolOfBethesda);
    w.count(ManAtBethesda, YearsIll, 38);
    w.mark(ManAtBethesda, Infirmity);
    w.heal(Jesus, ManAtBethesda, Infirmity);
    w.link(ManAtBethesda, Carried, SleepingMat);
    w.teach(Jesus, FatherAndSonAtWork);
    w.teach(Jesus, WitnessOfJohnWorksFatherAndScriptures);
}

pub fn chapter_6(w: &mut World) {
    w.move_to(Jesus, GalileeMountainside);
    w.count(BoysProvisions, BarleyLoaves, 5);
    w.count(BoysProvisions, Fish, 2);
    w.give(Jesus, Crowd, BlessedBread);
    w.count(Crowd, MenFed, 5000);
    w.count(Disciples, BasketsOfLeftovers, 12);
    w.mark(Jesus, WalkingOnWater);
    w.move_to(Jesus, Capernaum);
    w.teach(Jesus, BreadOfLife);
    w.mark(ManyDisciples, TurnedBack);
    w.link(Peter, ConfessedAsHolyOne, Jesus);
}

pub fn chapter_7(w: &mut World) {
    w.move_to(Jesus, Jerusalem);
    w.teach(Jesus, JudgmentByWhatIsRight);
    w.promise(Jesus, RiversOfLivingWater);
    w.link(Officers, DeclinedToArrest, Jesus);
    w.link(Nicodemus, AppealedForHearingFor, Jesus);
}

pub fn chapter_8(w: &mut World) {
    w.move_to(Jesus, Temple);
    w.command(Jesus, LetTheSinlessAccuse);
    w.mark(Accusers, Dispersed);
    w.command(Jesus, LeaveSinBehind);
    w.teach(Jesus, LightOfTheWorld);
    w.teach(Jesus, TruthAndFreedom);
    w.teach(Jesus, BeforeAbrahamIAm);
    w.move_to(Jesus, OutsideTemple);
}

pub fn chapter_9(w: &mut World) {
    w.mark(ManBornBlind, Blindness);
    w.command(Jesus, WashInPoolOfSiloam);
    w.move_to(ManBornBlind, PoolOfSiloam);
    w.link(ManBornBlind, WashedAt, PoolOfSiloam);
    w.heal(Jesus, ManBornBlind, Blindness);
    w.mark(ManBornBlind, Sighted);
    w.link(Pharisees, Questioned, ManBornBlind);
    w.mark(ManBornBlind, CastOut);
    w.link(ManBornBlind, BelievedIn, Jesus);
    w.link(ManBornBlind, Worshipped, Jesus);
}

pub fn chapter_10(w: &mut World) {
    w.teach(Jesus, GateForTheSheep);
    w.teach(Jesus, GoodShepherd);
    w.promise(Jesus, OneFlockUnderOneShepherd);
    w.move_to(Jesus, SolomonsColonnade);
    w.teach(Jesus, SheepHearTheShepherd);
    w.teach(Jesus, UnityWithTheFather);
    w.move_to(Jesus, BeyondJordan);
}

pub fn chapter_11(w: &mut World) {
    w.mark(LazarusOfBethany, Ill);
    w.die(LazarusOfBethany);
    w.move_to(Jesus, Bethany);
    w.count(LazarusOfBethany, DaysInTomb, 4);
    w.teach(Jesus, ResurrectionAndLife);
    w.lament(Jesus, DeathOfLazarus);
    w.pray(Jesus, ThanksgivingToFather);
    w.restore(LazarusOfBethany);
    w.unmark(LazarusOfBethany, Ill);
    w.move_to(LazarusOfBethany, OutsideTomb);
    w.link(Jesus, Raised, LazarusOfBethany);
    w.link(Council, PlottedAgainst, Jesus);
    w.move_to(Jesus, Ephraim);
}

pub fn chapter_12(w: &mut World) {
    w.move_to(Jesus, Bethany);
    w.link(MaryOfBethany, Anointed, Jesus);
    w.link(ChiefPriests, PlottedAgainst, LazarusOfBethany);
    w.move_to(Jesus, Jerusalem);
    w.mark(Crowd, WelcomingJesus);
    w.link(GreekVisitors, Approached, Philip);
    w.teach(Jesus, GrainOfWheat);
    w.teach(Jesus, WalkWhileYouHaveLight);
}

pub fn chapter_13(w: &mut World) {
    w.link(Jesus, WashedFeetOf, Disciples);
    w.command(Jesus, WashOneAnothersFeet);
    w.give(Jesus, JudasIscariot, MorselOfBread);
    w.mark(JudasIscariot, WentOutAtNight);
    w.command(Jesus, LoveOneAnother);
    w.promise(Jesus, PetersThreeDenials);
}

pub fn chapter_14(w: &mut World) {
    w.teach(Jesus, WayTruthAndLife);
    w.teach(Jesus, SeeingTheFatherInTheSon);
    w.promise(Jesus, ComingOfTheAdvocate);
    w.promise(Jesus, PeaceForDisciples);
    w.command(Jesus, TrustInGodAndInJesus);
}

pub fn chapter_15(w: &mut World) {
    w.teach(Jesus, TrueVine);
    w.command(Jesus, AbideInMe);
    w.command(Jesus, LoveOneAnother);
    w.teach(Jesus, LoveInLayingDownOnesLife);
    w.teach(Jesus, HatredFromTheWorld);
    w.promise(Jesus, WitnessOfTheAdvocate);
}

pub fn chapter_16(w: &mut World) {
    w.teach(Jesus, ComingPersecution);
    w.promise(Jesus, SpiritWillGuideIntoTruth);
    w.promise(Jesus, GriefTurnedToJoy);
    w.teach(Jesus, AskTheFatherInMyName);
    w.teach(Jesus, OvercomingTheWorld);
}

pub fn chapter_17(w: &mut World) {
    w.pray(Jesus, GlorificationOfTheSon);
    w.pray(Jesus, ProtectionOfTheDisciples);
    w.pray(Jesus, SanctificationInTruth);
    w.pray(Jesus, UnityOfFutureBelievers);
    w.pray(Jesus, BelieversToShareHisPresence);
}

pub fn chapter_18(w: &mut World) {
    w.move_to(Jesus, GardenBeyondKidron);
    w.link(JudasIscariot, Guided, ArrestingParty);
    w.mark(Jesus, Arrested);
    w.move_to(Jesus, HouseOfAnnas);
    w.link(Annas, SentPrisonerTo, Caiaphas);
    w.count(Peter, DenialsOfJesus, 3);
    w.move_to(Jesus, PilateCourt);
    w.teach(Jesus, KingdomBeyondThisWorld);
    w.link(Crowd, RequestedReleaseOf, Barabbas);
}

pub fn chapter_19(w: &mut World) {
    w.mark(Jesus, Condemned);
    w.move_to(Jesus, Golgotha);
    w.link(Jesus, EntrustedMaryTo, BelovedDisciple);
    w.die(Jesus);
    w.give(Nicodemus, BurialParty, MyrrhAndAloes);
    for person in [JosephOfArimathea, Nicodemus] {
        w.link(person, Buried, Jesus);
    }
    w.move_to(Jesus, GardenTomb);
}

pub fn chapter_20(w: &mut World) {
    w.move_to(MaryMagdalene, GardenTomb);
    for person in [Peter, BelovedDisciple] {
        w.move_to(person, GardenTomb);
    }
    w.mark(GardenTomb, Empty);
    w.restore(Jesus);
    w.link(Jesus, AppearedTo, MaryMagdalene);
    w.link(MaryMagdalene, ReportedResurrectionTo, Disciples);
    w.move_to(Jesus, DisciplesMeetingPlace);
    w.link(Jesus, AppearedTo, Disciples);
    w.give(Jesus, Disciples, HolySpirit);
    w.link(Jesus, AppearedTo, Thomas);
    w.link(Thomas, ConfessedAsLordAndGod, Jesus);
}

pub fn chapter_21(w: &mut World) {
    for person in [Peter, Thomas, Nathanael] {
        w.move_to(person, SeaOfGalilee);
    }
    w.count(Disciples, FishCaughtOvernight, 0);
    w.command(Jesus, CastNetOnRightSide);
    w.count(Disciples, FishCaughtInNet, 153);
    w.mark(FishingNet, Unbroken);
    w.link(BelovedDisciple, Recognized, Jesus);
    for gift in [Bread, Fish] {
        w.give(Jesus, Disciples, gift);
    }
    w.count(Peter, AffirmationsOfLove, 3);
    w.command(Jesus, FeedMySheep);
    w.command(Jesus, FollowMe);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wedding_at_cana_receives_wine_from_six_jars() {
        let mut world = World::default();
        chapter_2(&mut world);

        assert_eq!(world.quantity(StoneJars, Members), Some(6));
        assert!(world.has(StoneJars, FilledWithWine));
        assert!(!world.has(StoneJars, FilledWithWater));
        assert!(world.possesses(MasterOfFeast, Wine));
        assert!(!world.has(WeddingAtCana, OutOfWine));
    }
}
