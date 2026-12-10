# conformance-kit

Golden-fixture conformance harness for numeric code: load
[estate.data](https://github.com/WyattAu/engineering-standards) fixture
envelopes (`quant.fixture.v1`), read expected values by JSON path, and
compare against your implementation under a documented tolerance.

The pattern this generalizes: expected values come from an
**independent** reference implementation; neither side is trusted;
agreement is the acceptance gate. It caught four real bugs in one week
of the WyattAu quant workshop (a hand-computed recovery index, an IR
annualisation, a Gauss-Jordan inverse, and an asset-vs-active mean).

```rust
let fx = conformance_kit::Fixture::from_json_str(&std::fs::read_to_string("case.json")?)?;
let expected = fx.field_f64_array(&["expected_beta"])?;
for c in conformance_kit::compare_series(&expected, &actual, 1e-9) {
    assert!(c.passed, "{:?}", c);
}
```
