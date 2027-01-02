//! Unit tests for `src/m_math.rs`.

use edge::m_math::{M_ATan, M_Angle2Matrix, M_Cos, M_Sin, M_Tan, vec2_t};

#[test]
fn the_functions_give_the_same_bits_as_in_cpp() {
    // angle, and the bits of its sine, cosine and tangent
    #[rustfmt::skip]
    let angles = [
        (0x00000000, 0x00000000, 0x3F800000, 0x00000000),
        (0x20000000, 0x3F3504F3, 0x3F3504F3, 0x3F800000),
        (0x40000000, 0x3F800000, 0x248D3132, 0x5A6814B4),
        (0x80000000, 0x250D3132, 0xBF800000, 0xA50D3132),
        (0xC0000000, 0xBF800000, 0xA553C9CA, 0x599AB878),
        (0x12345678, 0x3EDD3A58, 0x3F66DE7F, 0x3EF54F2E),
        (0xFFFFFFFF, 0xB0C90FDA, 0x3F800000, 0xB0C90FDA),
    ];
    for (angle, sine, cosine, tangent) in angles {
        let result = (
            M_Sin(angle).to_bits(),
            M_Cos(angle).to_bits(),
            M_Tan(angle).to_bits(),
        );
        assert_eq!(result, (sine, cosine, tangent), "{angle:#X}");
    }
}

#[test]
fn a_slope_becomes_the_same_angle_as_in_cpp() {
    for (slope, angle) in [
        (0.0, 0x00000000),
        (1.0, 0x2000000E),
        (-1.0, 0xDFFFFFF2),
        (0.3, 0x0BE00140),
        (-0.3, 0xF41FFEC0),
        (1000.0, 0x3FF591D0),
        (-1e30, 0xBFFFFFE3),
    ] {
        assert_eq!(M_ATan(slope), angle, "{slope}");
    }
}

#[test]
fn the_axes_of_a_matrix_are_at_a_right_angle() {
    let (mut x, mut y) = (vec2_t::default(), vec2_t::default());
    M_Angle2Matrix(0x12345678, &mut x, &mut y);
    assert_eq!((x.x, x.y), (M_Cos(0x12345678), M_Sin(0x12345678)));
    assert_eq!((y.x, y.y), (-x.y, x.x));
}
