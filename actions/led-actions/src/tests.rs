use super::*;

// ── Inline test mock (avoids circular dev-dep on test-led-impl) ──────────

const TEST_LEDS: usize = 8;

struct TestMock {
    num_leds: usize,
    frame: u32,
    hue_offset: u8,
    brightness_val: u8,
    buf: [RGB8; TEST_LEDS],
}

impl TestMock {
    fn new(num_leds: usize) -> Self {
        Self {
            num_leds,
            frame: 0,
            hue_offset: 0,
            brightness_val: 40,
            buf: [RGB8::default(); TEST_LEDS],
        }
    }
}

impl WritesLeds for TestMock {
    fn write_colors(&mut self, _colors: &[RGB8]) {}
    fn num_leds(&self) -> usize {
        self.num_leds
    }
}

impl HasAnimationState for TestMock {
    fn frame(&self) -> u32 {
        self.frame
    }
    fn set_frame(&mut self, f: u32) {
        self.frame = f;
    }
    fn hue_offset(&self) -> u8 {
        self.hue_offset
    }
    fn set_hue_offset(&mut self, h: u8) {
        self.hue_offset = h;
    }
    fn brightness(&self) -> u8 {
        self.brightness_val
    }
    fn set_brightness(&mut self, b: u8) {
        self.brightness_val = b;
    }
    fn color_buf(&self) -> &[RGB8] {
        &self.buf[..self.num_leds]
    }
    fn color_buf_mut(&mut self) -> &mut [RGB8] {
        let n = self.num_leds;
        &mut self.buf[..n]
    }
}

// ── hsv_to_rgb ───────────────────────────────────────────────────────────

#[test]
fn hsv_white_at_zero_saturation() {
    let c = hsv_to_rgb(0, 0, 255);
    assert_eq!(c, RGB8 { r: 255, g: 255, b: 255 });
}

#[test]
fn hsv_black_at_zero_value() {
    let c = hsv_to_rgb(0, 255, 0);
    assert_eq!(c, RGB8 { r: 0, g: 0, b: 0 });
}

#[test]
fn hsv_red_region() {
    let c = hsv_to_rgb(0, 255, 255);
    assert_eq!(c.r, 255);
    assert_eq!(c.b, 0);
}

#[test]
fn hsv_green_region() {
    let c = hsv_to_rgb(85, 255, 255);
    assert!(c.g > c.r, "green channel should dominate at hue 85");
    assert!(c.g > c.b, "green channel should dominate at hue 85");
}

#[test]
fn hsv_blue_region() {
    let c = hsv_to_rgb(170, 255, 255);
    assert!(c.b > c.r, "blue channel should dominate at hue 170");
    assert!(c.b > c.g, "blue channel should dominate at hue 170");
}

#[test]
fn hsv_gray_at_half_value() {
    let c = hsv_to_rgb(0, 0, 128);
    assert_eq!(c.r, 128);
    assert_eq!(c.g, 128);
    assert_eq!(c.b, 128);
}

// ── compute_rainbow ──────────────────────────────────────────────────────

#[test]
fn rainbow_produces_varied_colors() {
    let mut m = TestMock::new(8);
    m.set_hue_offset(0);
    compute_rainbow(&mut m);

    let buf = m.color_buf();
    let first = buf[0];
    let any_different = buf[1..].iter().any(|c| *c != first);
    assert!(any_different, "rainbow should produce more than one unique color across 8 LEDs");
}

#[test]
fn rainbow_shifts_with_hue_offset() {
    let mut a = TestMock::new(8);
    a.set_hue_offset(0);
    compute_rainbow(&mut a);
    let snap_a: [RGB8; 8] = core::array::from_fn(|i| a.color_buf()[i]);

    let mut b = TestMock::new(8);
    b.set_hue_offset(128);
    compute_rainbow(&mut b);
    let snap_b: [RGB8; 8] = core::array::from_fn(|i| b.color_buf()[i]);

    assert_ne!(snap_a, snap_b, "different hue offsets should produce different patterns");
}

// ── compute_pulse ────────────────────────────────────────────────────────

#[test]
fn pulse_uniform_across_all_leds() {
    let mut m = TestMock::new(8);
    m.set_frame(42);
    m.set_hue_offset(100);
    compute_pulse(&mut m);

    let buf = m.color_buf();
    for i in 1..buf.len() {
        assert_eq!(buf[i], buf[0], "pulse: all LEDs should be the same color");
    }
}

#[test]
fn pulse_brightness_varies_with_frame() {
    fn pixel_brightness(m: &TestMock) -> u16 {
        let c = m.color_buf()[0];
        c.r as u16 + c.g as u16 + c.b as u16
    }

    let mut at_0 = TestMock::new(4);
    at_0.set_frame(0);
    at_0.set_hue_offset(0);
    compute_pulse(&mut at_0);

    let mut at_42 = TestMock::new(4);
    at_42.set_frame(42);
    at_42.set_hue_offset(0);
    compute_pulse(&mut at_42);

    assert_ne!(
        pixel_brightness(&at_0),
        pixel_brightness(&at_42),
        "pulse brightness should change over time"
    );
}

// ── compute_chase ────────────────────────────────────────────────────────

#[test]
fn chase_head_is_brightest() {
    let mut m = TestMock::new(8);
    m.set_frame(3);
    m.set_hue_offset(0);
    compute_chase(&mut m);

    let buf = m.color_buf();
    let brightness = |c: &RGB8| c.r as u16 + c.g as u16 + c.b as u16;
    let head_b = brightness(&buf[3]);

    for (i, px) in buf.iter().enumerate() {
        if i != 3 {
            assert!(
                head_b >= brightness(px),
                "head pixel (idx 3) should be >= pixel {i} in brightness"
            );
        }
    }
}

#[test]
fn chase_trail_fades_behind_head() {
    let mut m = TestMock::new(8);
    m.set_frame(5);
    m.set_hue_offset(0);
    compute_chase(&mut m);

    let buf = m.color_buf();
    let brightness = |c: &RGB8| c.r as u16 + c.g as u16 + c.b as u16;

    assert!(brightness(&buf[5]) >= brightness(&buf[4]));
    assert!(brightness(&buf[4]) >= brightness(&buf[3]));
    assert!(brightness(&buf[3]) >= brightness(&buf[2]));
}

#[test]
fn chase_pixels_far_from_head_are_dark() {
    let mut m = TestMock::new(8);
    m.set_frame(4); // head at index 4
    m.set_hue_offset(0);
    compute_chase(&mut m);

    let buf = m.color_buf();
    let brightness = |c: &RGB8| c.r as u16 + c.g as u16 + c.b as u16;

    // With head=4 and trail length 4, pixels 0 and 5-7 are far enough (dist >= 4)
    for i in [0usize, 5, 6, 7] {
        assert_eq!(brightness(&buf[i]), 0, "pixel {i} should be off (dist >= 4 from head at 4)");
    }
}
