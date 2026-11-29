use bible::books::{ezra, genesis, john, proverbs};
use bible::{BOOKS, Event, Expression, World, book};

#[test]
fn every_chapter_runs_independently_and_in_book_order() {
    assert_eq!(BOOKS.len(), 66);
    assert_eq!(BOOKS.iter().map(|b| b.chapters.len()).sum::<usize>(), 1_189);
    for book in BOOKS {
        let mut sequential = World::default();
        for (i, &chapter) in book.chapters.iter().enumerate() {
            let mut standalone = World::default();
            chapter(&mut standalone);
            assert!(
                !standalone.events().is_empty(),
                "{} {} was empty",
                book.name,
                i + 1
            );
            let previous = sequential.events().len();
            chapter(&mut sequential);
            assert!(
                sequential.events().len() > previous,
                "{} {} made no transition",
                book.name,
                i + 1
            );
        }
        assert!(book.chapter(0).is_none());
        assert!(book.chapter(book.chapters.len() + 1).is_none());
    }
}

#[test]
fn the_flood_recedes_and_noah_leaves_the_ark() {
    let mut world = World::default();
    genesis::chapter_6(&mut world);
    assert_eq!(world.creator(genesis::Ark), Some(genesis::Noah));
    genesis::chapter_7(&mut world);
    assert!(world.located(genesis::Noah, genesis::Ark));
    assert!(world.has(genesis::Earth, genesis::Flooded));
    assert_eq!(
        world.quantity(genesis::Flood, genesis::DaysOfRain),
        Some(40)
    );
    genesis::chapter_8(&mut world);
    assert!(!world.has(genesis::Earth, genesis::Flooded));
    assert!(world.located(genesis::Noah, genesis::DryLand));
}

#[test]
fn a_proverb_applies_its_consequence_when_the_premise_holds() {
    let mut world = World::default();
    proverbs::chapter_2(&mut world);
    assert!(!world.has(proverbs::Seeker, proverbs::Discerning));
    world.mark(proverbs::Seeker, proverbs::CherishesWisdom);
    proverbs::chapter_2(&mut world);
    assert!(world.has(proverbs::Seeker, proverbs::Discerning));
}

#[test]
fn numbered_books_and_single_chapter_books_resolve() {
    assert_eq!(book("1 john").unwrap().chapters.len(), 5);
    assert_eq!(book("first_john").unwrap().name, "1 John");
    assert!(book("obadiah").unwrap().chapter(1).is_some());
    assert!(book("obadiah").unwrap().chapter(2).is_none());
    assert!(book("John").unwrap().chapter(21).is_some());
}

#[test]
fn the_healing_at_siloam_changes_the_mans_condition() {
    let mut world = World::default();
    john::chapter_9(&mut world);
    assert!(!world.has(john::ManBornBlind, john::Blindness));
    assert!(world.has(john::ManBornBlind, john::Sighted));
    assert!(world.events().contains(&Event::Healed {
        healer: john::Jesus,
        patient: john::ManBornBlind,
        condition: john::Blindness
    }));
}

#[test]
fn ezras_caravan_delivers_the_vessels_to_the_temple() {
    let mut world = World::default();
    ezra::chapter_8(&mut world);
    assert!(world.expressed(ezra::Ezra, Expression::Prayer, ezra::SafeJourney));
    assert!(world.located(ezra::EzrasCaravan, ezra::Jerusalem));
    assert!(!world.possesses(ezra::PriestlyCustodians, ezra::SilverGoldAndVessels));
    assert!(world.possesses(ezra::TempleOfficials, ezra::SilverGoldAndVessels));
}
