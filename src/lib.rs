//! JSON serialisation with a type-level guarantee of success.
//!
//! ```
//! use straight_to_json::ToJson;
//! let json: String = 42_u32.to_json();
//! assert_eq!(json, "42");
//! ```
//!
//! With the default `derive` feature, use `#[infallible_to_json]` to generate
//! Serde's `Serialize` implementation and the marker together. Serialisation
//! delegates directly to `serde_json::to_string` in one pass, without intermediate
//! values or validation. Allocation failure and stack exhaustion remain possible.

extern crate self as straight_to_json;

// Keep the introduction's runnable examples checked alongside the API docs.
#[cfg(all(doctest, feature = "derive"))]
#[doc = include_str!("../README.md")]
mod readme {}

use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use std::hash::BuildHasher;

// Generated code uses this path, including Serde's derive macro, so applications
// do not need a direct serde dependency just to use infallible_to_json.
#[doc(hidden)]
pub use serde as __serde;

/// Generate Serde's `Serialize` implementation and the infallible marker together.
///
/// Enabled by the default `derive` feature. Do not also derive or manually
/// implement `Serialize`: the attribute generates that implementation itself.
/// Other derives, such as `Debug`, `Clone`, and `serde::Deserialize`, can be used
/// alongside this attribute.
///
/// Each serialised field must implement [`InfallibleToJson`]. Field bounds
/// preserve generics and where clauses; skipped fields need no marker. Structs
/// and externally tagged, adjacently tagged, and untagged enums are supported.
///
/// Custom serialisers (`with`, `serialize_with`, `into`, `getter`), `flatten`,
/// `skip_serializing_if`, remote derives, internally tagged enums, and skipped
/// enum variants are rejected: field bounds cannot prove their correctness.
/// Reserved Serde JSON type names, `serde(crate)`, conditional fields/variants,
/// `cfg_attr`, and unknown Serde attributes are also rejected. Whole-type `cfg`
/// attributes are supported. Recursive field types may require a manually audited
/// marker implementation because field bounds can form a trait-resolution cycle.
///
/// ```
/// use straight_to_json::{infallible_to_json, ToJson};
///
/// #[infallible_to_json]
/// #[derive(Debug, Clone)]
/// #[serde(rename_all = "camelCase")]
/// struct Record<T> { bird_name: String, value: T }
///
/// let record = Record { bird_name: "tūī".into(), value: 42_u32 };
/// assert_eq!(record.to_json(), r#"{"birdName":"tūī","value":42}"#);
/// ```
///
/// Invalid field types are rejected when using the resulting implementation:
///
/// ```compile_fail
/// use straight_to_json::{infallible_to_json, ToJson};
/// #[infallible_to_json]
/// struct Record<T> { value: T }
/// let value = std::collections::BTreeMap::from([((1_u8, 2_u8), 3_u8)]);
/// Record { value }.to_json();
/// ```
///
/// Unsupported Serde attributes produce an error:
///
/// ```compile_fail
/// use straight_to_json::infallible_to_json;
/// #[infallible_to_json]
/// struct Record {
///     #[serde(flatten)]
///     value: u32,
/// }
/// ```
///
/// A separate serialiser cannot replace the generated implementation:
///
/// ```compile_fail
/// use straight_to_json::infallible_to_json;
/// #[infallible_to_json]
/// struct Broken;
/// impl serde::Serialize for Broken {
///     fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
///         Err(serde::ser::Error::custom("deliberate error"))
///     }
/// }
/// ```
///
/// Renamed dependencies are detected automatically. To override the library
/// path, use `#[infallible_to_json(crate = "path::to::straight_to_json")]`.
#[cfg(feature = "derive")]
pub use straight_to_json_derive::infallible_to_json;

