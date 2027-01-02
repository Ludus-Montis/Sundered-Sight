use super::*;

const TOLERANCE: f32 = 1e-4;

/// How many pixels of drag turn the camera a quarter turn.
fn quarter_turn() -> Vec2 {
    Vec2::new(std::f32::consts::FRAC_PI_2 / DRAG_RADIANS_PER_PIXEL, 0.0)
}

fn facing_is(camera: &OrbitCamera, (x, y): (f64, f64)) -> bool {
    let facing = camera.facing();
    (facing.x() - x).abs() < 1e-4 && (facing.y() - y).abs() < 1e-4
}

#[test]
fn the_camera_starts_south_and_above_facing_north() {
    let camera = OrbitCamera::default();
    let (eye, aim) = camera.eye_and_aim(Vec3::ZERO, None);
    // Bevy's axes: +z is the world's south, +y its up.
    assert!(eye.z > aim.z, "south of what it looks at: {eye} {aim}");
    assert!(eye.y > aim.y, "above it");
    assert!(eye.x.abs() < TOLERANCE, "straight behind it");
    assert!(facing_is(&camera, (0.0, 1.0)), "facing north");
    assert!(!camera.is_first_person());
}

#[test]
fn dragging_orbits_and_the_pitch_is_held() {
    let mut camera = OrbitCamera::default();
    camera.dragged(quarter_turn());
    assert!(
        facing_is(&camera, (1.0, 0.0)),
        "a quarter turn right faces east"
    );
    let (eye, aim) = camera.eye_and_aim(Vec3::ZERO, None);
    assert!(
        eye.x < aim.x,
        "west of what it looks at, so facing east: {eye} {aim}"
    );

    camera.dragged(Vec2::new(0.0, 1.0e6));
    let (eye, aim) = camera.eye_and_aim(Vec3::ZERO, None);
    assert!(eye.y > aim.y, "never under what it looks at");
    camera.dragged(Vec2::new(0.0, -1.0e6));
    let (eye, aim) = camera.eye_and_aim(Vec3::ZERO, None);
    let flat = Vec2::new(eye.x - aim.x, eye.z - aim.z).length();
    assert!(flat > TOLERANCE, "never straight overhead: {eye} {aim}");
    assert!(eye.y > aim.y, "and still above");
}

#[test]
fn scrolling_zooms_within_limits() {
    let mut camera = OrbitCamera::default();
    camera.scrolled(1.0e4);
    let (eye, aim) = camera.eye_and_aim(Vec3::ZERO, None);
    assert!(
        (eye.distance(aim) - MIN_DISTANCE).abs() < TOLERANCE,
        "in to 2 m"
    );
    camera.scrolled(-1.0e4);
    let (eye, aim) = camera.eye_and_aim(Vec3::ZERO, None);
    assert!(
        (eye.distance(aim) - MAX_DISTANCE).abs() < TOLERANCE,
        "out to 25 m"
    );
}

#[test]
fn v_looks_from_the_eyes_and_back() {
    let mut camera = OrbitCamera::default();
    let feet = Vec3::new(2.5, 0.0, -2.5);
    camera.toggle_view();
    assert!(camera.is_first_person());
    let (eye, aim) = camera.eye_and_aim(feet, None);
    assert!(
        eye.distance(feet + Vec3::new(0.0, 1.7, 0.0)) < TOLERANCE,
        "at its eyes"
    );
    assert!(aim.z < eye.z, "looking north, as the orbit faced");
    assert!(facing_is(&camera, (0.0, 1.0)));
    camera.toggle_view();
    assert!(!camera.is_first_person(), "and back");
}

// Spec 0184, 4.2 R26: first person sits at the figure's eyes when it gives them.
#[test]
fn first_person_sits_at_the_figures_eyes() {
    let mut camera = OrbitCamera::default();
    camera.toggle_view();
    let (feet, eyes) = (Vec3::new(1.0, 0.0, -2.0), Vec3::new(0.0, 1.62, -0.08));

    let (eye, _) = camera.eye_and_aim(feet, Some(eyes));

    assert!(eye.distance(feet + eyes) <= 1e-6, "at its eyes: {eye}");
}
