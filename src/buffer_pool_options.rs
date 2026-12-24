// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use core::fmt;

/// Usable payload capacity and alignment, independent of kernel registration strategy. Backends must satisfy these requirements or return an error; backend metadata and allocation padding may require additional memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferPoolOptions {
    /// The number of buffers, which is the pool's exact shared capacity. Must be nonzero.
    pub buffer_count: usize,
    /// The usable payload length, in bytes, of each buffer. Must be nonzero.
    pub buffer_size: usize,
    /// Nonzero power-of-two alignment of each acquired buffer's first byte.
    pub alignment: usize,
}

impl BufferPoolOptions {
    /// Request `buffer_count` buffers of `buffer_size` bytes each, with an `alignment` of 1.
    pub const fn new(buffer_count: usize, buffer_size: usize) -> Self {
        Self {
            buffer_count,
            buffer_size,
            alignment: 1,
        }
    }

    /// Check that a pool can be built with these options: a nonzero count and size, a power-of-two alignment, and a padded total allocation of at most `isize::MAX` bytes.
    pub fn validate(self) -> Result<(), BufferPoolOptionsError> {
        if self.buffer_count == 0
            || self.buffer_size == 0
            || !self.alignment.is_power_of_two()
            || self
                .buffer_size
                .checked_add(self.alignment - 1)
                .and_then(|size| size.checked_mul(self.buffer_count))
                .is_none_or(|size| size > isize::MAX as usize)
        {
            return Err(BufferPoolOptionsError);
        }
        Ok(())
    }
}

/// [`BufferPoolOptions`] a pool cannot be built with: a zero count or size, an alignment that is not a power of two, or a total allocation that is not representable. With the `std` feature it converts into an [`std::io::Error`] of kind `InvalidInput`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferPoolOptionsError;

impl fmt::Display for BufferPoolOptionsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "nonzero capacity and size, power-of-two alignment, and a representable allocation are required",
        )
    }
}

impl core::error::Error for BufferPoolOptionsError {}

#[cfg(feature = "std")]
impl From<BufferPoolOptionsError> for std::io::Error {
    fn from(error: BufferPoolOptionsError) -> Self {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, error)
    }
}
