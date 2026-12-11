use std::fs::File;
use std::process::Command;

use candle_core::quantized::gguf_file::{self, Value};
use candle_core::quantized::{GgmlDType, QTensor};
use candle_core::{Device, Tensor};

/// Writes a tiny GGUF file, of the same layout as a real model's, and checks what
/// the program reports about it.
#[test]
fn describes_a_small_model_file() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("tiny.gguf");
    let device = Device::Cpu;
    let embeddings = Tensor::ones((16, 32), candle_core::DType::F32, &device).unwrap();
    let norm = Tensor::ones(32, candle_core::DType::F32, &device).unwrap();
    let embeddings = QTensor::quantize(&embeddings, GgmlDType::Q8_0).unwrap();
    let norm = QTensor::quantize(&norm, GgmlDType::F32).unwrap();
    let architecture = Value::String("tiny".to_string());
    let layers = Value::U32(1);
    let name = Value::String("a test model".to_string());
    let mut file = File::create(&path).unwrap();
    gguf_file::write(
        &mut file,
        &[
            ("general.architecture", &architecture),
            ("general.name", &name),
            ("tiny.block_count", &layers),
        ],
        &[
            ("token_embd.weight", &embeddings),
            ("output_norm.weight", &norm),
        ],
    )
    .unwrap();
    drop(file);

    let output = Command::new(env!("CARGO_BIN_EXE_ch31-gguf"))
        .arg(&path)
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.starts_with("architecture: tiny\n"));
    assert!(text.contains("  general.name = \"a test model\"\n"));
    assert!(text.contains("  tiny.block_count = U32(1)\n"));
    assert!(text.contains("2 tensors, 0.00 billion parameters"));
    assert!(text.contains("storage types: {\"F32\": 1, \"Q8_0\": 1}"));
    assert!(text.contains("  token_embd.weight: [16, 32] Q8_0\n"));
}

#[test]
fn needs_a_file_name() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch31-gguf"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
}
