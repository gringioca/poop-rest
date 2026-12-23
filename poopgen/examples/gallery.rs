#[path = "support/files.rs"]
mod files;

use std::{error::Error, fmt::Write as _};

use poopgen::{Accessory, Attributes, EyeShape, MouthShape, RenderOptions, Rgb, render_svg};

const HEADER: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>poopgen visual gallery</title>
<style>
:root { color-scheme: light; font-family: system-ui, sans-serif; color: #332735; background: #f8f3ec; }
* { box-sizing: border-box; }
body { margin: 0 auto; padding: 2rem clamp(1rem, 4vw, 3rem); max-width: 85rem; }
h1 { margin: 0 0 1.5rem; font-size: clamp(2rem, 6vw, 3.2rem); }
nav { display: flex; flex-wrap: wrap; gap: .6rem 1.25rem; }
a { color: #754267; text-underline-offset: .2em; }
section { margin: 3rem 0; scroll-margin-top: 1rem; }
h2 { border-bottom: 1px solid #d5c9cf; padding-bottom: .6rem; }
h3 { margin: 1.5rem 0 .6rem; }
.cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 12rem), 1fr)); gap: .85rem; align-items: start; }
.card { background: white; border: 1px solid #e6dbe0; border-radius: .8rem; overflow: hidden; }
.preview { display: grid; place-items: center; background: #f1e8e2; }
.preview svg { display: block; width: min(100%, 11.5rem); height: auto; }
.checker { background: repeating-conic-gradient(#ded9e2 0% 25%, #f9f7fa 0% 50%) 0 0 / 20px 20px; }
.caption { display: block; padding: .7rem .75rem .4rem; font-weight: 650; }
details { padding: 0 .75rem .7rem; }
summary { color: #65495f; font-size: .86rem; cursor: pointer; }
pre { margin: .6rem 0 0; font-size: .77rem; white-space: pre-wrap; overflow-wrap: anywhere; }
.hero { display: flex; align-items: start; flex-wrap: wrap; gap: 1.25rem; }
.hero .card { width: min(100%, 30rem); }
.hero .preview svg { width: min(100%, 28rem); }
.hero > pre { background: white; border-radius: .8rem; padding: 1rem; }
</style>
</head>
<body>
<h1>poopgen visual gallery</h1>
<nav aria-label="Gallery sections">
<a href="#default">Default</a>
<a href="#attributes">Attributes</a>
<a href="#expressions">Expressions</a>
<a href="#accessories">Accessories</a>
<a href="#backgrounds">Backgrounds</a>
<a href="#extremes">Extremes</a>
<a href="#combined">Combined</a>
</nav>
"##;

fn main() -> Result<(), Box<dyn Error>> {
    let mut html = String::from(HEADER);
    let default = Attributes::default();
    let options = RenderOptions::default();
    html.push_str(r#"<section id="default"><h2>Default appearance</h2><div class="hero">"#);
    card(&mut html, "Default poop", &default, options, false)?;
    writeln!(
        html,
        "<pre>{}</pre></div></section>",
        metadata(&default, &options)?
    )?;

    html.push_str(r#"<section id="attributes"><h2>Individual attribute variations</h2>"#);
    variants(
        &mut html,
        "Body width (%)",
        &[60, 80, 100, 120, 140],
        |a, v| a.width = v,
    )?;
    variants(
        &mut html,
        "Body height (%)",
        &[60, 80, 100, 120, 140],
        |a, v| a.height = v,
    )?;
    variants(&mut html, "Layers", &[2, 3, 4, 5], |a, v| a.layers = v)?;
    variants(&mut html, "Layer lines", &[false, true], |a, v| {
        a.layer_lines = v
    })?;
    variants(&mut html, "Tilt (°)", &[-30, -15, 0, 15, 30], |a, v| {
        a.tilt = v
    })?;
    variants(
        &mut html,
        "Hue (°)",
        &[0, 25, 55, 120, 205, 280, 359],
        |a, v| a.hue = v,
    )?;
    variants(
        &mut html,
        "Saturation (%)",
        &[0, 30, 60, 80, 100],
        |a, v| a.saturation = v,
    )?;
    variants(&mut html, "Lightness (%)", &[0, 20, 40, 70, 100], |a, v| {
        a.lightness = v
    })?;
    let size = &[50, 75, 100, 125, 150];
    variants(&mut html, "Eye width (%)", size, |a, v| a.eye_width = v)?;
    variants(&mut html, "Eye height (%)", size, |a, v| a.eye_height = v)?;
    variants(
        &mut html,
        "Eye spacing (%)",
        &[60, 80, 100, 120, 140],
        |a, v| a.eye_spacing = v,
    )?;
    variants(&mut html, "Pupil size (%)", size, |a, v| a.pupil_size = v)?;
    variants(&mut html, "Mouth width (%)", size, |a, v| a.mouth_width = v)?;
    variants(&mut html, "Mouth height (%)", size, |a, v| {
        a.mouth_height = v
    })?;
    html.push_str("</section>\n");

    expressions(&mut html)?;
    accessories(&mut html)?;
    backgrounds(&mut html)?;
    extremes(&mut html)?;
    combined(&mut html)?;
    html.push_str("</body>\n</html>\n");
    files::write("gallery.html", &html)?;
    Ok(())
}

fn variants<T: Copy + std::fmt::Display>(
    html: &mut String,
    title: &str,
    values: &[T],
    apply: impl Fn(&mut Attributes, T),
) -> Result<(), Box<dyn Error>> {
    writeln!(html, r#"<h3>{title}</h3><div class="cards">"#)?;
    for &value in values {
        let mut attributes = Attributes::default();
        apply(&mut attributes, value);
        figure(html, &format!("{title} · {value}"), &attributes)?;
    }
    html.push_str("</div>\n");
    Ok(())
}

fn card(
    html: &mut String,
    title: &str,
    attributes: &Attributes,
    options: RenderOptions,
    checker: bool,
) -> Result<(), Box<dyn Error>> {
    let preview = if checker {
        "preview checker"
    } else {
        "preview"
    };
    writeln!(
        html,
        r#"<article class="card"><div class="{preview}" aria-hidden="true">"#
    )?;
    html.push_str(&render_svg(attributes, &options)?);
    writeln!(
        html,
        r#"</div><span class="caption">{title}</span><details><summary>Attributes and rendering options</summary><pre>{}</pre></details></article>"#,
        metadata(attributes, &options)?
    )?;
    Ok(())
}

fn metadata(attributes: &Attributes, render_options: &RenderOptions) -> serde_json::Result<String> {
    #[derive(serde::Serialize)]
    struct Metadata<'a> {
        attributes: &'a Attributes,
        render_options: &'a RenderOptions,
    }

    serde_json::to_string_pretty(&Metadata {
        attributes,
        render_options,
    })
}

fn figure(html: &mut String, title: &str, attributes: &Attributes) -> Result<(), Box<dyn Error>> {
    card(html, title, attributes, RenderOptions::default(), false)
}

fn expressions(html: &mut String) -> Result<(), Box<dyn Error>> {
    html.push_str(
        r#"<section id="expressions"><h2>Facial expressions</h2><h3>Eyes</h3><div class="cards">"#,
    );
    use EyeShape::*;
    for shape in [Normal, Happy, Sleepy, Angry, Surprised, Closed, Crossed] {
        figure(
            html,
            &format!("{shape:?} eyes"),
            &Attributes {
                eye_shape: shape,
                ..Attributes::default()
            },
        )?;
    }
    html.push_str(r#"</div><h3>Mouths</h3><div class="cards">"#);
    use MouthShape::{Frown, Grin, Neutral, Smile, Smirk, TongueOut};
    for shape in [
        Smile,
        Grin,
        Neutral,
        Frown,
        MouthShape::Surprised,
        Smirk,
        TongueOut,
    ] {
        figure(
            html,
            &format!("{shape:?} mouth"),
            &Attributes {
                mouth_shape: shape,
                ..Attributes::default()
            },
        )?;
    }
    html.push_str(r#"</div><h3>Expression combinations</h3><div class="cards">"#);
    for (eyes, mouth) in [
        (Happy, Grin),
        (Surprised, MouthShape::Surprised),
        (Angry, Frown),
        (Crossed, TongueOut),
        (Closed, Neutral),
    ] {
        figure(
            html,
            &format!("{eyes:?} eyes · {mouth:?} mouth"),
            &Attributes {
                eye_shape: eyes,
                mouth_shape: mouth,
                ..Attributes::default()
            },
        )?;
    }
    html.push_str("</div></section>\n");
    Ok(())
}

fn accessories(html: &mut String) -> Result<(), Box<dyn Error>> {
    use Accessory::*;
    html.push_str(r#"<section id="accessories"><h2>Accessories</h2><h3>Individual accessories</h3><div class="cards">"#);
    for (label, accessory) in [
        ("Glasses", Glasses),
        ("Sunglasses", Sunglasses),
        ("Top hat", TopHat),
        ("Crown", Crown),
        ("Bow tie", BowTie),
        ("Mustache", Mustache),
        ("Halo", Halo),
        ("Horns", Horns),
        ("Clock necklace", ClockNecklace),
    ] {
        figure(
            html,
            label,
            &Attributes {
                accessories: vec![accessory],
                ..Attributes::default()
            },
        )?;
    }
    html.push_str(r#"</div><h3>Combinations and proportions</h3><div class="cards">"#);
    for (title, attributes) in [
        (
            "Top hat, glasses, mustache and bow tie",
            Attributes {
                accessories: vec![TopHat, Glasses, Mustache, BowTie],
                ..Attributes::default()
            },
        ),
        (
            "Wide body · sunglasses and clock",
            Attributes {
                width: 135,
                height: 75,
                eye_spacing: 130,
                accessories: vec![Sunglasses, ClockNecklace],
                ..Attributes::default()
            },
        ),
        (
            "Tall body · halo, glasses and bow tie",
            Attributes {
                width: 70,
                height: 135,
                eye_width: 150,
                eye_height: 125,
                eye_spacing: 75,
                accessories: vec![Halo, Glasses, BowTie],
                ..Attributes::default()
            },
        ),
    ] {
        figure(html, title, &attributes)?;
    }
    html.push_str("</div></section>\n");
    Ok(())
}

fn backgrounds(html: &mut String) -> Result<(), Box<dyn Error>> {
    html.push_str(r#"<section id="backgrounds"><h2>Backgrounds</h2><div class="cards">"#);
    for (title, color) in [
        ("Transparent", None),
        ("White", Some([255, 255, 255])),
        ("Dark plum", Some([38, 29, 47])),
        ("Mint", Some([177, 229, 205])),
        ("Blue", Some([172, 210, 252])),
        ("Rose", Some([243, 181, 190])),
    ] {
        let options = RenderOptions {
            background: color.map(|[r, g, b]| Rgb { r, g, b }),
        };
        card(
            html,
            title,
            &Attributes::default(),
            options,
            color.is_none(),
        )?;
    }
    html.push_str("</div></section>\n");
    Ok(())
}

fn extremes(html: &mut String) -> Result<(), Box<dyn Error>> {
    use Accessory::*;
    html.push_str(r#"<section id="extremes"><h2>Extreme combinations</h2><div class="cards">"#);
    for (title, attributes) in [
        (
            "Widest and shortest · two layers",
            Attributes {
                width: 140,
                height: 60,
                layers: 2,
                ..Attributes::default()
            },
        ),
        (
            "Narrowest and tallest · five layers",
            Attributes {
                width: 60,
                height: 140,
                layers: 5,
                ..Attributes::default()
            },
        ),
        (
            "Largest eyes · closest spacing",
            Attributes {
                eye_width: 150,
                eye_height: 150,
                eye_spacing: 60,
                ..Attributes::default()
            },
        ),
        (
            "Smallest eyes · widest spacing",
            Attributes {
                eye_width: 50,
                eye_height: 50,
                eye_spacing: 140,
                ..Attributes::default()
            },
        ),
        (
            "Largest pupils · smallest eyes",
            Attributes {
                eye_width: 50,
                eye_height: 50,
                pupil_size: 150,
                ..Attributes::default()
            },
        ),
        (
            "Largest mouth · tongue out",
            Attributes {
                mouth_width: 150,
                mouth_height: 150,
                mouth_shape: MouthShape::TongueOut,
                ..Attributes::default()
            },
        ),
        (
            "Tilt −30° · narrow and tall · crown and clock",
            Attributes {
                width: 60,
                height: 140,
                tilt: -30,
                accessories: vec![Crown, ClockNecklace],
                ..Attributes::default()
            },
        ),
        (
            "Tilt +30° · wide and short · horns and glasses",
            Attributes {
                width: 140,
                height: 60,
                tilt: 30,
                eye_width: 150,
                eye_height: 150,
                eye_spacing: 60,
                accessories: vec![Horns, Glasses, Mustache],
                ..Attributes::default()
            },
        ),
        (
            "Tilt +30° · largest body · hat and clock",
            Attributes {
                width: 140,
                height: 140,
                tilt: 30,
                accessories: vec![TopHat, ClockNecklace],
                ..Attributes::default()
            },
        ),
        (
            "Crossed · wide eyes and narrow grin",
            Attributes {
                eye_shape: EyeShape::Crossed,
                pupil_size: 150,
                eye_width: 150,
                eye_spacing: 140,
                mouth_shape: MouthShape::Grin,
                mouth_width: 50,
                ..Attributes::default()
            },
        ),
        (
            "Very dark · closed eyes",
            Attributes {
                lightness: 1,
                eye_shape: EyeShape::Closed,
                ..Attributes::default()
            },
        ),
        (
            "Very light · layer lines",
            Attributes {
                lightness: 98,
                layer_lines: true,
                ..Attributes::default()
            },
        ),
        (
            "Highly saturated",
            Attributes {
                hue: 320,
                saturation: 100,
                lightness: 50,
                ..Attributes::default()
            },
        ),
    ] {
        figure(html, title, &attributes)?;
    }
    html.push_str("</div></section>\n");
    Ok(())
}

fn combined(html: &mut String) -> Result<(), Box<dyn Error>> {
    use Accessory::*;
    html.push_str(r#"<section id="combined"><h2>Combined variations</h2><div class="cards">"#);
    for (title, attributes) in [
        (
            "Blue and bashful",
            Attributes {
                hue: 208,
                lightness: 55,
                mouth_shape: MouthShape::Smirk,
                eye_shape: EyeShape::Happy,
                tilt: -11,
                ..Attributes::default()
            },
        ),
        (
            "Mint monarch",
            Attributes {
                hue: 158,
                lightness: 49,
                layers: 4,
                eye_shape: EyeShape::Sleepy,
                mouth_shape: MouthShape::Grin,
                accessories: vec![Crown, BowTie],
                ..Attributes::default()
            },
        ),
        (
            "Grumpy in pink",
            Attributes {
                width: 115,
                height: 88,
                hue: 338,
                lightness: 61,
                layer_lines: true,
                eye_shape: EyeShape::Angry,
                mouth_shape: MouthShape::Frown,
                accessories: vec![Horns],
                ..Attributes::default()
            },
        ),
        (
            "Two layers, two kinds of time",
            Attributes {
                width: 87,
                height: 115,
                layers: 2,
                hue: 268,
                saturation: 36,
                eye_shape: EyeShape::Surprised,
                mouth_shape: MouthShape::Surprised,
                accessories: vec![Halo, ClockNecklace],
                ..Attributes::default()
            },
        ),
        (
            "Pistachio prankster",
            Attributes {
                hue: 81,
                saturation: 63,
                eye_shape: EyeShape::Crossed,
                eye_height: 115,
                pupil_size: 130,
                mouth_shape: MouthShape::TongueOut,
                tilt: 13,
                accessories: vec![Glasses],
                ..Attributes::default()
            },
        ),
    ] {
        figure(html, title, &attributes)?;
    }
    html.push_str("</div></section>\n");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use serde_json::{Value, json};

    #[rstest]
    #[case(None, Value::Null)]
    #[case(Some(Rgb { r: 38, g: 29, b: 47 }), json!({"r": 38, "g": 29, "b": 47}))]
    fn card_displays_its_render_inputs(#[case] background: Option<Rgb>, #[case] expected: Value) {
        let attributes = Attributes {
            layers: 5,
            ..Attributes::default()
        };
        let options = RenderOptions { background };
        let mut html = String::new();
        card(&mut html, "Preview", &attributes, options, false).unwrap();
        assert!(html.contains(&render_svg(&attributes, &options).unwrap()));
        let (_, details) = html
            .split_once("<summary>Attributes and rendering options</summary><pre>")
            .unwrap();
        let (data, _) = details.split_once("</pre>").unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(data).unwrap(),
            json!({"attributes": attributes, "render_options": {"background": expected}})
        );
    }
}
