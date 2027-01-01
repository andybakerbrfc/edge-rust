use std::str::FromStr;

/// How a demo is written to its file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DemoFormat {
    /// One line for each tic.  Easy to read and to compare.
    Text,
    /// About half the size.
    Binary,
}

impl DemoFormat {
    /// How a file in the binary format starts.
    pub const BINARY_START: [u8; 8] = *b"EDGEDEMO";

    /// Recognises the format of an existing demo.
    pub fn of_file(data: &[u8]) -> Self {
        if data.starts_with(&Self::BINARY_START) { Self::Binary } else { Self::Text }
    }
}

impl FromStr for DemoFormat {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, String> {
        match name.to_ascii_lowercase().as_str() {
            "text" => Ok(Self::Text),
            "binary" => Ok(Self::Binary),
            _ => Err(format!("unknown demo format '{name}': use text or binary")),
        }
    }
}
