use crate::{
    Accessory, Attributes, EyeShape, MouthShape, Rgb, limits, render::RenderOptions, render_svg,
};

/// A configurable poop emoji with appearance attributes and presentation options.
///
/// Use [`Poop::new`] or [`Poop::default`] to create a poop with its default
/// appearance. Customize it with the chainable builder methods, or inspect
/// its current configuration with the getters.
///
/// Builder methods consume and return the poop, preserving other settings.
/// Numeric attributes are clamped to their supported ranges; see [`limits`].
///
/// # Examples
///
/// ```
/// use poopgen::{EyeShape, Poop, Rgb};
///
/// let poop = Poop::new()
///     .with_width(120)
///     .with_eye_shape(EyeShape::Happy)
///     .with_background(Rgb { r: 255, g: 255, b: 255 });
///
/// assert_eq!(poop.width(), 120);
/// assert_eq!(poop.eye_shape(), EyeShape::Happy);
/// ```
#[must_use]
#[derive(Debug, Default)]
pub struct Poop {
    attributes: Attributes,
    render_options: RenderOptions,
}

// Constructors
impl Poop {
    /// Creates a poop with the default attributes and a transparent background.
    pub fn new() -> Self {
        Self::default()
    }
}

// Attribute builders
impl Poop {
    /// Sets the body width as a percentage of the nominal body width.
    ///
    /// The value is clamped to the inclusive range defined by
    /// [`limits::MIN_WIDTH`] and [`limits::MAX_WIDTH`].
    pub fn with_width(mut self, width: u8) -> Self {
        self.attributes.width = width.clamp(limits::MIN_WIDTH, limits::MAX_WIDTH);
        self
    }

    /// Sets the body height as a percentage of the nominal body height.
    ///
    /// The value is clamped to the inclusive range defined by
    /// [`limits::MIN_HEIGHT`] and [`limits::MAX_HEIGHT`].
    pub fn with_height(mut self, height: u8) -> Self {
        self.attributes.height = height.clamp(limits::MIN_HEIGHT, limits::MAX_HEIGHT);
        self
    }

    /// Sets the number of body layers.
    ///
    /// The value is clamped to the inclusive range defined by
    /// [`limits::MIN_LAYERS`] and [`limits::MAX_LAYERS`].
    pub fn with_layers(mut self, layers: u8) -> Self {
        self.attributes.layers = layers.clamp(limits::MIN_LAYERS, limits::MAX_LAYERS);
        self
    }

    /// Sets whether curved lines are drawn at the seams between body layers.
    pub fn with_layer_lines(mut self, layer_lines: bool) -> Self {
        self.attributes.layer_lines = layer_lines;
        self
    }

    /// Sets the clockwise tilt in degrees (negative values tilt counterclockwise).
    ///
    /// The value is clamped to the inclusive range defined by
    /// [`limits::MIN_TILT`] and [`limits::MAX_TILT`].
    pub fn with_tilt(mut self, tilt: i8) -> Self {
        self.attributes.tilt = tilt.clamp(limits::MIN_TILT, limits::MAX_TILT);
        self
    }

    /// Sets the HSL hue in degrees.
    ///
    /// The value is clamped to the inclusive range defined by
    /// [`limits::MIN_HUE`] and [`limits::MAX_HUE`].
    pub fn with_hue(mut self, hue: u16) -> Self {
        self.attributes.hue = hue.clamp(limits::MIN_HUE, limits::MAX_HUE);
        self
    }

    /// Sets the HSL saturation as a percentage.
    ///
    /// The value is clamped to the inclusive range defined by
    /// [`limits::MIN_SATURATION`] and [`limits::MAX_SATURATION`].
    pub fn with_saturation(mut self, saturation: u8) -> Self {
        self.attributes.saturation =
            saturation.clamp(limits::MIN_SATURATION, limits::MAX_SATURATION);
        self
    }

    /// Sets the HSL lightness as a percentage.
    ///
    /// The value is clamped to the inclusive range defined by
    /// [`limits::MIN_LIGHTNESS`] and [`limits::MAX_LIGHTNESS`].
    pub fn with_lightness(mut self, lightness: u8) -> Self {
        self.attributes.lightness = lightness.clamp(limits::MIN_LIGHTNESS, limits::MAX_LIGHTNESS);
        self
    }

