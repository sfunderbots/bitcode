#![cfg(feature = "quantization")]
use bitcode as quantized_bitcode;
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Sample {
    position: f64,
    velocity: f32,
    nested: Option<Vec<f64>>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct NamedSample {
    position: f64,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct SelectiveSample {
    quantized: f64,
    #[serde(with = "bitcode::skip_quantization")]
    precise: f64,
    #[serde(with = "bitcode::skip_quantization")]
    precise_values: Vec<f32>,
}

#[test]
fn full_precision_roundtrips_exactly() {
    let value = Sample {
        position: 1.234567890123,
        velocity: -2.75,
        nested: Some(vec![0.1, 4.0]),
    };
    let bytes = quantized_bitcode::serialize(&value).unwrap();
    assert_eq!(value, quantized_bitcode::deserialize(&bytes).unwrap());
}

#[test]
fn fixed_point_roundtrips_nested_values() {
    let value = Sample {
        position: 1.234,
        velocity: -2.75,
        nested: Some(vec![0.1, 4.0]),
    };
    let config = quantized_bitcode::Config::fixed_i16(1000.0);
    let bytes = quantized_bitcode::serialize_with_config(&value, config).unwrap();
    let decoded: Sample = quantized_bitcode::deserialize_with_config(&bytes, config).unwrap();
    assert!((decoded.position - value.position).abs() <= 0.0005);
    assert!((decoded.velocity - value.velocity).abs() <= 0.0005);
    assert_eq!(decoded.nested.as_ref().unwrap().len(), 2);
    assert!(bytes.len() < quantized_bitcode::serialize(&value).unwrap().len());
}

#[test]
fn fixed_i32_supports_large_scaled_values() {
    let config = quantized_bitcode::Config::fixed_i32(1000.0);
    let bytes = quantized_bitcode::serialize_with_config(&123456.789_f64, config).unwrap();
    let value: f64 = quantized_bitcode::deserialize_with_config(&bytes, config).unwrap();
    assert!((value - 123456.789).abs() <= 0.0005);
}

#[test]
fn invalid_quantization_is_rejected() {
    let config = quantized_bitcode::Config::fixed_i16(1000.0);
    assert!(quantized_bitcode::serialize_with_config(&f64::NAN, config).is_err());
    assert!(quantized_bitcode::serialize_with_config(&100.0_f64, config).is_err());
    assert!(quantized_bitcode::serialize_with_config(
        &1.0_f64,
        quantized_bitcode::Config::fixed_i16(0.0)
    )
    .is_err());
}

#[test]
fn best_effort_quantization_clamps_and_reports() {
    let config = quantized_bitcode::Config::fixed_i16(1000.0);
    let result = quantized_bitcode::serialize_with_config_best_effort(
        &NamedSample { position: 100.0 },
        config,
    )
    .unwrap();

    assert_eq!(result.warnings.len(), 1);
    assert_eq!(result.warnings[0].value, 100.0);
    assert_eq!(result.warnings[0].clamped_value, 32.767);
    assert_eq!(result.warnings[0].field, Some("position"));

    let decoded: NamedSample =
        quantized_bitcode::deserialize_with_config(&result.bytes, config).unwrap();
    assert_eq!(decoded.position, 32.767);
}

#[test]
fn skip_quantization_preserves_selected_fields() {
    let value = SelectiveSample {
        quantized: 1.234567890123,
        precise: 1.234567890123,
        precise_values: vec![1.234567_f32, -9.876543_f32],
    };
    let config = quantized_bitcode::Config::fixed_i16(1000.0);
    let bytes = quantized_bitcode::serialize_with_config(&value, config).unwrap();
    let decoded: SelectiveSample =
        quantized_bitcode::deserialize_with_config(&bytes, config).unwrap();

    assert!((decoded.quantized - value.quantized).abs() > 0.0001);
    assert_eq!(decoded.precise, value.precise);
    assert_eq!(decoded.precise_values, value.precise_values);
}
