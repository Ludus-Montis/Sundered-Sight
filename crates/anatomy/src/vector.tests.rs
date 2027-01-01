use super::{Vector, between, heading, tilt, turned};

fn close(a: Vector, b: Vector) {
    for (x, y) in a.into_iter().zip(b) {
        assert!((x - y).abs() < 1e-12, "{a:?} against {b:?}");
    }
}

#[test]
fn between_takes_one_way_to_the_other() {
    for (from, to) in [
        ([0.0, 0.0, -1.0], [0.0, 0.6, -0.8]),
        ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.0, 1.0], [0.0, 0.0, -1.0]),
        ([0.0, 1.0, 0.0], [0.0, 1.0, 0.0]),
    ] {
        close(turned(between(from, to), from), to);
    }
}

#[test]
fn a_heading_east_of_north_turns_north_east() {
    close(
        turned(heading(std::f64::consts::FRAC_PI_2), [0.0, 1.0, 0.0]),
        [1.0, 0.0, 0.0],
    );
}

#[test]
fn a_tilt_leans_the_upright_towards_its_way() {
    let up = turned(tilt([0.0, 0.1]), [0.0, 0.0, 1.0]);
    close(up, [0.0, 0.1_f64.sin(), 0.1_f64.cos()]);
}