/// A type whose values always serialise successfully as JSON text.
///
/// Implemented for `()`, `bool`, `char`, all signed and unsigned integer types,
/// `f32`, `f64`, `str`, and `String`. Containers propagate the guarantee through
/// `Option`, `Vec`, slices, arrays, `Box`, tuples of up to 16 elements, and
/// `BTreeMap`/`HashMap` with `String` keys. Also supported: `VecDeque`, `LinkedList`,
/// `BinaryHeap`, `BTreeSet`, `HashSet`, `Result`, `Cow<str>`, `Cow<[T]>`, `Wrapping`,
/// `Saturating`, `Reverse`, `Range`, `RangeFrom`, `RangeTo`, `RangeInclusive`,
/// non-zero integers, `Duration`, `PhantomData`, `serde_json::Value`, and
/// `serde_json::Number`. The `rc` feature adds `Rc`
/// and `Arc`. Containers require marked contents; `PhantomData` does not.
/// Hash collections and heaps do not promise sorted output.
///
/// References (`&T` and `&mut T`) propagate the guarantee, including unsized
/// strings and slices. Borrowed fields need no allocation or manual marker.
///
/// Non-finite floats serialise as `null`, following `serde_json`. All 128-bit
/// integers are supported as JSON text; they need not fit into a
/// `serde_json::Value` or another consumer's numeric representation.
///
/// # Safety
///
/// For every value of the implementing type, `Serialize` must complete with
/// `Ok` and emit exactly one valid JSON value when used by
/// `serde_json::to_string`, `serde_json::to_string_pretty`, `serde_json::to_vec`,
/// or `serde_json::to_writer` with a `Vec<u8>` destination. For the writer,
/// the newly appended bytes must form that value regardless of existing buffer
/// contents. It must not return a custom error, panic, produce
/// invalid serialiser event sequences, or use unsupported JSON representations
/// (such as compound map keys). This includes nested serialisers and Serde
/// callbacks. Resource exhaustion is outside this guarantee.
///
/// A derived `Serialize` implementation is not by itself sufficient: inspect
/// field types, enum representations, and Serde attributes. The optional `infallible_to_json`
/// attribute performs these checks and generates both implementations.
///
/// This is a correctness contract. The crate defensively panics on unexpected
/// serialisation errors; it never uses unchecked unwraps or assumes a violated
/// contract permits undefined behaviour. It does not validate output from a
/// faulty serialiser that returns `Ok`.
///
/// Unsupported types cannot opt in simply by deriving `Serialize`:
///
/// ```compile_fail
/// use straight_to_json::ToJson;
/// #[derive(serde::Serialize)]
/// struct Ordinary { value: u32 }
/// Ordinary { value: 42 }.to_json();
/// ```
///
/// References and containers do not bypass the inner type's requirement:
///
/// ```compile_fail
/// use straight_to_json::ToJson;
/// let value = std::time::SystemTime::UNIX_EPOCH;
/// Some(&value).to_json();
/// ```
///
/// The guarantee applies to JSON text (including pretty output and byte buffers),
/// not arbitrary Serde serialisers,
/// `serde_json::to_value`, or fallible I/O writers.
pub unsafe trait InfallibleToJson: Serialize {}

/// Extension methods for types with guaranteed JSON serialisation.
pub trait ToJson: InfallibleToJson {
    /// Serialise this value to a compact JSON string.
    ///
    /// # Panics
    ///
    /// Panics if an incorrect [`InfallibleToJson`] implementation returns
    /// a serialisation error or panics itself.
    #[inline]
    #[must_use]
    fn to_json(&self) -> String {
        serde_json::to_string(self)
            .expect("InfallibleToJson contract violated: JSON serialisation failed")
    }

    /// Serialise this value to an indented JSON string.
    ///
    /// # Panics
    ///
    /// Panics if the marker contract is violated, just like [`Self::to_json`].
    #[inline]
    #[must_use]
    fn to_json_pretty(&self) -> String {
        serde_json::to_string_pretty(self)
            .expect("InfallibleToJson contract violated: JSON serialisation failed")
    }

    /// Serialise this value to compact UTF-8 JSON bytes.
    ///
    /// # Panics
    ///
    /// Panics if the marker contract is violated, just like [`Self::to_json`].
    #[inline]
    #[must_use]
    fn to_json_vec(&self) -> Vec<u8> {
        serde_json::to_vec(self)
            .expect("InfallibleToJson contract violated: JSON serialisation failed")
    }

    /// Append compact JSON to a byte buffer, reusing its spare capacity.
    ///
    /// Existing bytes are preserved; no separator or newline is inserted. Call
    /// `buffer.clear()` first to replace the previous value without reallocating.
    /// Unlike an arbitrary I/O writer, a `Vec<u8>` cannot return an I/O error.
    ///
    /// ```
    /// use straight_to_json::ToJson;
    /// let mut buffer = Vec::with_capacity(1024);
    /// for value in [1_u32, 2] {
    ///     value.append_json(&mut buffer);
    ///     buffer.push(b'\n');
    /// }
    /// assert_eq!(buffer, b"1\n2\n");
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if the marker contract is violated. In that case the buffer may
    /// contain a partially written value. Allocation failure remains possible.
    #[inline]
    fn append_json(&self, buffer: &mut Vec<u8>) {
        serde_json::to_writer(buffer, self)
            .expect("InfallibleToJson contract violated: JSON serialisation failed");
    }
}

impl<T: InfallibleToJson + ?Sized> ToJson for T {}

macro_rules! impl_primitives {
    ($($ty:ty),* $(,)?) => {
        $(
            // SAFETY: Serde emits a supported JSON scalar. Non-finite floats
            // emit null, and serde_json escapes strings.
            unsafe impl InfallibleToJson for $ty {}
        )*
    };
}

impl_primitives!(
    (),
    bool,
    char,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize,
    f32,
    f64,
    str,
    String,
);

// SAFETY: Serde delegates references directly to the guaranteed referent.
unsafe impl<T: InfallibleToJson + ?Sized> InfallibleToJson for &T {}
// SAFETY: Serialisation only borrows the mutable reference and delegates to T.
unsafe impl<T: InfallibleToJson + ?Sized> InfallibleToJson for &mut T {}

