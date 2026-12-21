//! Writes a document back out pretty, to see how each item comes out.
//!
//! ```text
//! cargo run --example pp
//! ```
//!
//! It reads the document below (one of every item, with a `tilemap`, a
//! `timeline` and a `palette` that hold something), writes it with two
//! spaces of indent and a space after the colon, and prints the result.
//! There is no assertion: the point is to look at what a writer would get.

fn main() {
    let text = r##"[
  {"utul": "0.1"},
  {"type": "sprite", "name": "cat", "classes": ["body", "tail"], "pixels": ["⬛⬜", "⬜⬛"]},
  {"type": "sprite", "name": "tail", "pixels": ["⬛"]},
  {"type": "composition", "name": "kitty", "width": 4, "height": 4,
   "placements": [{"item": "cat"}, {"item": "tail", "x": -1, "y": 2}]},
  {"type": "effect", "name": "cut", "item": "kitty",
   "ops": [{"op": "clip", "x": 1, "y": 0, "width": 2, "height": 1}]},
  {"type": "alias", "name": "puss", "item": "kitty"},
  {"type": "tilemap", "name": "field", "tiles": [["tail", "tail"], ["tail", "tail"]]},
  {"type": "timeline", "name": "walk", "frames": [
    {"item": "cat", "duration": 2},
    {"item": "cat", "duration": 1}]},
  {"type": "palette", "name": "p", "colors": [
    {"tint": "red", "ink": "#cc3333"},
    {"class": "body", "ink": "#ff8800", "blank": "#ffffff00"},
    {"ink": "#000000"}]},
  {"type": "tint", "name": "red", "item": "puss"},
  {"type": "rendering", "name": "main", "item": "walk", "palettes": ["p"], "timescale": 12}
]"##;

    let path = utul::DocumentPath::new("example.json").expect("a relative path");
    let document = match utul::Document::parse(path, text) {
        Ok(document) => document,
        Err(err) => {
            eprintln!("the example document is not valid: {err}");
            std::process::exit(1);
        }
    };
    let pretty = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&document)
    })
    .to_string();
    println!("{pretty}");
}
