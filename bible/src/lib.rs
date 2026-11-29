//! The books in canonical order and their independently executable chapters.

pub use scripture_core::{Entity, Event, Expression, World};

pub mod books;
include!(concat!(env!("OUT_DIR"), "/books.rs"));

pub type Chapter = fn(&mut World);

pub struct Book {
    pub name: &'static str,
    pub module: &'static str,
    pub chapters: &'static [Chapter],
}

impl Book {
    /// Resolve a one-based biblical chapter number.
    pub fn chapter(&self, number: usize) -> Option<Chapter> {
        self.chapters.get(number.checked_sub(1)?).copied()
    }

    pub fn run(&self, world: &mut World) {
        for chapter in self.chapters {
            chapter(world);
        }
    }
}

/// Find a book by title or Rust module name, ignoring ASCII case.
pub fn book(name: &str) -> Option<&'static Book> {
    let name = name.trim();
    let name = if name.eq_ignore_ascii_case("Song of Solomon") {
        "Song of Songs"
    } else {
        name
    };
    BOOKS
        .iter()
        .find(|book| book.name.eq_ignore_ascii_case(name) || book.module.eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use books::jonah;

    #[test]
    fn alternate_titles_and_module_names_find_the_same_book() {
        let canonical = book("Song of Songs").unwrap();
        for title in [" Song of Solomon ", "SONG_OF_SONGS", "song of songs"] {
            assert!(std::ptr::eq(book(title).unwrap(), canonical), "{title}");
        }
        assert!(book("").is_none());
        assert!(book("Songs").is_none());
    }

    #[test]
    fn chapter_two_dispatches_to_jonahs_prayer() {
        let jonah = book("Jonah").unwrap();
        let mut world = World::default();
        jonah.chapter(2).unwrap()(&mut world);

        assert!(world.expressed(
            jonah::Jonah,
            Expression::Prayer,
            jonah::DeliveranceFromTheDeep
        ));
        assert!(world.located(jonah::Jonah, jonah::DryLand));
        assert!(jonah.chapter(usize::MAX).is_none());
    }

    #[test]
    fn running_a_book_appends_its_chapters_in_order_to_the_supplied_world() {
        let mut expected = World::default();
        expected.mark(jonah::Jonah, Entity("ReaderCheckpoint"));
        jonah::chapter_1(&mut expected);
        jonah::chapter_2(&mut expected);
        jonah::chapter_3(&mut expected);
        jonah::chapter_4(&mut expected);

        let mut actual = World::default();
        actual.mark(jonah::Jonah, Entity("ReaderCheckpoint"));
        book("Jonah").unwrap().run(&mut actual);
        assert_eq!(actual.events(), expected.events());
        assert!(actual.located(jonah::Jonah, jonah::EastOfNineveh));
    }
}
