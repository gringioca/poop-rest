# poopgen

`poopgen` builds procedural poop emoji images as standalone SVGs. Use `Poop`
to customize the appearance and optional canvas background, then call
`to_svg()` to render the image as a string.

`poopgen` is in early development. Its public API may have breaking changes
before `1.0.0`.

## Render an image

```rust
use poopgen::{Accessory, MouthShape, Poop, Rgb};

fn main() {
    let poop = Poop::new()
        .with_hue(282)
        .with_tilt(-10)
        .with_mouth_shape(MouthShape::Grin)
        .with_accessories(vec![Accessory::Glasses, Accessory::ClockNecklace])
        .with_background(Rgb { r: 242, g: 226, b: 200 });

    let svg = poop.to_svg();
    assert!(svg.starts_with("<svg "));
}
```

`Poop::new()` starts with the defaults below and a transparent background.
The chainable `with_*` methods clamp numeric values to the supported ranges.
Use `without_background()` to restore a transparent canvas.

With a fixed version of the library, identical attributes and options produce
byte-identical SVGs. All output uses the same 400 × 400 canvas. The SVG is
self-contained and can be embedded inline alongside other rendered poops.
Callers select the attributes and handle any file output.

## Attributes

| Field | Default | Range or meaning |
| --- | --- | --- |
| `width` | 100 | 60–140% of the reference body width |
| `height` | 100 | 60–140% of the reference body height |
| `layers` | 3 | 2–5 rounded layers, including the curl |
| `layer_lines` | false | Draw an extra curved line at each seam |
| `tilt` | 0 | −30 to 30 degrees clockwise |
| `hue` | 25 | 0–359 degrees in HSL |
| `saturation` | 60 | 0–100% in HSL |
| `lightness` | 40 | 0–100% in HSL |
| `eye_shape` | `Normal` | `Normal`, `Happy`, `Sleepy`, `Angry`, `Surprised`, `Closed`, `Crossed` |
| `eye_width` | 100 | 50–150% of the expression’s reference width |
| `eye_height` | 100 | 50–150% of the expression’s reference height |
| `eye_spacing` | 100 | 60–140% of the reference distance between eye centers |
| `pupil_size` | 100 | 50–150% of the expression’s reference pupil size |
| `mouth_shape` | `Smile` | `Smile`, `Grin`, `Neutral`, `Frown`, `Surprised`, `Smirk`, `TongueOut` |
| `mouth_width` | 100 | 50–150% of the expression’s reference width |
| `mouth_height` | 100 | 50–150% of the expression’s reference height |
| `accessories` | Empty | Ordered list of wearable decorations |

Body proportions scale the entire character. Eyes and mouth scale further from
their expression’s reference dimensions. Happy and closed eyes have no pupils.
For the line mouths, height scales the curve and stroke together. Glass frames
follow the eyes and narrow when the eyes are close together. Sunglasses cover
the eyes. The clock face stays circular while its chain follows the body.

`Attributes`, its enums, `RenderOptions`, and `Rgb` support Serde. Enum values use
snake_case, such as `tongue_out` and `clock_necklace`. Omitted attributes use the
values above. A missing or null `background` produces a transparent canvas.
When supplied, the `r`, `g`, and `b` channels are integers from 0 to 255. The fill
covers the entire canvas and stays outside the character’s transforms.

Serde checks field names, types, and enum spellings. The numeric ranges in the
table are enforced by the `Poop` builder methods.

### Accessories

The first listed accessory wins within each of these groups.

- Eyewear — `Glasses` or `Sunglasses`
- Headwear — `TopHat`, `Crown`, `Halo`, or `Horns`
- Neckwear — `BowTie` or `ClockNecklace`

`Mustache` works with every group. Repeated entries render once. The fixed paint
order is horns behind the body, then the body and face, then other headwear,
eyewear, mustache, and neckwear. All accessories tilt with the character. The
clock necklace uses a gold chain, an oversized analog face, and fixed hand
positions.

## Tests and visual gallery

Run from the workspace with Cargo.

```sh
cargo test -p poopgen --all-features
cargo run -p poopgen --example gallery
```

The gallery prints the path to `target/poopgen/gallery.html` by default. Open it
in a browser to compare the default emoji and its variations. The gallery embeds
the SVGs and styling and works directly from disk. Expand **Attributes and
rendering options** below an image to see its complete values.

Serde is the library’s only production dependency. Tests use `serde_json` for
model round trips and gallery data, `rstest` for named cases, `proptest` for
reproducible combined inputs, `roxmltree` and `usvg` for XML and SVG geometry
checks, and `insta` for reviewed SVG snapshots.
