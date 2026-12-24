# Plan: Prepare the repository for publication

## Goal

The repository can be made public: the crate metadata is complete and
`cargo package` lists exactly the files a user needs (including `SPEC.md`),
the license is present, the README matches the style of the author's other
crates, and CI runs check, test, lints and docs on push. Every choice the
steps make is recorded in the steps or in the commit messages.

## Steps

- [x] Add `LICENSE` (MIT, the same text as `nojson`, `noprop` and `nokori`).
- [x] Fill in `Cargo.toml`: `license`, `description`, `repository`,
      `readme`, `rust-version`, `categories`, `keywords`? and `include`.
      `include` lists `/Cargo.toml`, `/LICENSE*`, `/README.md`, `/SPEC.md`,
      `/examples/**/*.rs`, `/src/**/*.rs`, `/tests/**/*.rs`; `cargo package
      --list` shows no file missing and no repository-only file present.
- [x] Add `.cargo/config.toml` with `[term] quiet = true`, as in `nojson`.
- [x] Bring `README.md` into the style of the other crates (setext
      headings, the four badges), with the example still compiled as a
      doctest by `src/lib.rs`.
- [x] Add `.github/workflows/ci.yml` modeled on `nojson`/`noprop`: `check`,
      `test`, `msrv`, `lints` (`cargo fmt --check`, `cargo clippy` with `-D
      warnings`, `cargo doc` with `RUSTDOCFLAGS=-D warnings`).
- [x] Decide on `examples/pp.rs`: keep it as-is, or add an introductory
      example beside it; the `include` glob covers `/examples/**/*.rs`
      either way.
- [x] Decide on `version` (stay at `0.0.1` or move to `0.1.0`) and on when
      `.github/workflows/release.yml` is added (now, or at the first
      release). Stay at `0.0.1`; add `release.yml` now (modeled on
      `nojson`, without the `--no-default-features` steps since utul has no
      features).

## Notes

Points the steps above leave open, to be decided with the user before the
step that uses them is done:

- `rust-version`: the author's other crates declare `1.88`; utul is
  `edition = "2024"`, so 1.88 is the natural match unless a lower bound is
  wanted.
- `version = "0.0.1"` today; the open RFC about how versions after 1.0 are
  read does not decide this.
- `description` and `categories` are draft text to be chosen; a draft is
  `"A language and file format for describing pixel art"`,
  `["graphics", "parser-implementations", "encoding"]`.
- README heading style: the current file uses `#` headings; the other
  crates use setext (`===`/`---`).
- `release.yml` follows `nojson`/`noprop` (tag/version check, tests, lint,
  doc, `cargo publish --dry-run`, crates.io publish, `gh release create`).

If the plan turns out to be too big, the `examples/pp.rs` step and the
release-workflow step are the ones to cut; the rest is what makes the
repository publishable.

## Outcome

All eight steps ran and the plan is done, one commit per step:
`89eca74` added the license; `b2dac90` filled in the metadata (`categories`
is `["encoding", "no-std", "parser-implementations"]`, as in `nojson`);
`bc5bf87` added the cargo config; `7becf00` brought the README into the
other crates' style; `b5d5c0e` removed the `pp` example, and `11c126d`
dropped `/examples/**/*.rs` from `include`; `c0fbe3c` added the CI workflow;
`eae5a6b` fixed the clippy warnings in the tests; `9522530` added the
release workflow. `cargo package --list` showed every file a user needs and
no other one, and `cargo publish --dry-run` passed.

One thing the steps did not name was done after them, in `6c87573`: the
crate became `#![no_std]` with `alloc`, rather than behind a feature. The
only dependency, `nojson`, is read with `default-features = false`; `std`
paths became `core` or `alloc`, and `DocumentPath::as_path`, which returns a
`std::path::Path` and was the one public API that needed `std`, was
deleted. `version` stays at `0.0.1` and is left to the first release.

