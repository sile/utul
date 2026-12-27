utul
====

[![utul](https://img.shields.io/crates/v/utul.svg)](https://crates.io/crates/utul)
[![Documentation](https://docs.rs/utul/badge.svg)](https://docs.rs/utul)
[![Actions Status](https://github.com/sile/utul/workflows/CI/badge.svg)](https://github.com/sile/utul/actions)
![License](https://img.shields.io/crates/l/utul)

A JSON-based language and file format for describing pixel art.

- JSON: a document is an array of *items*.
- Every item is an object whose `type` names it.
- Items are named and referred to by name.
- Edited and rendered with [`utu`](https://github.com/sile/utu).


Example
-------

```rust
use utul::{Document, DocumentPath, ItemName, Library, Ticks};

let text = r##"[
  {"utul": "0.1"},
  {"type": "sprite", "name": "dot", "pixels": ["⬛⬛", "⬛⬜"]},
  {"type": "rendering", "name": "main", "item": "dot"}
]"##;
let path = DocumentPath::new("cat.json").expect("a path");
let document = Document::parse(path.clone(), text).expect("the document is valid");

let mut library = Library::new();
library.add(document).expect("the document is checked");

let name = ItemName::new(path, "main").expect("the name has no `@`");
let rendering = library
    .resolve_item(&name)
    .and_then(|item| item.as_rendering())
    .expect("there is a rendering");
let frame = library
    .draw(rendering, Ticks::new(0))
    .expect("tick 0 is inside the picture's length");

assert_eq!((frame.width, frame.height), (2, 2));
assert_eq!(frame.pixels[0], utul::Rgba::BLACK);
assert_eq!(frame.pixels[3], utul::Rgba::TRANSPARENT);
```


Where things are
----------------

[`SPEC.md`](SPEC.md) — the language itself: every item, every rule. This
is the authority.
