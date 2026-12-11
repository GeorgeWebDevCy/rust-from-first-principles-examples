// A tensor's number of dimensions is part of its type.
use burn::prelude::*;

fn main() {
    let device = Device::flex();
    let column: Tensor<2> = Tensor::<1>::zeros([3], &device);
    println!("{column}");
}
