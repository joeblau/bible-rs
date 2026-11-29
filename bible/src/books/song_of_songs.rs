use scripture_core::prelude::*;

entities!(
    AppleTree,
    Attendants,
    BelongsTo,
    BlowUponGarden,
    Brothers,
    CallsTo,
    CityStreets,
    ComparedTo,
    Crowns,
    DaughtersOfJerusalem,
    DeathInStrength,
    Departed,
    Door,
    EnclosedGarden,
    Finds,
    FloodsCannotQuenchLove,
    Garden,
    Invitation,
    Invites,
    KnocksAt,
    LeadsTo,
    LeansOn,
    LetLoveAwakenInItsTime,
    LilyAmongThorns,
    Love,
    MothersHouse,
    Owns,
    PalmTree,
    Passed,
    Seek,
    Seeks,
    Shulammite,
    Solomon,
    SolomonsMother,
    SolomonsPalanquin,
    SongLover,
    SpiceBeds,
    SunDarkened,
    Tirzah,
    VineyardAtBaalHamon,
    VineyardKeeper,
    Vineyards,
    Winter,
    WoundedByWatchmen
);

pub fn chapter_1(w: &mut World) {
    w.appoint(Brothers, Shulammite, VineyardKeeper);
    w.mark(Shulammite, SunDarkened);
    w.link(Shulammite, Seeks, SongLover);
    w.praise(SongLover, Shulammite);
    w.praise(Shulammite, SongLover);
}

pub fn chapter_2(w: &mut World) {
    w.link(Shulammite, ComparedTo, LilyAmongThorns);
    w.link(SongLover, ComparedTo, AppleTree);
    w.mark(Winter, Passed);
    w.link(SongLover, Invites, Shulammite);
    w.command(Shulammite, LetLoveAwakenInItsTime);
}

pub fn chapter_3(w: &mut World) {
    w.move_to(Shulammite, CityStreets);
    w.link(Shulammite, Seeks, SongLover);
    w.unlink(Shulammite, Seeks, SongLover);
    w.link(Shulammite, Finds, SongLover);
    w.move_to(SongLover, MothersHouse);
    w.count(SolomonsPalanquin, Attendants, 60);
    w.link(SolomonsMother, Crowns, Solomon);
}

pub fn chapter_4(w: &mut World) {
    w.praise(SongLover, Shulammite);
    w.link(Shulammite, ComparedTo, EnclosedGarden);
    w.link(Shulammite, Invites, SongLover);
    w.command(Shulammite, BlowUponGarden);
}

pub fn chapter_5(w: &mut World) {
    w.move_to(SongLover, Garden);
    w.link(SongLover, KnocksAt, Door);
    w.mark(SongLover, Departed);
    w.mark(Shulammite, WoundedByWatchmen);
    w.praise(Shulammite, SongLover);
}

pub fn chapter_6(w: &mut World) {
    w.link(DaughtersOfJerusalem, Seek, SongLover);
    w.move_to(SongLover, SpiceBeds);
    w.link(Shulammite, BelongsTo, SongLover);
    w.link(SongLover, BelongsTo, Shulammite);
    w.link(Shulammite, ComparedTo, Tirzah);
}

pub fn chapter_7(w: &mut World) {
    w.praise(SongLover, Shulammite);
    w.link(Shulammite, ComparedTo, PalmTree);
    w.link(Shulammite, Invites, SongLover);
    w.link(Invitation, LeadsTo, Vineyards);
}

pub fn chapter_8(w: &mut World) {
    w.link(Shulammite, LeansOn, SongLover);
    w.link(Love, ComparedTo, DeathInStrength);
    w.teach(Shulammite, FloodsCannotQuenchLove);
    w.link(Solomon, Owns, VineyardAtBaalHamon);
    w.link(Shulammite, CallsTo, SongLover);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shulammite_declares_the_strength_and_endurance_of_love() {
        let mut world = World::default();
        chapter_8(&mut world);

        assert!(world.related(Love, ComparedTo, DeathInStrength));
        assert!(world.expressed(Shulammite, Expression::Teaching, FloodsCannotQuenchLove));
    }
}
