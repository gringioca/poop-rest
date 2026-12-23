use std::fmt::Write as _;

use crate::Accessory;

use super::eyes::Eyes;

/// First-listed item wins within each slot. Slots also define the paint order.
#[derive(Default)]
pub(super) struct Accessories {
    headwear: Option<Accessory>,
    eyewear: Option<Accessory>,
    neckwear: Option<Accessory>,
    pub(super) mustache: bool,
}

impl Accessories {
    pub(super) fn select(accessories: &[Accessory]) -> Self {
        use Accessory::*;

        let mut selected = Self::default();
        for &accessory in accessories {
            let slot = match accessory {
                Glasses | Sunglasses => &mut selected.eyewear,
                TopHat | Crown | Halo | Horns => &mut selected.headwear,
                BowTie | ClockNecklace => &mut selected.neckwear,
                Mustache => {
                    selected.mustache = true;
                    continue;
                }
            };
            slot.get_or_insert(accessory);
        }
        selected
    }

    pub(super) fn behind_body(&self, svg: &mut String) {
        if self.headwear == Some(Accessory::Horns) {
            svg.push_str(
                r##"<g class="horns" stroke="#542530" stroke-width="3.5" stroke-linejoin="round">
<path d="M -37 -24 C -71 -24 -81 -54 -66 -85 C -63 -66 -56 -57 -41 -58 Q -21 -52 -37 -24 Z" fill="#c45254"/>
<path d="M 37 -24 C 71 -24 81 -54 66 -85 C 63 -66 56 -57 41 -58 Q 21 -52 37 -24 Z" fill="#c45254"/>
<path d="M -66 -68 Q -65 -49 -53 -43 M 66 -68 Q 65 -49 53 -43" fill="none" stroke="#ee8981" stroke-width="2.5" stroke-linecap="round"/>
</g>
"##,
            );
        }
    }

    pub(super) fn foreground(&self, svg: &mut String, eyes: &Eyes, width: f64, height: f64) {
        match self.headwear {
            Some(Accessory::TopHat) => top_hat(svg),
            Some(Accessory::Crown) => crown(svg),
            Some(Accessory::Halo) => halo(svg),
            _ => {}
        }
        if let Some(eyewear) = self.eyewear {
            glasses(svg, eyes, eyewear == Accessory::Sunglasses);
        }
        if self.mustache {
            mustache(svg);
        }
        match self.neckwear {
            Some(Accessory::BowTie) => bow_tie(svg),
            Some(Accessory::ClockNecklace) => clock(svg, width, height),
            _ => {}
        }
    }
}

fn glasses(svg: &mut String, eyes: &Eyes, sunglasses: bool) {
    let class = if sunglasses { "sunglasses" } else { "glasses" };
    let fill = if sunglasses { "#2b2432" } else { "#bfe5ed" };
    let opacity = if sunglasses { ".96" } else { ".24" };
    let half_width = (18.0 * eyes.width).min(eyes.spacing - 2.0);
    let half_height = 15.5 * eyes.height;
    let outer = eyes.spacing + half_width;
    let inner = eyes.spacing - half_width;
    let temple = outer + 6.0;
    let y = Eyes::Y;
    writeln!(
        svg,
        r##"<g class="{class}" transform="translate(0 {y})" stroke="#332534" stroke-width="3.2" stroke-linecap="round">
<path d="M -{temple:.2} -7 L -{outer:.2} -3 M -{inner:.2} -2 Q 0 -7 {inner:.2} -2 M {outer:.2} -3 L {temple:.2} -7" fill="none"/>"##
    )
    .unwrap();
    let w = 2.0 * half_width;
    let h = 2.0 * half_height;
    for side in [-1, 1] {
        let x = f64::from(side) * eyes.spacing - half_width;
        let corner = if sunglasses { "6" } else { "10" };
        writeln!(
            svg,
            r#"<rect x="{x:.2}" y="-{half_height:.2}" width="{w:.2}" height="{h:.2}" rx="{corner}" fill="{fill}" fill-opacity="{opacity}"/>"#
        )
        .unwrap();
        if sunglasses {
            let start = x + w * 0.30;
            let end = x + w * 0.63;
            let top = -half_height * 0.55;
            let bottom = half_height * 0.25;
            writeln!(
                svg,
                r##"<path d="M {start:.2} {bottom:.2} L {end:.2} {top:.2}" stroke="#b7a9c5" opacity=".58" stroke-width="2.4"/>"##
            )
            .unwrap();
        }
    }
    svg.push_str("</g>\n");
}

