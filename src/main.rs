mod regulator;

use crate::regulator::{Gains, Regulator};
use std::time::Instant;

use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, Clone, Copy, Default)]
struct V3D(f32, f32, f32);

//  `V3D: std::ops::Div<i32>`
//  `V3D: std::ops::Mul<i32>`
//  `f32: std::ops::Mul<V3D>`

impl Add<&V3D> for &V3D {
    type Output = V3D;
    fn add(self, rhs: &V3D) -> V3D {
        V3D(self.0 + rhs.0, self.1 + rhs.1, self.2 + rhs.2)
    }
}

impl Sub<&V3D> for &V3D {
    type Output = V3D;
    fn sub(self, rhs: &V3D) -> V3D {
        V3D(self.0 - rhs.0, self.1 - rhs.1, self.2 - rhs.2)
    }
}

impl Mul<i32> for &V3D {
    type Output = V3D;
    fn mul(self, rhs: i32) -> V3D {
        let rhs = rhs as f32;
        V3D(self.0 * rhs, self.1 * rhs, self.2 * rhs)
    }
}

impl Div<i32> for &V3D {
    type Output = V3D;
    fn div(self, rhs: i32) -> V3D {
        let rhs = rhs as f32;
        V3D(self.0 / rhs, self.1 / rhs, self.2 / rhs)
    }
}

impl Mul<&V3D> for f32 {
    type Output = V3D;
    fn mul(self, rhs: &V3D) -> V3D {
        V3D(rhs.0 * self, rhs.1 * self, rhs.2 * self)
    }
}

fn main() {
    let gains = Gains {
        p: 0.0050,
        i: 0.0001,
        d: 0.00001,
    };

    let mut regulator = Regulator::<V3D>::new(gains);
    let mut position = V3D(0.0, 0.0, 0.0);
    let delta: i32 = 1;
    let mut start = Instant::now();
    let setpoint = V3D(0.0, 0.0, 0.0);
    let gvec = V3D(0.0, 0.0, -9.8);

    loop {
        let output = regulator
            .output(position, setpoint, delta)
            .unwrap_or_default();
        position = &(&position + &(&gvec * (delta * delta))) + &output;
        println!("Position {:?}: input {:?}", position, output);
        let duration = start.elapsed();
        println!("Delta: {:?}", duration);
        start = Instant::now();
    }
}
