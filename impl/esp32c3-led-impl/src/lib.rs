#![no_std]

use bloxide_timer::TimerId;
use esp_hal::Blocking;
use esp_hal_smartled::{buffer_size, color_order, RmtSmartLeds, Ws2812Timing};
use led_actions::{HasAnimationState, HasCurrentTimer, WritesLeds};
use smart_leds::{brightness, gamma, SmartLedsWrite};
use smart_leds_trait::RGB8;

/// Maximum number of LEDs supported. Determines buffer sizes at compile time.
pub const MAX_LEDS: usize = 64;

/// Default brightness level (0-255). Keeps power consumption reasonable.
pub const DEFAULT_BRIGHTNESS: u8 = 40;

/// Type alias for the concrete WS2812 LED driver on ESP32-C3.
pub type Ws2812Driver<'d> = RmtSmartLeds<
    'd,
    { buffer_size::<RGB8>(MAX_LEDS) },
    Blocking,
    RGB8,
    color_order::Grb,
    Ws2812Timing,
>;

/// Concrete behavior type for the LED blox on ESP32-C3.
///
/// Wraps the `RmtSmartLeds` hardware driver and stores all mutable animation
/// state. The LED driver is `Option` to support `Default` (required by
/// `MachineSpec::on_init_entry` for supervisor resets); it is always `Some`
/// during normal operation.
pub struct LedBehavior<'d> {
    led: Option<Ws2812Driver<'d>>,
    num_leds: usize,
    frame: u32,
    hue_offset: u8,
    led_brightness: u8,
    color_buf: [RGB8; MAX_LEDS],
    current_timer: Option<TimerId>,
}

impl Default for LedBehavior<'static> {
    fn default() -> Self {
        Self {
            led: None,
            num_leds: 0,
            frame: 0,
            hue_offset: 0,
            led_brightness: DEFAULT_BRIGHTNESS,
            color_buf: [RGB8::default(); MAX_LEDS],
            current_timer: None,
        }
    }
}

impl<'d> LedBehavior<'d> {
    pub fn new(led: Ws2812Driver<'d>, num_leds: usize) -> Self {
        Self {
            led: Some(led),
            num_leds: num_leds.min(MAX_LEDS),
            frame: 0,
            hue_offset: 0,
            led_brightness: DEFAULT_BRIGHTNESS,
            color_buf: [RGB8::default(); MAX_LEDS],
            current_timer: None,
        }
    }
}

impl<'d> WritesLeds for LedBehavior<'d> {
    fn write_colors(&mut self, colors: &[RGB8]) {
        if let Some(ref mut led) = self.led {
            let n = colors.len().min(self.num_leds);
            let iter = colors[..n].iter().cloned();
            if led
                .write(brightness(gamma(iter), self.led_brightness))
                .is_err()
            {
                log::warn!("LED write failed");
            }
        }
    }

    fn num_leds(&self) -> usize {
        self.num_leds
    }
}

impl<'d> HasAnimationState for LedBehavior<'d> {
    fn frame(&self) -> u32 {
        self.frame
    }
    fn set_frame(&mut self, frame: u32) {
        self.frame = frame;
    }
    fn hue_offset(&self) -> u8 {
        self.hue_offset
    }
    fn set_hue_offset(&mut self, hue: u8) {
        self.hue_offset = hue;
    }
    fn brightness(&self) -> u8 {
        self.led_brightness
    }
    fn set_brightness(&mut self, brightness: u8) {
        self.led_brightness = brightness;
    }
    fn color_buf(&self) -> &[RGB8] {
        &self.color_buf[..self.num_leds]
    }
    fn color_buf_mut(&mut self) -> &mut [RGB8] {
        let n = self.num_leds;
        &mut self.color_buf[..n]
    }
}

impl<'d> HasCurrentTimer for LedBehavior<'d> {
    fn current_timer(&self) -> Option<TimerId> {
        self.current_timer
    }
    fn set_current_timer(&mut self, timer: Option<TimerId>) {
        self.current_timer = timer;
    }
}
