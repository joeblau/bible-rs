# Bible in Rust

Each of the 66 books in the Protestant canon has a Rust module. Each of its 1,189 chapters has a function that takes a mutable `World`. The functions adapt selected events, laws, prayers, prophecies, and teachings from each chapter. The chapter numbering follows the [66-book King James Bible](https://www.gutenberg.org/files/30/30-h/30-h.htm).

The Gospel modules use the longer ending of Mark 16 and the reading of seventy disciples in Luke 10.

## Run a chapter

```sh
cargo run -- list
cargo run -- run Genesis 7
cargo run -- run 1 Samuel 3
cargo run -- run Ruth
cargo test --workspace
```

Running a single chapter starts with an empty world and prints its events in order. Running a book carries the same world from chapter to chapter. A world represents the account you choose to execute. For example, running each Gospel in a fresh world lets you inspect each account of the resurrection independently.

## Query the story

```rust
use bible::{books::genesis, World};

let mut world = World::default();
genesis::chapter_6(&mut world);
assert_eq!(world.creator(genesis::Ark), Some(genesis::Noah));

genesis::chapter_7(&mut world);
assert!(world.located(genesis::Noah, genesis::Ark));
assert!(world.has(genesis::Earth, genesis::Flooded));

genesis::chapter_8(&mut world);
assert!(world.located(genesis::Noah, genesis::DryLand));
assert!(!world.has(genesis::Earth, genesis::Flooded));
```

The `bible/src/books` directory contains the chapter implementations. The `scripture-core` crate owns locations, quantities, possessions, conditions, and relationships. A gift transfers an item between participants. Healing removes the named condition. A prayer or promise records its speaker, kind, and subject, so a caller can distinguish a request from its fulfillment. `world.events()` preserves previous transitions after the current state changes.

For runtime lookup, `bible::book("Genesis")` returns the book and `book.chapter(7)` returns its one-based chapter function. Cargo builds the lookup table from canonical chapter counts, so a missing chapter function fails compilation.
