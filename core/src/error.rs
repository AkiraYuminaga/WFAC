//! Error type shared by the safe core and the FFI layer.

use std::fmt;

/// Everything that can go wrong in the core. Each variant maps to a stable FFI error code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WfacError {
    /// A required pointer argument was null.
    NullPointer,
    /// Width or height is zero, negative, or too large.
    InvalidSize,
    /// A buffer does not have the length implied by its dimensions.
    LengthMismatch,
    /// The image does not have the expected number of channels.
    ChannelMismatch,
    /// Colour correction is enabled but no reference image was supplied.
    MissingReference,
    /// A parameter is outside its valid range (NaN, negative, ...).
    InvalidParameter,
    /// An unknown enum value was passed across the FFI boundary.
    UnknownKind,
    /// A panic was caught at the FFI boundary (indicates a bug in the core).
    Panic,
}

impl WfacError {
    /// Stable numeric code used by the C ABI (0 is reserved for success).
    pub const fn code(self) -> i32 {
        match self {
            WfacError::NullPointer => 1,
            WfacError::InvalidSize => 2,
            WfacError::LengthMismatch => 3,
            WfacError::ChannelMismatch => 4,
            WfacError::MissingReference => 5,
            WfacError::InvalidParameter => 6,
            WfacError::UnknownKind => 7,
            WfacError::Panic => 99,
        }
    }

    /// Human-readable message (NUL-terminated so the FFI layer can hand it out directly).
    pub const fn message_c(self) -> &'static str {
        match self {
            WfacError::NullPointer => "null pointer argument\0",
            WfacError::InvalidSize => "invalid image size\0",
            WfacError::LengthMismatch => "buffer length does not match image size\0",
            WfacError::ChannelMismatch => "image must have 3 channels (RGB)\0",
            WfacError::MissingReference => "colour correction needs a reference image\0",
            WfacError::InvalidParameter => "parameter out of range\0",
            WfacError::UnknownKind => "unknown enum value\0",
            WfacError::Panic => "internal error (panic caught at FFI boundary)\0",
        }
    }
}

impl fmt::Display for WfacError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = self.message_c();
        f.write_str(&msg[..msg.len() - 1])
    }
}

impl std::error::Error for WfacError {}

/// Result alias used throughout the crate.
pub type Result<T> = std::result::Result<T, WfacError>;
