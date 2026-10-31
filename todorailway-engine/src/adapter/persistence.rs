mod core_to_io;
mod io_to_core;

pub(crate) use core_to_io::try_core_persistence_request_into_io;
pub(crate) use io_to_core::try_io_restore_triplet_into_core;

#[cfg(test)]
pub(crate) use core_to_io::try_core_restore_triplet_into_io;

#[cfg(test)]
pub(crate) use io_to_core::try_io_persistence_op_into_core;
