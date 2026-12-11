//! Tokenizers: train a small byte-pair encoding (BPE) tokenizer, then use it to
//! split text into tokens and ids, and back.
use tokenizers::models::bpe::{BPE, BpeTrainerBuilder};
use tokenizers::normalizers::Lowercase;
use tokenizers::pre_tokenizers::whitespace::Whitespace;
use tokenizers::{
    AddedToken, DecoderWrapper, NormalizerWrapper, PostProcessorWrapper, PreTokenizerWrapper,
    Tokenizer, TokenizerBuilder, TokenizerImpl,
};

/// A tokenizer whose parts are chosen at run time.
type Parts = TokenizerImpl<
    BPE,
    NormalizerWrapper,
    PreTokenizerWrapper,
    PostProcessorWrapper,
    DecoderWrapper,
>;

/// A tiny training corpus. Real tokenizers learn from billions of words.
const CORPUS: &str = "The ferry left the harbour. The ferries leave the harbours at dawn. \
    The harbour master watched the ferry. Fog lifted from the harbour. \
    The fishing boats left the harbour before the ferry. Boats and ferries.";

fn main() -> tokenizers::Result<()> {
    let mut trainer = BpeTrainerBuilder::new()
        .vocab_size(60)
        .min_frequency(2)
        .special_tokens(vec![AddedToken::from("[UNK]", true)])
        .show_progress(false)
        .build();
    // Lower-case everything, split at spaces and punctuation, then apply BPE.
    let mut tokenizer: Parts = TokenizerBuilder::new()
        .with_model(BPE::builder().unk_token("[UNK]".into()).build()?)
        .with_normalizer(Some(Lowercase.into()))
        .with_pre_tokenizer(Some(Whitespace {}.into()))
        .build()?;
    let path = std::env::temp_dir().join("ch31-corpus.txt");
    std::fs::write(&path, CORPUS)?;
    tokenizer.train_from_files(&mut trainer, vec![path.to_string_lossy().into_owned()])?;
    std::fs::remove_file(&path)?;
    let tokenizer: Tokenizer = tokenizer.into();
    println!("vocabulary: {} tokens", tokenizer.get_vocab_size(true));

    for text in [
        "The ferry left the harbour.",
        "Harbours",
        "Ferrymen at the pier",
    ] {
        let encoding = tokenizer.encode(text, false)?;
        println!("{text:?}");
        println!("  tokens: {:?}", encoding.get_tokens());
        println!("  ids:    {:?}", encoding.get_ids());
        println!(
            "  back:   {:?}",
            tokenizer.decode(encoding.get_ids(), true)?
        );
    }
    Ok(())
}
