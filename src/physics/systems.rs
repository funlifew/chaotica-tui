//! The catalog's equations, default parameters, and suggested viewing presets.
//!
//! Each vector field is an autonomous ODE: dx/dt, dy/dt, dz/dt.
//! The initial states and integration steps are chosen for numerical exploration.

use crate::math::vector::Vec3;

use super::attractor::{Attractor, Parameter as P, SystemSpec as S};

pub(super) static SYSTEMS: [S; Attractor::ALL.len()] = [
    S {
        name: "Lorenz",
        slug: "lorenz",
        description: "The classic butterfly: two lobes of convective chaos.",
        parameters: &[
            P::new("σ", r"\sigma", 10.0, 0.5),
            P::new("ρ", r"\rho", 28.0, 1.0),
            P::new("β", r"\beta", 8.0 / 3.0, 0.1),
        ],
        equations: ["σ(y − x)", "x(ρ − z) − y", "xy − βz"],
        latex: [r"\sigma(y-x)", r"x(\rho-z)-y", r"xy-\beta z"],
        initial: Vec3::new(1.0, 1.0, 1.0),
        dt: 0.005,
        center: Vec3::new(0.0, 0.0, 25.0),
        radius: 32.0,
        burn_in: 2_000,
        camera: [0.72, 0.02],
        derivative: |Vec3 { x, y, z }, p| {
            let (sigma, rho, beta) = (p[0], p[1], p[2]);
            Vec3::new(sigma * (y - x), x * (rho - z) - y, x * y - beta * z)
        },
    },
    S {
        name: "Rössler",
        slug: "rossler",
        description: "A winding spiral with a nonlinear fold.",
        parameters: &[
            P::new("a", "a", 0.2, 0.01),
            P::new("b", "b", 0.2, 0.01),
            P::new("c", "c", 5.7, 0.1),
        ],
        equations: ["−y − z", "x + ay", "b + z(x − c)"],
        latex: ["-y-z", "x+ay", "b+z(x-c)"],
        initial: Vec3::new(0.1, 0.0, 0.0),
        dt: 0.02,
        center: Vec3::new(0.0, 0.0, 5.0),
        radius: 18.0,
        burn_in: 5_000,
        camera: [0.50, -1.08],
        derivative: |Vec3 { x, y, z }, p| Vec3::new(-y - z, x + p[0] * y, p[1] + z * (x - p[2])),
    },
    S {
        name: "Thomas",
        slug: "thomas",
        description: "Cyclic sine coupling, with threefold symmetry.",
        parameters: &[P::new("b", "b", 0.208186, 0.01)],
        equations: ["sin(y) − bx", "sin(z) − by", "sin(x) − bz"],
        latex: [r"\sin y-bx", r"\sin z-by", r"\sin x-bz"],
        initial: Vec3::new(1.0, 0.1, 0.0),
        dt: 0.03,
        center: Vec3::zero(),
        radius: 5.0,
        burn_in: 3_000,
        camera: [2.356, -0.615],
        derivative: |Vec3 { x, y, z }, p| {
            Vec3::new(y.sin() - p[0] * x, z.sin() - p[0] * y, x.sin() - p[0] * z)
        },
    },
    S {
        name: "Aizawa",
        slug: "aizawa",
        description: "A rotating shell with a narrow axial funnel.",
        parameters: &[
            P::new("a", "a", 0.95, 0.01),
            P::new("b", "b", 0.7, 0.01),
            P::new("c", "c", 0.6, 0.01),
            P::new("d", "d", 3.5, 0.1),
            P::new("e", "e", 0.25, 0.01),
            P::new("f", "f", 0.1, 0.01),
        ],
        equations: [
            "(z − b)x − dy",
            "dx + (z − b)y",
            "c + az − z³/3 − (x² + y²)(1 + ez) + fzx³",
        ],
        latex: [
            "(z-b)x-dy",
            "dx+(z-b)y",
            r"c+az-\frac{z^3}{3}-(x^2+y^2)(1+ez)+fzx^3",
        ],
        initial: Vec3::new(0.1, 0.0, 0.0),
        dt: 0.008,
        center: Vec3::new(0.0, 0.0, 0.5),
        radius: 2.0,
        burn_in: 5_000,
        camera: [0.30, 0.35],
        derivative: |Vec3 { x, y, z }, p| {
            let (a, b, c, d, e, f) = (p[0], p[1], p[2], p[3], p[4], p[5]);
            Vec3::new(
                (z - b) * x - d * y,
                d * x + (z - b) * y,
                c + a * z - z.powi(3) / 3.0 - (x * x + y * y) * (1.0 + e * z) + f * z * x.powi(3),
            )
        },
    },
    S {
        name: "Halvorsen",
        slug: "halvorsen",
        description: "Three interacting lobes in a cyclic quadratic flow.",
        parameters: &[P::new("a", "a", 1.4, 0.05)],
        equations: [
            "−ax − 4y − 4z − y²",
            "−ay − 4z − 4x − z²",
            "−az − 4x − 4y − x²",
        ],
        latex: ["-ax-4y-4z-y^2", "-ay-4z-4x-z^2", "-az-4x-4y-x^2"],
        initial: Vec3::new(-5.0, 0.0, 0.0),
        dt: 0.006,
        center: Vec3::new(-3.0, -3.0, -3.0),
        radius: 15.0,
        burn_in: 3_000,
        camera: [2.356, -0.615],
        derivative: |Vec3 { x, y, z }, p| {
            let a = p[0];
            Vec3::new(
                -a * x - 4.0 * y - 4.0 * z - y * y,
                -a * y - 4.0 * z - 4.0 * x - z * z,
                -a * z - 4.0 * x - 4.0 * y - x * x,
            )
        },
    },
    S {
        name: "Chen",
        slug: "chen",
        description: "A double-scroll flow related to the Lorenz family.",
        parameters: &[
            P::new("a", "a", 35.0, 0.5),
            P::new("b", "b", 3.0, 0.1),
            P::new("c", "c", 28.0, 0.5),
        ],
        equations: ["a(y − x)", "(c − a)x − xz + cy", "xy − bz"],
        latex: ["a(y-x)", "(c-a)x-xz+cy", "xy-bz"],
        initial: Vec3::new(1.0, 1.0, 1.0),
        dt: 0.003,
        center: Vec3::new(0.0, 0.0, 24.0),
        radius: 45.0,
        burn_in: 3_000,
        camera: [3.02, 0.05],
        derivative: |Vec3 { x, y, z }, p| {
            let (a, b, c) = (p[0], p[1], p[2]);
            Vec3::new(a * (y - x), (c - a) * x - x * z + c * y, x * y - b * z)
        },
    },
    S {
        name: "Lü",
        slug: "lu",
        description: "A two-scroll system bridging Lorenz and Chen.",
        parameters: &[
            P::new("a", "a", 36.0, 0.5),
            P::new("b", "b", 3.0, 0.1),
            P::new("c", "c", 20.0, 0.5),
        ],
        equations: ["a(y − x)", "cy − xz", "xy − bz"],
        latex: ["a(y-x)", "cy-xz", "xy-bz"],
        initial: Vec3::new(0.4, 0.2, 0.4),
        dt: 0.003,
        center: Vec3::new(0.0, 0.0, 22.0),
        radius: 35.0,
        burn_in: 4_000,
        camera: [0.65, -0.05],
        derivative: |Vec3 { x, y, z }, p| {
            Vec3::new(p[0] * (y - x), p[2] * y - x * z, x * y - p[1] * z)
        },
    },
    S {
        name: "Rucklidge",
        slug: "rucklidge",
        description: "A folded convection flow with two wings.",
        parameters: &[
            P::new("κ", r"\kappa", 2.0, 0.05),
            P::new("λ", r"\lambda", 6.7, 0.1),
        ],
        equations: ["−κx + λy − yz", "x", "y² − z"],
        latex: [r"-\kappa x+\lambda y-yz", "x", "y^2-z"],
        initial: Vec3::new(1.0, 0.0, 4.5),
        dt: 0.015,
        center: Vec3::new(0.0, 0.0, 5.0),
        radius: 15.0,
        burn_in: 4_000,
        camera: [0.50, 0.28],
        derivative: |Vec3 { x, y, z }, p| Vec3::new(-p[0] * x + p[1] * y - y * z, x, y * y - z),
    },
    S {
        name: "Dadras",
        slug: "dadras",
        description: "A quadratic system with interwoven spiral lobes.",
        parameters: &[
            P::new("a", "a", 3.0, 0.05),
            P::new("b", "b", 2.7, 0.05),
            P::new("c", "c", 4.7, 0.05),
            P::new("d", "d", 2.0, 0.05),
            P::new("h", "h", 9.0, 0.1),
        ],
        equations: ["y − ax + byz", "cy + z − xz", "dxy − hz"],
        latex: ["y-ax+byz", "cy+z-xz", "dxy-hz"],
        initial: Vec3::new(5.0, 0.0, -4.0),
        dt: 0.006,
        center: Vec3::zero(),
        radius: 25.0,
        burn_in: 4_000,
        camera: [2.99, 0.38],
        derivative: |Vec3 { x, y, z }, p| {
            Vec3::new(
                y - p[0] * x + p[1] * y * z,
                p[2] * y + z - x * z,
                p[3] * x * y - p[4] * z,
            )
        },
    },
    S {
        name: "Genesio–Tesi",
        slug: "genesio-tesi",
        description: "A third-order oscillator with a quadratic feedback term.",
        parameters: &[
            P::new("a", "a", 1.2, 0.02),
            P::new("b", "b", 2.92, 0.02),
            P::new("c", "c", 6.0, 0.1),
        ],
        equations: ["y", "z", "−az − by − cx + x²"],
        latex: ["y", "z", "-az-by-cx+x^2"],
        initial: Vec3::new(0.2, -0.3, 0.1),
        dt: 0.015,
        center: Vec3::zero(),
        radius: 18.0,
        burn_in: 6_000,
        camera: [1.68, 0.38],
        derivative: |Vec3 { x, y, z }, p| Vec3::new(y, z, -p[0] * z - p[1] * y - p[2] * x + x * x),
    },
    S {
        name: "Burke–Shaw",
        slug: "burke-shaw",
        description: "A pair of spirals with strongly coupled coordinates.",
        parameters: &[
            P::new("σ", r"\sigma", 10.0, 0.1),
            P::new("ν", r"\nu", 4.272, 0.02),
        ],
        equations: ["−σ(x + y)", "−y − σxz", "σxy + ν"],
        latex: [r"-\sigma(x+y)", r"-y-\sigma xz", r"\sigma xy+\nu"],
        initial: Vec3::new(0.6, 0.0, 0.1),
        dt: 0.005,
        center: Vec3::zero(),
        radius: 5.0,
        burn_in: 5_000,
        camera: [1.95, 0.30],
        derivative: |Vec3 { x, y, z }, p| {
            Vec3::new(-p[0] * (x + y), -y - p[0] * x * z, p[0] * x * y + p[1])
        },
    },
    S {
        name: "Sprott B",
        slug: "sprott-b",
        description: "An algebraically simple chaotic flow with five terms.",
        parameters: &[P::new("a", "a", 1.0, 0.02)],
        equations: ["yz", "x − y", "a − xy"],
        latex: ["yz", "x-y", "a-xy"],
        initial: Vec3::new(0.1, 0.0, 0.0),
        dt: 0.02,
        center: Vec3::zero(),
        radius: 6.0,
        burn_in: 4_000,
        camera: [0.34, 0.45],
        derivative: |Vec3 { x, y, z }, p| Vec3::new(y * z, x - y, p[0] - x * y),
    },
];
