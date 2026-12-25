use std::f64::consts::FRAC_PI_2;

fn approx(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "expected {b}, got {a}");
}

#[test]
fn compose_and_inverse_form_identity() {
    let p = Pose2D { x: 3.0, y: -4.0, theta: 1.2 };
    let id = p.compose(p.inverse());
    approx(id.x, 0.0);
    approx(id.y, 0.0);
    approx(id.theta, 0.0);
}

#[test]
fn compose_rotates_local_translation() {
    let start = Pose2D { x: 1.0, y: 2.0, theta: FRAC_PI_2 };
    let step = Pose2D { x: 5.0, y: 0.0, theta: 0.0 };
    let end = start.compose(step);
    approx(end.x, 1.0);
    approx(end.y, 7.0);
    approx(end.theta, FRAC_PI_2);

    let world = start.transform_point([2.0, 0.0]);
    approx(world[0], 1.0);
    approx(world[1], 4.0);
}

#[test]
fn pose_error_is_zero_for_consistent_edge() {
    let a = Pose2D { x: 2.0, y: 1.0, theta: 0.5 };
    let odom = Pose2D { x: 1.0, y: -0.5, theta: -0.3 };
    let b = a.compose(odom);
    let err = pose_error(a, b, odom);
    approx(err.x, 0.0);
    approx(err.y, 0.0);
    approx(err.theta, 0.0);
}
