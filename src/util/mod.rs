pub(crate) mod serde_str_adapter;

mod fs_util;
mod macros;
mod read_write_error;
mod reader;
mod util;
mod writer;

pub use fs_util::*;
pub use read_write_error::*;
pub use reader::*;
pub use util::*;
pub use writer::*;

pub type ReadWriteResult<T> = Result<T, ReadWriteError>;
