use std::ops::{Add, Mul,Sub,Div};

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
    T: Add<T, Output = T>,
    T: Sub<T, Output = T>,
    T: Mul<i32, Output = T>,
    T: Div<i32, Output = T>,
    f32: Mul<T, Output = T>, 
    T:Copy,   
    
{
       
    pub fn new(gains: Gains) -> Self {
        Regulator {
            gains,
            prev_err: T::default(),
            integral: T::default(),
        }
    }

    pub fn output(&mut self, value: T, setpoint: T, dt: i32) -> Option<T> {
        
        let dt: i32 = if dt == 0 { 1 } else { dt };

        let error = setpoint - value;
    
        let derivative = (error - self.prev_err) / dt;
        self.integral = self.integral + error * dt;
        self.prev_err = error;

        let proportional: T =  self.gains.p * error;
        let integral: T = self.gains.i * self.integral ;
        let differential: T = self.gains.d * derivative;

        Some(proportional + integral + differential)
    }
}
