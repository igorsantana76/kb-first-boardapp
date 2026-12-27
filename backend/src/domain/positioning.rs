//! Fractional positioning for ordered collections (columns and cards).
//!
//! Every item stores a `REAL` position. New items are appended with a gap of
//! [`STEP`], and an item inserted between two neighbours receives their
//! midpoint. This keeps reorders O(1) (a single row update) at the cost of
//! eventually exhausting floating-point precision after ~52 consecutive
//! insertions inside the same gap — surfaced as
//! [`PositioningError::PrecisionExhausted`] so callers can rebalance later.
//!
//! The frontend mirrors these rules in `computePosition` (App.svelte):
//! append = `last + 1000`, prepend = `first - 1000`, between = midpoint.

/// Distance between adjacent items when appending or prepending.
pub const STEP: f64 = 1000.0;

/// Reasons a position cannot be computed.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum PositioningError {
    /// One of the inputs is `NaN` or infinite.
    #[error("position must be a finite number")]
    NonFinite,
    /// `before` must be strictly smaller than `after`.
    #[error("invalid bounds: before ({before}) must be lower than after ({after})")]
    InvalidBounds { before: f64, after: f64 },
    /// The gap is too small (or the values are so large) that no `f64`
    /// can be placed strictly between/beyond the neighbours.
    #[error("cannot place a position between {before} and {after} without losing precision; rebalance is required")]
    PrecisionExhausted { before: f64, after: f64 },
}

fn ensure_finite(value: f64) -> Result<(), PositioningError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(PositioningError::NonFinite)
    }
}

/// Position placed after `last` (or [`STEP`] when the list is empty).
pub fn append_position(last: Option<f64>) -> Result<f64, PositioningError> {
    match last {
        None => Ok(STEP),
        Some(last) => {
            ensure_finite(last)?;
            let position = last + STEP;
            ensure_finite(position)?;
            if position <= last {
                return Err(PositioningError::PrecisionExhausted {
                    before: last,
                    after: position,
                });
            }
            Ok(position)
        }
    }
}

/// Position placed before `first` (or [`STEP`] when the list is empty).
pub fn prepend_position(first: Option<f64>) -> Result<f64, PositioningError> {
    match first {
        None => Ok(STEP),
        Some(first) => {
            ensure_finite(first)?;
            let position = first - STEP;
            ensure_finite(position)?;
            if position >= first {
                return Err(PositioningError::PrecisionExhausted {
                    before: position,
                    after: first,
                });
            }
            Ok(position)
        }
    }
}

/// Exact midpoint between two strictly ordered neighbours.
pub fn midpoint(before: f64, after: f64) -> Result<f64, PositioningError> {
    ensure_finite(before)?;
    ensure_finite(after)?;

    if before >= after {
        return Err(PositioningError::InvalidBounds { before, after });
    }

    // `before + (after - before) / 2` cannot overflow for finite inputs whose
    // difference is finite and keeps full precision near `before`.
    let middle = before + (after - before) / 2.0;

    if !middle.is_finite() || middle <= before || middle >= after {
        return Err(PositioningError::PrecisionExhausted { before, after });
    }

    Ok(middle)
}

