# vendor/galeed-crates

A source snapshot of three crates of the GALEED desktop app (`galeed`, `galeed-roster`, `galeed-evidence`), taken
whole from GALEED's source at commit `27208ce1`. ERAVON's crates `eravon-galeed`, `eravon-evidence` and
`eravon-roster` depend on it by path, and the app's and the command line's build scripts read its BIP-39 word list.

It is not a member of the root workspace (the root `Cargo.toml` excludes `vendor`). `FAMILY-LITERALS.md` is the
family literal registry these crates read. Licence: MIT, as each crate's `Cargo.toml` states.
