/// A strongly typed representation of a Game Boy address.
///
/// This type encapsulates a valid 16-bit address within the emulated address space,
/// preventing direct manipulation of raw primitive values throughout the core.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Address {
    value: u16,
}

impl Address {
    /// Creates a new `Address` from a 16-bit value.
    #[must_use]
    pub const fn new(value: u16) -> Self {
        Self { value }
    }

    /// Returns the underlying 16-bit address value.
    #[must_use]
    pub const fn value(&self) -> u16 {
        self.value
    }
}

impl From<u16> for Address {
    fn from(value: u16) -> Self {
        Self::new(value)
    }
}

impl From<Address> for u16 {
    fn from(address: Address) -> u16 {
        address.value
    }
}

impl std::fmt::Debug for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Address({:#06X})", self.value)
    }
}
