#[path = "support/files.rs"]
mod files;

use std::{error::Error, fmt::Write as _};

use poopgen::{Accessory, EyeShape, MouthShape, Poop, Rgb, defaults};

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
    let default = Poop::new();
    html.push_str(r#"<section id="default"><h2>Default appearance</h2><div class="hero">"#);
    card(&mut html, "Default poop", &default, false)?;
    writeln!(html, "<pre>{}</pre></div></section>", metadata(&default)?)?;

    html.push_str(r#"<section id="attributes"><h2>Individual attribute variations</h2>"#);
    variants(
        &mut html,
        "Body width (%)",
        &[60, 80, 100, 120, 140],
        Poop::with_width,
    )?;
    variants(
        &mut html,
        "Body height (%)",
        &[60, 80, 100, 120, 140],
        Poop::with_height,
    )?;
    variants(&mut html, "Layers", &[2, 3, 4, 5], Poop::with_layers)?;
    variants(
        &mut html,
        "Layer lines",
        &[false, true],
        Poop::with_layer_lines,
    )?;
    variants(
        &mut html,
        "Tilt (°)",
        &[-30, -15, 0, 15, 30],
        Poop::with_tilt,
    )?;
    variants(
        &mut html,
        "Hue (°)",
        &[0, 25, 55, 120, 205, 280, 359],
        Poop::with_hue,
    )?;
    variants(
        &mut html,
        "Saturation (%)",
        &[0, 30, 60, 80, 100],
        Poop::with_saturation,
    )?;
    variants(
        &mut html,
        "Lightness (%)",
        &[0, 20, 40, 70, 100],
        Poop::with_lightness,
    )?;
    let size = &[50, 75, 100, 125, 150];
    variants(&mut html, "Eye width (%)", size, Poop::with_eye_width)?;
    variants(&mut html, "Eye height (%)", size, Poop::with_eye_height)?;
    variants(
        &mut html,
        "Eye spacing (%)",
        &[60, 80, 100, 120, 140],
        Poop::with_eye_spacing,
    )?;
    variants(&mut html, "Pupil size (%)", size, Poop::with_pupil_size)?;
    variants(&mut html, "Mouth width (%)", size, Poop::with_mouth_width)?;
    variants(&mut html, "Mouth height (%)", size, Poop::with_mouth_height)?;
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
    apply: impl Fn(Poop, T) -> Poop,
) -> Result<(), Box<dyn Error>> {
    writeln!(html, r#"<h3>{title}</h3><div class="cards">"#)?;
    for &value in values {
        let poop = apply(Poop::new(), value);
        figure(html, &format!("{title} · {value}"), &poop)?;
    }
    html.push_str("</div>\n");
    Ok(())
}

fn card(html: &mut String, title: &str, poop: &Poop, checker: bool) -> Result<(), Box<dyn Error>> {
    let preview = if checker {
        "preview checker"
    } else {
        "preview"
    };
    writeln!(
        html,
        r#"<article class="card"><div class="{preview}" aria-hidden="true">"#
    )?;
    html.push_str(&poop.to_svg());
    writeln!(
        html,
        r#"</div><span class="caption">{title}</span><details><summary>Attributes and rendering options</summary><pre>{}</pre></details></article>"#,
        metadata(poop)?
    )?;
    Ok(())
}

fn metadata(poop: &Poop) -> serde_json::Result<String> {
    let eye_shape = match poop.eye_shape() {
        EyeShape::Normal => "normal",
        EyeShape::Happy => "happy",
        EyeShape::Sleepy => "sleepy",
        EyeShape::Angry => "angry",
        EyeShape::Surprised => "surprised",
        EyeShape::Closed => "closed",
        EyeShape::Crossed => "crossed",
    };
    let mouth_shape = match poop.mouth_shape() {
        MouthShape::Smile => "smile",
        MouthShape::Grin => "grin",
        MouthShape::Neutral => "neutral",
        MouthShape::Frown => "frown",
        MouthShape::Surprised => "surprised",
        MouthShape::Smirk => "smirk",
        MouthShape::TongueOut => "tongue_out",
    };
    let accessories: Vec<_> = poop
        .accessories()
        .iter()
        .map(|accessory| match accessory {
            Accessory::Glasses => "glasses",
            Accessory::Sunglasses => "sunglasses",
            Accessory::TopHat => "top_hat",
            Accessory::Crown => "crown",
            Accessory::BowTie => "bow_tie",
            Accessory::Mustache => "mustache",
            Accessory::Halo => "halo",
            Accessory::Horns => "horns",
            Accessory::ClockNecklace => "clock_necklace",
        })
        .collect();
    let background = poop
        .background()
        .map(|Rgb { r, g, b }| serde_json::json!({ "r": r, "g": g, "b": b }));

    serde_json::to_string_pretty(&serde_json::json!({
        "attributes": {
            "width": poop.width(),
            "height": poop.height(),
            "layers": poop.layers(),
            "layer_lines": poop.layer_lines(),
            "tilt": poop.tilt(),
            "hue": poop.hue(),
            "saturation": poop.saturation(),
            "lightness": poop.lightness(),
            "eye_shape": eye_shape,
            "eye_width": poop.eye_width(),
            "eye_height": poop.eye_height(),
            "eye_spacing": poop.eye_spacing(),
            "pupil_size": poop.pupil_size(),
            "mouth_shape": mouth_shape,
            "mouth_width": poop.mouth_width(),
            "mouth_height": poop.mouth_height(),
            "accessories": accessories,
        },
        "render_options": {"background": background}
    }))
}

fn figure(html: &mut String, title: &str, poop: &Poop) -> Result<(), Box<dyn Error>> {
    card(html, title, poop, false)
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
            &Poop::new().with_eye_shape(shape),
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
            &Poop::new().with_mouth_shape(shape),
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
            &Poop::new().with_eye_shape(eyes).with_mouth_shape(mouth),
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
        figure(html, label, &Poop::new().with_accessory(accessory))?;
    }
    html.push_str(r#"</div><h3>Combinations and proportions</h3><div class="cards">"#);
    for (title, poop) in [
        (
            "Top hat, glasses, mustache and bow tie",
            Poop::new().with_accessories(vec![TopHat, Glasses, Mustache, BowTie]),
        ),
        (
            "Wide body · sunglasses and clock",
            Poop::new()
                .with_width(135)
                .with_height(75)
                .with_eye_spacing(130)
                .with_accessories(vec![Sunglasses, ClockNecklace]),
        ),
        (
            "Tall body · halo, glasses and bow tie",
            Poop::new()
                .with_width(70)
                .with_height(135)
                .with_eye_width(150)
                .with_eye_height(125)
                .with_eye_spacing(75)
                .with_accessories(vec![Halo, Glasses, BowTie]),
        ),
    ] {
        figure(html, title, &poop)?;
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
        let poop = match color {
            Some([r, g, b]) => Poop::new().with_background(Rgb { r, g, b }),
            None => Poop::new(),
        };
        card(html, title, &poop, color.is_none())?;
    }
    html.push_str("</div></section>\n");
    Ok(())
}

fn extremes(html: &mut String) -> Result<(), Box<dyn Error>> {
    use Accessory::*;
    html.push_str(r#"<section id="extremes"><h2>Extreme combinations</h2><div class="cards">"#);
    for (title, poop) in [
        (
            "Widest and shortest · two layers",
            Poop::new().with_width(140).with_height(60).with_layers(2),
        ),
        (
            "Narrowest and tallest · five layers",
            Poop::new().with_width(60).with_height(140).with_layers(5),
        ),
        (
            "Largest eyes · closest spacing",
            Poop::new()
                .with_eye_width(150)
                .with_eye_height(150)
                .with_eye_spacing(60),
        ),
        (
            "Smallest eyes · widest spacing",
            Poop::new()
                .with_eye_width(50)
                .with_eye_height(50)
                .with_eye_spacing(140),
        ),
        (
            "Largest pupils · smallest eyes",
            Poop::new()
                .with_eye_width(50)
                .with_eye_height(50)
                .with_pupil_size(150),
        ),
        (
            "Largest mouth · tongue out",
            Poop::new()
                .with_mouth_width(150)
                .with_mouth_height(150)
                .with_mouth_shape(MouthShape::TongueOut),
        ),
        (
            "Tilt −30° · narrow and tall · crown and clock",
            Poop::new()
                .with_width(60)
                .with_height(140)
                .with_tilt(-30)
                .with_accessories(vec![Crown, ClockNecklace]),
        ),
        (
            "Tilt +30° · wide and short · horns and glasses",
            Poop::new()
                .with_width(140)
                .with_height(60)
                .with_tilt(30)
                .with_eye_width(150)
                .with_eye_height(150)
                .with_eye_spacing(60)
                .with_accessories(vec![Horns, Glasses, Mustache]),
        ),
        (
            "Tilt +30° · largest body · hat and clock",
            Poop::new()
                .with_width(140)
                .with_height(140)
                .with_tilt(30)
                .with_accessories(vec![TopHat, ClockNecklace]),
        ),
        (
            "Crossed · wide eyes and narrow grin",
            Poop::new()
                .with_eye_shape(EyeShape::Crossed)
                .with_pupil_size(150)
                .with_eye_width(150)
                .with_eye_spacing(140)
                .with_mouth_shape(MouthShape::Grin)
                .with_mouth_width(50),
        ),
        (
            "Very dark · closed eyes",
            Poop::new()
                .with_lightness(1)
                .with_eye_shape(EyeShape::Closed),
        ),
        (
            "Very light · layer lines",
            Poop::new().with_lightness(98).with_layer_lines(true),
        ),
        (
            "Highly saturated",
            Poop::new()
                .with_hue(320)
                .with_saturation(100)
                .with_lightness(50),
        ),
    ] {
        figure(html, title, &poop)?;
    }
    html.push_str("</div></section>\n");
    Ok(())
}

fn combined(html: &mut String) -> Result<(), Box<dyn Error>> {
    use Accessory::*;
    html.push_str(r#"<section id="combined"><h2>Combined variations</h2><div class="cards">"#);
    for (title, poop) in [
        (
            "Blue and bashful",
            Poop::new()
                .with_hue(208)
                .with_lightness(55)
                .with_mouth_shape(MouthShape::Smirk)
                .with_eye_shape(EyeShape::Happy)
                .with_tilt(-11),
        ),
        (
            "Mint monarch",
            Poop::new()
                .with_hue(158)
                .with_lightness(49)
                .with_layers(4)
                .with_eye_shape(EyeShape::Sleepy)
                .with_mouth_shape(MouthShape::Grin)
                .with_accessories(vec![Crown, BowTie]),
        ),
        (
            "Grumpy in pink",
            Poop::new()
                .with_width(115)
                .with_height(88)
                .with_hue(338)
                .with_lightness(61)
                .with_layer_lines(true)
                .with_eye_shape(EyeShape::Angry)
                .with_mouth_shape(MouthShape::Frown)
                .with_accessory(Horns),
        ),
        (
            "Two layers, two kinds of time",
            Poop::new()
                .with_width(87)
                .with_height(115)
                .with_layers(2)
                .with_hue(268)
                .with_saturation(36)
                .with_eye_shape(EyeShape::Surprised)
                .with_mouth_shape(MouthShape::Surprised)
                .with_accessories(vec![Halo, ClockNecklace]),
        ),
        (
            "Pistachio prankster",
            Poop::new()
                .with_hue(81)
                .with_saturation(63)
                .with_eye_shape(EyeShape::Crossed)
                .with_eye_height(115)
                .with_pupil_size(130)
                .with_mouth_shape(MouthShape::TongueOut)
                .with_tilt(13)
                .with_accessory(Glasses),
        ),
    ] {
        figure(html, title, &poop)?;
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
        let poop = Poop::new().with_layers(5);
        let poop = match background {
            Some(color) => poop.with_background(color),
            None => poop,
        };
        let mut html = String::new();
        card(&mut html, "Preview", &poop, false).unwrap();
        assert!(html.contains(&poop.to_svg()));
        let (_, details) = html
            .split_once("<summary>Attributes and rendering options</summary><pre>")
            .unwrap();
        let (data, _) = details.split_once("</pre>").unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(data).unwrap(),
            json!({
                "attributes": {
                    "width": defaults::WIDTH, "height": defaults::HEIGHT,
                    "layers": 5, "layer_lines": defaults::LAYER_LINES, "tilt": defaults::TILT,
                    "hue": defaults::HUE, "saturation": defaults::SATURATION,
                    "lightness": defaults::LIGHTNESS, "eye_shape": "normal",
                    "eye_width": defaults::EYE_WIDTH, "eye_height": defaults::EYE_HEIGHT,
                    "eye_spacing": defaults::EYE_SPACING, "pupil_size": defaults::PUPIL_SIZE,
                    "mouth_shape": "smile", "mouth_width": defaults::MOUTH_WIDTH,
                    "mouth_height": defaults::MOUTH_HEIGHT,
                    "accessories": []
                },
                "render_options": {"background": expected}
            })
        );
    }

    #[test]
    fn metadata_uses_snake_case_enum_names_in_accessory_order() {
        let poop = Poop::new()
            .with_eye_shape(EyeShape::Sleepy)
            .with_mouth_shape(MouthShape::TongueOut)
            .with_accessories(vec![
                Accessory::TopHat,
                Accessory::ClockNecklace,
                Accessory::Glasses,
            ]);

        let data = metadata(&poop).unwrap();
        let data: Value = serde_json::from_str(&data).unwrap();
        let attributes = &data["attributes"];
        assert_eq!(attributes["eye_shape"], "sleepy");
        assert_eq!(attributes["mouth_shape"], "tongue_out");
        assert_eq!(
            attributes["accessories"],
            json!(["top_hat", "clock_necklace", "glasses"])
        );
    }
}
