//! An orthographic camera with named projections and cached trigonometry.

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::math::vector::Vec3;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Projection {
    #[default]
    Orbit,
    Xy,
    Xz,
    Yz,
}

impl Projection {
    pub fn label(self) -> &'static str {
        match self {
            Self::Orbit => "3D",
            Self::Xy => "XY",
            Self::Xz => "XZ",
            Self::Yz => "YZ",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Orbit => Self::Xy,
            Self::Xy => Self::Xz,
            Self::Xz => Self::Yz,
            Self::Yz => Self::Orbit,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Camera {
    pub yaw: f64,
    pub pitch: f64,
    pub zoom: f64,
    pub projection: Projection,
}

impl Default for Camera {
    fn default() -> Self {
        Self::with_pose([0.35, 0.2])
    }
}

impl Camera {
    pub fn with_pose([yaw, pitch]: [f64; 2]) -> Self {
        Self {
            yaw: yaw.rem_euclid(TAU),
            pitch: pitch.clamp(-FRAC_PI_2, FRAC_PI_2),
            zoom: 1.0,
            projection: Projection::Orbit,
        }
    }

    pub fn rotate(&mut self, yaw: f64, pitch: f64) {
        self.yaw = (self.yaw + yaw).rem_euclid(TAU);
        self.pitch = (self.pitch + pitch).clamp(-FRAC_PI_2, FRAC_PI_2);
        self.projection = Projection::Orbit;
    }

    pub fn zoom_in(&mut self) {
        self.zoom = (self.zoom * 1.1).min(10.0);
    }

    pub fn zoom_out(&mut self) {
        self.zoom = (self.zoom / 1.1).max(0.1);
    }

    pub fn set_projection(&mut self, projection: Projection, default_pose: [f64; 2]) {
        let [yaw, pitch] = match projection {
            Projection::Orbit => default_pose,
            Projection::Xy => [0.0, -FRAC_PI_2],
            Projection::Xz => [0.0, 0.0],
            Projection::Yz => [FRAC_PI_2, 0.0],
        };
        self.yaw = yaw.rem_euclid(TAU);
        self.pitch = pitch;
        self.projection = projection;
    }

    /// Build once per frame; every trail sample then shares the same transform.
    /// Zoom is applied to the viewport bounds, not the transformed points.
    pub fn projector(self, center: Vec3) -> Projector {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch.sin_cos();
        Projector {
            center,
            sin_yaw,
            cos_yaw,
            sin_pitch,
            cos_pitch,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Projector {
    center: Vec3,
    sin_yaw: f64,
    cos_yaw: f64,
    sin_pitch: f64,
    cos_pitch: f64,
}

impl Projector {
    pub fn project(self, position: Vec3) -> (f64, f64) {
        let point = position - self.center;
        let x = point.x * self.cos_yaw + point.y * self.sin_yaw;
        let depth = -point.x * self.sin_yaw + point.y * self.cos_yaw;
        let y = point.z * self.cos_pitch - depth * self.sin_pitch;
        (x, y)
    }
}
