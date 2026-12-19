use macroquad::math::Vec2 as MqVec2;
use rapier2d::math::Vec2 as RapierVec2;
use std::ops::{Add, Div, Mul, Sub};

pub type Vec2fOp = fn(Vec2f) -> Vec2f;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2f {
    pub x: f32,
    pub y: f32,
}

impl Vec2f {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    #[inline]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    #[inline]
    pub const fn from_rapier(vec: RapierVec2) -> Self {
        Self { x: vec.x, y: vec.y }
    }

    // #[inline]
    // pub const fn from_mq(vec: MqVec2) -> Self {
    //     Self { x: vec.x, y: vec.y }
    // }

    #[inline]
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    #[inline]
    pub fn normalize_or_zero(self) -> Self {
        let len = self.length();
        if len > 0.0 { self / len } else { Self::ZERO }
    }

    #[inline]
    pub fn to_rapier(self) -> RapierVec2 {
        RapierVec2::new(self.x, self.y)
    }

    #[inline]
    pub fn to_mq(self) -> MqVec2 {
        MqVec2::new(self.x, self.y)
    }
}

pub fn vec2f(x: f32, y: f32) -> Vec2f {
    Vec2f::new(x, y)
}

impl Add for Vec2f {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Vec2f {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul<f32> for Vec2f {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl Div<f32> for Vec2f {
    type Output = Self;
    #[inline]
    fn div(self, rhs: f32) -> Self {
        Self::new(self.x / rhs, self.y / rhs)
    }
}