    /// Sets the eye expression.
    pub fn with_eye_shape(mut self, eye_shape: EyeShape) -> Self {
        self.attributes.eye_shape = eye_shape;
        self
    }

    /// Sets the eye width as a percentage of the nominal eye width.
    ///
    /// The value is clamped to the inclusive range defined by
    /// [`limits::MIN_EYE_WIDTH`] and [`limits::MAX_EYE_WIDTH`].
    pub fn with_eye_width(mut self, eye_width: u8) -> Self {
        self.attributes.eye_width = eye_width.clamp(limits::MIN_EYE_WIDTH, limits::MAX_EYE_WIDTH);
        self
    }

    /// Sets the eye height as a percentage of the nominal eye height.
    ///
    /// The value is clamped to the inclusive range defined by
    /// [`limits::MIN_EYE_HEIGHT`] and [`limits::MAX_EYE_HEIGHT`].
    pub fn with_eye_height(mut self, eye_height: u8) -> Self {
        self.attributes.eye_height =
            eye_height.clamp(limits::MIN_EYE_HEIGHT, limits::MAX_EYE_HEIGHT);
        self
    }

    /// Sets the eye spacing as a percentage of the nominal eye spacing.
    ///
    /// The value is clamped to the inclusive range defined by
    /// [`limits::MIN_EYE_SPACING`] and [`limits::MAX_EYE_SPACING`].
    pub fn with_eye_spacing(mut self, eye_spacing: u8) -> Self {
        self.attributes.eye_spacing =
            eye_spacing.clamp(limits::MIN_EYE_SPACING, limits::MAX_EYE_SPACING);
        self
    }

    /// Sets the pupil size as a percentage of the nominal pupil size.
    ///
    /// The value is clamped to the inclusive range defined by
    /// [`limits::MIN_PUPIL_SIZE`] and [`limits::MAX_PUPIL_SIZE`].
    ///
    /// This setting only affects eye expressions with visible pupils.
    pub fn with_pupil_size(mut self, pupil_size: u8) -> Self {
        self.attributes.pupil_size =
            pupil_size.clamp(limits::MIN_PUPIL_SIZE, limits::MAX_PUPIL_SIZE);
        self
    }

    /// Sets the mouth expression.
    pub fn with_mouth_shape(mut self, mouth_shape: MouthShape) -> Self {
        self.attributes.mouth_shape = mouth_shape;
        self
    }

    /// Sets the mouth width as a percentage of the nominal mouth width.
    ///
    /// The value is clamped to the inclusive range defined by
    /// [`limits::MIN_MOUTH_WIDTH`] and [`limits::MAX_MOUTH_WIDTH`].
    pub fn with_mouth_width(mut self, mouth_width: u8) -> Self {
        self.attributes.mouth_width =
            mouth_width.clamp(limits::MIN_MOUTH_WIDTH, limits::MAX_MOUTH_WIDTH);
        self
    }

    /// Sets the mouth height as a percentage of the nominal mouth height.
    ///
    /// The value is clamped to the inclusive range defined by
    /// [`limits::MIN_MOUTH_HEIGHT`] and [`limits::MAX_MOUTH_HEIGHT`].
    pub fn with_mouth_height(mut self, mouth_height: u8) -> Self {
        self.attributes.mouth_height =
            mouth_height.clamp(limits::MIN_MOUTH_HEIGHT, limits::MAX_MOUTH_HEIGHT);
        self
    }

    /// Replaces all accessories with the supplied collection.
    ///
    /// Duplicate accessories are removed, preserving the order of their first
    /// occurrence. Conflicting accessories are retained; the first accessory
    /// in each conflicting group takes precedence when rendered.
    ///
    /// Pass an empty vector to remove all accessories.
    pub fn with_accessories(mut self, accessories: Vec<Accessory>) -> Self {
        let mut unique_accessories: Vec<Accessory> = Vec::new();
        for accessory in accessories {
            if !unique_accessories.contains(&accessory) {
                unique_accessories.push(accessory);
            }
        }
        self.attributes.accessories = unique_accessories;
        self
    }

    /// Adds an accessory if it is not already present.
    ///
    /// Existing accessories retain their order. A conflicting accessory is
    /// accepted, but the first accessory in each conflicting group takes
    /// precedence when rendered.
    pub fn with_accessory(mut self, accessory: Accessory) -> Self {
        if !self.attributes.accessories.contains(&accessory) {
            self.attributes.accessories.push(accessory);
        }
        self
    }
}

