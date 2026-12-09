//! DICTATION-UX-02: where the pointer is, on which output.
//!
//! Hyprland reports the pointer in layout coordinates (`j/cursorpos`) and
//! each output's place in the same layout (`j/monitors`: `x`, `y`), with its
//! mode in pixels before scale and rotation. An output's logical size is its
//! mode divided by its scale, width and height swapped when it is turned a
//! quarter (odd `transform`). Pure: parsing and locating, no transport.

use crate::{BackendError, ObservedRuntimeOutput};

/// A point in Hyprland's layout coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutPoint {
    pub x: f64,
    pub y: f64,
}

impl LayoutPoint {
    /// `{"x": …, "y": …}`. Anything else, or a value that is not finite,
    /// is refused: a guessed pointer would put a surface in the wrong place.
    pub fn parse(reply: &[u8]) -> Result<Self, BackendError> {
        let value: serde_json::Value =
            serde_json::from_slice(reply).map_err(|_| BackendError::Parse)?;
        let x = value
            .get("x")
            .and_then(serde_json::Value::as_f64)
            .ok_or(BackendError::Parse)?;
        let y = value
            .get("y")
            .and_then(serde_json::Value::as_f64)
            .ok_or(BackendError::Parse)?;
        if !x.is_finite() || !y.is_finite() {
            return Err(BackendError::Parse);
        }
        Ok(Self { x, y })
    }
}

/// The pointer on one output, in that output's logical coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct PointerOnOutput {
    /// The output's connector name (`DP-2`).
    pub output: String,
    pub x: f32,
    pub y: f32,
}

/// An output's logical rectangle in the layout.
pub fn logical_rect(output: &ObservedRuntimeOutput) -> (f64, f64, f64, f64) {
    let scale = f64::from(output.scale_milli) / 1000.0;
    let (w, h) = if output.transform % 2 != 0 {
        (output.height, output.width)
    } else {
        (output.width, output.height)
    };
    (
        output.x as f64,
        output.y as f64,
        w as f64 / scale,
        h as f64 / scale,
    )
}

/// The output the point is on, and the point in its coordinates. Outputs
/// share edges: the right and bottom edges belong to the next output. A
/// point on no output (between outputs of different sizes) is on none.
pub fn locate(outputs: &[ObservedRuntimeOutput], point: LayoutPoint) -> Option<PointerOnOutput> {
    outputs.iter().find_map(|output| {
        let (x, y, w, h) = logical_rect(output);
        (point.x >= x && point.x < x + w && point.y >= y && point.y < y + h).then(|| {
            PointerOnOutput {
                output: output.name.clone(),
                x: (point.x - x) as f32,
                y: (point.y - y) as f32,
            }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output(
        name: &str,
        x: i64,
        y: i64,
        w: i64,
        h: i64,
        scale_milli: u32,
        t: i64,
    ) -> ObservedRuntimeOutput {
        ObservedRuntimeOutput {
            session_signature: "s".to_owned(),
            runtime_monitor_id: 0,
            name: name.to_owned(),
            x,
            y,
            width: w,
            height: h,
            refresh_millihz: 60_000,
            scale_milli,
            transform: t,
        }
    }

    #[test]
    fn the_reply_is_read_or_refused() {
        assert_eq!(
            LayoutPoint::parse(br#"{"x": 2700, "y": 1500}"#).unwrap(),
            LayoutPoint {
                x: 2700.0,
                y: 1500.0
            }
        );
        assert!(LayoutPoint::parse(br#"{"x": 1}"#).is_err());
        assert!(LayoutPoint::parse(b"2700, 1500").is_err());
    }

    #[test]
    fn the_operators_two_screens_turned_and_not() {
        // Consigne 12: HDMI-A-1 at (10,590) 2560×1440, DP-2 at (2570,390)
        // 1920×1080 turned a quarter: 1080×1920 logical.
        let outputs = [
            output("HDMI-A-1", 10, 590, 2560, 1440, 1000, 0),
            output("DP-2", 2570, 390, 1920, 1080, 1000, 1),
        ];
        let on = locate(
            &outputs,
            LayoutPoint {
                x: 3000.0,
                y: 2000.0,
            },
        )
        .unwrap();
        assert_eq!((on.output.as_str(), on.x, on.y), ("DP-2", 430.0, 1610.0));
        let on = locate(&outputs, LayoutPoint { x: 10.0, y: 590.0 }).unwrap();
        assert_eq!((on.output.as_str(), on.x, on.y), ("HDMI-A-1", 0.0, 0.0));
        // The shared edge belongs to the output on the right.
        assert_eq!(
            locate(
                &outputs,
                LayoutPoint {
                    x: 2570.0,
                    y: 1000.0
                }
            )
            .unwrap()
            .output,
            "DP-2"
        );
        // Above the shorter screen there is no output.
        assert!(locate(&outputs, LayoutPoint { x: 100.0, y: 400.0 }).is_none());
    }

    #[test]
    fn a_scaled_output_is_smaller_in_the_layout() {
        let outputs = [output("eDP-1", 0, 0, 2880, 1800, 2000, 0)];
        assert_eq!(logical_rect(&outputs[0]), (0.0, 0.0, 1440.0, 900.0));
        assert!(locate(&outputs, LayoutPoint { x: 1500.0, y: 10.0 }).is_none());
    }
}
