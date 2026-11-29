use scripture_core::prelude::*;

entities!(
    PubliclyHonored,
    Ahasuerus,
    Provinces,
    Susa,
    RoyalFeast,
    FeastDays,
    SummonVashti,
    Vashti,
    RefusedSummons,
    Queen,
    Mordecai,
    Raised,
    Esther,
    RoyalPalace,
    JewishIdentityConcealed,
    ReportedPlotTo,
    Credited,
    RoyalChronicles,
    Recorded,
    MordecaisIntervention,
    Haman,
    ChiefOfficial,
    RefusedToBow,
    Enraged,
    Pur,
    ChosenMonth,
    ChosenDay,
    SignetRing,
    JewsOfPersia,
    ThreatenedByDecree,
    DecreeAgainstJews,
    Hathach,
    CopyOfDecree,
    AskedForIntercessionFrom,
    FastInSusa,
    FastOfSusa,
    Days,
    ResolvedToApproachKing,
    InnerCourt,
    ExtendedScepterTo,
    EsthersBanquet,
    InvitedToSecondBanquet,
    EnragedAtMordecai,
    Sleepless,
    Consulted,
    HonorMordecai,
    RoyalRobe,
    ProclaimedHonorOf,
    SecondBanquet,
    RequestedLifeFor,
    IdentifiedAccuser,
    Condemned,
    HamansEstate,
    StewardOfHamansEstate,
    Issued,
    DecreeOfDefense,
    AuthorizedToAssemble,
    Rejoicing,
    DeliveredFromEnemies,
    DeclinedPlunder,
    KeepPurimYearly,
    Purim,
    Includes,
    FoodForNeighbors,
    GiftsToPoor,
    Confirmed,
    CollectTribute,
    SecondToKing,
    SoughtWelfareOf,
    SpokePeaceTo,
    HisPeople
);

pub fn chapter_1(w: &mut World) {
    w.count(Ahasuerus, Provinces, 127);
    w.move_to(Ahasuerus, Susa);
    w.count(RoyalFeast, FeastDays, 7);
    w.mark(Vashti, Queen);
    w.command(Ahasuerus, SummonVashti);
    w.mark(Vashti, RefusedSummons);
    w.unmark(Vashti, Queen);
}

pub fn chapter_2(w: &mut World) {
    w.link(Mordecai, Raised, Esther);
    w.move_to(Esther, RoyalPalace);
    w.mark(Esther, JewishIdentityConcealed);
    w.appoint(Ahasuerus, Esther, Queen);
    w.link(Mordecai, ReportedPlotTo, Esther);
    w.link(Esther, Credited, Mordecai);
    w.link(RoyalChronicles, Recorded, MordecaisIntervention);
}

pub fn chapter_3(w: &mut World) {
    w.appoint(Ahasuerus, Haman, ChiefOfficial);
    w.mark(Mordecai, RefusedToBow);
    w.mark(Haman, Enraged);
    w.count(Pur, ChosenMonth, 12);
    w.count(Pur, ChosenDay, 13);
    w.give(Ahasuerus, Haman, SignetRing);
    w.mark(JewsOfPersia, ThreatenedByDecree);
}

pub fn chapter_4(w: &mut World) {
    w.lament(Mordecai, DecreeAgainstJews);
    w.give(Hathach, Esther, CopyOfDecree);
    w.link(Mordecai, AskedForIntercessionFrom, Esther);
    w.command(Esther, FastInSusa);
    w.count(FastOfSusa, Days, 3);
    w.mark(Esther, ResolvedToApproachKing);
}

pub fn chapter_5(w: &mut World) {
    w.move_to(Esther, InnerCourt);
    w.link(Ahasuerus, ExtendedScepterTo, Esther);
    w.move_to(Ahasuerus, EsthersBanquet);
    w.move_to(Haman, EsthersBanquet);
    w.link(Esther, InvitedToSecondBanquet, Haman);
    w.mark(Haman, EnragedAtMordecai);
}

pub fn chapter_6(w: &mut World) {
    w.mark(Ahasuerus, Sleepless);
    w.link(Ahasuerus, Consulted, RoyalChronicles);
    w.link(RoyalChronicles, Recorded, MordecaisIntervention);
    if !w.has(Mordecai, PubliclyHonored) {
        w.command(Ahasuerus, HonorMordecai);
        w.give(Haman, Mordecai, RoyalRobe);
        w.link(Haman, ProclaimedHonorOf, Mordecai);
        w.mark(Mordecai, PubliclyHonored);
    }
    w.move_to(Haman, SecondBanquet);
}

pub fn chapter_7(w: &mut World) {
    w.link(Esther, RequestedLifeFor, JewsOfPersia);
    w.link(Esther, IdentifiedAccuser, Haman);
    w.unmark(Esther, JewishIdentityConcealed);
    w.mark(Haman, Condemned);
    w.die(Haman);
}

pub fn chapter_8(w: &mut World) {
    w.give(Ahasuerus, Esther, HamansEstate);
    w.give(Haman, Ahasuerus, SignetRing);
    w.give(Ahasuerus, Mordecai, SignetRing);
    w.appoint(Esther, Mordecai, StewardOfHamansEstate);
    w.link(Mordecai, Issued, DecreeOfDefense);
    w.mark(JewsOfPersia, AuthorizedToAssemble);
    w.mark(Susa, Rejoicing);
}

pub fn chapter_9(w: &mut World) {
    w.mark(JewsOfPersia, DeliveredFromEnemies);
    w.mark(JewsOfPersia, DeclinedPlunder);
    w.unmark(JewsOfPersia, ThreatenedByDecree);
    w.command(Mordecai, KeepPurimYearly);
    w.link(Purim, Includes, FoodForNeighbors);
    w.link(Purim, Includes, GiftsToPoor);
    w.link(Esther, Confirmed, Purim);
}

pub fn chapter_10(w: &mut World) {
    w.command(Ahasuerus, CollectTribute);
    w.mark(Mordecai, SecondToKing);
    w.link(Mordecai, SoughtWelfareOf, JewsOfPersia);
    w.link(Mordecai, SpokePeaceTo, HisPeople);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mordecai_receives_the_royal_robe_only_once() {
        let mut world = World::default();
        chapter_6(&mut world);
        assert!(world.has(Mordecai, PubliclyHonored));
        assert!(world.possesses(Mordecai, RoyalRobe));
        let first_visit = world.events().len();
        chapter_6(&mut world);
        assert!(!world.events()[first_visit..].contains(&Event::Given {
            giver: Haman,
            recipient: Mordecai,
            item: RoyalRobe
        }));
        assert!(world.located(Haman, SecondBanquet));
    }
}
