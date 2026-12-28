use std::fmt::Write as _;

use crate::attributes::{Attributes, MouthShape};

use super::{face_ink, percent};

pub(super) fn render(svg: &mut String, attributes: &Attributes, y: i32) {
    let width = percent(attributes.mouth_width);
    let height = percent(attributes.mouth_height);
    let ink = face_ink(attributes);
    writeln!(
        svg,
        r#"<g class="mouth" transform="translate(0 {y}) scale({width:.2} {height:.2})" stroke-linecap="round" stroke-linejoin="round">"#
    )
    .unwrap();

    let (contour, detail) = match attributes.mouth_shape {
        MouthShape::Smile => (
            "M -31 -7 Q 0 5 31 -7 C 24 7 15 15 0 15 S -24 7 -31 -7 Z",
            r##"<path d="M -15 10 Q 0 2 15 10 Q 0 18 -15 10 Z" fill="#ec8a81"/>"##,
        ),
        MouthShape::Grin => (
            "M -33 -4 Q 0 2 33 -4 Q 25 14 0 14 Q -25 14 -33 -4 Z",
            r##"<path d="M -29 -3 Q 0 2 29 -3 Q 26 3 21 5 Q 0 9 -21 5 Q -26 3 -29 -3 Z" fill="#fff8eb"/>"##,
        ),
        MouthShape::Neutral => ("M -19 1 Q 0 -3 19 1", ""),
        MouthShape::Frown => ("M -27 8 C -15 -10 15 -10 27 8", ""),
        MouthShape::Surprised => (
            "M 0 -10 C 9 -10 15 -3 15 4 C 15 12 8 15 0 15 S -15 12 -15 4 C -15 -3 -9 -10 0 -10 Z",
            r##"<path d="M -9 10 Q 0 3 9 10 Q 0 16 -9 10 Z" fill="#ec8a81"/>"##,
        ),
        MouthShape::Smirk => ("M -24 4 Q 4 14 27 -8", ""),
        MouthShape::TongueOut => (
            "M -29 -7 Q -3 4 28 -7 Q 22 12 0 12 Q -20 12 -29 -7 Z",
            r##"<path d="M -7 5 Q 4 7 16 1 L 15 10 C 14 22 -6 22 -7 10 Z" fill="#f69794" stroke="#572a2d" stroke-width="2.2"/>
<path d="M 4 7 L 4 12" fill="none" stroke="#b85162" stroke-width="1.7"/>"##,
        ),
    };
    if detail.is_empty() {
        writeln!(
            svg,
            r#"<path d="{contour}" fill="none" stroke="{ink}" stroke-width="3.5"/>"#
        )
        .unwrap();
    } else {
        writeln!(
            svg,
            r##"<path d="{contour}" fill="#3c2023" stroke="{ink}" stroke-width="2.4"/>"##
        )
        .unwrap();
        svg.push_str(detail);
        svg.push('\n');
    }
    svg.push_str("</g>\n");
}
