use core::fmt;
use core::marker::PhantomData;
use serde::de::{Deserializer, Visitor};
use serde::{Deserialize, Serialize, Serializer};

pub(crate) const MARKER: &str = "__bitcode_skip_quantization";

/// Serializes the annotated field without applying bitcode float quantization.
///
/// Use with Serde's `with` attribute:
///
/// ```
/// # #[cfg(feature = "serde")]
/// #[derive(serde::Serialize, serde::Deserialize)]
/// struct Sample {
///     #[serde(with = "bitcode::skip_quantization")]
///     value: f64,
/// }
/// ```
pub fn serialize<S, T>(value: &T, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    T: Serialize + ?Sized,
{
    serializer.serialize_newtype_struct(MARKER, value)
}

pub fn deserialize<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    SkipQuantization::<T>::deserialize(deserializer).map(|value| value.0)
}

struct SkipQuantization<T>(T);

impl<T: Serialize> Serialize for SkipQuantization<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_newtype_struct(MARKER, &self.0)
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for SkipQuantization<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SkipVisitor<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for SkipVisitor<T> {
            type Value = SkipQuantization<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a bitcode skip-quantization value")
            }

            fn visit_newtype_struct<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
            where
                D: Deserializer<'de>,
            {
                T::deserialize(deserializer).map(SkipQuantization)
            }
        }

        deserializer.deserialize_newtype_struct(MARKER, SkipVisitor(PhantomData))
    }
}
