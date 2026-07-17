use crate::address::Address;

/// Represents the participant initiating a routed transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Requester {
    /// The Central Processing Unit.
    Cpu,
    /// The Direct Memory Access engine.
    Dma,
}

/// Represents the kind of memory operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionKind {
    /// A memory read operation.
    Read,
    /// A memory write operation.
    Write,
}

/// Represents a routed memory transaction description.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoutedTransaction {
    /// A read transaction description.
    Read {
        /// The requester of the read transaction.
        requester: Requester,
        /// The target address.
        address: Address,
    },
    /// A write transaction description.
    Write {
        /// The requester of the write transaction.
        requester: Requester,
        /// The target address.
        address: Address,
        /// The value to write.
        value: u8,
    },
}

impl RoutedTransaction {
    /// Creates a new read transaction description.
    #[must_use]
    pub const fn new_read(requester: Requester, address: Address) -> Self {
        Self::Read { requester, address }
    }

    /// Creates a new write transaction description carrying a value.
    #[must_use]
    pub const fn new_write(requester: Requester, address: Address, value: u8) -> Self {
        Self::Write {
            requester,
            address,
            value,
        }
    }

    /// Returns the requester of this transaction.
    #[must_use]
    pub const fn requester(&self) -> Requester {
        match *self {
            Self::Read { requester, .. } | Self::Write { requester, .. } => requester,
        }
    }

    /// Returns the target address of this transaction.
    #[must_use]
    pub const fn address(&self) -> Address {
        match *self {
            Self::Read { address, .. } | Self::Write { address, .. } => address,
        }
    }

    /// Returns the kind of operation (Read or Write).
    #[must_use]
    pub const fn kind(&self) -> TransactionKind {
        match self {
            Self::Read { .. } => TransactionKind::Read,
            Self::Write { .. } => TransactionKind::Write,
        }
    }

    /// Returns the value of a write transaction, or `None` if it is a read transaction.
    #[must_use]
    pub const fn write_value(&self) -> Option<u8> {
        match *self {
            Self::Read { .. } => None,
            Self::Write { value, .. } => Some(value),
        }
    }
}
