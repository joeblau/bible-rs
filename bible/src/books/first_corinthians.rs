use scripture_core::prelude::*;

entities!(
    AdaptsTo,
    Apollos,
    Apostles,
    ApostlesProphetsAndTeachers,
    ApostlesRightToMaterialSupport,
    AppearedTo,
    Appoints,
    AvoidBoastingInLeaders,
    BaptizedInto,
    Believers,
    BelieversBodies,
    BoastInTheLord,
    BuildsUp,
    Cephas,
    CharacterizedBy,
    ChloesHousehold,
    ChristAsFirstfruitsOfResurrection,
    ChristCrucified,
    Church,
    Collection,
    ComesFrom,
    Community,
    ComparedTo,
    ConductInPublicPrayer,
    ConsiderTheWeakConscience,
    CorinthianChurch,
    CorinthianDivisions,
    Corinthians,
    Cross,
    DiedFor,
    DifferentHearers,
    DisciplineOfTheAthlete,
    DistributedBy,
    DividedByJealousy,
    DivisionsAtTheMeal,
    DoEverythingInLove,
    ExamineYourselves,
    FaithHopeAndLove,
    FleeIdolatry,
    FleeSexualImmorality,
    ForegoMeatIfItCausesStumbling,
    FoundationOf,
    FreedomIfUnbelievingSpouseLeaves,
    GiftsWithoutLoveAreEmpty,
    Gives,
    God,
    GodsMysteries,
    GodsPower,
    GodsWisdom,
    GreatestOf,
    Growth,
    HolySpirit,
    IdolsHaveNoDivinePower,
    ImitateChrist,
    ImitatePaul,
    Imperishability,
    IntendedFor,
    InterpretTongues,
    Israel,
    JerusalemBelievers,
    Jesus,
    JesusCrucified,
    JudgeThoseWithinTheChurch,
    Kindness,
    Knowledge,
    LawsuitsBetweenBelievers,
    LordsSupper,
    Love,
    Macedonia,
    MaintainOrderInWorship,
    MaximumSpeakers,
    MayProduce,
    MembersNeedOneAnother,
    MutualMaritalObligations,
    OneBody,
    Outlasts,
    PassedThrough,
    PassoverLamb,
    Patience,
    Paul,
    PlansVisitThrough,
    Planted,
    Pride,
    Prophecy,
    ProphecyBuildsUpTheChurch,
    PursueLove,
    RefrainFromPrematureJudgment,
    RemainWithWillingSpouse,
    RemoveUnrepentantOffender,
    Reports,
    ResurrectionBody,
    Reveals,
    Sea,
    SeekNeighborsGood,
    SeekUnityAtCorinth,
    Sends,
    Serves,
    SetAsideWeeklyCollection,
    SettleDisputesAmongBelievers,
    SexualWrongdoingAtCorinth,
    SharedLoaf,
    Signifies,
    Sins,
    SpiritualDiscernment,
    SpiritualGifts,
    StephanasHousehold,
    StewardsOf,
    TemplesOf,
    TheTwelve,
    Timothy,
    TonguesInAssembly,
    UndividedDevotion,
    WaitForOneAnother,
    WaivedSupportInCorinth,
    Watered,
    WeighProphecies,
    WidowFreeToMarryInTheLord,
    WildernessWarnings
);

pub fn chapter_1(w: &mut World) {
    w.link(ChloesHousehold, Reports, CorinthianDivisions);
    w.command(Paul, SeekUnityAtCorinth);
    w.teach(Paul, ChristCrucified);
    w.link(Cross, Reveals, GodsPower);
    w.command(Paul, BoastInTheLord);
}

pub fn chapter_2(w: &mut World) {
    w.teach(Paul, JesusCrucified);
    w.link(HolySpirit, Reveals, GodsWisdom);
    w.link(SpiritualDiscernment, ComesFrom, HolySpirit);
}

pub fn chapter_3(w: &mut World) {
    w.mark(Corinthians, DividedByJealousy);
    w.link(Paul, Planted, CorinthianChurch);
    w.link(Apollos, Watered, CorinthianChurch);
    w.link(God, Gives, Growth);
    w.link(Jesus, FoundationOf, Church);
    w.command(Paul, AvoidBoastingInLeaders);
}

pub fn chapter_4(w: &mut World) {
    w.link(Apostles, StewardsOf, GodsMysteries);
    w.command(Paul, RefrainFromPrematureJudgment);
    w.link(Paul, Sends, Timothy);
    w.command(Paul, ImitatePaul);
}

