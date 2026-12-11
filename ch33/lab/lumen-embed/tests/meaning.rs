//! Ranking by meaning, with a stand-in embedder that needs no model.
use lumen_core::{DocId, Index};
use lumen_embed::{EmbedError, Embedder, HashingEmbedder, rank_by_meaning};
use lumen_vector::Vector;

fn library() -> Index {
    let mut index = Index::new();
    index.add(
        "harbour.txt",
        String::from("Fog over the harbour. The ferry waits."),
    );
    index.add("barn.txt", String::from("The barn holds the harvest."));
    // Long enough for several passages; only the last one is about ferries.
    let long = format!(
        "{} The ferry crossed the harbour.",
        "Cows graze. ".repeat(200)
    );
    index.add("long.txt", long);
    index
}

#[test]
fn documents_are_ranked_by_their_closest_passage() {
    let index = library();
    let ids = [DocId(0), DocId(1), DocId(2)];
    let ranked =
        rank_by_meaning(&index, &ids, "ferry harbour", &HashingEmbedder::new(256)).unwrap();
    let order: Vec<DocId> = ranked.iter().map(|&(id, _)| id).collect();
    // The long document's one passage about ferries puts it above the barn.
    assert_eq!(order, [DocId(0), DocId(2), DocId(1)]);
    assert!(ranked.windows(2).all(|pair| pair[0].1 >= pair[1].1));
}

/// An embedder that fails, to check the error comes back.
struct Broken;

impl Embedder for Broken {
    fn name(&self) -> &str {
        "broken"
    }

    fn dimensions(&self) -> usize {
        1
    }

    fn embed(&self, _texts: &[&str]) -> Result<Vec<Vector>, EmbedError> {
        Err("no model".into())
    }
}

#[test]
fn an_embedders_error_is_returned() {
    let index = library();
    let error = rank_by_meaning(&index, &[DocId(0)], "fog", &Broken).unwrap_err();
    assert_eq!(error.to_string(), "no model");
}

#[test]
fn no_documents_means_no_results() {
    let ranked = rank_by_meaning(&library(), &[], "fog", &HashingEmbedder::new(8)).unwrap();
    assert!(ranked.is_empty());
}
