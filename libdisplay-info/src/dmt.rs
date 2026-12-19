//! Low-level API for VESA Display Monitor Timing (DMT).
//!
//! The library implements VESA DMT version 1.0 revision 13.
use libdisplay_info_derive::FFIFrom;

use crate::ffi;

#[cfg(not(feature = "v0_4"))]
pub type Code = u8;

/// A DMT Timing Code.
#[cfg(feature = "v0_4")]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, FFIFrom)]
#[ffi(ffi::dmt::di_dmt_code)]
#[repr(transparent)]
pub struct Code {
    pub code: u8,
}

pub type DmtCode = Code;
pub type TimingCode = Code;

#[cfg(feature = "v0_4")]
impl Code {
    pub const fn new(code: u8) -> Self {
        Self { code }
    }
}

#[cfg(feature = "v0_4")]
impl From<u8> for Code {
    fn from(code: u8) -> Self {
        Self { code }
    }
}

#[cfg(feature = "v0_4")]
impl From<Code> for u8 {
    fn from(code: Code) -> Self {
        code.code
    }
}

#[cfg(feature = "v0_4")]
impl From<u16> for Code {
    fn from(code: u16) -> Self {
        Self { code: code as u8 }
    }
}

#[cfg(feature = "v0_4")]
impl From<i32> for Code {
    fn from(code: i32) -> Self {
        Self { code: code as u8 }
    }
}

#[cfg(feature = "v0_4")]
impl From<ffi::displayid::di_dmt_code> for Code {
    fn from(code: ffi::displayid::di_dmt_code) -> Self {
        Self { code: code.code }
    }
}

// A DMT timing.
#[cfg(not(feature = "v0_4"))]
#[derive(Debug, Copy, Clone, FFIFrom)]
#[ffi(ffi::dmt::di_dmt_timing)]
pub struct Timing {
    pub dmt_id: u8,
    pub edid_std_id: u16,
    pub cvt_id: u32,
    pub horiz_video: i32,
    pub vert_video: i32,
    pub refresh_rate_hz: f32,
    pub pixel_clock_hz: i32,
    pub horiz_blank: i32,
    pub vert_blank: i32,
    pub horiz_front_porch: i32,
    pub vert_front_porch: i32,
    pub horiz_sync_pulse: i32,
    pub vert_sync_pulse: i32,
    pub horiz_border: i32,
    pub vert_border: i32,
    pub reduced_blanking: bool,
}

// A DMT timing.
#[cfg(feature = "v0_4")]
#[derive(Debug, Copy, Clone, FFIFrom)]
#[ffi(ffi::dmt::di_dmt_timing)]
pub struct Timing {
    pub dmt_code: Code,
    pub edid_std_id: u16,
    pub cvt_id: u32,
    pub horiz_video: i32,
    pub vert_video: i32,
    pub refresh_rate_hz: f32,
    pub pixel_clock_hz: i32,
    pub horiz_blank: i32,
    pub vert_blank: i32,
    pub horiz_front_porch: i32,
    pub vert_front_porch: i32,
    pub horiz_sync_pulse: i32,
    pub vert_sync_pulse: i32,
    pub horiz_border: i32,
    pub vert_border: i32,
    pub reduced_blanking: bool,
}

impl Timing {
    /// Get the DMT Timing Code.
    pub fn dmt_id(&self) -> u8 {
        #[cfg(not(feature = "v0_4"))]
        {
            self.dmt_id
        }
        #[cfg(feature = "v0_4")]
        {
            self.dmt_code.code
        }
    }

    /// Get a VESA Display Monitor Timing (DMT) from a DMT Timing Code.
    ///
    /// Returns `None` if the DMT Timing Code is unknown.
    #[cfg(feature = "v0_4")]
    pub fn from_code(code: impl Into<Code>) -> Option<Self> {
        let code = code.into();
        let timing =
            unsafe { ffi::dmt::di_dmt_timing_from_code(ffi::dmt::di_dmt_code { code: code.code }) };

        if timing.is_null() {
            None
        } else {
            Some(Self::from(unsafe { *timing }))
        }
    }

    /// Get a VESA Display Monitor Timing (DMT) from a DMT Timing Code.
    #[cfg(feature = "v0_4")]
    pub fn from_dmt_code(code: Code) -> Option<Self> {
        Self::from_code(code)
    }

    /// Get a DMT Timing Code from a VESA Display Monitor Timing (DMT).
    ///
    /// Returns a code of 0 if the DMT Timing Code is unknown.
    #[cfg(feature = "v0_4")]
    pub fn to_code(&self) -> Code {
        let timing = ffi::dmt::di_dmt_timing {
            dmt_code: ffi::dmt::di_dmt_code {
                code: self.dmt_code.code,
            },
            edid_std_id: self.edid_std_id,
            cvt_id: self.cvt_id,
            horiz_video: self.horiz_video,
            vert_video: self.vert_video,
            refresh_rate_hz: self.refresh_rate_hz,
            pixel_clock_hz: self.pixel_clock_hz,
            horiz_blank: self.horiz_blank,
            vert_blank: self.vert_blank,
            horiz_front_porch: self.horiz_front_porch,
            vert_front_porch: self.vert_front_porch,
            horiz_sync_pulse: self.horiz_sync_pulse,
            vert_sync_pulse: self.vert_sync_pulse,
            horiz_border: self.horiz_border,
            vert_border: self.vert_border,
            reduced_blanking: self.reduced_blanking,
        };

        Code::from(unsafe { ffi::dmt::di_dmt_timing_to_code(&timing) })
    }

    /// Get a DMT Timing Code from a VESA Display Monitor Timing (DMT).
    #[cfg(feature = "v0_4")]
    pub fn to_dmt_code(&self) -> Code {
        self.to_code()
    }
}
