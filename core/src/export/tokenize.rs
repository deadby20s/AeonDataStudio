//! Tokenizers for tokenized export: built-in tiktoken encodings or a Hugging Face `tokenizer.json`.

use aeon_shared::{TokenizerChoice, TokenizerInfo};

use crate::error::{AppError, AppResult};

pub enum Tokenizer {
    Tiktoken { bpe: tiktoken_rs::CoreBPE, info: TokenizerInfo },
    HuggingFace { tok: Box<tokenizers::Tokenizer>, info: TokenizerInfo },
}

/// Special tokens tried, in order, as the end-of-text token of a Hugging Face tokenizer.
const HF_EOS_CANDIDATES: [&str; 6] = ["<|endoftext|>", "</s>", "<|end_of_text|>", "<eos>", "<|eot_id|>", "[SEP]"];

fn dtype_for(vocab_size: u64) -> &'static str {
    if vocab_size <= 1 << 16 { "uint16" } else { "uint32" }
}

impl Tokenizer {
    pub fn load(choice: &TokenizerChoice) -> AppResult<Self> {
        match choice {
            TokenizerChoice::Tiktoken(name) => {
                // (vocab size, id of <|endoftext|>)
                let (bpe, vocab, eos) = match name.as_str() {
                    "o200k_base" => (tiktoken_rs::o200k_base(), 200_019u64, 199_999u32),
                    "cl100k_base" => (tiktoken_rs::cl100k_base(), 100_277, 100_257),
                    "p50k_base" => (tiktoken_rs::p50k_base(), 50_281, 50_256),
                    "r50k_base" => (tiktoken_rs::r50k_base(), 50_257, 50_256),
                    other => return Err(AppError::InvalidInput(format!("Unknown tiktoken encoding \"{other}\""))),
                };
                let bpe = bpe.map_err(|e| AppError::Internal(format!("Could not load {name}: {e}")))?;
                let info = TokenizerInfo {
                    name: name.clone(),
                    vocab_size: vocab,
                    eos_id: Some(eos),
                    dtype: dtype_for(vocab).to_string(),
                };
                Ok(Tokenizer::Tiktoken { bpe, info })
            }
            TokenizerChoice::HuggingFace(path) => {
                let tok = tokenizers::from_file(path)
                    .map_err(|e| AppError::InvalidInput(format!("Could not load tokenizer {path}: {e}")))?;
                let vocab = tok.get_vocab_size(true) as u64;
                let eos_id = HF_EOS_CANDIDATES.iter().find_map(|t| tok.token_to_id(t));
                let name = std::path::Path::new(path)
                    .parent()
                    .and_then(|p| p.file_name())
                    .map(|n| format!("{} (tokenizer.json)", n.to_string_lossy()))
                    .unwrap_or_else(|| path.clone());
                let info = TokenizerInfo { name, vocab_size: vocab, eos_id, dtype: dtype_for(vocab).to_string() };
                Ok(Tokenizer::HuggingFace { tok: Box::new(tok), info })
            }
        }
    }

    pub fn info(&self) -> &TokenizerInfo {
        match self {
            Tokenizer::Tiktoken { info, .. } | Tokenizer::HuggingFace { info, .. } => info,
        }
    }

    /// Token ids of `text`, without special tokens.
    pub fn encode(&self, text: &str) -> AppResult<Vec<u32>> {
        match self {
            Tokenizer::Tiktoken { bpe, .. } => Ok(bpe.encode_ordinary(text)),
            // `encode_into` stays on this thread; export already encodes documents in parallel.
            // `no_specials` only stops the post-processor adding [CLS]/[SEP]; without
            // `encode_special_tokens`, a special token written in the text (`<|endoftext|>`) would
            // still become its id. Non-special added tokens are matched either way.
            Tokenizer::HuggingFace { tok, .. } => {
                let mut tokens = Vec::with_capacity(text.len() / 4);
                let options = tokenizers::EncodeOptions::no_specials().with_encode_special_tokens(true);
                tok.encode_into(text, &options, &mut tokens)
                    .map_err(|e| AppError::Internal(format!("Tokenizing failed: {e}")))?;
                Ok(tokens.into_iter().map(u32::from).collect())
            }
        }
    }

