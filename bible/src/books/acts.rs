use scripture_core::prelude::*;

entities!(
    AbstainFromIdolFoodBloodStrangledMeatAndSexualImmorality,
    AcclaimedAsGod,
    Accompanies,
    AccusedByFalseWitnesses,
    Accuses,
    Achaia,
    AdramyttianShip,
    Agabus,
    AgrippaII,
    AlexandrianShip,
    AlsoKnownAs,
    Ananias,
    AnaniasOfDamascus,
    Angel,
    AngelOfAssurance,
    Antioch,
    AntiochDisciples,
    Apollos,
    Apostle,
    Apostles,
    AppealToCaesar,
    AppealsTo,
    Aquila,
    AssuranceInCorinth,
    Athens,
    Azotus,
    BaptismOfGentiles,
    BaptizeGentileListeners,
    Baptized,
    BaptizedInJesusName,
    Barnabas,
    BearWitness,
    Believers,
    Believing,
    Berea,
    Bereans,
    BittenByViper,
    Blind,
    BoldWitness,
    Bound,
    Caesar,
    Caesarea,
    Called,
    Canceled,
    CaughtInStorm,
    Chains,
    Christians,
    Church,
    ChurchLeadership,
    ComingFamine,
    ComingJudgment,
    ConfirmedFalsePrice,
    Consults,
    Corinth,
    Cornelius,
    CorneliusMessengers,
    Council,
    CouncilLetter,
    CreatorOfAllNations,
    Crispus,
    Cyprus,
    Damaris,
    Damascus,
    DefendingArtemisTrade,
    Demetrius,
    Derbe,
    Detained,
    Dionysius,
    Disciples,
    Dismissed,
    Divided,
    DiviningSpirit,
    ElderAppointments,
    Elymas,
    EncounterOnDamascusRoad,
    EphesianAssembly,
    EphesianDisciples,
    EphesianElders,
    EphesianTheater,
    Ephesus,
    EthiopianOfficial,
    Eutychus,
    ExaminingScriptures,
    FaithInJesus,
    FamineRelief,
    Felix,
    Festus,
    FeverAndDysentery,
    FieldProceeds,
    ForEphesianElders,
    ForHelpInPrison,
    ForPeter,
    ForPubliusFather,
    ForTabitha,
    Foretells,
    ForgivenessForAccusers,
    ForgivenessThroughJesus,
    Gamaliel,
    Gathered,
    GentileFaith,
    GentileListeners,
    God,
    GodBeyondManmadeTemples,
    GodShowsNoPartiality,
    Granted,
    GreekSpeakingBelievers,
    GuidanceForSuccession,
    Hears,
    Heaven,
    HeavenlyCommission,
    HerodAgrippaI,
    HoldsInCustody,
    HolySpirit,
    Iconium,
    Imprisoned,
    Instructed,
    InvitesToFaith,
    JamesSonOfZebedee,
    Jerusalem,
    JerusalemBelievers,
    JerusalemCouncil,
    Jesus,
    JesusAsSonOfGod,
    JesusAtGodsRightHand,
    JesusChrist,
    JesusFromIsaiah,
    John,
    JohnMark,
    Joppa,
    JudasHouse,
    JudeanElders,
    JudgedUndeservingOfDeath,
    KingdomOfGod,
    LeaveApostlesAlone,
    LocalElders,
    Lydia,
    Lystra,
    MacedonianAppeal,
    Malta,
    ManAtBeautifulGate,
    ManAtLystra,
    MarysHouse,
    Matthias,
    MenChosenForService,
    MessiahsSufferingAndResurrection,
    Miletus,
    MissionToGentiles,
    MonthsTeachingInCorinth,
    NeglectedWidows,
    NewlyBaptized,
    ObedienceToGod,
    Open,
    OtherLanguages,
    Paphos,
    Paul,
    PaulsImprisonment,
    PaulsNephew,
    Pentecost,
    PeopleAboard,
    Peter,
    Philip,
    Philippi,
    PhilippianJailer,
    PisidianAntioch,
    Priscilla,
    Prison,
    PrisonDoors,
    Prophecy,
    ProposedFlogging,
    PubliusFather,
    RejectionOfMoses,
    RepentAndBeBaptized,
    RepentOfBuyingGodsGift,
    RepentanceAndRestoration,
    ResurrectionOfJesus,
    ResurrectionOfJustAndUnjust,
    ResurrectionOfTheDead,
    RisenJesus,
    RoadToDamascus,
    RomanCitizenByBirth,
    RomanCommander,
    Rome,
    SalvationByGrace,
    Samaria,
    Samaritans,
    Sapphira,
    SaulOfTarsus,
    Seized,
    SergiusPaulus,
    SetApartBarnabasAndSaul,
    SharesIn,
    SharingPossessions,
    SheetOfAnimals,
    ShepherdTheChurch,
    Ship,
    ShipSurvivors,
    Shore,
    Silas,
    SilenceAboutJesus,
    SlaveGirl,
    Stephen,
    StephensDeath,
    Succeeds,
    SurvivalOfEveryoneAboard,
    Syria,
    Tabitha,
    TableService,
    Temple,
    TemporarilyBlind,
    Tertullus,
    Thessalonica,
    Timothy,
    TookCustodyOf,
    Troas,
    TurnToLivingGod,
    UnableToWalk,
    Unharmed,
    ValueOfBurnedMagicBooks,
    Walking,
    Warns,
    WithheldProceeds,
    WitnessInRome,
    Witnessed,
    WorksWith,
    Wrecked,
    YearsInCustodyUnderFelix,
    YearsInRentedHouse
);

