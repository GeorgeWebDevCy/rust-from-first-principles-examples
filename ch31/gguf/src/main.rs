//! What's in a model file: the metadata and tensors of a GGUF file, read with
//! Candle without loading the weights.
use std::collections::BTreeMap;
use std::fs::File;

use candle_core::quantized::gguf_file::{Content, Value};

/// A metadata value, shortened for printing: long arrays (such as the
/// tokenizer's vocabulary) are summarised.
fn show(value: &Value) -> String {
    match value {
        Value::String(text) => format!("{text:?}"),
        Value::Array(items) => format!("[{} values]", items.len()),
        other => format!("{other:?}"),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: ch31-gguf MODEL.gguf");
        std::process::exit(2);
    };
    let mut file = File::open(&path)?;
    // Reads the header, metadata and tensor directory: a few megabytes, however
    // large the file. The weights stay on disk.
    let content = Content::read(&mut file)?;

    let architecture = content.metadata["general.architecture"]
        .to_string()?
        .clone();
    println!("architecture: {architecture}");
    let keys: BTreeMap<_, _> = content.metadata.iter().collect();
    for (key, value) in keys {
        // The architecture's own settings, the model's name, and the sizes of the
        // tokenizer's tables.
        let wanted = key.starts_with(&architecture)
            || key == "general.name"
            || (key.starts_with("tokenizer.ggml.") && matches!(value, Value::Array(_)));
        if wanted {
            println!("  {key} = {}", show(value));
        }
    }

    let mut parameters = 0usize;
    let mut bytes = 0usize;
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    for info in content.tensor_infos.values() {
        let count = info.shape.elem_count();
        parameters += count;
        bytes += count / info.ggml_dtype.block_size() * info.ggml_dtype.type_size();
        *kinds.entry(format!("{:?}", info.ggml_dtype)).or_default() += 1;
    }
    println!(
        "{} tensors, {:.2} billion parameters, {:.2} GB of weights",
        content.tensor_infos.len(),
        parameters as f64 / 1e9,
        bytes as f64 / 1e9
    );
    println!("storage types: {kinds:?}");
    println!(
        "{:.2} bits per parameter on average",
        bytes as f64 * 8.0 / parameters as f64
    );

    let mut names: Vec<_> = content.tensor_infos.keys().collect();
    names.sort();
    for name in names
        .iter()
        .filter(|n| n.starts_with("blk.0.") || !n.starts_with("blk."))
    {
        let info = &content.tensor_infos[name.as_str()];
        println!("  {name}: {:?} {:?}", info.shape.dims(), info.ggml_dtype);
    }
    Ok(())
}
