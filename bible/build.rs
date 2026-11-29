use std::{env, fmt::Write as _, fs, path::PathBuf};

// The chapter counts determine the function pointers checked by rustc.
const CANON: &[(&str, &str, usize)] = &[
    ("Genesis", "genesis", 50),
    ("Exodus", "exodus", 40),
    ("Leviticus", "leviticus", 27),
    ("Numbers", "numbers", 36),
    ("Deuteronomy", "deuteronomy", 34),
    ("Joshua", "joshua", 24),
    ("Judges", "judges", 21),
    ("Ruth", "ruth", 4),
    ("1 Samuel", "first_samuel", 31),
    ("2 Samuel", "second_samuel", 24),
    ("1 Kings", "first_kings", 22),
    ("2 Kings", "second_kings", 25),
    ("1 Chronicles", "first_chronicles", 29),
    ("2 Chronicles", "second_chronicles", 36),
    ("Ezra", "ezra", 10),
    ("Nehemiah", "nehemiah", 13),
    ("Esther", "esther", 10),
    ("Job", "job", 42),
    ("Psalms", "psalms", 150),
    ("Proverbs", "proverbs", 31),
    ("Ecclesiastes", "ecclesiastes", 12),
    ("Song of Songs", "song_of_songs", 8),
    ("Isaiah", "isaiah", 66),
    ("Jeremiah", "jeremiah", 52),
    ("Lamentations", "lamentations", 5),
    ("Ezekiel", "ezekiel", 48),
    ("Daniel", "daniel", 12),
    ("Hosea", "hosea", 14),
    ("Joel", "joel", 3),
    ("Amos", "amos", 9),
    ("Obadiah", "obadiah", 1),
    ("Jonah", "jonah", 4),
    ("Micah", "micah", 7),
    ("Nahum", "nahum", 3),
    ("Habakkuk", "habakkuk", 3),
    ("Zephaniah", "zephaniah", 3),
    ("Haggai", "haggai", 2),
    ("Zechariah", "zechariah", 14),
    ("Malachi", "malachi", 4),
    ("Matthew", "matthew", 28),
    ("Mark", "mark", 16),
    ("Luke", "luke", 24),
    ("John", "john", 21),
    ("Acts", "acts", 28),
    ("Romans", "romans", 16),
    ("1 Corinthians", "first_corinthians", 16),
    ("2 Corinthians", "second_corinthians", 13),
    ("Galatians", "galatians", 6),
    ("Ephesians", "ephesians", 6),
    ("Philippians", "philippians", 4),
    ("Colossians", "colossians", 4),
    ("1 Thessalonians", "first_thessalonians", 5),
    ("2 Thessalonians", "second_thessalonians", 3),
    ("1 Timothy", "first_timothy", 6),
    ("2 Timothy", "second_timothy", 4),
    ("Titus", "titus", 3),
    ("Philemon", "philemon", 1),
    ("Hebrews", "hebrews", 13),
    ("James", "james", 5),
    ("1 Peter", "first_peter", 5),
    ("2 Peter", "second_peter", 3),
    ("1 John", "first_john", 5),
    ("2 John", "second_john", 1),
    ("3 John", "third_john", 1),
    ("Jude", "jude", 1),
    ("Revelation", "revelation", 22),
];

// Generate the repetitive dispatch table at compile time. All chapter bodies
// live in ordinary, hand-editable modules and can also be called directly.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let mut index = String::new();
    index.push_str("pub static BOOKS: &[crate::Book] = &[\n");
    for &(name, module, count) in CANON {
        writeln!(
            index,
            "crate::Book {{ name: {name:?}, module: {module:?}, chapters: &["
        )
        .unwrap();
        for number in 1..=count {
            writeln!(index, "books::{module}::chapter_{number},").unwrap();
        }
        index.push_str("] },\n");
    }
    index.push_str("];\n");
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("books.rs");
    fs::write(output, index).unwrap();
}
