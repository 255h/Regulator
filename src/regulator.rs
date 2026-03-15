use std::ops::{Add, Div, Mul, Sub};

pub struct Gains {
    pub p: f32,
    pub i: f32,
    pub d: f32,
}

pub struct Regulator<T> {
    prev_err: T,
    integral: T,
    gains: Gains,
}

impl<T> Regulator<T>
where
    T: Default,
    for<'a> &'a T: Add<&'a T, Output = T>,
    for<'a> &'a T: Sub<&'a T, Output = T>,
    for<'a> &'a T: Mul<i32, Output = T>,
    for<'a> &'a T: Div<i32, Output = T>,
    for<'a> f32: Mul<&'a T, Output = T>,
{
    // pub fn last_error(&self) -> &T {
    //    &self.prev_err
    // }

    // pub fn integral_error(&self) -> &T {
    //     &self.integral
    // }

    pub fn new(gains: Gains) -> Self {
        Regulator {
            gains,
            prev_err: T::default(),
            integral: T::default(),
        }
    }

    pub fn output(&mut self, value: T, setpoint: T, dt: i32) -> Option<T> {
        if dt == 0 {
            return None;
        }

        let error = &setpoint - &value;

        let derivative = &(&error - &self.prev_err) / dt;
        self.integral = &self.integral + &(&error * dt);

        let proportional: T = self.gains.p * &error;
        let integral: T = self.gains.i * &self.integral;
        let differential: T = self.gains.d * &derivative;

        self.prev_err = error;

        Some(&(&proportional + &integral) + &differential)
    }
}
