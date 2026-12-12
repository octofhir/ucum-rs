//! FHIR integration for UCUM operations.
//!
//! This module provides integration between the UCUM core library and FHIR,
//! allowing for conversion between UCUM units and FHIR Quantity data types.
//! Enable `fhir-quantity` for `no_std` + `alloc` or `fhir` for the full library.

use crate::prelude::*;
use crate::{EvalResult, Quantity as UcumQuantity, UcumError, convert_evaluated, eval};
use thiserror::Error;

use serde::{Deserialize, Serialize};

/// Error type for FHIR integration.
#[derive(Error, Debug)]
pub enum FhirError {
    /// Error from the UCUM core library.
    #[error("UCUM error: {0}")]
    UcumError(#[from] UcumError),

    /// Missing the required field.
    #[error("Missing required field: {0}")]
    MissingField(&'static str),

    /// Invalid UCUM code.
    #[error("Invalid UCUM code: {}", crate::error::excerpt(.0))]
    InvalidCode(String),

    /// Invalid system URI.
    #[error("Invalid system URI: {}", crate::error::excerpt(.0))]
    InvalidSystem(String),
}

/// FHIR Quantity data type.
///
/// This struct represents a FHIR Quantity, which is a measured amount or an amount that can
/// potentially be measured. The FHIR Quantity data type includes a value and a unit, where
/// the unit may be a UCUM code.
///
/// See the [FHIR Quantity](http://hl7.org/fhir/datatypes.html#Quantity) documentation for more details.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FhirQuantity {
    /// The value of the quantity.
    pub value: f64,

    /// The human-readable unit representation.
    pub unit: Option<String>,

    /// The system that defines the coded unit form.
    /// For UCUM, this is `http://unitsofmeasure.org`.
    pub system: Option<String>,

    /// The coded form of the unit, from the system.
    /// For UCUM, this is the UCUM code.
    pub code: Option<String>,

    /// The [FHIR comparator](https://hl7.org/fhir/R5/codesystem-quantity-comparator.html)
    /// qualifying the value, e.g. `<`, `<=`, `>=`, `>`, or `ad`.
    pub comparator: Option<String>,
}

impl Default for FhirQuantity {
    fn default() -> Self {
        Self {
            value: 0.0,
            unit: None,
            system: None,
            code: None,
            comparator: None,
        }
    }
}

impl FhirQuantity {
    /// Create a new FHIR Quantity with a UCUM code.
    ///
    /// This is a convenience method for creating a FHIR Quantity with a UCUM code.
    /// It sets the system to `http://unitsofmeasure.org` and the code to the provided UCUM code.
    ///
    /// # Arguments
    ///
    /// * `value` - The value of the quantity.
    /// * `ucum_code` - The UCUM code for the unit.
    ///
    /// # Returns
    ///
    /// A new FHIR Quantity with the provided value and UCUM code.
    ///
    /// # Examples
    ///
    /// ```
    /// use octofhir_ucum::fhir::FhirQuantity;
    ///
    /// let quantity = FhirQuantity::with_ucum_code(10.0, "mg");
    /// assert_eq!(quantity.value, 10.0);
    /// assert_eq!(quantity.code, Some("mg".to_string()));
    /// assert_eq!(quantity.system, Some("http://unitsofmeasure.org".to_string()));
    /// ```
    pub fn with_ucum_code(value: f64, ucum_code: &str) -> Self {
        Self {
            value,
            unit: Some(ucum_code.to_string()),
            system: Some("http://unitsofmeasure.org".to_string()),
            code: Some(ucum_code.to_string()),
            comparator: None,
        }
    }

    /// Check if this quantity uses UCUM units.
    ///
    /// # Returns
    ///
    /// `true` if the system is `http://unitsofmeasure.org`, `false` otherwise.
    pub fn is_ucum(&self) -> bool {
        self.system
            .as_ref()
            .map(|s| s == "http://unitsofmeasure.org")
            .unwrap_or(false)
    }

    /// Convert this FHIR Quantity to a UCUM Quantity.
    ///
    /// # Returns
    ///
    /// A Result containing the UCUM Quantity, or an error if the conversion fails.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The system is not `http://unitsofmeasure.org`
    /// - The code is missing
    /// - The code is not a valid UCUM code (case sensitive)
    /// - The measurement is infinite or NaN (UCUM §18.5)
    pub fn to_ucum_quantity(&self) -> Result<UcumQuantity, FhirError> {
        let (unit, _) = eval(self.measurement_code()?)?;
        Ok(UcumQuantity {
            value: self.value,
            unit,
        })
    }

