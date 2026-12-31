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

The public `poopgen::limits` module defines the supported numeric ranges.

| Attribute | Default | Range or meaning |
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
| `background` | `None` (transparent) | Optional RGB color for the canvas |

Body proportions scale the entire character. Eyes and mouth scale further from
their expression’s reference dimensions. Happy and closed eyes have no pupils.
For the line mouths, height scales the curve and stroke together. Glass frames
follow the eyes and narrow when the eyes are close together. Sunglasses cover
the eyes. The clock face stays circular while its chain follows the body.

Use `with_background()` to fill the canvas with an `Rgb` color. Each channel
ranges from 0 to 255. The fill covers the entire canvas and stays outside the
character’s transforms.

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

## Serialization

Enable the optional `serde` feature by adding `features = ["serde"]` to your
`poopgen` dependency in `Cargo.toml`. The example also uses `serde_json`.

```rust
# #[cfg(feature = "serde")]
use poopgen::{Poop, Rgb};

# #[cfg(feature = "serde")]
fn main() -> serde_json::Result<()> {
    let poop = Poop::new().with_background(Rgb { r: 255, g: 128, b: 0 });
    let json = serde_json::to_string(&poop)?;
    let restored: Poop = serde_json::from_str(&json)?;
    assert_eq!(restored, poop);
    Ok(())
}
# #[cfg(not(feature = "serde"))]
# fn main() {}
```

In JSON, `Poop` serializes as a single flat object containing all fields in the
attributes table, including fields with default values. Deserialization
requires every field and rejects unknown fields. It also accepts a complete
JSON array with values in the order shown in the table.

Eye shapes, mouth shapes, and accessories serialize as snake_case strings such
as `"tongue_out"`. RGB colors serialize as six uppercase hexadecimal characters
without a prefix, as in `"FF8000"`. Deserialization also accepts lowercase
hexadecimal and an optional `#` prefix. Use an explicit `null` for a transparent
background.

Deserialization rejects numeric values outside the ranges in `poopgen::limits`.
The builder clamps those values to the supported ranges. If all fields can be
read as their expected types, range violations are reported together.
Structural and type errors may fail fast. Deserialization removes duplicate
accessories in first-occurrence order and retains conflicting accessories.

## Tests and visual gallery

Run from the workspace with Cargo.

```sh
cargo test -p poopgen --all-targets
cargo test -p poopgen --features serde
cargo run -p poopgen --example gallery
```

The gallery prints the path to `target/poopgen/gallery.html` by default. Open it
in a browser to compare the default emoji and its variations. The gallery embeds
the SVGs and styling and works directly from disk. Expand **Attributes and
rendering options** below an image to see its complete values.

The library has no production dependencies when the `serde` feature is disabled.
The gallery uses `serde_json` for its metadata. Tests use `rstest` for named
cases, `proptest` for reproducible combined inputs, `roxmltree` and `usvg` for
XML and SVG geometry checks, and `insta` for reviewed SVG snapshots.