// Render option builders
impl Poop {
    /// Sets the canvas background to the supplied RGB color.
    ///
    /// Replaces any previously configured background color.
    pub fn with_background(mut self, rgb: Rgb) -> Self {
        self.render_options.background = Some(rgb);
        self
    }

    /// Removes the canvas background, leaving it transparent.
    pub fn without_background(mut self) -> Self {
        self.render_options.background = None;
        self
    }
}

// Attribute getters
impl Poop {
    /// Returns the body width as a percentage of the nominal body width.
    pub fn width(&self) -> u8 {
        self.attributes.width
    }

    /// Returns the body height as a percentage of the nominal body height.
    pub fn height(&self) -> u8 {
        self.attributes.height
    }

    /// Returns the number of body layers.
    pub fn layers(&self) -> u8 {
        self.attributes.layers
    }

    /// Returns whether curved lines are drawn at the seams between body layers.
    pub fn layer_lines(&self) -> bool {
        self.attributes.layer_lines
    }

    /// Returns the clockwise tilt in degrees (negative values tilt counterclockwise).
    pub fn tilt(&self) -> i8 {
        self.attributes.tilt
    }

    /// Returns the HSL hue in degrees.
    pub fn hue(&self) -> u16 {
        self.attributes.hue
    }

    /// Returns the HSL saturation as a percentage.
    pub fn saturation(&self) -> u8 {
        self.attributes.saturation
    }

    /// Returns the HSL lightness as a percentage.
    pub fn lightness(&self) -> u8 {
        self.attributes.lightness
    }

    /// Returns the eye expression.
    pub fn eye_shape(&self) -> EyeShape {
        self.attributes.eye_shape
    }

    /// Returns the eye width as a percentage of the nominal eye width.
    pub fn eye_width(&self) -> u8 {
        self.attributes.eye_width
    }

    /// Returns the eye height as a percentage of the nominal eye height.
    pub fn eye_height(&self) -> u8 {
        self.attributes.eye_height
    }

    /// Returns the eye spacing as a percentage of the nominal eye spacing.
    pub fn eye_spacing(&self) -> u8 {
        self.attributes.eye_spacing
    }

    /// Returns the pupil size as a percentage of the nominal pupil size.
    ///
    /// This setting only affects eye expressions with visible pupils.
    pub fn pupil_size(&self) -> u8 {
        self.attributes.pupil_size
    }

    /// Returns the mouth expression.
    pub fn mouth_shape(&self) -> MouthShape {
        self.attributes.mouth_shape
    }

    /// Returns the mouth width as a percentage of the nominal mouth width.
    pub fn mouth_width(&self) -> u8 {
        self.attributes.mouth_width
    }

    /// Returns the mouth height as a percentage of the nominal mouth height.
    pub fn mouth_height(&self) -> u8 {
        self.attributes.mouth_height
    }

    /// Returns the accessories in their configured order.
    pub fn accessories(&self) -> &[Accessory] {
        &self.attributes.accessories
    }
}

// Render option getters
impl Poop {
    /// Returns the background color, or `None` if the canvas is transparent.
    pub fn background(&self) -> Option<Rgb> {
        self.render_options.background
    }
}

