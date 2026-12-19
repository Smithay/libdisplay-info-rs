//! Low-level API for HDMI Video Identification Codes (HDMI VIC).
#[cfg(any(feature = "v0_3", feature = "v0_4"))]
pub use crate::cta::HdmiVideoFormat;
pub use crate::cta::{HdmiVic, HdmiVic as Vic};
