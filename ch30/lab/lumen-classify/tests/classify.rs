use std::fs;

use lumen_classify::{Classifier, cross_validate, labelled};
use lumen_core::{LumenError, Words};

/// 48 short documents in three folders: farm, sea and weather.
fn topics() -> Vec<lumen_classify::Example> {
    labelled(concat!(env!("CARGO_MANIFEST_DIR"), "/../topics")).unwrap()
}

#[test]
fn folders_are_labels() {
    let examples = topics();
    assert_eq!(examples.len(), 48);
    assert_eq!(examples[0].label, "farm");
    assert!(examples[0].path.ends_with("/topics/farm/farm-01.txt"));
    assert_eq!(examples[47].label, "weather");

    // A file directly in the folder has no label.
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("sea")).unwrap();
    fs::write(folder.path().join("sea/a.txt"), "boat").unwrap();
    fs::write(folder.path().join("loose.txt"), "boat").unwrap();
    let found = labelled(folder.path().to_str().unwrap()).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].label, "sea");
}

#[test]
fn predicts_the_topic() {
    let classifier = Classifier::train(&topics(), &Words, 1.0).unwrap();
    assert_eq!(classifier.labels(), ["farm", "sea", "weather"]);
    assert_eq!(classifier.tokenizer(), "words");

    let text = "Fog over the harbour. The ferry waits at the pier until the fog lifts.";
    let predictions = classifier.predict(&Words, text);
    assert_eq!(predictions[0].label, "sea");
    let total: f64 = predictions.iter().map(|p| p.probability).sum();
    assert!((total - 1.0).abs() < 1e-12);
    assert!(
        predictions
            .windows(2)
            .all(|w| w[0].probability >= w[1].probability)
    );
    assert_eq!(
        classifier
            .best(&Words, "The cows grazed in the meadow.")
            .label,
        "farm"
    );
}

#[test]
fn unknown_words_leave_the_prior() {
    let classifier = Classifier::train(&topics(), &Words, 1.0).unwrap();
    for prediction in classifier.predict(&Words, "zebra xylophone") {
        assert!((prediction.probability - 1.0 / 3.0).abs() < 1e-12);
    }
}

#[test]
fn long_documents_do_not_underflow() {
    // Thousands of words: each one multiplies in a probability well below 1, so
    // the product would be 0.0 in f64. Adding logarithms keeps the answer.
    let classifier = Classifier::train(&topics(), &Words, 1.0).unwrap();
    let text = "The ferry crossed to the island with the tide. ".repeat(500);
    let best = classifier.best(&Words, &text);
    assert_eq!(best.label, "sea");
    assert!(best.probability.is_finite() && best.probability > 0.999);
}

#[test]
fn cross_validation_tests_every_document_once() {
    let examples = topics();
    let evaluation = cross_validate(&examples, &Words, 4, 1.0).unwrap();
    assert_eq!(evaluation.documents, 48);
    assert_eq!(evaluation.correct, 43);
    assert_eq!(evaluation.confusion.values().sum::<usize>(), 48);
    assert!(cross_validate(&examples, &Words, 1, 1.0).is_none());
    assert!(cross_validate(&examples, &Words, 49, 1.0).is_none());
    assert!(Classifier::train(&[], &Words, 1.0).is_none());
}

#[test]
fn saves_and_loads() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("topics.json");
    let classifier = Classifier::train(&topics(), &Words, 1.0).unwrap();
    classifier.save(&path).unwrap();
    assert_eq!(Classifier::load(&path).unwrap(), classifier);

    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, text.replacen("\"format\": 1", "\"format\": 9", 1)).unwrap();
    assert!(matches!(
        Classifier::load(&path),
        Err(LumenError::Format { found: 9, .. })
    ));
}
