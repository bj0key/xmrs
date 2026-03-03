#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopMode {
    /// No loop.
    None,
    /// Forward loop.
    Forward,
    /// Ping-pong loop (AKA a bidirectional loop)
    PingPong,
}

impl LoopMode {
    pub const fn try_from_ty(ty: u8) -> Option<Self> {
        match ty & 0b11 {
            0b00 => Some(Self::None),
            0b01 => Some(Self::Forward),
            0b10 => Some(Self::PingPong),
            _ => None, // 0b11 pattern is invalid
        }
    }

    /// Gets a static string representation of the loop type.
    pub const fn as_str(self) -> &'static str {
        match self {
            LoopMode::None => "No loop",
            LoopMode::Forward => "Forward loop",
            LoopMode::PingPong => "Ping-pong loop",
        }
    }
}

impl std::fmt::Display for LoopMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleDepth {
    Eight,
    Sixteen,
}

impl SampleDepth {
    pub const fn from_ty(ty: u8) -> Self {
        // 16-bit if 4th bit is set, otherwise 8-bit
        if ty & 0x10 != 0 {
            Self::Sixteen
        } else {
            Self::Eight
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            SampleDepth::Eight => "8-bit",
            SampleDepth::Sixteen => "16-bit",
        }
    }
}

impl std::fmt::Display for SampleDepth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}