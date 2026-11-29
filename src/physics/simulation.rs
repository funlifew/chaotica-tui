//! Fixed-step RK4 integration with bounded trajectory history.

use std::collections::VecDeque;

use crate::math::{rk4::rk4_step, vector::Vec3};

use super::attractor::Attractor;

pub const MAX_TRAIL_LENGTH: usize = 15_000;
const MAX_MAGNITUDE: f64 = 1_000_000.0;

pub struct Simulation {
    pub attractor: Attractor,
    pub position: Vec3,
    pub trajectory: VecDeque<Vec3>,
    pub parameters: Vec<f64>,
    pub time: f64,
    pub dt: f64,
    pub unstable: bool,
}

impl Simulation {
    /// Start at the exact catalog initial condition.
    pub fn new(attractor: Attractor) -> Self {
        let spec = attractor.spec();
        let mut trajectory = VecDeque::with_capacity(MAX_TRAIL_LENGTH);
        trajectory.push_back(spec.initial);

        Self {
            attractor,
            position: spec.initial,
            trajectory,
            parameters: attractor.default_parameters(),
            time: 0.0,
            dt: spec.dt,
            unstable: false,
        }
    }

    /// Advance beyond the transient so the initial dashboard already has a trail.
    /// Reset still returns to the exact initial condition and time zero.
    pub fn seeded(attractor: Attractor) -> Self {
        let mut simulation = Self::new(attractor);
        simulation.update(attractor.spec().burn_in + MAX_TRAIL_LENGTH);
        simulation
    }

    pub fn step(&mut self) {
        if self.unstable {
            return;
        }

        let next = rk4_step(self.position, self.dt, |position| {
            self.attractor.derivative(position, &self.parameters)
        });

        if !next.is_finite() || next.magnitude() > MAX_MAGNITUDE {
            self.unstable = true;
            return;
        }

        self.position = next;
        self.time += self.dt;

        if self.trajectory.len() >= MAX_TRAIL_LENGTH {
            self.trajectory.pop_front();
        }
        self.trajectory.push_back(next);
    }

    pub fn update(&mut self, steps: usize) {
        for _ in 0..steps {
            self.step();
            if self.unstable {
                break;
            }
        }
    }

    pub fn reset(&mut self) {
        self.position = self.attractor.spec().initial;
        self.time = 0.0;
        self.unstable = false;
        self.trajectory.clear();
        self.trajectory.push_back(self.position);
    }

    pub fn restore_parameters(&mut self) {
        self.parameters = self.attractor.default_parameters();
        self.reset();
    }

    pub fn adjust_parameter(&mut self, index: usize, direction: f64) {
        if let Some(definition) = self.attractor.parameters().get(index) {
            self.parameters[index] =
                (self.parameters[index] + definition.step * direction).clamp(-100.0, 100.0);
            self.reset();
        }
    }
}
