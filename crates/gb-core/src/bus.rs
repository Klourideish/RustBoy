#![allow(dead_code)]

use crate::router::RouteOwner;

/// Represents the explicit outcome of a bus transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BusResult {
    /// A read transaction successfully completed with a value.
    Read(u8),
    /// A write transaction successfully completed.
    WriteComplete,
    /// The target hardware region is unimplemented.
    Unimplemented(RouteOwner),
}
