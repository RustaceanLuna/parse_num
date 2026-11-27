use core::fmt::{self, Display};

/// Error returned when parsing an integers with `parse_num` fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParseIntError {
    /// Input slice was empty.
    Empty,
    /// Too many digits than the type's mathematical max digit count, which is
    /// stored in `limit`.
    TooManyDigits { limit: usize },
    /// A byte that doesn't represent any digit for the used base is encountered
    /// at index `valid_up_to`.
    InvalidDigit { valid_up_to: usize },
    /// Integer overflowed while being parsed. This differs `Empty` in cases
    /// where the digit count is within limit, but the parsed integer doesn't
    /// fit in the type (e.g., `b"300" => u8`, `b"-32769" => i16`).
    Overflow,
}

impl Display for ParseIntError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("cannot parse integer from empty bytes"),
            Self::TooManyDigits { limit } => write!(f, "too many digits (max is {}", limit),
            Self::InvalidDigit { valid_up_to } => {
                write!(f, "an invalid digit is found at byte {}", valid_up_to)
            }
            Self::Overflow => f.write_str("integer overflow when parsed"),
        }
    }
}
