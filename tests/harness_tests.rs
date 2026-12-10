use conformance_kit::{compare_scalar, compare_series, Fixture, FixtureError};

fn envelope(payload: &str) -> String {
    format!(
        r#"{{"fmt":"estate.data","ver":1,"kind":"quant.fixture.v1","updatedAt":"2026-12-10T00:00:00Z","data":{payload}}}"#
    )
}

#[test]
fn loads_envelope_and_reads_fields() {
    let fx = Fixture::from_json_str(&envelope(
        r#"{"name":"case","expected":[1.5,2.5],"tol":1e-9,"label":"beta"}"#,
    ))
    .expect("fixture");
    assert!(fx.is_envelope());
    assert_eq!(fx.kind(), "quant.fixture.v1");
    assert_eq!(fx.field_f64(&["tol"]).unwrap(), 1e-9);
    assert_eq!(fx.field_f64_array(&["expected"]).unwrap(), vec![1.5, 2.5]);
    assert_eq!(fx.field_str(&["label"]).unwrap(), "beta");
}

#[test]
fn rejects_non_envelope() {
    let err = Fixture::from_json_str(r#"{"hello":"world"}"#).unwrap_err();
    assert_eq!(err, FixtureError::NotEnvelope);
    let err = Fixture::from_json_str("not json").unwrap_err();
    assert_eq!(err, FixtureError::Malformed);
}

#[test]
fn missing_and_wrong_type_paths() {
    let fx = Fixture::from_json_str(&envelope(r#"{"a":{"b":1.0}}"#)).unwrap();
    assert!(matches!(fx.field_f64(&["a", "nope"]), Err(FixtureError::MissingField(_))));
    assert!(matches!(fx.field_f64(&["a"]), Err(FixtureError::WrongType(_))));
}

#[test]
fn scalar_comparison_tolerance() {
    assert!(compare_scalar(1.0, 1.0 + 1e-10, 1e-9).passed);
    assert!(!compare_scalar(1.0, 1.0 + 1e-6, 1e-9).passed);
    let c = compare_scalar(2.0, 2.5, 0.1);
    assert!(!c.passed);
    assert!((c.abs_error - 0.5).abs() < 1e-15);
}

#[test]
fn series_comparison_flags_length_mismatch() {
    let cs = compare_series(&[1.0, 2.0, 3.0], &[1.0, 2.0], 1e-9);
    assert_eq!(cs.len(), 3);
    assert!(cs[0].passed && cs[1].passed);
    assert!(!cs[2].passed, "missing actual element must fail");
    let cs = compare_series(&[1.0], &[1.0, 2.0], 1e-9);
    assert_eq!(cs.len(), 2);
    assert!(!cs[1].passed, "extra actual element must fail");
}