pub fn chapter_5(w: &mut World) {
    w.lament(Paul, SexualWrongdoingAtCorinth);
    w.command(Paul, RemoveUnrepentantOffender);
    w.link(Jesus, ComparedTo, PassoverLamb);
    w.command(Paul, JudgeThoseWithinTheChurch);
}

pub fn chapter_6(w: &mut World) {
    w.lament(Paul, LawsuitsBetweenBelievers);
    w.command(Paul, SettleDisputesAmongBelievers);
    w.command(Paul, FleeSexualImmorality);
    w.link(BelieversBodies, TemplesOf, HolySpirit);
}

pub fn chapter_7(w: &mut World) {
    w.teach(Paul, MutualMaritalObligations);
    w.command(Paul, RemainWithWillingSpouse);
    w.teach(Paul, FreedomIfUnbelievingSpouseLeaves);
    w.teach(Paul, UndividedDevotion);
    w.teach(Paul, WidowFreeToMarryInTheLord);
}

pub fn chapter_8(w: &mut World) {
    w.teach(Paul, IdolsHaveNoDivinePower);
    w.link(Knowledge, MayProduce, Pride);
    w.link(Love, BuildsUp, Community);
    w.command(Paul, ConsiderTheWeakConscience);
    w.promise(Paul, ForegoMeatIfItCausesStumbling);
}

pub fn chapter_9(w: &mut World) {
    w.teach(Paul, ApostlesRightToMaterialSupport);
    w.mark(Paul, WaivedSupportInCorinth);
    w.link(Paul, AdaptsTo, DifferentHearers);
    w.teach(Paul, DisciplineOfTheAthlete);
}

pub fn chapter_10(w: &mut World) {
    w.link(Israel, PassedThrough, Sea);
    w.teach(Paul, WildernessWarnings);
    w.command(Paul, FleeIdolatry);
    w.link(SharedLoaf, Signifies, OneBody);
    w.command(Paul, SeekNeighborsGood);
}

pub fn chapter_11(w: &mut World) {
    w.command(Paul, ImitateChrist);
    w.teach(Paul, ConductInPublicPrayer);
    w.lament(Paul, DivisionsAtTheMeal);
    w.teach(Paul, LordsSupper);
    w.command(Paul, ExamineYourselves);
    w.command(Paul, WaitForOneAnother);
}

pub fn chapter_12(w: &mut World) {
    w.link(SpiritualGifts, DistributedBy, HolySpirit);
    w.link(Believers, BaptizedInto, OneBody);
    w.teach(Paul, MembersNeedOneAnother);
    w.link(God, Appoints, ApostlesProphetsAndTeachers);
}

pub fn chapter_13(w: &mut World) {
    w.link(Love, CharacterizedBy, Patience);
    w.link(Love, CharacterizedBy, Kindness);
    w.teach(Paul, GiftsWithoutLoveAreEmpty);
    w.link(Love, Outlasts, Prophecy);
    w.link(Love, GreatestOf, FaithHopeAndLove);
}

pub fn chapter_14(w: &mut World) {
    w.command(Paul, PursueLove);
    w.teach(Paul, ProphecyBuildsUpTheChurch);
    w.count(TonguesInAssembly, MaximumSpeakers, 3);
    w.command(Paul, InterpretTongues);
    w.command(Paul, WeighProphecies);
    w.command(Paul, MaintainOrderInWorship);
}

pub fn chapter_15(w: &mut World) {
    w.link(Jesus, DiedFor, Sins);
    w.link(Jesus, AppearedTo, Cephas);
    w.link(Jesus, AppearedTo, TheTwelve);
    w.link(Jesus, AppearedTo, Paul);
    w.teach(Paul, ChristAsFirstfruitsOfResurrection);
    w.link(ResurrectionBody, CharacterizedBy, Imperishability);
    w.praise(Paul, God);
}

pub fn chapter_16(w: &mut World) {
    w.command(Paul, SetAsideWeeklyCollection);
    w.link(Collection, IntendedFor, JerusalemBelievers);
    w.link(Paul, PlansVisitThrough, Macedonia);
    w.link(StephanasHousehold, Serves, Believers);
    w.command(Paul, DoEverythingInLove);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn love_outlasts_prophecy_and_gives_spiritual_gifts_their_value() {
        let mut world = World::default();
        chapter_13(&mut world);

        assert!(world.related(Love, Outlasts, Prophecy));
        assert!(world.related(Love, GreatestOf, FaithHopeAndLove));
        assert!(world.expressed(Paul, Expression::Teaching, GiftsWithoutLoveAreEmpty));
    }
}
