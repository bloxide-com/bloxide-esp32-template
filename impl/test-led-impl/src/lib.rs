//! Mock LED behavior for host-target testing.
//!
//! `MockLedBehavior` implements the same behavior traits as
//! `esp32c3-led-impl::LedBehavior` but instead of driving real hardware,
//! it records every `write_colors` call into a log that tests can inspect.

#![no_std]
extern crate alloc;

use alloc::vec::Vec;
use bloxide_timer::TimerId;
use led_actions::{HasAnimationState, HasCurrentTimer, WritesLeds};
use smart_leds_trait::RGB8;

const MAX_LEDS: usize = 64;

/// A single recorded LED write: the frame number and the color data sent.
#[derive(Debug, Clone)]
pub struct LedWriteRecord {
    pub frame: u32,
    pub colors: Vec<RGB8>,
}

/// Mock behavior that records LED writes for test assertions.
#[derive(Clone)]
pub struct MockLedBehavior {
    num_leds: usize,
    frame: u32,
    hue_offset: u8,
    led_brightness: u8,
    color_buf: [RGB8; MAX_LEDS],
    current_timer: Option<TimerId>,
    /// Every `write_colors` call appends a record here.
    pub write_log: Vec<LedWriteRecord>,
}

impl MockLedBehavior {
    pub fn new(num_leds: usize) -> Self {
        Self {
            num_leds: num_leds.min(MAX_LEDS),
            frame: 0,
            hue_offset: 0,
            led_brightness: 40,
            color_buf: [RGB8::default(); MAX_LEDS],
            current_timer: None,
            write_log: Vec::new(),
        }
    }

    pub fn last_write(&self) -> Option<&LedWriteRecord> {
        self.write_log.last()
    }

    pub fn write_count(&self) -> usize {
        self.write_log.len()
    }
}

impl Default for MockLedBehavior {
    fn default() -> Self {
        Self::new(8)
    }
}

impl WritesLeds for MockLedBehavior {
    fn write_colors(&mut self, colors: &[RGB8]) {
        self.write_log.push(LedWriteRecord {
            frame: self.frame,
            colors: colors.to_vec(),
        });
    }

    fn num_leds(&self) -> usize {
        self.num_leds
    }
}

impl HasAnimationState for MockLedBehavior {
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

impl HasCurrentTimer for MockLedBehavior {
    fn current_timer(&self) -> Option<TimerId> {
        self.current_timer
    }
    fn set_current_timer(&mut self, timer: Option<TimerId>) {
        self.current_timer = timer;
    }
}
