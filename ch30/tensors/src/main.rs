//! Burn: tensors on a device, and automatic differentiation.
use burn::prelude::*;

/// A tensor's values as a plain vector, for printing.
fn values<const D: usize>(tensor: Tensor<D>) -> Vec<f32> {
    tensor.into_data().try_to_vec::<f32>().unwrap()
}

fn tensors(device: &Device) {
    let a = Tensor::<2>::from_data([[1.0, 2.0], [3.0, 4.0]], device);
    let b = Tensor::<2>::from_data([[0.0, 1.0], [1.0, 0.0]], device);
    println!("shape {:?}", a.dims());
    println!("a * b, value by value: {:?}", values(a.clone() * b.clone()));
    println!("a.matmul(b): {:?}", values(a.clone().matmul(b)));
    println!("a + 10: {:?}", values(a.clone() + 10.0));
    println!("sum of each column: {:?}", values(a.clone().sum_dim(0)));
    println!("as one row: {:?}", values(a.clone().reshape([1, 4])));
    // Operations take their inputs by value. `clone` is cheap, because a tensor is
    // a handle to shared data, but it's needed to use `a` again.
    println!("exp: {:.3?}", values(a.exp()));
}

fn gradients(device: &Device) {
    // A device with autodiff records every operation, so it can work backwards.
    let device = device.clone().autodiff();
    // y = sum(x²) + 3·x₀, so dy/dx = 2x + (3, 0, 0).
    let x = Tensor::<1>::from_data([1.0, -2.0, 0.5], &device).require_grad();
    let first = x.clone().slice(0..1);
    let y = (x.clone() * x.clone()).sum() + first * 3.0;
    println!("y = {:?}", values(y.clone()));

    let grads = y.backward();
    let dx = x.grad(&grads).unwrap();
    println!("dy/dx = {:?}", values(dx));
}

fn descent(device: &Device) {
    let device = device.clone().autodiff();
    // Gradient descent finds the bottom of (w − 3)² by stepping downhill.
    let mut w = 0.0f32;
    for step in 0..=20 {
        let t = Tensor::<1>::from_data([w], &device).require_grad();
        let loss = (t.clone() - 3.0).powi_scalar(2).sum();
        let grads = loss.backward();
        let slope: f32 = t.grad(&grads).unwrap().into_scalar();
        if step % 5 == 0 {
            println!("step {step:>2}: w = {w:.4}, slope {slope:.4}");
        }
        w -= 0.1 * slope;
    }
}

fn main() {
    // Flex: Burn's pure-Rust CPU backend. A GPU would be `Device::wgpu(..)`, with
    // the same code.
    let device = Device::flex();
    tensors(&device);
    gradients(&device);
    descent(&device);
}
