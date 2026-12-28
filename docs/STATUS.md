# Architect · Current scope

Sketch conceptual building layouts with an experimental Rust CLI.

This CLI is a conceptual prototype. Deflection and slenderness checks are incomplete. Do not use its results to approve a structure.

## Validation boundaries

Start with the [source instructions](../README.md) and the [example or implementation](../examples/design_intent.json). Compare the observed result with the expected behavior before relying on it.

Run `python scripts/check-public-source.py` with Python 3.10 or later for an offline link and inventory check. It does not install dependencies, start a service or validate application behavior.

## Roadmap and limits

The status labels below come from source or project notes. A TODO records an idea without a delivery date or commitment.

- **Source TODO** · Integrate with external ML service for advanced generative layouts. [Source](../src/ai/mod.rs)
- **Unavailable** · Deflection, slenderness and C-channel section modulus have explicit limits. [Source](../src/structural/mod.rs)

## Reporting results

Record the commit, operating system, tool versions, exact command and observed output. Distinguish source checks from interactive use, installation and release qualification. Mark checks that require unavailable inputs as unverified.