    fn measurement_code(&self) -> Result<&str, FhirError> {
        if !self.is_ucum() {
            return Err(FhirError::InvalidSystem(
                self.system.clone().unwrap_or_else(|| "None".to_string()),
            ));
        }
        let code = self
            .code
            .as_deref()
            .ok_or(FhirError::MissingField("code"))?;
        if !self.value.is_finite() {
            return Err(
                UcumError::non_finite_value("FHIR Quantity", &self.value.to_string()).into(),
            );
        }
        Ok(code)
    }
}

/// Trait for converting to a FHIR Quantity.
pub trait ToFhirQuantity {
    /// Convert to a FHIR Quantity.
    ///
    /// # Returns
    ///
    /// A Result containing the FHIR Quantity, or an error if the conversion fails.
    fn to_fhir_quantity(&self) -> Result<FhirQuantity, FhirError>;
}

impl ToFhirQuantity for UcumQuantity {
    fn to_fhir_quantity(&self) -> Result<FhirQuantity, FhirError> {
        // Convert the UnitExpr to a string
        let code = format!("{}", self.unit);

        // Create a FHIR Quantity
        Ok(FhirQuantity {
            value: self.value,
            unit: Some(code.clone()),
            system: Some("http://unitsofmeasure.org".to_string()),
            code: Some(code),
            comparator: None,
        })
    }
}

/// A decreasing scale reverses a bound (UCUM §21.2 and §22.4). All proper
/// unit magnitudes and prefix scales are positive. Among the UCUM functions,
/// only logarithms with a negative coefficient, such as pH, decrease.
fn decreasing(unit: &EvalResult) -> bool {
    unit.special
        .and_then(|s| s.unit.special.logarithm())
        .is_some_and(|((numerator, _), _)| numerator < 0)
}

fn converted_comparator<'a>(
    comparator: Option<&'a str>,
    from: &EvalResult,
    to: &EvalResult,
) -> Option<&'a str> {
    if decreasing(from) == decreasing(to) {
        return comparator;
    }
    match comparator {
        Some("<") => Some(">"),
        Some(">") => Some("<"),
        Some("<=") => Some(">="),
        Some(">=") => Some("<="),
        other => other,
    }
}

/// Convert a FHIR Quantity with a UCUM code to another UCUM unit, as [`crate::convert`]
/// does. A decreasing conversion reverses inequalities, preserving strictness.
/// Other comparators, including `ad`, are carried through unchanged.
///
/// ```
/// use octofhir_ucum::fhir::{FhirQuantity, convert_quantity};
///
/// let quantity = FhirQuantity::with_ucum_code(37.0, "Cel");
/// let converted = convert_quantity(&quantity, "[degF]").unwrap();
/// assert!((converted.value - 98.6).abs() < 1e-9);
/// ```
pub fn convert_quantity(
    quantity: &FhirQuantity,
    target_unit: &str,
) -> Result<FhirQuantity, FhirError> {
    let source_code = quantity.measurement_code()?;
    let (_, source) = eval(source_code)?;
    let (_, target) = eval(target_unit)?;
    let value = convert_evaluated(quantity.value, source_code, &source, target_unit, &target)?;
    let comparator = converted_comparator(quantity.comparator.as_deref(), &source, &target);
    Ok(FhirQuantity {
        comparator: comparator.map(str::to_string),
        ..FhirQuantity::with_ucum_code(value, target_unit)
    })
}

fn within_tolerance(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() / a.abs().max(b.abs()) < 1e-6
}

