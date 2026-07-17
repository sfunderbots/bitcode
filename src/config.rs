use core::fmt::{Display, Formatter};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FloatEncoding {
    FullPrecision,
    FixedPointI16 { scale: f64 },
    FixedPointI32 { scale: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Config {
    pub float_encoding: FloatEncoding,
}

impl Config {
    pub const fn full_precision() -> Self {
        Self {
            float_encoding: FloatEncoding::FullPrecision,
        }
    }
    pub const fn fixed_i16(scale: f64) -> Self {
        Self {
            float_encoding: FloatEncoding::FixedPointI16 { scale },
        }
    }
    pub const fn fixed_i32(scale: f64) -> Self {
        Self {
            float_encoding: FloatEncoding::FixedPointI32 { scale },
        }
    }
}
impl Default for Config {
    fn default() -> Self {
        Self::full_precision()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum QuantizationTarget {
    I16,
    I32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct QuantizationError {
    pub value: f64,
    pub scale: f64,
    pub target: QuantizationTarget,
}
impl Display for QuantizationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "cannot quantize {} with scale {} into {}",
            self.value,
            self.scale,
            match self.target {
                QuantizationTarget::I16 => "i16",
                QuantizationTarget::I32 => "i32",
            }
        )
    }
}
pub(crate) fn quantize(value: f64, encoding: FloatEncoding) -> Result<i32, QuantizationError> {
    let (scale, target) = match encoding {
        FloatEncoding::FixedPointI16 { scale } => (scale, QuantizationTarget::I16),
        FloatEncoding::FixedPointI32 { scale } => (scale, QuantizationTarget::I32),
        FloatEncoding::FullPrecision => unreachable!(),
    };
    let scaled = value * scale;
    let (min, max) = match target {
        QuantizationTarget::I16 => (i16::MIN as f64, i16::MAX as f64),
        QuantizationTarget::I32 => (i32::MIN as f64, i32::MAX as f64),
    };
    if !value.is_finite()
        || !scale.is_finite()
        || scale == 0.0
        || !scaled.is_finite()
        || scaled.round() < min
        || scaled.round() > max
    {
        return Err(QuantizationError {
            value,
            scale,
            target,
        });
    }
    Ok(scaled.round() as i32)
}
pub(crate) fn dequantize(value: i32, encoding: FloatEncoding) -> f64 {
    match encoding {
        FloatEncoding::FixedPointI16 { scale } | FloatEncoding::FixedPointI32 { scale } => {
            value as f64 / scale
        }
        FloatEncoding::FullPrecision => unreachable!(),
    }
}
