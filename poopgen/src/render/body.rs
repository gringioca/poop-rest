use std::fmt::Write as _;

use crate::Attributes;

#[derive(Clone, Copy)]
struct Seam {
    x: i32,
    y: i32,
}

impl Seam {
    fn curve(self) -> String {
        format!("Q 0 {} {} {}", self.y + 20, -self.x, self.y)
    }
}

fn tip(seam: Seam) -> String {
    format!(
        "M {} {} C -61 {} -52 {} -30 {} C -10 {} 10 -77 -2 -101 \
         C 23 -100 37 -81 24 -64 C 21 -60 17 -56 12 -54 \
         C 39 -56 57 {} {} {}",
        -seam.x,
        seam.y,
        seam.y - 10,
        seam.y - 29,
        seam.y - 36,
        seam.y - 43,
        seam.y - 15,
        seam.x,
        seam.y,
    )
}

fn upper_contour(seams: &[Seam], include_base: bool) -> String {
    let mut path = tip(seams[0]);
    for pair in seams.windows(2) {
        let [upper, lower] = [pair[0], pair[1]];
        write!(
            path,
            " C {} {} {} {} {} {}",
            upper.x + 19,
            upper.y - 6,
            lower.x + 13,
            lower.y - (lower.y - upper.y) * 2 / 5,
            lower.x,
            lower.y
        )
        .unwrap();
    }

    let last = seams[seams.len() - 1];
    if include_base {
        write!(
            path,
            " C {} {} 112 {} 112 57 C 112 83 92 94 60 94 H -60 \
             C -92 94 -112 83 -112 57 C -112 {} {} {} {} {}",
            last.x + 24,
            last.y - 6,
            last.y + 10,
            last.y + 10,
            -last.x - 24,
            last.y - 6,
            -last.x,
            last.y,
        )
        .unwrap();
    } else {
        write!(path, " {}", last.curve()).unwrap();
    }

    for pair in seams.windows(2).rev() {
        let [upper, lower] = [pair[0], pair[1]];
        write!(
            path,
            " C {} {} {} {} {} {}",
            -lower.x - 13,
            lower.y - (lower.y - upper.y) * 2 / 5,
            -upper.x - 19,
            upper.y - 6,
            -upper.x,
            upper.y
        )
        .unwrap();
    }
    path.push_str(" Z");
    path
}

fn seams(layers: u8) -> Vec<Seam> {
    if layers == 2 {
        return vec![Seam { x: 61, y: -14 }];
    }

    let intervals = i32::from(layers) - 2;
    (0..=intervals)
        .map(|step| Seam {
            x: 46 + 30 * step / intervals,
            y: -37 + 54 * step / intervals,
        })
        .collect()
}

fn color(attributes: &Attributes, lightness: i32) -> String {
    format!(
        "hsl({}, {}%, {lightness}%)",
        attributes.hue, attributes.saturation
    )
}

pub(super) fn render(svg: &mut String, attributes: &Attributes) {
    let seams = seams(attributes.layers);
    let outline = upper_contour(&seams, true);
    let lightness = i32::from(attributes.lightness);
    let base = 5 + lightness * 89 / 100;
    let top = base + (100 - base) / 4;
    let edge = color(attributes, base * 57 / 100);
    svg.push_str("<g class=\"body\">\n");
    path(svg, &outline, &color(attributes, base), "");
    for count in (1..=seams.len()).rev() {
        let shade = top - (top - base) * (count as i32 - 1) / seams.len() as i32;
        path(
            svg,
            &upper_contour(&seams[..count], false),
            &color(attributes, shade),
            "",
        );
    }

    path(
        svg,
        "M -106 58 C -98 77 -79 84 -53 84 H 53 C 79 84 98 77 106 58 \
         C 106 79 87 90 60 90 H -60 C -87 90 -106 79 -106 58 Z",
        &edge,
        r#"opacity=".25""#,
    );
    let gloss = color(attributes, top + (100 - top) / 2);
    let seam = seams[0];
    let glint = format!(
        "M -36 {} C -37 {} -26 {} -15 {} C -19 {} -28 {} -36 {} Z",
        seam.y - 12,
        seam.y - 21,
        seam.y - 28,
        seam.y - 28,
        seam.y - 24,
        seam.y - 22,
        seam.y - 12,
    );
    path(svg, &glint, &gloss, r#"opacity=".55""#);
    path(
        svg,
        "M 6 -93 Q 23 -83 15 -71 Q 16 -83 6 -93 Z",
        &gloss,
        r#"opacity=".62""#,
    );

    if attributes.layer_lines {
        for seam in seams {
            let line = format!("M {} {} {}", seam.x, seam.y, seam.curve());
            path(
                svg,
                &line,
                "none",
                &format!(r#"class="layer-line" stroke="{edge}" stroke-width="2.5" opacity=".66""#),
            );
        }
    }
    path(
        svg,
        &outline,
        "none",
        &format!(r#"stroke="{edge}" stroke-width="4" stroke-linejoin="round""#),
    );
    svg.push_str("</g>\n");
}

fn path(svg: &mut String, geometry: &str, fill: &str, extra: &str) {
    writeln!(svg, r#"<path d="{geometry}" fill="{fill}" {extra}/>"#).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(2)]
    #[case(3)]
    #[case(4)]
    #[case(5)]
    fn layer_seams_widen_toward_base(#[case] layers: u8) {
        let seams = seams(layers);
        assert_eq!(seams.len(), usize::from(layers - 1));
        assert!(
            seams
                .windows(2)
                .all(|pair| pair[0].x < pair[1].x && pair[0].y < pair[1].y)
        );
    }
}
