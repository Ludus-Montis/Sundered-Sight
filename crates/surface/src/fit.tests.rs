use super::Planes;

fn near(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9)
}

#[test]
fn no_crossings_fit_nothing() {
    assert_eq!(Planes::default().fit(), None);
}

#[test]
fn three_planes_meet_near_their_corner() {
    let mut planes = Planes::default();
    planes.add([0.5, 0.2, 0.9], [1.0, 0.0, 0.0]);
    planes.add([0.1, 0.5, 0.3], [0.0, 1.0, 0.0]);
    planes.add([0.8, 0.6, 0.5], [0.0, 0.0, 1.0]);
    let fit = planes.fit().expect("crossings");
    // The pull toward the mean moves it a little: by 0.05 / 1.05 of the way.
    let mean = [1.4 / 3.0, 1.3 / 3.0, 1.7 / 3.0];
    let pulled = mean.map(|m| (0.5 + 0.05 * m) / 1.05);
    assert!(near(fit, pulled), "{fit:?}, not {pulled:?}");
}

#[test]
fn a_flat_face_keeps_its_crossings_mean_along_it() {
    let mut planes = Planes::default();
    for (x, y) in [(0.0, 0.2), (1.0, 0.6), (0.3, 0.0), (0.5, 1.0)] {
        planes.add([x, y, 0.4], [0.0, 0.0, 1.0]);
    }
    let fit = planes.fit().expect("crossings");
    assert!(near(fit, [0.45, 0.45, 0.4]), "{fit:?}");
}

#[test]
fn a_fit_outside_the_cell_is_clamped_into_it() {
    let mut planes = Planes::default();
    planes.add([1.0, 0.5, 0.5], [0.6, 0.8, 0.0]);
    planes.add([0.0, 1.0, 0.5], [0.8, -0.6, 0.0]);
    planes.add([0.5, 0.5, 1.0], [0.0, 0.0, 1.0]);
    // Unclamped, the first two planes meet at y = 1.16, past the cell's far side.
    let fit = planes.fit().expect("crossings");
    assert!(fit.iter().all(|v| (0.0..=1.0).contains(v)), "{fit:?}");
    assert!(
        (fit[1] - 1.0).abs() < 1e-12,
        "held to the far side: {fit:?}"
    );
}

#[test]
fn a_singular_system_has_no_solution() {
    let flat = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0]];
    assert_eq!(super::solve(flat, [1.0, 1.0, 1.0]), None);
}