pub fn chapter_1(w: &mut World) {
    w.promise(Jesus, HolySpirit);
    w.command(Jesus, BearWitness);
    w.move_to(Jesus, Heaven);
    w.move_to(Apostles, Jerusalem);
    w.count(Believers, Gathered, 120);
    w.pray(Believers, GuidanceForSuccession);
    w.appoint(Believers, Matthias, Apostle);
}

pub fn chapter_2(w: &mut World) {
    w.give(HolySpirit, Disciples, OtherLanguages);
    w.teach(Peter, ResurrectionOfJesus);
    w.command(Peter, RepentAndBeBaptized);
    w.count(Pentecost, NewlyBaptized, 3000);
    w.mark(Believers, SharingPossessions);
}

pub fn chapter_3(w: &mut World) {
    w.move_to(Peter, Temple);
    w.move_to(John, Temple);
    w.mark(ManAtBeautifulGate, UnableToWalk);
    w.heal(Peter, ManAtBeautifulGate, UnableToWalk);
    w.mark(ManAtBeautifulGate, Walking);
    w.move_to(ManAtBeautifulGate, Temple);
    w.praise(ManAtBeautifulGate, God);
    w.teach(Peter, RepentanceAndRestoration);
}

pub fn chapter_4(w: &mut World) {
    w.mark(Peter, Detained);
    w.mark(John, Detained);
    w.command(Council, SilenceAboutJesus);
    w.unmark(Peter, Detained);
    w.unmark(John, Detained);
    w.pray(Believers, BoldWitness);
    w.give(Barnabas, Apostles, FieldProceeds);
}

pub fn chapter_5(w: &mut World) {
    w.mark(Ananias, WithheldProceeds);
    w.die(Ananias);
    w.mark(Sapphira, ConfirmedFalsePrice);
    w.die(Sapphira);
    w.move_to(Apostles, Prison);
    w.move_to(Apostles, Temple);
    w.teach(Peter, ObedienceToGod);
    w.command(Gamaliel, LeaveApostlesAlone);
}

pub fn chapter_6(w: &mut World) {
    w.lament(GreekSpeakingBelievers, NeglectedWidows);
    w.count(Disciples, MenChosenForService, 7);
    w.appoint(Apostles, Stephen, TableService);
    w.appoint(Apostles, Philip, TableService);
    w.move_to(Stephen, Council);
    w.mark(Stephen, AccusedByFalseWitnesses);
}

pub fn chapter_7(w: &mut World) {
    w.teach(Stephen, RejectionOfMoses);
    w.teach(Stephen, GodBeyondManmadeTemples);
    w.vision(Stephen, JesusAtGodsRightHand);
    w.pray(Stephen, ForgivenessForAccusers);
    w.die(Stephen);
    w.link(Paul, Witnessed, StephensDeath);
}

pub fn chapter_8(w: &mut World) {
    w.move_to(Philip, Samaria);
    w.mark(Samaritans, Baptized);
    w.give(God, Samaritans, HolySpirit);
    w.command(Peter, RepentOfBuyingGodsGift);
    w.teach(Philip, JesusFromIsaiah);
    w.mark(EthiopianOfficial, Baptized);
    w.move_to(Philip, Azotus);
}

pub fn chapter_9(w: &mut World) {
    w.move_to(Paul, RoadToDamascus);
    w.vision(Paul, RisenJesus);
    w.mark(Paul, Blind);
    w.move_to(Paul, Damascus);
    w.move_to(AnaniasOfDamascus, JudasHouse);
    w.heal(AnaniasOfDamascus, Paul, Blind);
    w.mark(Paul, Baptized);
    w.teach(Paul, JesusAsSonOfGod);
    w.move_to(Peter, Joppa);
    w.die(Tabitha);
    w.pray(Peter, ForTabitha);
    w.restore(Tabitha);
}

