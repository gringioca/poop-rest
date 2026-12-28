use std::fmt::Write as _;

use crate::attributes::{Attributes, EyeShape};

use super::{face_ink, percent};

const INK: &str = "#4a2a23";
const WHITE: &str = "#fff8eb";

pub(super) struct Eyes {
    pub(super) spacing: f64,
    pub(super) width: f64,
    pub(super) height: f64,
}

impl Eyes {
    pub(super) const Y: i32 = 14;

    pub(super) fn new(attributes: &Attributes) -> Self {
        Self {
            spacing: 38.0 * percent(attributes.eye_spacing),
            width: percent(attributes.eye_width),
            height: percent(attributes.eye_height),
        }
    }

    pub(super) fn render(&self, svg: &mut String, attributes: &Attributes) {
        for side in [-1, 1] {
            let x = f64::from(side) * self.spacing;
            let y = Self::Y;
            let (width, height) = (self.width, self.height);
            writeln!(
                svg,
                r#"<g class="eye" transform="translate({x:.2} {y}) scale({width:.2} {height:.2})">"#
            )
            .unwrap();

            let (pupil_x, pupil_y, pupil_radius) = match attributes.eye_shape {
                EyeShape::Normal | EyeShape::Crossed => {
                    write_eye(svg, r#"<ellipse rx="13.5" ry="14""#);
                    let x = if attributes.eye_shape == EyeShape::Crossed {
                        f64::from(-side) * 4.1
                    } else {
                        1.1
                    };
                    (x, 1.4, 5.8)
                }
                EyeShape::Happy | EyeShape::Closed => {
                    let curve = if attributes.eye_shape == EyeShape::Happy {
                        "M -13 4 C -7 -10 7 -10 13 4"
                    } else {
                        "M -13 -3 Q 0 8 13 -3"
                    };
                    let ink = face_ink(attributes);
                    writeln!(
                        svg,
                        r#"<path d="{curve}" fill="none" stroke="{ink}" stroke-width="3.6" stroke-linecap="round"/>"#
                    )
                    .unwrap();
                    svg.push_str("</g>\n");
                    continue;
                }
                EyeShape::Sleepy => {
                    write_eye(
                        svg,
                        r#"<path d="M -13 -5 H 13 C 15 3 10 12 0 12 S -15 3 -13 -5 Z""#,
                    );
                    (1.0, 3.0, 4.9)
                }
                EyeShape::Angry => {
                    // Both tops slope down toward the nose.
                    let slant = -side * 6;
                    let eye = format!(
                        r#"<path d="M -13 {} L 13 {} C 15 3 10 13 0 13 S -15 4 -13 {} Z""#,
                        -4 - slant,
                        -4 + slant,
                        -4 - slant,
                    );
                    write_eye(svg, &eye);
                    (f64::from(side) * 2.3, 3.3, 4.4)
                }
                EyeShape::Surprised => {
                    write_eye(svg, r#"<ellipse rx="10.5" ry="15""#);
                    (0.0, 0.0, 3.8)
                }
            };
            let radius = pupil_radius * percent(attributes.pupil_size);
            let shine_x = pupil_x - radius * 0.31;
            let shine_y = pupil_y - radius * 0.37;
            let shine_radius = radius * 0.32;
            writeln!(
                svg,
                r##"<circle class="pupil" cx="{pupil_x:.2}" cy="{pupil_y:.2}" r="{radius:.2}" fill="#24191b"/>
<circle cx="{shine_x:.2}" cy="{shine_y:.2}" r="{shine_radius:.2}" fill="{WHITE}"/>"##
            )
            .unwrap();
            svg.push_str("</g>\n");
        }
    }
}

fn write_eye(svg: &mut String, element: &str) {
    writeln!(
        svg,
        r#"{element} fill="{WHITE}" stroke="{INK}" stroke-width="2.6" stroke-linejoin="round"/>"#
    )
    .unwrap();
}
