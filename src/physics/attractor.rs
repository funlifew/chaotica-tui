//! Public catalog of autonomous three-dimensional dynamical systems.

use crate::math::vector::Vec3;

use super::systems::SYSTEMS;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Attractor {
    Lorenz,
    Rossler,
    Thomas,
    Aizawa,
    Halvorsen,
    Chen,
    Lu,
    Rucklidge,
    Dadras,
    GenesioTesi,
    BurkeShaw,
    SprottB,
}

#[derive(Debug, Clone, Copy)]
pub struct Parameter {
    pub name: &'static str,
    pub latex: &'static str,
    pub default: f64,
    pub step: f64,
}

impl Parameter {
    pub const fn new(name: &'static str, latex: &'static str, default: f64, step: f64) -> Self {
        Self {
            name,
            latex,
            default,
            step,
        }
    }
}

/// Everything needed to simulate, describe and present one system.
/// Terminal equations and LaTeX are kept next to the implemented vector field.
#[derive(Debug)]
pub struct SystemSpec {
    pub name: &'static str,
    pub slug: &'static str,
    pub description: &'static str,
    pub parameters: &'static [Parameter],
    pub equations: [&'static str; 3],
    pub latex: [&'static str; 3],
    pub initial: Vec3,
    pub dt: f64,
    pub center: Vec3,
    pub radius: f64,
    pub burn_in: usize,
    pub camera: [f64; 2],
    pub derivative: fn(Vec3, &[f64]) -> Vec3,
}

impl Attractor {
    pub const ALL: [Self; 12] = [
        Self::Lorenz,
        Self::Rossler,
        Self::Thomas,
        Self::Aizawa,
        Self::Halvorsen,
        Self::Chen,
        Self::Lu,
        Self::Rucklidge,
        Self::Dadras,
        Self::GenesioTesi,
        Self::BurkeShaw,
        Self::SprottB,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub fn spec(self) -> &'static SystemSpec {
        &SYSTEMS[self.index()]
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|system| system.spec().slug.eq_ignore_ascii_case(slug))
    }

    pub fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    pub fn previous(self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub fn name(self) -> &'static str {
        self.spec().name
    }

    pub fn parameters(self) -> &'static [Parameter] {
        self.spec().parameters
    }

    pub fn default_parameters(self) -> Vec<f64> {
        self.parameters()
            .iter()
            .map(|param| param.default)
            .collect()
    }

    pub fn derivative(self, position: Vec3, parameters: &[f64]) -> Vec3 {
        (self.spec().derivative)(position, parameters)
    }
}
