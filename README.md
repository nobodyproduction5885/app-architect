# Architect

**Side project** · Source under review

Sketch conceptual building layouts with an experimental Rust CLI.

[Current scope](docs/STATUS.md) · [Security](SECURITY.md) · [Contributing](CONTRIBUTING.md)

## Try a small example

Start with [`examples/design_intent.json`](examples/design_intent.json).

Inspect a conceptual design input and note which outputs are estimates. The structural module also omits a C-channel section calculation. Model-backed generation remains a proposal.

PDF export uses the selected paper size and the built-in Helvetica font. Labels must fit the WinAnsi character set. If a label cannot be represented, export returns an error so you can revise the label without silently losing text.

## Scope and data

This CLI is a conceptual prototype. Deflection and slenderness checks are incomplete. Do not use its results to approve a structure.

Use fictional inputs in a separate workspace. Keep credentials, personal data, exports and backups outside the checkout.

## Check the source

Use the Rust toolchain and [Cargo manifest](Cargo.toml). Start in a clean checkout at the repository root.

```sh
cargo check --locked --manifest-path Cargo.toml
```

These checks cover selected components. See [validation boundaries](docs/STATUS.md) before using the results to assess a release.

## License

[Source-available evaluation](LICENSE) applies to the original project material. Third-party components retain their own terms.
