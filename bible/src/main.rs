use bible::{BOOKS, Book, World, book};
use std::{
    env,
    io::{self, Write},
    process::ExitCode,
};

const USAGE: &str = "Usage: bible list | bible run <book> [chapter]";

fn show_chapter(
    output: &mut impl Write,
    book: &Book,
    number: usize,
    chapter: bible::Chapter,
    world: &mut World,
) -> io::Result<()> {
    let start = world.events().len();
    chapter(world);
    writeln!(output, "{} {number}", book.name)?;
    for event in &world.events()[start..] {
        writeln!(output, "  {event:?}")?;
    }
    Ok(())
}

fn run(args: &[String], output: &mut impl Write) -> Result<(), Box<dyn std::error::Error>> {
    match args {
        [cmd] if cmd == "-h" || cmd == "--help" => writeln!(output, "{USAGE}")?,
        [cmd] if cmd == "list" => {
            for book in BOOKS {
                writeln!(output, "{} ({})", book.name, book.chapters.len())?;
            }
        }
        [cmd, title @ ..] if cmd == "run" && !title.is_empty() => {
            let mut world = World::default();
            if let Some(book) = book(&title.join(" ")) {
                for (index, &chapter) in book.chapters.iter().enumerate() {
                    show_chapter(output, book, index + 1, chapter, &mut world)?;
                }
            } else {
                let (last, words) = title.split_last().unwrap();
                let name = words.join(" ");
                let book = book(&name).ok_or_else(|| {
                    format!(
                        "Unknown book: {}. Use 'bible list' for book titles.",
                        title.join(" ")
                    )
                })?;
                let number = last
                    .parse::<usize>()
                    .ok()
                    .and_then(|n| book.chapter(n).map(|chapter| (n, chapter)));
                let (number, chapter) = number.ok_or_else(|| {
                    format!(
                        "{} has chapters 1 through {}.",
                        book.name,
                        book.chapters.len()
                    )
                })?;
                show_chapter(output, book, number, chapter, &mut world)?;
            }
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match run(&args, &mut io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err)
            if err
                .downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe) =>
        {
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn invoke(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
        let args = args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
        let mut output = Vec::new();
        run(&args, &mut output)?;
        Ok(String::from_utf8(output)?)
    }

    #[test]
    fn multipart_and_quoted_titles_select_the_same_single_chapter() {
        let output = invoke(&["run", "1", "Samuel", "3"]).unwrap();
        assert_eq!(output, invoke(&["run", "1 Samuel", "3"]).unwrap());
        let headings: Vec<_> = output
            .lines()
            .filter(|line| !line.starts_with("  "))
            .collect();
        assert_eq!(headings, ["1 Samuel 3"]);
        assert!(output.lines().any(|line| line.starts_with("  ")));
    }

    #[test]
    fn running_jonah_prints_each_chapters_events_once() {
        let mut chapter_output = String::new();
        for chapter in ["1", "2", "3", "4"] {
            chapter_output.push_str(&invoke(&["run", "Jonah", chapter]).unwrap());
        }
        assert_eq!(invoke(&["run", "Jonah"]).unwrap(), chapter_output);
    }

    #[test]
    fn invalid_chapters_report_the_books_valid_range() {
        for chapter in ["0", "2", "-1", "one"] {
            let err = invoke(&["run", "Jude", chapter]).unwrap_err();
            assert!(
                err.to_string().contains("Jude has chapters 1 through 1"),
                "{chapter}: {err}"
            );
        }
    }

    #[test]
    fn unknown_books_and_missing_arguments_report_distinct_errors() {
        assert!(
            invoke(&["run", "Atlantis", "3"])
                .unwrap_err()
                .to_string()
                .contains("Unknown book: Atlantis")
        );
        assert_eq!(invoke(&["run"]).unwrap_err().to_string(), USAGE);
    }
}
