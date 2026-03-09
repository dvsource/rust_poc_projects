use std::time::Instant;
use ndarray::{Array2, s};
use rand::Rng;

fn matrix_multiply(a: &Array2<f64>, b: &Array2<f64>) -> Array2<f64> {
    a.dot(b)
}

fn main() {
    // Create two large matrices (e.g., 1000x1000)
    let size = 1000;
    let mut rng = rand::rng();
    let a = Array2::from_shape_fn((size, size), |_| rng.random::<f64>());
    let b = Array2::from_shape_fn((size, size), |_| rng.random::<f64>());

    // Measure execution time
    let start_time = Instant::now();
    let result = matrix_multiply(&a, &b); // `result` is now used
    let end_time = start_time.elapsed();

    println!("Rust Matrix Multiplication Time: {:?}", end_time);

    // Optional: Print a small portion of the result to verify correctness
    println!("Result (2x2 slice): {:?}", result.slice(s![0..2, 0..2]));
}