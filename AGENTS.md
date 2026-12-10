# AGENTS.md — conformance-kit

Golden-fixture harness (N-02 of the quant workshop). Testing-tools crate.

## Hard rules

1. Fixtures are estate.data envelopes; never invent a second fixture format.
2. Tolerance is always explicit at the comparison site, never a default hidden here.
3. Length mismatch in series comparison MUST fail (never silently truncate).
4. CI is the shared rust-kit workflow, tier a.

## Known traps

- The std test prelude masks no_std errors: the package-verify build is the truth
  (learned publishing analytics-kit: vec! and float intrinsics compiled in tests but
  not in the tarball).
