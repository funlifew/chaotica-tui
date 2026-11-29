use chaotica_tui::{
    math::vector::Vec3,
    render::{
        camera::{Camera, Projection},
        viewport::Viewport,
    },
};

#[test]
fn center_projects_to_origin() {
    let camera = Camera::default();
    let center = Vec3::new(1.0, 2.0, 3.0);
    assert_eq!(camera.projector(center).project(center), (0.0, 0.0));
}

#[test]
fn all_axis_projections_match_coordinates() {
    let point = Vec3::new(2.0, 3.0, 4.0);
    let mut camera = Camera::default();
    for (projection, expected) in [
        (Projection::Xy, (2.0, 3.0)),
        (Projection::Xz, (2.0, 4.0)),
        (Projection::Yz, (3.0, 4.0)),
    ] {
        camera.set_projection(projection, [0.0, 0.0]);
        let actual = camera.projector(Vec3::zero()).project(point);
        assert!((actual.0 - expected.0).abs() < 1e-10);
        assert!((actual.1 - expected.1).abs() < 1e-10);
    }
}

#[test]
fn camera_rotation_and_zoom_are_bounded() {
    let mut camera = Camera::default();
    camera.rotate(1000.0, 1000.0);
    assert!((0.0..std::f64::consts::TAU).contains(&camera.yaw));
    assert_eq!(camera.pitch, std::f64::consts::FRAC_PI_2);
    for _ in 0..200 {
        camera.zoom_in();
    }
    assert_eq!(camera.zoom, 10.0);
    for _ in 0..200 {
        camera.zoom_out();
    }
    assert_eq!(camera.zoom, 0.1);
}

#[test]
fn viewport_preserves_aspect_ratio_and_zoom() {
    let normal = Viewport::new(&[], 10.0, 2.0, 1.0, false);
    let zoomed = Viewport::new(&[], 10.0, 2.0, 2.0, false);
    assert!((normal.width() / normal.height() - 2.0).abs() < 1e-10);
    assert!((zoomed.width() - normal.width() / 2.0).abs() < 1e-10);
}

#[test]
fn auto_fit_centers_trajectory() {
    let points = vec![(5.0, 8.0); 300];
    let view = Viewport::new(&points, 10.0, 1.0, 1.0, true);
    assert!((view.x[0] + view.x[1] - 10.0).abs() < 1e-10);
    assert!((view.y[0] + view.y[1] - 16.0).abs() < 1e-10);
}

#[test]
fn viewport_clips_visible_segments_and_rejects_invisible_segments() {
    let view = Viewport {
        x: [-10.0, 10.0],
        y: [-10.0, 10.0],
    };
    assert_eq!(
        view.clip((-2.0, 0.0), (2.0, 0.0)),
        Some(((-2.0, 0.0), (2.0, 0.0)))
    );
    assert_eq!(
        view.clip((-20.0, 0.0), (20.0, 0.0)),
        Some(((-10.0, 0.0), (10.0, 0.0)))
    );
    assert_eq!(
        view.clip((0.0, -20.0), (0.0, 20.0)),
        Some(((0.0, -10.0), (0.0, 10.0)))
    );
    assert!(view.clip((20.0, 20.0), (30.0, 30.0)).is_none());
    assert!(view.clip((20.0, 20.0), (20.0, 20.0)).is_none());
    assert_eq!(
        view.clip((0.0, 0.0), (0.0, 0.0)),
        Some(((0.0, 0.0), (0.0, 0.0)))
    );
}
