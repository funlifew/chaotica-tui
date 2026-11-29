use std::collections::HashSet;

use chaotica_tui::{
    math::{rk4::rk4_step, vector::Vec3},
    physics::{
        attractor::Attractor,
        simulation::{MAX_TRAIL_LENGTH, Simulation},
    },
};

fn assert_near(actual: Vec3, expected: Vec3) {
    assert!(
        (actual - expected).magnitude() < 1e-10,
        "{actual:?} != {expected:?}"
    );
}

#[test]
fn vector_arithmetic() {
    let a = Vec3::new(1.0, 2.0, 3.0);
    let b = Vec3::new(4.0, 5.0, 6.0);
    assert_eq!(a + b, Vec3::new(5.0, 7.0, 9.0));
    assert_eq!(b - a, Vec3::new(3.0, 3.0, 3.0));
    assert_eq!(a * 2.0, Vec3::new(2.0, 4.0, 6.0));
    assert_eq!(Vec3::new(3.0, 4.0, 0.0).magnitude(), 5.0);
}

#[test]
fn rk4_constant_velocity() {
    let result = rk4_step(Vec3::zero(), 1.0, |_| Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(result, Vec3::new(1.0, 2.0, 3.0));
}

#[test]
fn rk4_exponential_growth() {
    let result = rk4_step(Vec3::new(1.0, 0.0, 0.0), 0.1, |p| p);
    assert!((result.x - 0.1_f64.exp()).abs() < 1e-6);
}

#[test]
fn catalog_has_unique_slugs_and_complete_metadata() {
    let mut slugs = HashSet::new();
    for (index, system) in Attractor::ALL.into_iter().enumerate() {
        let spec = system.spec();
        assert_eq!(system.index(), index);
        assert!(slugs.insert(spec.slug));
        assert_eq!(Attractor::from_slug(spec.slug), Some(system));
        assert!(spec.dt > 0.0 && spec.radius > 0.0 && spec.initial.is_finite());
        assert!(!spec.parameters.is_empty());
        assert!(
            spec.parameters
                .iter()
                .all(|p| p.default.is_finite() && p.step > 0.0)
        );
        assert!(spec.equations.iter().all(|eq| !eq.is_empty()));
        assert!(spec.latex.iter().all(|eq| !eq.is_empty()));
        assert_eq!(system.next().previous(), system);
    }
    assert_eq!(Attractor::SprottB.next(), Attractor::Lorenz);
    assert_eq!(Attractor::Lorenz.previous(), Attractor::SprottB);
    assert_eq!(Attractor::from_slug("unknown"), None);
}

#[test]
fn every_vector_field_matches_a_known_sample() {
    let point = Vec3::new(1.0, 2.0, 3.0);
    let beta = 0.208186;
    // Independently evaluated at the same point using the catalog defaults.
    let cases = [
        (Attractor::Lorenz, Vec3::new(10.0, 23.0, -6.0)),
        (Attractor::Rossler, Vec3::new(-5.0, 1.4, -13.9)),
        (
            Attractor::Thomas,
            Vec3::new(
                2.0_f64.sin() - beta,
                3.0_f64.sin() - 2.0 * beta,
                1.0_f64.sin() - 3.0 * beta,
            ),
        ),
        (Attractor::Aizawa, Vec3::new(-4.7, 8.1, -14.0)),
        (Attractor::Halvorsen, Vec3::new(-25.4, -27.8, -17.2)),
        (Attractor::Chen, Vec3::new(35.0, 46.0, -7.0)),
        (Attractor::Lu, Vec3::new(36.0, 37.0, -7.0)),
        (Attractor::Rucklidge, Vec3::new(5.4, 1.0, 1.0)),
        (Attractor::Dadras, Vec3::new(15.2, 9.4, -23.0)),
        (Attractor::GenesioTesi, Vec3::new(2.0, 3.0, -14.44)),
        (Attractor::BurkeShaw, Vec3::new(-30.0, -32.0, 24.272)),
        (Attractor::SprottB, Vec3::new(6.0, -1.0, -1.0)),
    ];
    for (system, expected) in cases {
        assert_near(
            system.derivative(point, &system.default_parameters()),
            expected,
        );
    }
}

#[test]
fn all_default_systems_are_finite_and_nontrivial_over_long_runs() {
    for system in Attractor::ALL {
        let mut simulation = Simulation::seeded(system);
        simulation.update(80_000);
        assert!(!simulation.unstable, "{} diverged", system.name());
        assert!(simulation.position.is_finite());
        assert_eq!(simulation.trajectory.len(), MAX_TRAIL_LENGTH);
        let first = *simulation.trajectory.front().unwrap();
        assert!(
            simulation
                .trajectory
                .iter()
                .any(|&p| (p - first).magnitude() > 0.01),
            "{} collapsed to a single point",
            system.name()
        );
    }
}

#[test]
fn seeded_trails_are_ready_but_reset_starts_at_zero() {
    for system in Attractor::ALL {
        let mut sim = Simulation::seeded(system);
        assert_eq!(sim.trajectory.len(), MAX_TRAIL_LENGTH);
        assert!(sim.time > 0.0);
        sim.reset();
        assert_eq!(sim.position, system.spec().initial);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.trajectory.len(), 1);
    }
}

#[test]
fn simulation_advances_time_and_bounds_its_history() {
    let mut sim = Simulation::new(Attractor::Lorenz);
    sim.update(100);
    assert!((sim.time - 0.5).abs() < 1e-10);
    sim.update(MAX_TRAIL_LENGTH);
    assert_eq!(sim.trajectory.len(), MAX_TRAIL_LENGTH);
    assert_eq!(sim.trajectory.back(), Some(&sim.position));
}

#[test]
fn parameter_edit_resets_and_restore_returns_defaults() {
    let mut sim = Simulation::seeded(Attractor::Lorenz);
    let defaults = sim.parameters.clone();
    sim.adjust_parameter(0, 1.0);
    assert!((sim.parameters[0] - 10.5).abs() < 1e-12);
    assert_eq!(sim.time, 0.0);
    assert_eq!(sim.trajectory.len(), 1);
    sim.adjust_parameter(99, 1.0);
    assert!((sim.parameters[0] - 10.5).abs() < 1e-12);
    sim.restore_parameters();
    assert_eq!(sim.parameters, defaults);
}

#[test]
fn divergence_never_appends_invalid_samples_and_reset_recovers() {
    let mut sim = Simulation::new(Attractor::Lorenz);
    sim.position = Vec3::new(1e8, -1e8, 1e8);
    let len = sim.trajectory.len();
    sim.step();
    assert!(sim.unstable);
    assert_eq!(sim.trajectory.len(), len);
    assert_eq!(sim.time, 0.0);
    sim.reset();
    sim.step();
    assert!(!sim.unstable);
    assert!(sim.position.is_finite());
}
