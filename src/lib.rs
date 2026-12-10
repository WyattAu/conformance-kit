//! Conformance harness (N-02): golden-fixture loading and comparison
//! for numeric code, in the estate.data envelope.
//!
//! The pattern this crate generalizes, proven against four real bugs
//! in one week of the quant workshop: expected values come from an
//! INDEPENDENT reference implementation, are stored as fixtures, and
//! both sides are compared under a documented tolerance. Neither
//! implementation is trusted; agreement is the acceptance gate.
//!
//! Fixtures are estate.data envelopes: `fmt: estate.data`, `ver: 1`,
//! `kind: quant.fixture.v1`, `data` holding the case payload.
//!
//! ```no_run
//! # use conformance_kit::Fixture;
//! let text = std::fs::read_to_string("case.json").expect("read");
//! let fx = Fixture::from_json_str(&text)?;
//! assert_eq!(fx.kind(), "quant.fixture.v1");
//! let expected: Vec<f64> = fx.field_f64_array(&["expected_beta"])?;
//! # Ok::<(), conformance_kit::FixtureError>(())
//! ```

#![cfg_attr(not(feature = "std"), no_std)]
extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

/// Fixture loading and field-access errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixtureError {
    /// Not an estate.data envelope (fmt missing or wrong).
    NotEnvelope,
    /// A path segment was not found.
    MissingField(String),
    /// A value was not the expected JSON type.
    WrongType(String),
    /// JSON could not be parsed.
    Malformed,
}

impl core::fmt::Display for FixtureError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotEnvelope => write!(f, "not an estate.data envelope"),
            Self::MissingField(p) => write!(f, "missing field: {p}"),
            Self::WrongType(p) => write!(f, "wrong type at: {p}"),
            Self::Malformed => write!(f, "malformed fixture JSON"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for FixtureError {}

/// A parsed fixture envelope. Field access is path-based:
/// `["data", "expected", "beta"]` walks the JSON object tree.
///
/// The payload is kept as a compact JSON string (this crate carries no
/// serde dependency); accessors parse the relevant slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fixture {
    fmt: String,
    ver: u32,
    kind: String,
    payload: String,
}

/// One comparison outcome.
#[derive(Debug, Clone, PartialEq)]
pub struct Comparison {
    pub expected: f64,
    pub actual: f64,
    pub abs_error: f64,
    pub tolerance: f64,
    pub passed: bool,
}

impl Fixture {
    /// Parse from JSON text. `std` convenience.
    ///
    /// # Errors
    /// [`FixtureError::Malformed`] on invalid JSON;
    /// [`FixtureError::NotEnvelope`] when `fmt` is not `estate.data`.
    #[cfg(feature = "std")]
    pub fn from_json_str(s: &str) -> Result<Self, FixtureError> {
        let v: serde_json::Value = serde_json::from_str(s).map_err(|_| FixtureError::Malformed)?;
        Self::from_value(v)
    }

    #[cfg(feature = "std")]
    fn from_value(v: serde_json::Value) -> Result<Self, FixtureError> {
        let fmt = v.get("fmt").and_then(|x| x.as_str()).unwrap_or_default();
        if fmt != "estate.data" {
            return Err(FixtureError::NotEnvelope);
        }
        let ver = v.get("ver").and_then(|x| x.as_u64()).unwrap_or(1) as u32;
        let kind = v.get("kind").and_then(|x| x.as_str()).unwrap_or_default().to_string();
        let payload = v.get("data").cloned().unwrap_or(serde_json::Value::Null).to_string();
        Ok(Self { fmt: fmt.to_string(), ver, kind, payload })
    }

    /// The envelope's `kind` string.
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The envelope version.
    #[must_use]
    pub fn ver(&self) -> u32 {
        self.ver
    }

    /// Whether the envelope header is well-formed.
    #[must_use]
    pub fn is_envelope(&self) -> bool {
        self.fmt == "estate.data" && self.ver >= 1
    }

    /// Walk a path and return a f64.
    ///
    /// # Errors
    /// [`FixtureError::MissingField`] or [`FixtureError::WrongType`].
    #[cfg(feature = "std")]
    pub fn field_f64(&self, path: &[&str]) -> Result<f64, FixtureError> {
        let v = self.walk(path)?;
        v.as_f64().ok_or_else(|| FixtureError::WrongType(path.join(".")))
    }

    /// Walk a path and return an array of f64.
    ///
    /// # Errors
    /// [`FixtureError::MissingField`] or [`FixtureError::WrongType`].
    #[cfg(feature = "std")]
    pub fn field_f64_array(&self, path: &[&str]) -> Result<Vec<f64>, FixtureError> {
        let v = self.walk(path)?;
        let arr = v.as_array().ok_or_else(|| FixtureError::WrongType(path.join(".")))?;
        arr.iter()
            .map(|x| x.as_f64().ok_or_else(|| FixtureError::WrongType(path.join("."))))
            .collect()
    }

    /// Walk a path and return a string.
    ///
    /// # Errors
    /// [`FixtureError::MissingField`] or [`FixtureError::WrongType`].
    #[cfg(feature = "std")]
    pub fn field_str(&self, path: &[&str]) -> Result<String, FixtureError> {
        let v = self.walk(path)?;
        v.as_str().map(alloc::string::ToString::to_string).ok_or_else(|| FixtureError::WrongType(path.join(".")))
    }

    #[cfg(feature = "std")]
    fn walk(&self, path: &[&str]) -> Result<serde_json::Value, FixtureError> {
        let mut v: serde_json::Value =
            serde_json::from_str(&self.payload).map_err(|_| FixtureError::Malformed)?;
        for seg in path {
            v = v.get(*seg).cloned().ok_or_else(|| FixtureError::MissingField((*seg).to_string()))?;
        }
        Ok(v)
    }
}

/// Compare a scalar under a documented tolerance.
#[must_use]
pub fn compare_scalar(expected: f64, actual: f64, tolerance: f64) -> Comparison {
    let abs_error = (expected - actual).abs();
    Comparison { expected, actual, abs_error, tolerance, passed: abs_error <= tolerance }
}

/// Compare two series element-wise; returns one outcome per index.
/// Length mismatch is a failure recorded at the first extra index
/// (expected NaN, actual the extra value, or vice versa).
#[must_use]
pub fn compare_series(expected: &[f64], actual: &[f64], tolerance: f64) -> Vec<Comparison> {
    let mut out = Vec::with_capacity(expected.len().max(actual.len()));
    for i in 0..expected.len().max(actual.len()) {
        match (expected.get(i), actual.get(i)) {
            (Some(&e), Some(&a)) => out.push(compare_scalar(e, a, tolerance)),
            (Some(&e), None) => out.push(Comparison {
                expected: e, actual: f64::NAN, abs_error: f64::INFINITY, tolerance, passed: false,
            }),
            (None, Some(&a)) => out.push(Comparison {
                expected: f64::NAN, actual: a, abs_error: f64::INFINITY, tolerance, passed: false,
            }),
            (None, None) => break,
        }
    }
    out
}
