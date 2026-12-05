# Contributing to FixLang

Adding a new language requires no engine changes:

1. Create a new JSON file in `layouts/<code>.json` (use `layouts/fa.json` or `layouts/fr.json` as a template).
2. Include the Windows `klid` (8-character hex code), `normal_map`, `shift_map`, and optional `ligatures`, `post_rules`, or `translit_to_target` / `translit_to_latin` maps.
3. Register the new file in `RAW_LAYOUTS` inside `src/loader.rs`.
4. Add unit tests in `src/converter.rs` and run `cargo test`.
5. Open a Pull Request.