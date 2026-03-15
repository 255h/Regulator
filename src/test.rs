use std::ops::Mul;

#[derive(Debug)]
struct Vec3f(f32, f32, f32);

impl Mul<f32> for &Vec3f {
    type Output = Vec3f;
    fn mul(self, rhs: f32) -> Vec3f {
        Vec3f(self.0 * rhs, self.1 * rhs, self.2 * rhs)
    }
}

impl Mul<&Vec3f> for f32 {
    type Output = Vec3f;
    fn mul(self, rhs: &Vec3f) -> Vec3f {
        Vec3f(self * rhs.0, self * rhs.1, self * rhs.2)
    }
}

fn main() {
    let vec_a = Vec3f(1.0, 1.0, 1.0);
    let val: f32 = 2.0;

    let vec_b = &vec_a * val;
    let vec_c = val * &vec_a;

    println!(
        "{}=={:?},{}=={:?}",
        stringify!(vec_b),
        vec_b,
        stringify!(vec_c),
        vec_c
    );
}
