use std::ops::{Add, Sub, Mul, Neg, Div};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };

    pub fn new(x: f64, y: f64, z: f64) -> Self { Vec3 { x, y, z } }

    pub fn length_sq(self) -> f64 { self.x*self.x + self.y*self.y + self.z*self.z }
    pub fn length(self) -> f64 { self.length_sq().sqrt() }
    pub fn normalize(self) -> Self { self * (1.0 / self.length()) }
    pub fn dot(self, o: Vec3) -> f64 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Vec3) -> Self {
        Vec3::new(self.y*o.z - self.z*o.y, self.z*o.x - self.x*o.z, self.x*o.y - self.y*o.x)
    }
    pub fn reflect(self, n: Vec3) -> Self { self - n * (2.0 * self.dot(n)) }
    pub fn refract(self, n: Vec3, ni_over_nt: f64) -> Option<Self> {
        let uv = self.normalize();
        let dt = uv.dot(n);
        let discriminant = 1.0 - ni_over_nt * ni_over_nt * (1.0 - dt * dt);
        if discriminant > 0.0 {
            Some(uv * ni_over_nt - n * (ni_over_nt * dt + discriminant.sqrt()))
        } else {
            None
        }
    }
    pub fn near_zero(self) -> bool {
        const EPS: f64 = 1e-8;
        self.x.abs() < EPS && self.y.abs() < EPS && self.z.abs() < EPS
    }
}

impl Add for Vec3 { type Output = Vec3; fn add(self, o: Vec3) -> Vec3 { Vec3::new(self.x+o.x, self.y+o.y, self.z+o.z) } }
impl Sub for Vec3 { type Output = Vec3; fn sub(self, o: Vec3) -> Vec3 { Vec3::new(self.x-o.x, self.y-o.y, self.z-o.z) } }
impl Mul for Vec3 { type Output = Vec3; fn mul(self, o: Vec3) -> Vec3 { Vec3::new(self.x*o.x, self.y*o.y, self.z*o.z) } }
impl Mul<f64> for Vec3 { type Output = Vec3; fn mul(self, t: f64) -> Vec3 { Vec3::new(self.x*t, self.y*t, self.z*t) } }
impl Div<f64> for Vec3 { type Output = Vec3; fn div(self, t: f64) -> Vec3 { self * (1.0/t) } }
impl Neg for Vec3 { type Output = Vec3; fn neg(self) -> Vec3 { Vec3::new(-self.x, -self.y, -self.z) } }