// SAFETY: Serde emits null or delegates to the guaranteed inner serialiser.
unsafe impl<T: InfallibleToJson> InfallibleToJson for Option<T> {}
// SAFETY: Serde emits a JSON array of guaranteed elements.
unsafe impl<T: InfallibleToJson> InfallibleToJson for Vec<T> {}
// SAFETY: Serde emits a JSON array of guaranteed elements.
unsafe impl<T: InfallibleToJson> InfallibleToJson for [T] {}
// SAFETY: Serde serialises supported arrays exactly as slices. The Serialize
// bound accommodates Serde versions supporting only arrays up to length 32.
unsafe impl<T: InfallibleToJson, const N: usize> InfallibleToJson for [T; N] where [T; N]: Serialize {}
// SAFETY: Serde delegates to the guaranteed inner serialiser.
unsafe impl<T: InfallibleToJson + ?Sized> InfallibleToJson for Box<T> {}
// SAFETY: String keys are valid JSON keys and all values are guaranteed.
unsafe impl<V: InfallibleToJson> InfallibleToJson for BTreeMap<String, V> {}
// SAFETY: String keys are valid JSON keys and all values are guaranteed.
unsafe impl<V: InfallibleToJson, S: BuildHasher> InfallibleToJson for HashMap<String, V, S> {}

macro_rules! impl_tuples {
    ($head:ident $(, $tail:ident)*) => {
        // SAFETY: Serde emits an array containing only guaranteed elements.
        unsafe impl<$head: InfallibleToJson, $($tail: InfallibleToJson),*>
            InfallibleToJson for ($head, $($tail,)*) {}
        impl_tuples!($($tail),*);
    };
    () => {};
}

impl_tuples!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);

macro_rules! impl_containers {
    ($($container:path),* $(,)?) => {$(
        // SAFETY: Serde emits a supported sequence/struct or delegates to T.
        // Iteration and serialisation do not invoke user comparison callbacks.
        unsafe impl<T: InfallibleToJson> InfallibleToJson for $container {}
    )*};
}

impl_containers!(
    std::collections::VecDeque<T>,
    std::collections::LinkedList<T>,
    std::collections::BinaryHeap<T>,
    std::collections::BTreeSet<T>,
    std::num::Wrapping<T>,
    std::num::Saturating<T>,
    std::cmp::Reverse<T>,
    std::ops::Range<T>,
    std::ops::RangeFrom<T>,
    std::ops::RangeTo<T>,
    std::ops::RangeInclusive<T>,
);

// SAFETY: Iteration emits guaranteed elements without invoking the hasher.
unsafe impl<T: InfallibleToJson, S: BuildHasher> InfallibleToJson
    for std::collections::HashSet<T, S>
{
}
// SAFETY: Both externally tagged variants contain a guaranteed value.
unsafe impl<T: InfallibleToJson, E: InfallibleToJson> InfallibleToJson for Result<T, E> {}
// SAFETY: Serde emits null and never accesses T.
unsafe impl<T: ?Sized> InfallibleToJson for std::marker::PhantomData<T> {}
// SAFETY: Both Cow variants borrow an ordinary string without user callbacks.
unsafe impl InfallibleToJson for std::borrow::Cow<'_, str> {}
// SAFETY: Both Cow variants borrow a slice of guaranteed elements.
unsafe impl<T: InfallibleToJson + Clone> InfallibleToJson for std::borrow::Cow<'_, [T]> {}
// A blanket Cow<T> impl would also run a user-defined Owned::borrow callback,
// which the marker on T alone cannot guarantee will complete without panicking.

// SAFETY: Duration emits an object containing two unsigned integers.
unsafe impl InfallibleToJson for std::time::Duration {}

macro_rules! impl_nonzero {
    ($($name:ident),* $(,)?) => {$(
        // SAFETY: Serde serialises the underlying integer returned by get().
        unsafe impl InfallibleToJson for std::num::$name {}
    )*};
}
impl_nonzero!(
    NonZeroU8,
    NonZeroU16,
    NonZeroU32,
    NonZeroU64,
    NonZeroU128,
    NonZeroUsize,
    NonZeroI8,
    NonZeroI16,
    NonZeroI32,
    NonZeroI64,
    NonZeroI128,
    NonZeroIsize,
);

// SAFETY: Serde dereferences the pointer and delegates to the guaranteed T.
#[cfg(feature = "rc")]
unsafe impl<T: InfallibleToJson + ?Sized> InfallibleToJson for std::rc::Rc<T> {}
// SAFETY: Serde dereferences the pointer and delegates to the guaranteed T.
#[cfg(feature = "rc")]
unsafe impl<T: InfallibleToJson + ?Sized> InfallibleToJson for std::sync::Arc<T> {}

// SAFETY: Value contains only JSON scalars, arrays and string-keyed objects;
// Number's constructors enforce its JSON number representation. This also holds
// when arbitrary_precision or preserve_order is enabled downstream.
unsafe impl InfallibleToJson for serde_json::Value {}
// SAFETY: Number always contains a valid JSON number, including its private
// arbitrary_precision representation when that feature is enabled.
unsafe impl InfallibleToJson for serde_json::Number {}