pub fn chapter_10(w: &mut World) {
    w.vision(Cornelius, Angel);
    w.move_to(CorneliusMessengers, Joppa);
    w.vision(Peter, SheetOfAnimals);
    w.move_to(Peter, Caesarea);
    w.teach(Peter, GodShowsNoPartiality);
    w.give(HolySpirit, GentileListeners, OtherLanguages);
    w.command(Peter, BaptizeGentileListeners);
}

pub fn chapter_11(w: &mut World) {
    w.move_to(Peter, Jerusalem);
    w.teach(Peter, BaptismOfGentiles);
    w.praise(JerusalemBelievers, God);
    w.move_to(Barnabas, Antioch);
    w.move_to(Paul, Antioch);
    w.link(AntiochDisciples, Called, Christians);
    w.vision(Agabus, ComingFamine);
    w.give(AntiochDisciples, JudeanElders, FamineRelief);
}

pub fn chapter_12(w: &mut World) {
    w.die(JamesSonOfZebedee);
    w.mark(Peter, Imprisoned);
    w.pray(Church, ForPeter);
    w.unmark(Peter, Imprisoned);
    w.move_to(Peter, MarysHouse);
    w.mark(HerodAgrippaI, AcclaimedAsGod);
    w.die(HerodAgrippaI);
}

pub fn chapter_13(w: &mut World) {
    w.link(Paul, AlsoKnownAs, SaulOfTarsus);
    w.command(HolySpirit, SetApartBarnabasAndSaul);
    w.move_to(Barnabas, Cyprus);
    w.move_to(Paul, Paphos);
    w.mark(Elymas, TemporarilyBlind);
    w.mark(SergiusPaulus, Believing);
    w.move_to(JohnMark, Jerusalem);
    w.move_to(Paul, PisidianAntioch);
    w.teach(Paul, ForgivenessThroughJesus);
    w.move_to(Paul, Iconium);
}

pub fn chapter_14(w: &mut World) {
    w.move_to(Paul, Lystra);
    w.mark(ManAtLystra, UnableToWalk);
    w.heal(Paul, ManAtLystra, UnableToWalk);
    w.mark(ManAtLystra, Walking);
    w.command(Barnabas, TurnToLivingGod);
    w.move_to(Paul, Derbe);
    w.appoint(Paul, LocalElders, ChurchLeadership);
    w.link(Barnabas, SharesIn, ElderAppointments);
    w.move_to(Paul, Antioch);
    w.teach(Paul, GentileFaith);
}

pub fn chapter_15(w: &mut World) {
    w.move_to(Paul, Jerusalem);
    w.move_to(Barnabas, Jerusalem);
    w.teach(Peter, SalvationByGrace);
    w.command(
        JerusalemCouncil,
        AbstainFromIdolFoodBloodStrangledMeatAndSexualImmorality,
    );
    w.give(Council, AntiochDisciples, CouncilLetter);
    w.move_to(Barnabas, Cyprus);
    w.move_to(JohnMark, Cyprus);
    w.move_to(Paul, Syria);
    w.link(Silas, Accompanies, Paul);
}

pub fn chapter_16(w: &mut World) {
    w.link(Timothy, Accompanies, Paul);
    w.vision(Paul, MacedonianAppeal);
    w.move_to(Paul, Philippi);
    w.mark(Lydia, Baptized);
    w.unmark(SlaveGirl, DiviningSpirit);
    w.mark(Paul, Imprisoned);
    w.mark(Silas, Imprisoned);
    w.pray(Paul, ForHelpInPrison);
    w.praise(Silas, God);
    w.mark(PrisonDoors, Open);
    w.teach(Paul, FaithInJesus);
    w.mark(PhilippianJailer, Baptized);
    w.unmark(Paul, Imprisoned);
    w.unmark(Silas, Imprisoned);
}

pub fn chapter_17(w: &mut World) {
    w.move_to(Paul, Thessalonica);
    w.teach(Paul, MessiahsSufferingAndResurrection);
    w.move_to(Paul, Berea);
    w.mark(Bereans, ExaminingScriptures);
    w.move_to(Paul, Athens);
    w.teach(Paul, CreatorOfAllNations);
    w.teach(Paul, ComingJudgment);
    w.mark(Dionysius, Believing);
    w.mark(Damaris, Believing);
}

pub fn chapter_18(w: &mut World) {
    w.move_to(Paul, Corinth);
    w.link(Paul, WorksWith, Aquila);
    w.link(Paul, WorksWith, Priscilla);
    w.mark(Crispus, Believing);
    w.vision(Paul, AssuranceInCorinth);
    w.count(Paul, MonthsTeachingInCorinth, 18);
    w.move_to(Paul, Ephesus);
    w.link(Priscilla, Instructed, Apollos);
    w.link(Aquila, Instructed, Apollos);
    w.move_to(Apollos, Achaia);
}

