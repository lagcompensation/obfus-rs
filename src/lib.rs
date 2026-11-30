#![deny(unsafe_op_in_unsafe_fn)]
#![no_std]

use core::fmt;
use core::ops::Deref;

/// rrxmrrxmsx_0 mixer.
#[inline]
#[must_use]
const fn rrxmrrxmsx_0(mut value: u64) -> u64 {
    value ^= value.rotate_right(25) ^ value.rotate_right(50);
    value = value.wrapping_mul(0xa24b_aed4_963e_e407);
    value ^= value.rotate_right(24) ^ value.rotate_right(49);
    value = value.wrapping_mul(0x9fb2_1c65_1e98_df25);

    value ^ (value >> 28)
}

#[doc(hidden)]
pub mod detail {
    use super::rrxmrrxmsx_0;

    /// Computes a 64-bit FNV-1a hash followed by an avalanche mixer.
    #[inline]
    #[must_use]
    pub const fn hash(data: &str) -> u64 {
        let bytes = data.as_bytes();

        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        let mut i = 0;

        while i < bytes.len() {
            hash ^= bytes[i] as u64;
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);

            i += 1;
        }

        hash ^= hash >> 33;
        hash = hash.wrapping_mul(0xff51_afd7_ed55_8ccd);
        hash ^= hash >> 33;
        hash = hash.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        hash ^= hash >> 33;

        hash
    }

    /// Generates a compile-time seed.
    #[must_use]
    pub const fn seed(file: &str, line: u32, column: u32, value: &str, salt: Option<&str>) -> u64 {
        let file_hash = hash(file);
        let value_hash = hash(value);
        let salt_hash = match salt {
            Some(salt) => hash(salt),
            None => 0x517c_c1b7_2722_0a95,
        };

        rrxmrrxmsx_0(
            file_hash
                .wrapping_add(value_hash.rotate_left(17))
                .wrapping_add(salt_hash.rotate_left(31))
                .wrapping_add((line as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15))
                .wrapping_add((column as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9)),
        )
    }

    /// Obfuscates a byte slice at compile time.
    #[must_use]
    #[inline]
    pub const fn encrypt<const N: usize>(data: &[u8], seed: u64) -> [u8; N] {
        assert!(data.len() == N);

        let mut output = [0u8; N];
        let mut i = 0;
        let mut key = 0u64;

        while i < N {
            let offset = i & 7;

            if offset == 0 {
                key = rrxmrrxmsx_0(seed.wrapping_add((i >> 3) as u64));
            }

            output[i] = data[i] ^ (key >> (offset * 8)) as u8;

            i += 1;
        }

        output
    }

    /// Volatile-clears a mutable byte slice.
    #[inline(never)]
    pub(crate) fn zeroize(data: &mut [u8]) {
        for byte in data {
            // SAFETY: `byte` is a valid, aligned, exclusive `&mut u8`
            // obtained from a live slice, so a volatile write to it.
            unsafe {
                core::ptr::write_volatile(byte, 0);
            }
        }
    }
}

/// A heap-allocation-free obfuscated string.
#[must_use = "obfuscated string is unused"]
pub struct ObfuscatedString<const N: usize> {
    data: [u8; N],
}

impl<const N: usize> Drop for ObfuscatedString<N> {
    #[inline]
    fn drop(&mut self) {
        detail::zeroize(&mut self.data);
    }
}

impl<const N: usize> ObfuscatedString<N> {
    /// Decrypts encrypted bytes at runtime.
    ///
    /// # Safety
    ///
    /// The decrypted bytes must contain valid UTF-8.
    #[doc(hidden)]
    #[inline(never)]
    pub unsafe fn new_unchecked(data: &[u8; N], seed: u64) -> Self {
        Self {
            data: core::hint::black_box(detail::encrypt(data, seed)),
        }
    }

    /// Returns the string as a UTF-8 slice.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        // SAFETY: `new_unchecked` requires the decrypted bytes to be valid UTF-8.
        unsafe { core::str::from_utf8_unchecked(&self.data) }
    }

    /// Returns the byte length of the string.
    #[inline]
    #[must_use]
    pub const fn len(&self) -> usize {
        N
    }

    /// Returns `true` if the string is empty.
    #[inline]
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        N == 0
    }
}

impl<const N: usize> Deref for ObfuscatedString<N> {
    type Target = str;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.as_str()
    }
}

impl<const N: usize> AsRef<str> for ObfuscatedString<N> {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl<const N: usize> fmt::Display for ObfuscatedString<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl<const N: usize> fmt::Debug for ObfuscatedString<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ObfuscatedString").field("len", &N).finish()
    }
}

impl<const N: usize> PartialEq for ObfuscatedString<N> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl<const N: usize> PartialEq<str> for ObfuscatedString<N> {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl<const N: usize> PartialEq<&str> for ObfuscatedString<N> {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl<const N: usize> PartialEq<ObfuscatedString<N>> for &str {
    #[inline]
    fn eq(&self, other: &ObfuscatedString<N>) -> bool {
        *self == other.as_str()
    }
}

impl<const N: usize> PartialEq<ObfuscatedString<N>> for str {
    #[inline]
    fn eq(&self, other: &ObfuscatedString<N>) -> bool {
        self == other.as_str()
    }
}

impl<const N: usize> Eq for ObfuscatedString<N> {}

/// Obfuscates a string literal at compile time.
///
/// The encrypted bytes are decrypted when the expression is evaluated.
///
/// # Example
///
/// ```
/// let message = obfus::obfstr!("Hello, World!");
/// assert_eq!(message, "Hello, World!");
/// ```
#[macro_export]
macro_rules! obfstr {
    ($value:literal) => {{
        const SALT: Option<&'static str> = option_env!("OBFSTR_SALT");
        const SEED: u64 = $crate::detail::seed(file!(), line!(), column!(), $value, SALT);

        const ENCRYPTED: [u8; $value.len()] =
            $crate::detail::encrypt::<{ $value.len() }>($value.as_bytes(), SEED);

        // SAFETY: ENCRYPTED was generated from a valid UTF-8 string literal
        // using the same seed passed to new_unchecked.
        unsafe { $crate::ObfuscatedString::new_unchecked(&ENCRYPTED, SEED) }
    }};
}