    #[cfg(test)]
    pub fn decode(&self, ids: &[u32]) -> String {
        match self {
            Tokenizer::Tiktoken { bpe, .. } => bpe.decode(ids).unwrap_or_default(),
            Tokenizer::HuggingFace { tok, .. } => {
                tok.decode(ids, &tokenizers::DecodeOptions::keep_specials()).unwrap_or_default()
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiktoken_round_trips_and_reports_metadata() {
        let t = Tokenizer::load(&TokenizerChoice::Tiktoken("r50k_base".into())).unwrap();
        let ids = t.encode("Hello world, café!").unwrap();
        assert!(!ids.is_empty());
        assert_eq!(t.decode(&ids), "Hello world, café!");
        assert_eq!(t.info().dtype, "uint16");
        assert_eq!(t.info().eos_id, Some(50_256));
        let big = Tokenizer::load(&TokenizerChoice::Tiktoken("cl100k_base".into())).unwrap();
        assert_eq!(big.info().dtype, "uint32");
        // "<|endoftext|>" in text is encoded as ordinary text, never as the special token.
        assert!(!big.encode("<|endoftext|>").unwrap().contains(&100_257));
    }

    #[test]
    fn hugging_face_file_encodes_without_special_tokens() {
        // A `1.0` file, as published on the Hub, whose post-processor would add [CLS] and [SEP].
        let json = r###"{
            "version": "1.0", "truncation": null, "padding": null,
            "added_tokens": [
                {"id": 1, "content": "[CLS]", "single_word": false, "lstrip": false, "rstrip": false, "normalized": false, "special": true},
                {"id": 2, "content": "[SEP]", "single_word": false, "lstrip": false, "rstrip": false, "normalized": false, "special": true}
            ],
            "normalizer": {"type": "Lowercase"},
            "pre_tokenizer": {"type": "Whitespace"},
            "post_processor": {"type": "BertProcessing", "sep": ["[SEP]", 2], "cls": ["[CLS]", 1]},
            "decoder": {"type": "WordPiece", "prefix": "##", "cleanup": false},
            "model": {
                "type": "WordPiece", "unk_token": "[UNK]", "continuing_subword_prefix": "##", "max_input_chars_per_word": 100,
                "vocab": {"[UNK]": 0, "[CLS]": 1, "[SEP]": 2, "hello": 3, "world": 4, "token": 5, "##izer": 6}
            }
        }"###;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tokenizer.json");
        std::fs::write(&path, json).unwrap();
        let t = Tokenizer::load(&TokenizerChoice::HuggingFace(path.to_string_lossy().into_owned())).unwrap();
        assert_eq!(t.info().vocab_size, 7);
        assert_eq!(t.info().eos_id, Some(2));
        let ids = t.encode("Hello world tokenizer").unwrap();
        assert_eq!(ids, [3, 4, 5, 6]);
        assert_eq!(t.decode(&ids), "hello world tokenizer");
        assert_eq!(t.encode("hello qqq").unwrap(), [3, 0]);
        // A literal "[SEP]" in text goes through the model as text, never as the special token.
        let ids = t.encode("hello [SEP] world").unwrap();
        assert!(!ids.contains(&2), "{ids:?}");
        assert_eq!(ids, [3, 0, 0, 0, 4]);
    }

    #[test]
    fn hugging_face_byte_level_keeps_literal_endoftext_as_text() {
        // A GPT-2 style byte-level BPE: `<|endoftext|>` is a special added token, `<tool>` a
        // non-special one (added vocabulary, matched like any other token).
        let json = r###"{
            "version": "1.0", "truncation": null, "padding": null,
            "added_tokens": [
                {"id": 0, "content": "<|endoftext|>", "single_word": false, "lstrip": false, "rstrip": false, "normalized": false, "special": true},
                {"id": 14, "content": "<tool>", "single_word": false, "lstrip": false, "rstrip": false, "normalized": false, "special": false}
            ],
            "normalizer": null,
            "pre_tokenizer": {"type": "ByteLevel", "add_prefix_space": false, "trim_offsets": true, "use_regex": true},
            "post_processor": {"type": "ByteLevel", "add_prefix_space": false, "trim_offsets": true, "use_regex": true},
            "decoder": {"type": "ByteLevel", "add_prefix_space": false, "trim_offsets": true, "use_regex": true},
            "model": {
                "type": "BPE", "dropout": null, "unk_token": null, "continuing_subword_prefix": null,
                "end_of_word_suffix": null, "fuse_unk": false, "byte_fallback": false, "ignore_merges": false,
                "vocab": {"<|endoftext|>": 0, "<": 1, "|": 2, "e": 3, "n": 4, "d": 5, "o": 6, "f": 7, "t": 8,
                          "x": 9, ">": 10, "\u0120": 11, "h": 12, "i": 13, "<tool>": 14},
                "merges": []
            }
        }"###;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tokenizer.json");
        std::fs::write(&path, json).unwrap();
        let t = Tokenizer::load(&TokenizerChoice::HuggingFace(path.to_string_lossy().into_owned())).unwrap();
        // Export still appends the real end-of-text id after each document.
        assert_eq!(t.info().eos_id, Some(0));
        let text = "hi <|endoftext|>hi";
        let ids = t.encode(text).unwrap();
        assert!(!ids.contains(&0), "{ids:?}");
        assert_eq!(t.decode(&ids), text);
        // Non-special added tokens are unaffected.
        assert_eq!(t.encode("hi<tool>").unwrap(), [12, 13, 14]);
    }

    #[test]
    fn unknown_inputs_are_rejected() {
        assert!(Tokenizer::load(&TokenizerChoice::Tiktoken("nope".into())).is_err());
        assert!(Tokenizer::load(&TokenizerChoice::HuggingFace("C:/does/not/exist.json".into())).is_err());
    }
}
