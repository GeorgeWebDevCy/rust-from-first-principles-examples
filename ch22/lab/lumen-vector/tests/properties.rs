//! Properties every vector should have, checked on random vectors.
use lumen_vector::Vector;
use proptest::prelude::*;

/// Two vectors of the same length (1 to 8), values between -100 and 100.
fn pair() -> impl Strategy<Value = (Vector, Vector)> {
    (1..=8usize).prop_flat_map(|len| {
        (
            prop::collection::vec(-100.0f32..100.0, len),
            prop::collection::vec(-100.0f32..100.0, len),
        )
            .prop_map(|(a, b)| (Vector::from(a), Vector::from(b)))
    })
}

proptest! {
    #[test]
    fn cosine_is_symmetric_and_bounded((a, b) in pair()) {
        let ab = a.cosine_similarity(&b);
        prop_assert_eq!(ab, b.cosine_similarity(&a));
        if let Some(cosine) = ab {
            prop_assert!((-1.0..=1.0).contains(&cosine));
        }
    }

    #[test]
    fn a_vector_points_the_same_way_as_itself((a, _b) in pair()) {
        prop_assume!(a.norm() > 1e-3);
        let cosine = a.cosine_similarity(&a).unwrap();
        prop_assert!((cosine - 1.0).abs() < 1e-5, "cosine was {}", cosine);
    }

    #[test]
    fn adding_then_subtracting_gets_back_close((a, b) in pair()) {
        let back = &(&a + &b) - &b;
        for i in 0..a.len() {
            prop_assert!((back[i] - a[i]).abs() < 1e-3);
        }
    }

    #[test]
    fn display_round_trips((a, _b) in pair()) {
        prop_assert_eq!(a.to_string().parse::<Vector>(), Ok(a));
    }
}