/// Position for an item that must sit between optional neighbours.
///
/// | `before` | `after`  | Result                         |
/// |----------|----------|--------------------------------|
/// | `None`   | `None`   | [`STEP`]                       |
/// | `Some`   | `None`   | [`append_position`]            |
/// | `None`   | `Some`   | [`prepend_position`]           |
/// | `Some`   | `Some`   | [`midpoint`]                   |
pub fn position_between(before: Option<f64>, after: Option<f64>) -> Result<f64, PositioningError> {
    match (before, after) {
        (None, None) => Ok(STEP),
        (Some(before), None) => append_position(Some(before)),
        (None, Some(after)) => prepend_position(Some(after)),
        (Some(before), Some(after)) => midpoint(before, after),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_into_empty_list_starts_at_step() {
        assert_eq!(append_position(None), Ok(STEP));
    }

    #[test]
    fn append_adds_step_to_last_position() {
        assert_eq!(append_position(Some(STEP)), Ok(2.0 * STEP));
        assert_eq!(append_position(Some(250.0)), Ok(1250.0));
        assert_eq!(append_position(Some(-500.0)), Ok(500.0));
    }

    #[test]
    fn prepend_into_empty_list_starts_at_step() {
        assert_eq!(prepend_position(None), Ok(STEP));
    }

    #[test]
    fn prepend_subtracts_step_and_allows_negative_positions() {
        assert_eq!(prepend_position(Some(STEP)), Ok(0.0));
        assert_eq!(prepend_position(Some(250.0)), Ok(-750.0));
        assert_eq!(prepend_position(Some(0.0)), Ok(-STEP));
    }

    #[test]
    fn append_and_prepend_keep_strict_ordering() {
        let last = append_position(Some(4000.0)).expect("append");
        let first = prepend_position(Some(1000.0)).expect("prepend");
        assert!(first < 1000.0);
        assert!(last > 4000.0);
    }

    #[test]
    fn append_and_prepend_reject_non_finite_inputs() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(append_position(Some(bad)), Err(PositioningError::NonFinite));
            assert_eq!(
                prepend_position(Some(bad)),
                Err(PositioningError::NonFinite)
            );
        }
    }

    #[test]
    fn append_and_prepend_report_exhaustion_at_f64_limits() {
        // `f64::MAX + 1000.0` rounds back to `f64::MAX`, so no strictly
        // greater position exists and the caller must rebalance.
        assert_eq!(
            append_position(Some(f64::MAX)),
            Err(PositioningError::PrecisionExhausted {
                before: f64::MAX,
                after: f64::MAX
            })
        );
        assert_eq!(
            prepend_position(Some(f64::MIN)),
            Err(PositioningError::PrecisionExhausted {
                before: f64::MIN,
                after: f64::MIN
            })
        );
    }

    #[test]
    fn midpoint_returns_average_of_ordered_neighbours() {
        assert_eq!(midpoint(1000.0, 2000.0), Ok(1500.0));
        assert_eq!(midpoint(-2000.0, -1000.0), Ok(-1500.0));
        assert_eq!(midpoint(0.0, 1.0), Ok(0.5));
    }

    #[test]
    fn midpoint_result_is_strictly_between_neighbours() {
        let before = 1000.0;
        let after = 2000.0;
        let middle = midpoint(before, after).expect("midpoint");
        assert!(middle > before && middle < after);
    }

    #[test]
    fn midpoint_rejects_unordered_or_equal_bounds() {
        assert_eq!(
            midpoint(2000.0, 1000.0),
            Err(PositioningError::InvalidBounds {
                before: 2000.0,
                after: 1000.0
            })
        );
        assert_eq!(
            midpoint(1000.0, 1000.0),
            Err(PositioningError::InvalidBounds {
                before: 1000.0,
                after: 1000.0
            })
        );
    }

    #[test]
    fn midpoint_rejects_non_finite_inputs() {
        assert_eq!(midpoint(f64::NAN, 1.0), Err(PositioningError::NonFinite));
        assert_eq!(
            midpoint(0.0, f64::INFINITY),
            Err(PositioningError::NonFinite)
        );
    }

    #[test]
    fn midpoint_reports_precision_exhaustion_when_gap_is_too_small() {
        let before: f64 = 1.0;
        let after = f64::from_bits(before.to_bits() + 1); // next representable f64
        assert_eq!(
            midpoint(before, after),
            Err(PositioningError::PrecisionExhausted { before, after })
        );
    }

    #[test]
    fn repeated_midpoints_eventually_exhaust_precision() {
        let mut before = 1000.0;
        let after = 2000.0;
        let mut exhausted = false;

        for _ in 0..200 {
            match midpoint(before, after) {
                Ok(middle) => before = middle,
                Err(PositioningError::PrecisionExhausted { .. }) => {
                    exhausted = true;
                    break;
                }
                Err(other) => panic!("unexpected error: {other}"),
            }
        }

        assert!(
            exhausted,
            "bisecting a gap must eventually exhaust f64 precision"
        );
    }

    #[test]
    fn position_between_handles_every_neighbour_combination() {
        assert_eq!(position_between(None, None), Ok(STEP));
        assert_eq!(position_between(Some(1000.0), None), Ok(2000.0));
        assert_eq!(position_between(None, Some(1000.0)), Ok(0.0));
        assert_eq!(position_between(Some(1000.0), Some(2000.0)), Ok(1500.0));
    }

    #[test]
    fn position_between_propagates_errors() {
        assert_eq!(
            position_between(Some(3000.0), Some(2000.0)),
            Err(PositioningError::InvalidBounds {
                before: 3000.0,
                after: 2000.0
            })
        );
        assert_eq!(
            position_between(Some(f64::NAN), Some(2000.0)),
            Err(PositioningError::NonFinite)
        );
        assert_eq!(
            position_between(Some(2000.0), Some(f64::NAN)),
            Err(PositioningError::NonFinite)
        );
    }
}