/// Whether two FHIR Quantities represent the same value or the same bound.
/// The comparator must match after conversion. The relative error must be
/// below 1e-6 in both units. Zero only matches zero on its scale.
///
/// ```
/// use octofhir_ucum::fhir::{FhirQuantity, are_equivalent};
///
/// let mut limit = FhirQuantity::with_ucum_code(0.5, "g");
/// limit.comparator = Some("<".into());
/// let mut result = FhirQuantity::with_ucum_code(500.0, "mg");
/// assert!(!are_equivalent(&limit, &result)?);
/// result.comparator = Some("<".into());
/// assert!(are_equivalent(&limit, &result)?);
/// # Ok::<(), octofhir_ucum::fhir::FhirError>(())
/// ```
///
/// # Errors
///
/// Returns an error for invalid or incommensurable units, non-finite values,
/// or a conversion outside the numeric range or domain of either unit.
pub fn are_equivalent(a: &FhirQuantity, b: &FhirQuantity) -> Result<bool, FhirError> {
    let a_code = a.measurement_code()?;
    let b_code = b.measurement_code()?;
    let (_, a_unit) = eval(a_code)?;
    if a_code == b_code {
        return Ok(a.comparator == b.comparator && within_tolerance(a.value, b.value));
    }
    let (_, b_unit) = eval(b_code)?;
    let b_in_a = convert_evaluated(b.value, b_code, &b_unit, a_code, &a_unit)?;
    // A relative error depends on the origin of the scale (e.g. Cel vs K).
    // Check both directions so the caller's choice of operand order is immaterial.
    let a_in_b = convert_evaluated(a.value, a_code, &a_unit, b_code, &b_unit)?;
    Ok(
        a.comparator.as_deref() == converted_comparator(b.comparator.as_deref(), &b_unit, &a_unit)
            && within_tolerance(a.value, b_in_a)
            && within_tolerance(b.value, a_in_b),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fhir_quantity_with_ucum_code() {
        let quantity = FhirQuantity::with_ucum_code(10.0, "mg");
        assert_eq!(quantity.value, 10.0);
        assert_eq!(quantity.code, Some("mg".to_string()));
        assert_eq!(
            quantity.system,
            Some("http://unitsofmeasure.org".to_string())
        );
    }

    #[test]
    fn test_is_ucum() {
        let quantity = FhirQuantity::with_ucum_code(10.0, "mg");
        assert!(quantity.is_ucum());

        let quantity = FhirQuantity {
            value: 10.0,
            unit: Some("mg".to_string()),
            system: Some("http://example.org".to_string()),
            code: Some("mg".to_string()),
            comparator: None,
        };
        assert!(!quantity.is_ucum());
    }

    #[test]
    fn test_to_ucum_quantity() {
        let quantity = FhirQuantity::with_ucum_code(10.0, "mg");
        let ucum_quantity = quantity.to_ucum_quantity().unwrap();
        assert_eq!(ucum_quantity.value, 10.0);
        assert_eq!(format!("{}", ucum_quantity.unit), "mg");
    }

    #[test]
    fn test_to_fhir_quantity() {
        let expr = crate::parse_expression("mg").unwrap();
        let ucum_quantity = UcumQuantity {
            value: 10.0,
            unit: expr,
        };
        let fhir_quantity = ucum_quantity.to_fhir_quantity().unwrap();
        assert_eq!(fhir_quantity.value, 10.0);
        assert_eq!(fhir_quantity.code, Some("mg".to_string()));
        assert_eq!(
            fhir_quantity.system,
            Some("http://unitsofmeasure.org".to_string())
        );
    }

    #[test]
    fn test_convert_quantity() {
        let quantity = FhirQuantity::with_ucum_code(1000.0, "mg");
        let converted = convert_quantity(&quantity, "g").unwrap();
        assert!(
            (converted.value - 1.0).abs() < 1e-10,
            "Expected ~1.0, got {}",
            converted.value
        );
        assert_eq!(converted.code, Some("g".to_string()));
    }

    #[test]
    fn test_are_equivalent() {
        let a = FhirQuantity::with_ucum_code(1.0, "g");
        let b = FhirQuantity::with_ucum_code(1000.0, "mg");
        assert!(are_equivalent(&a, &b).unwrap());

        let c = FhirQuantity::with_ucum_code(1.0, "g");
        let d = FhirQuantity::with_ucum_code(2.0, "g");
        assert!(!are_equivalent(&c, &d).unwrap());
    }

    #[test]
    fn test_error_handling() {
        // Invalid system
        let quantity = FhirQuantity {
            value: 10.0,
            unit: Some("mg".to_string()),
            system: Some("http://example.org".to_string()),
            code: Some("mg".to_string()),
            comparator: None,
        };
        let result = quantity.to_ucum_quantity();
        assert!(result.is_err());
        if let Err(FhirError::InvalidSystem(system)) = result {
            assert_eq!(system, "http://example.org");
        } else {
            panic!("Expected InvalidSystem error");
        }

        // Missing code
        let quantity = FhirQuantity {
            value: 10.0,
            unit: Some("mg".to_string()),
            system: Some("http://unitsofmeasure.org".to_string()),
            code: None,
            comparator: None,
        };
        let result = quantity.to_ucum_quantity();
        assert!(result.is_err());
        if let Err(FhirError::MissingField(field)) = result {
            assert_eq!(field, "code");
        } else {
            panic!("Expected MissingField error");
        }

        // Invalid code with invalid syntax (using a character that's not allowed in UCUM)
        let quantity = FhirQuantity::with_ucum_code(10.0, "!invalid");
        let result = quantity.to_ucum_quantity();
        assert!(result.is_err());
    }

    #[test]
    fn test_non_commensurable_units() {
        let a = FhirQuantity::with_ucum_code(1.0, "g");
        let b = FhirQuantity::with_ucum_code(1.0, "s");
        let result = are_equivalent(&a, &b);
        assert!(result.is_err());
    }
}