// Render images
impl Poop {
    /// Renders the poop as a standalone SVG document.
    ///
    /// Rendering is deterministic and does not modify the poop.
    ///
    /// # Panics
    ///
    /// Panics if an internal attribute violates its supported range.
    /// This cannot occur when using the public builder API correctly.
    pub fn to_svg(&self) -> String {
        render_svg(&self.attributes, &self.render_options)
            .expect("Poop attributes must be within their supported ranges")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn width_returns_attribute() {
        let mut poop = Poop::new();
        let expected = limits::MIN_WIDTH;

        poop.attributes.width = expected;

        assert_eq!(expected, poop.width());
    }

    #[test]
    fn height_returns_attribute() {
        let mut poop = Poop::new();
        let expected = limits::MIN_HEIGHT;

        poop.attributes.height = expected;

        assert_eq!(expected, poop.height());
    }

    #[test]
    fn layers_returns_attribute() {
        let mut poop = Poop::new();
        let expected = limits::MIN_LAYERS;

        poop.attributes.layers = expected;

        assert_eq!(expected, poop.layers());
    }

    #[test]
    fn layer_lines_returns_attribute() {
        let mut poop = Poop::new();
        let expected = true;

        poop.attributes.layer_lines = expected;

        assert_eq!(expected, poop.layer_lines());
    }

    #[test]
    fn tilt_returns_attribute() {
        let mut poop = Poop::new();
        let expected = limits::MIN_TILT;

        poop.attributes.tilt = expected;

        assert_eq!(expected, poop.tilt());
    }

    #[test]
    fn hue_returns_attribute() {
        let mut poop = Poop::new();
        let expected = limits::MIN_HUE;

        poop.attributes.hue = expected;

        assert_eq!(expected, poop.hue());
    }

    #[test]
    fn saturation_returns_attribute() {
        let mut poop = Poop::new();
        let expected = limits::MIN_SATURATION;

        poop.attributes.saturation = expected;

        assert_eq!(expected, poop.saturation());
    }

    #[test]
    fn lightness_returns_attribute() {
        let mut poop = Poop::new();
        let expected = limits::MIN_LIGHTNESS;

        poop.attributes.lightness = expected;

        assert_eq!(expected, poop.lightness());
    }

    #[test]
    fn eye_shape_returns_attribute() {
        let mut poop = Poop::new();
        let expected = EyeShape::Happy;

        poop.attributes.eye_shape = expected;

        assert_eq!(expected, poop.eye_shape());
    }

    #[test]
    fn eye_width_returns_attribute() {
        let mut poop = Poop::new();
        let expected = limits::MIN_EYE_WIDTH;

        poop.attributes.eye_width = expected;

        assert_eq!(expected, poop.eye_width());
    }

    #[test]
    fn eye_height_returns_attribute() {
        let mut poop = Poop::new();
        let expected = limits::MIN_EYE_HEIGHT;

        poop.attributes.eye_height = expected;

        assert_eq!(expected, poop.eye_height());
    }

    #[test]
    fn eye_spacing_returns_attribute() {
        let mut poop = Poop::new();
        let expected = limits::MIN_EYE_SPACING;

        poop.attributes.eye_spacing = expected;

        assert_eq!(expected, poop.eye_spacing());
    }

    #[test]
    fn pupil_size_returns_attribute() {
        let mut poop = Poop::new();
        let expected = limits::MIN_PUPIL_SIZE;

        poop.attributes.pupil_size = expected;

        assert_eq!(expected, poop.pupil_size());
    }

    #[test]
    fn mouth_shape_returns_attribute() {
        let mut poop = Poop::new();
        let expected = MouthShape::Frown;

        poop.attributes.mouth_shape = expected;

        assert_eq!(expected, poop.mouth_shape());
    }

    #[test]
    fn mouth_width_returns_attribute() {
        let mut poop = Poop::new();
        let expected = limits::MIN_MOUTH_WIDTH;

        poop.attributes.mouth_width = expected;

        assert_eq!(expected, poop.mouth_width());
    }

    #[test]
    fn mouth_height_returns_attribute() {
        let mut poop = Poop::new();
        let expected = limits::MIN_MOUTH_HEIGHT;

        poop.attributes.mouth_height = expected;

        assert_eq!(expected, poop.mouth_height());
    }

    #[test]
    fn accessories_returns_attribute() {
        let mut poop = Poop::new();
        let expected = vec![Accessory::TopHat, Accessory::Glasses];

        poop.attributes.accessories = expected.clone();

        assert_eq!(expected.as_slice(), poop.accessories());
    }

    #[test]
    fn background_returns_render_option() {
        let mut poop = Poop::new();
        let expected = Some(Rgb { r: 1, g: 2, b: 3 });

        poop.render_options.background = expected;

        assert_eq!(expected, poop.background());
    }

    #[rstest]
    #[case::accepts_min(limits::MIN_WIDTH, limits::MIN_WIDTH)]
    #[case::accepts_max(limits::MAX_WIDTH, limits::MAX_WIDTH)]
    #[case::accepts_valid(limits::MIN_WIDTH + 1, limits::MIN_WIDTH + 1)]
    #[case::clamps_to_min(limits::MIN_WIDTH - 1, limits::MIN_WIDTH)]
    #[case::clamps_to_max(limits::MAX_WIDTH + 1, limits::MAX_WIDTH)]
    fn with_width_sets_and_clamps(#[case] input: u8, #[case] expected: u8) {
        let poop = Poop::new().with_width(input);

        assert_eq!(expected, poop.attributes.width);
    }

    #[rstest]
    #[case::accepts_min(limits::MIN_HEIGHT, limits::MIN_HEIGHT)]
    #[case::accepts_max(limits::MAX_HEIGHT, limits::MAX_HEIGHT)]
    #[case::accepts_valid(limits::MIN_HEIGHT + 1, limits::MIN_HEIGHT + 1)]
    #[case::clamps_to_min(limits::MIN_HEIGHT - 1, limits::MIN_HEIGHT)]
    #[case::clamps_to_max(limits::MAX_HEIGHT + 1, limits::MAX_HEIGHT)]
    fn with_height_sets_and_clamps(#[case] input: u8, #[case] expected: u8) {
        let poop = Poop::new().with_height(input);

        assert_eq!(expected, poop.attributes.height);
    }

    #[rstest]
    #[case::accepts_min(limits::MIN_LAYERS, limits::MIN_LAYERS)]
    #[case::accepts_max(limits::MAX_LAYERS, limits::MAX_LAYERS)]
    #[case::accepts_valid(limits::MIN_LAYERS + 1, limits::MIN_LAYERS + 1)]
    #[case::clamps_to_min(limits::MIN_LAYERS - 1, limits::MIN_LAYERS)]
    #[case::clamps_to_max(limits::MAX_LAYERS + 1, limits::MAX_LAYERS)]
    fn with_layers_sets_and_clamps(#[case] input: u8, #[case] expected: u8) {
        let poop = Poop::new().with_layers(input);

        assert_eq!(expected, poop.attributes.layers);
    }

    #[rstest]
    #[case::enabled(true)]
    #[case::disabled(false)]
    fn with_layer_lines_sets_attribute(#[case] expected: bool) {
        let mut poop = Poop::new();
        poop.attributes.layer_lines = !expected;

        poop = poop.with_layer_lines(expected);

        assert_eq!(expected, poop.attributes.layer_lines);
    }

    #[rstest]
    #[case::accepts_min(limits::MIN_TILT, limits::MIN_TILT)]
    #[case::accepts_max(limits::MAX_TILT, limits::MAX_TILT)]
    #[case::accepts_valid(limits::MIN_TILT + 1, limits::MIN_TILT + 1)]
    #[case::clamps_to_min(limits::MIN_TILT - 1, limits::MIN_TILT)]
    #[case::clamps_to_max(limits::MAX_TILT + 1, limits::MAX_TILT)]
    fn with_tilt_sets_and_clamps(#[case] input: i8, #[case] expected: i8) {
        let poop = Poop::new().with_tilt(input);

        assert_eq!(expected, poop.attributes.tilt);
    }

    #[rstest]
    #[case::accepts_min(limits::MIN_HUE, limits::MIN_HUE)]
    #[case::accepts_max(limits::MAX_HUE, limits::MAX_HUE)]
    #[case::accepts_valid(limits::MIN_HUE + 1, limits::MIN_HUE + 1)]
    #[case::clamps_to_max(limits::MAX_HUE + 1, limits::MAX_HUE)]
    fn with_hue_sets_and_clamps(#[case] input: u16, #[case] expected: u16) {
        let poop = Poop::new().with_hue(input);

        assert_eq!(expected, poop.attributes.hue);
    }

    #[rstest]
    #[case::accepts_min(limits::MIN_SATURATION, limits::MIN_SATURATION)]
    #[case::accepts_max(limits::MAX_SATURATION, limits::MAX_SATURATION)]
    #[case::accepts_valid(limits::MIN_SATURATION + 1, limits::MIN_SATURATION + 1)]
    #[case::clamps_to_max(limits::MAX_SATURATION + 1, limits::MAX_SATURATION)]
    fn with_saturation_sets_and_clamps(#[case] input: u8, #[case] expected: u8) {
        let poop = Poop::new().with_saturation(input);

        assert_eq!(expected, poop.attributes.saturation);
    }

    #[rstest]
    #[case::accepts_min(limits::MIN_LIGHTNESS, limits::MIN_LIGHTNESS)]
    #[case::accepts_max(limits::MAX_LIGHTNESS, limits::MAX_LIGHTNESS)]
    #[case::accepts_valid(limits::MIN_LIGHTNESS + 1, limits::MIN_LIGHTNESS + 1)]
    #[case::clamps_to_max(limits::MAX_LIGHTNESS + 1, limits::MAX_LIGHTNESS)]
    fn with_lightness_sets_and_clamps(#[case] input: u8, #[case] expected: u8) {
        let poop = Poop::new().with_lightness(input);

        assert_eq!(expected, poop.attributes.lightness);
    }

    #[rstest]
    #[case::normal(EyeShape::Normal)]
    #[case::happy(EyeShape::Happy)]
    #[case::sleepy(EyeShape::Sleepy)]
    #[case::angry(EyeShape::Angry)]
    #[case::surprised(EyeShape::Surprised)]
    #[case::closed(EyeShape::Closed)]
    #[case::crossed(EyeShape::Crossed)]
    fn with_eye_shape_sets_attribute(#[case] expected: EyeShape) {
        let mut poop = Poop::new();
        poop.attributes.eye_shape = match expected {
            EyeShape::Normal => EyeShape::Happy,
            _ => EyeShape::Normal,
        };

        poop = poop.with_eye_shape(expected);

        assert_eq!(expected, poop.attributes.eye_shape);
    }

    #[rstest]
    #[case::accepts_min(limits::MIN_EYE_WIDTH, limits::MIN_EYE_WIDTH)]
    #[case::accepts_max(limits::MAX_EYE_WIDTH, limits::MAX_EYE_WIDTH)]
    #[case::accepts_valid(limits::MIN_EYE_WIDTH + 1, limits::MIN_EYE_WIDTH + 1)]
    #[case::clamps_to_min(limits::MIN_EYE_WIDTH - 1, limits::MIN_EYE_WIDTH)]
    #[case::clamps_to_max(limits::MAX_EYE_WIDTH + 1, limits::MAX_EYE_WIDTH)]
    fn with_eye_width_sets_and_clamps(#[case] input: u8, #[case] expected: u8) {
        let poop = Poop::new().with_eye_width(input);

        assert_eq!(expected, poop.attributes.eye_width);
    }

    #[rstest]
    #[case::accepts_min(limits::MIN_EYE_HEIGHT, limits::MIN_EYE_HEIGHT)]
    #[case::accepts_max(limits::MAX_EYE_HEIGHT, limits::MAX_EYE_HEIGHT)]
    #[case::accepts_valid(limits::MIN_EYE_HEIGHT + 1, limits::MIN_EYE_HEIGHT + 1)]
    #[case::clamps_to_min(limits::MIN_EYE_HEIGHT - 1, limits::MIN_EYE_HEIGHT)]
    #[case::clamps_to_max(limits::MAX_EYE_HEIGHT + 1, limits::MAX_EYE_HEIGHT)]
    fn with_eye_height_sets_and_clamps(#[case] input: u8, #[case] expected: u8) {
        let poop = Poop::new().with_eye_height(input);

        assert_eq!(expected, poop.attributes.eye_height);
    }

    #[rstest]
    #[case::accepts_min(limits::MIN_EYE_SPACING, limits::MIN_EYE_SPACING)]
    #[case::accepts_max(limits::MAX_EYE_SPACING, limits::MAX_EYE_SPACING)]
    #[case::accepts_valid(limits::MIN_EYE_SPACING + 1, limits::MIN_EYE_SPACING + 1)]
    #[case::clamps_to_min(limits::MIN_EYE_SPACING - 1, limits::MIN_EYE_SPACING)]
    #[case::clamps_to_max(limits::MAX_EYE_SPACING + 1, limits::MAX_EYE_SPACING)]
    fn with_eye_spacing_sets_and_clamps(#[case] input: u8, #[case] expected: u8) {
        let poop = Poop::new().with_eye_spacing(input);

        assert_eq!(expected, poop.attributes.eye_spacing);
    }

    #[rstest]
    #[case::accepts_min(limits::MIN_PUPIL_SIZE, limits::MIN_PUPIL_SIZE)]
    #[case::accepts_max(limits::MAX_PUPIL_SIZE, limits::MAX_PUPIL_SIZE)]
    #[case::accepts_valid(limits::MIN_PUPIL_SIZE + 1, limits::MIN_PUPIL_SIZE + 1)]
    #[case::clamps_to_min(limits::MIN_PUPIL_SIZE - 1, limits::MIN_PUPIL_SIZE)]
    #[case::clamps_to_max(limits::MAX_PUPIL_SIZE + 1, limits::MAX_PUPIL_SIZE)]
    fn with_pupil_size_sets_and_clamps(#[case] input: u8, #[case] expected: u8) {
        let poop = Poop::new().with_pupil_size(input);

        assert_eq!(expected, poop.attributes.pupil_size);
    }

    #[rstest]
    #[case::smile(MouthShape::Smile)]
    #[case::grin(MouthShape::Grin)]
    #[case::neutral(MouthShape::Neutral)]
    #[case::frown(MouthShape::Frown)]
    #[case::surprised(MouthShape::Surprised)]
    #[case::smirk(MouthShape::Smirk)]
    #[case::tongue_out(MouthShape::TongueOut)]
    fn with_mouth_shape_sets_attribute(#[case] expected: MouthShape) {
        let mut poop = Poop::new();
        poop.attributes.mouth_shape = match expected {
            MouthShape::Smile => MouthShape::Frown,
            _ => MouthShape::Smile,
        };

        poop = poop.with_mouth_shape(expected);

        assert_eq!(expected, poop.attributes.mouth_shape);
    }

    #[rstest]
    #[case::accepts_min(limits::MIN_MOUTH_WIDTH, limits::MIN_MOUTH_WIDTH)]
    #[case::accepts_max(limits::MAX_MOUTH_WIDTH, limits::MAX_MOUTH_WIDTH)]
    #[case::accepts_valid(limits::MIN_MOUTH_WIDTH + 1, limits::MIN_MOUTH_WIDTH + 1)]
    #[case::clamps_to_min(limits::MIN_MOUTH_WIDTH - 1, limits::MIN_MOUTH_WIDTH)]
    #[case::clamps_to_max(limits::MAX_MOUTH_WIDTH + 1, limits::MAX_MOUTH_WIDTH)]
    fn with_mouth_width_sets_and_clamps(#[case] input: u8, #[case] expected: u8) {
        let poop = Poop::new().with_mouth_width(input);

        assert_eq!(expected, poop.attributes.mouth_width);
    }

    #[rstest]
    #[case::accepts_min(limits::MIN_MOUTH_HEIGHT, limits::MIN_MOUTH_HEIGHT)]
    #[case::accepts_max(limits::MAX_MOUTH_HEIGHT, limits::MAX_MOUTH_HEIGHT)]
    #[case::accepts_valid(limits::MIN_MOUTH_HEIGHT + 1, limits::MIN_MOUTH_HEIGHT + 1)]
    #[case::clamps_to_min(limits::MIN_MOUTH_HEIGHT - 1, limits::MIN_MOUTH_HEIGHT)]
    #[case::clamps_to_max(limits::MAX_MOUTH_HEIGHT + 1, limits::MAX_MOUTH_HEIGHT)]
    fn with_mouth_height_sets_and_clamps(#[case] input: u8, #[case] expected: u8) {
        let poop = Poop::new().with_mouth_height(input);

        assert_eq!(expected, poop.attributes.mouth_height);
    }

    #[rstest]
    #[case::empty(
        vec![],
        vec![],
    )]
    #[case::single(
        vec![Accessory::Glasses],
        vec![Accessory::Glasses],
    )]
    #[case::multiple(
        vec![Accessory::TopHat, Accessory::Glasses],
        vec![Accessory::TopHat, Accessory::Glasses],
    )]
    #[case::deduplicates(
        vec![Accessory::Glasses, Accessory::Glasses],
        vec![Accessory::Glasses],
    )]
    #[case::conflicting_accepted(
        vec![Accessory::Glasses, Accessory::Sunglasses],
        vec![Accessory::Glasses, Accessory::Sunglasses],
    )]
    fn with_accessories_sets_attribute(
        #[case] input: Vec<Accessory>,
        #[case] expected: Vec<Accessory>,
    ) {
        let mut poop = Poop::new();
        poop.attributes.accessories = vec![Accessory::Crown];

        poop = poop.with_accessories(input);

        assert_eq!(expected, poop.attributes.accessories);
    }

    #[rstest]
    #[case::simple(1)]
    #[case::does_not_duplicate(3)]
    fn with_accessory_adds_accessory(#[case] iterations: usize) {
        const TEST_ACCESSORY: Accessory = Accessory::ClockNecklace;

        let mut poop = Poop::new();
        poop.attributes.accessories.clear();

        for _ in 0..iterations {
            poop = poop.with_accessory(TEST_ACCESSORY);
        }

        assert_eq!(poop.attributes.accessories, vec![TEST_ACCESSORY])
    }

    #[test]
    fn with_accessory_preserves_existing_accessories() {
        let mut poop = Poop::new();
        poop.attributes.accessories = vec![Accessory::Glasses];

        poop = poop.with_accessory(Accessory::TopHat);

        assert_eq!(
            vec![Accessory::Glasses, Accessory::TopHat],
            poop.attributes.accessories
        );
    }

    #[test]
    fn with_background_adds_background() {
        let expected = Rgb { r: 1, g: 2, b: 3 };
        let mut poop = Poop::new();
        poop.render_options.background = None;

        poop = poop.with_background(expected);

        assert_eq!(Some(expected), poop.render_options.background);
    }

    #[test]
    fn without_background_removes_background() {
        let mut poop = Poop::new();
        poop.render_options.background = Some(Rgb { r: 1, g: 2, b: 3 });

        poop = poop.without_background();

        assert_eq!(None, poop.render_options.background);
    }

    //TODO: This test is redundant once the old API is deprecated.
    #[test]
    fn to_svg_delegates_to_renderer() {
        let poop = Poop::new().with_width(120).with_eye_shape(EyeShape::Happy);

        let expected = render_svg(&poop.attributes, &poop.render_options).unwrap();

        assert_eq!(expected, poop.to_svg());
    }

    //TODO: Move this into an integration test, since it tests most of the public API
    #[test]
    fn builder_chains_and_preserves_attributes() {
        // Given
        let background = Rgb { r: 1, g: 2, b: 3 };

        // When
        let poop = Poop::new()
            .with_width(110)
            .with_height(120)
            .with_layers(4)
            .with_layer_lines(true)
            .with_tilt(-15)
            .with_hue(180)
            .with_saturation(75)
            .with_lightness(55)
            .with_eye_shape(EyeShape::Happy)
            .with_eye_width(80)
            .with_eye_height(90)
            .with_eye_spacing(115)
            .with_pupil_size(130)
            .with_mouth_shape(MouthShape::Grin)
            .with_mouth_width(140)
            .with_mouth_height(70)
            .with_accessories(vec![Accessory::Glasses, Accessory::TopHat])
            .with_accessory(Accessory::ClockNecklace)
            .with_background(background);

        // Then
        assert_eq!(110, poop.width());
        assert_eq!(120, poop.height());
        assert_eq!(4, poop.layers());
        assert!(poop.layer_lines());
        assert_eq!(-15, poop.tilt());
        assert_eq!(180, poop.hue());
        assert_eq!(75, poop.saturation());
        assert_eq!(55, poop.lightness());
        assert_eq!(EyeShape::Happy, poop.eye_shape());
        assert_eq!(80, poop.eye_width());
        assert_eq!(90, poop.eye_height());
        assert_eq!(115, poop.eye_spacing());
        assert_eq!(130, poop.pupil_size());
        assert_eq!(MouthShape::Grin, poop.mouth_shape());
        assert_eq!(140, poop.mouth_width());
        assert_eq!(70, poop.mouth_height());
        assert_eq!(
            &[
                Accessory::Glasses,
                Accessory::TopHat,
                Accessory::ClockNecklace,
            ],
            poop.accessories()
        );
        assert_eq!(Some(background), poop.background());

        // Verify that removing the background preserves every attribute.
        let poop = poop.without_background();

        assert_eq!(None, poop.background());
        assert_eq!(110, poop.width());
        assert_eq!(120, poop.height());
        assert_eq!(4, poop.layers());
        assert!(poop.layer_lines());
        assert_eq!(-15, poop.tilt());
        assert_eq!(180, poop.hue());
        assert_eq!(75, poop.saturation());
        assert_eq!(55, poop.lightness());
        assert_eq!(EyeShape::Happy, poop.eye_shape());
        assert_eq!(80, poop.eye_width());
        assert_eq!(90, poop.eye_height());
        assert_eq!(115, poop.eye_spacing());
        assert_eq!(130, poop.pupil_size());
        assert_eq!(MouthShape::Grin, poop.mouth_shape());
        assert_eq!(140, poop.mouth_width());
        assert_eq!(70, poop.mouth_height());
        assert_eq!(
            &[
                Accessory::Glasses,
                Accessory::TopHat,
                Accessory::ClockNecklace,
            ],
            poop.accessories()
        );
    }
}
