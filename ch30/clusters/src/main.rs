//! linfa: k-means clustering finds groups in data that has no labels.
use linfa::DatasetBase;
use linfa::prelude::*;
use linfa_clustering::KMeans;
use ndarray::{Array2, Axis, array};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// Sightings of seals, as (kilometres east, kilometres north) of the harbour,
/// around three haul-out rocks that the program doesn't know about.
fn sightings(rng: &mut StdRng) -> Array2<f64> {
    let rocks = [(2.0, 8.0), (9.0, 7.0), (5.0, 1.0)];
    let mut points = Array2::zeros((90, 2));
    for (i, mut point) in points.rows_mut().into_iter().enumerate() {
        let (east, north) = rocks[i % 3];
        point[0] = east + rng.gen_range(-1.5..1.5);
        point[1] = north + rng.gen_range(-1.5..1.5);
    }
    points
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut rng = StdRng::seed_from_u64(30);
    let points = sightings(&mut rng);
    let data = DatasetBase::from(points);

    for k in 1..=5 {
        let model = KMeans::params_with_rng(k, rng.clone())
            .max_n_iterations(100)
            .tolerance(1e-6)
            .fit(&data)?;
        // Inertia: the average squared distance from a point to its centroid.
        println!("k = {k}: inertia {:.1}", model.inertia());
    }

    let model = KMeans::params_with_rng(3, rng.clone()).fit(&data)?;
    let mut centroids = model.centroids().to_owned();
    // Sort the centroids by their east coordinate, so the output doesn't depend on
    // which cluster the algorithm happened to number first.
    let mut order: Vec<usize> = (0..centroids.nrows()).collect();
    order.sort_by(|&a, &b| centroids[[a, 0]].total_cmp(&centroids[[b, 0]]));
    centroids = centroids.select(Axis(0), &order);
    println!("centroids (east, north):\n{centroids:.2}");

    let clusters = model.predict(&data);
    let sizes: Vec<usize> = (0..3)
        .map(|c| clusters.iter().filter(|&&x| x == order[c]).count())
        .collect();
    println!("points per cluster: {sizes:?}");

    let new = array![[2.5, 7.0], [8.0, 8.0]];
    let assigned = model.predict(&new);
    for (point, cluster) in new.rows().into_iter().zip(assigned.iter()) {
        let position = order.iter().position(|c| c == cluster).unwrap();
        println!(
            "{point} belongs to the cluster at {:.2}",
            centroids.row(position)
        );
    }
    Ok(())
}