fn top_hat(svg: &mut String) {
    svg.push_str(
        r##"<g class="top-hat" transform="translate(8 -89) rotate(-8)" stroke="#251e2b" stroke-width="3" stroke-linejoin="round">
<path d="M -24 0 L -28 -29 Q 0 -37 28 -29 L 24 0 Z" fill="#493b55"/>
<path d="M -25 -10 Q 0 -5 25 -10 L 24 2 H -24 Z" fill="#c14d64"/>
<path d="M -29 0 Q 0 5 29 0 C 45 -4 47 5 33 9 Q 0 18 -33 9 C -47 5 -45 -4 -29 0 Z" fill="#342b40"/>
<path d="M -20 -24 Q -14 -26 -8 -26" fill="none" stroke="#8f789a" stroke-linecap="round"/>
</g>
"##,
    );
}

fn crown(svg: &mut String) {
    svg.push_str(
        r##"<g class="crown" transform="translate(9 -88) rotate(7)" stroke="#8b4c23" stroke-width="3" stroke-linejoin="round">
<path d="M -29 5 L -37 -24 L -16 -12 L 0 -36 L 16 -12 L 37 -24 L 29 5 Q 0 14 -29 5 Z" fill="#f3b842"/>
<path d="M -28 1 Q 0 9 28 1" fill="none" stroke="#ffdf81"/>
<path d="M 0 -17 L 7 -8 L 0 1 L -7 -8 Z" fill="#d95266" stroke-width="2"/>
<circle cx="-19" cy="-4" r="2" fill="#ffefae" stroke="none"/>
<circle cx="19" cy="-4" r="2" fill="#ffefae" stroke="none"/>
</g>
"##,
    );
}

fn halo(svg: &mut String) {
    svg.push_str(
        r##"<g class="halo" transform="translate(7 -119) rotate(-5)" fill="none">
<ellipse rx="39" ry="8" stroke="#a66427" stroke-width="6.5"/>
<ellipse rx="39" ry="8" stroke="#ffcf56" stroke-width="4.3"/>
<path d="M -28 -4 Q -18 -7 0 -7" stroke="#fff1b7" stroke-width="2" stroke-linecap="round"/>
</g>
"##,
    );
}

fn mustache(svg: &mut String) {
    svg.push_str(
        r##"<g class="mustache" transform="translate(0 43)">
<path d="M 0 -2 C -10 -13 -24 8 -33 -4 C -30 11 -10 8 0 2 C 10 8 30 11 33 -4 C 24 8 10 -13 0 -2 Z" fill="#352530" stroke="#bb8f7e" stroke-width="1.4"/>
</g>
"##,
    );
}

fn bow_tie(svg: &mut String) {
    svg.push_str(
        r##"<g class="bow-tie" transform="translate(0 96)" stroke="#4e2a53" stroke-width="3" stroke-linejoin="round">
<path d="M 0 -3 L -23 -12 Q -30 -13 -30 -6 V 7 Q -30 13 -24 12 L 0 5 L 24 12 Q 30 13 30 7 V -6 Q 30 -13 23 -12 Z" fill="#ae549b"/>
<path d="M -8 0 L -20 -4 M 8 0 L 20 -4" fill="none" stroke="#e595c6" stroke-linecap="round" stroke-width="2"/>
<rect x="-7" y="-7" width="14" height="14" rx="4" fill="#d577b5"/>
</g>
"##,
    );
}

fn clock(svg: &mut String, width: f64, height: f64) {
    // Keep the pendant circular around its attachment on the stretched chain.
    let diameter_scale = (width * height).sqrt().min(1.30);
    let sx = diameter_scale / width;
    let sy = diameter_scale / height;
    let chain = "M -93 32 C -91 61 -58 81 -3 96 H 3 C 58 81 91 61 93 32";
    writeln!(
        svg,
        r##"<g class="clock-necklace" stroke-linecap="round" stroke-linejoin="round">
<path d="{chain}" fill="none" stroke="#814c28" stroke-width="7.5"/>
<path d="{chain}" fill="none" stroke="#efb548" stroke-width="4.5"/>
<path d="{chain}" fill="none" stroke="#fff0a3" stroke-width="2" stroke-dasharray="2 5"/>
<g class="clock-face" transform="translate(0 91) scale({sx:.5} {sy:.5}) translate(0 25)">
<circle r="26" fill="#eeb43d" stroke="#814c28" stroke-width="3"/>
<circle r="21" fill="#fff3d4" stroke="#a46a33" stroke-width="1.7"/>
<path d="M 0 -17 V -13 M 17 0 H 13 M 0 17 V 13 M -17 0 H -13" stroke="#754a37" stroke-width="2"/>
<path d="M -8 -12 L 0 0 L 11 -7" fill="none" stroke="#392830" stroke-width="2.8"/>
<circle r="2.6" fill="#b35148"/>
</g>
</g>"##,
    )
    .unwrap();
}