pub fn chapter_19(w: &mut World) {
    w.move_to(Paul, Ephesus);
    w.mark(EphesianDisciples, BaptizedInJesusName);
    w.give(HolySpirit, EphesianDisciples, Prophecy);
    w.count(Ephesus, ValueOfBurnedMagicBooks, 50000);
    w.mark(Demetrius, DefendingArtemisTrade);
    w.move_to(EphesianAssembly, EphesianTheater);
    w.mark(EphesianAssembly, Dismissed);
}

pub fn chapter_20(w: &mut World) {
    w.move_to(Paul, Troas);
    w.die(Eutychus);
    w.restore(Eutychus);
    w.move_to(Paul, Miletus);
    w.command(Paul, ShepherdTheChurch);
    w.pray(Paul, ForEphesianElders);
    w.move_to(EphesianElders, Ship);
}

pub fn chapter_21(w: &mut World) {
    w.move_to(Paul, Caesarea);
    w.link(Agabus, Foretells, PaulsImprisonment);
    w.move_to(Paul, Jerusalem);
    w.move_to(Paul, Temple);
    w.mark(Paul, Seized);
    w.mark(Paul, Bound);
    w.count(Paul, Chains, 2);
    w.link(RomanCommander, TookCustodyOf, Paul);
}

pub fn chapter_22(w: &mut World) {
    w.teach(Paul, EncounterOnDamascusRoad);
    w.teach(Paul, MissionToGentiles);
    w.mark(Paul, RomanCitizenByBirth);
    if w.has(Paul, RomanCitizenByBirth) {
        w.mark(ProposedFlogging, Canceled);
    }
    w.unmark(Paul, Bound);
    w.move_to(Paul, Council);
}

pub fn chapter_23(w: &mut World) {
    w.teach(Paul, ResurrectionOfTheDead);
    w.mark(Council, Divided);
    w.promise(Jesus, WitnessInRome);
    w.link(PaulsNephew, Warns, RomanCommander);
    w.move_to(Paul, Caesarea);
    w.link(Felix, HoldsInCustody, Paul);
}

pub fn chapter_24(w: &mut World) {
    w.link(Tertullus, Accuses, Paul);
    w.teach(Paul, ResurrectionOfJustAndUnjust);
    w.teach(Paul, ComingJudgment);
    w.count(Paul, YearsInCustodyUnderFelix, 2);
    w.mark(Paul, Detained);
    w.link(Festus, Succeeds, Felix);
}

pub fn chapter_25(w: &mut World) {
    w.move_to(Festus, Jerusalem);
    w.move_to(Festus, Caesarea);
    w.link(Paul, AppealsTo, Caesar);
    w.mark(AppealToCaesar, Granted);
    w.link(Festus, Consults, AgrippaII);
}

pub fn chapter_26(w: &mut World) {
    w.link(AgrippaII, Hears, Paul);
    w.teach(Paul, HeavenlyCommission);
    w.teach(Paul, ResurrectionOfJesus);
    w.link(Paul, InvitesToFaith, AgrippaII);
    w.mark(Paul, JudgedUndeservingOfDeath);
}

pub fn chapter_27(w: &mut World) {
    w.move_to(Paul, AdramyttianShip);
    w.move_to(Paul, AlexandrianShip);
    w.mark(Ship, CaughtInStorm);
    w.vision(Paul, AngelOfAssurance);
    w.promise(Paul, SurvivalOfEveryoneAboard);
    w.count(Ship, PeopleAboard, 276);
    w.mark(Ship, Wrecked);
    w.move_to(ShipSurvivors, Shore);
}

pub fn chapter_28(w: &mut World) {
    w.move_to(Paul, Malta);
    w.mark(Paul, BittenByViper);
    w.mark(Paul, Unharmed);
    w.mark(PubliusFather, FeverAndDysentery);
    w.pray(Paul, ForPubliusFather);
    w.heal(Paul, PubliusFather, FeverAndDysentery);
    w.move_to(Paul, Rome);
    w.count(Paul, YearsInRentedHouse, 2);
    w.teach(Paul, KingdomOfGod);
    w.teach(Paul, JesusChrist);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipwreck_survivors_reach_shore_and_paul_reaches_rome() {
        let mut world = World::default();
        chapter_27(&mut world);
        assert_eq!(world.quantity(Ship, PeopleAboard), Some(276));
        assert!(world.has(Ship, Wrecked));
        assert!(world.located(ShipSurvivors, Shore));

        chapter_28(&mut world);
        assert!(world.has(Paul, Unharmed));
        assert!(world.located(Paul, Rome));
        assert_eq!(world.quantity(Paul, YearsInRentedHouse), Some(2));
    }
}
