#![no_std]

#[cfg(test)]
mod tests;

use bloxide_core::{
    accessor::HasSelfId, capability::BloxRuntime, messaging::ActorRef, transition::ActionResult,
};
use bloxide_macros::delegatable;
use bloxide_timer::{cancel_timer, set_timer, HasTimerRef, TimerId};
use led_messages::{LedMsg, Tick};
use smart_leds_trait::RGB8;

/// Animation frame tick interval in milliseconds (~30fps).
pub const TICK_MS: u64 = 33;

/// Number of frames before auto-cycling to the next animation mode (~5s at 30fps).
pub const MODE_CHANGE_FRAMES: u32 = 150;

// ── Accessor traits ───────────────────────────────────────────────────────────

/// Provides access to this actor's own mailbox (for timer-delivered self messages).
pub trait HasSelfRef<R: BloxRuntime> {
    fn self_ref(&self) -> &ActorRef<LedMsg, R>;
}

// ── Behavior traits ───────────────────────────────────────────────────────────

/// Write RGB8 color data to the LED strip hardware.
#[delegatable]
pub trait WritesLeds {
    fn write_colors(&mut self, colors: &[RGB8]);
    fn num_leds(&self) -> usize;
}

/// Animation state: frame counter, hue offset, brightness, and scratch buffer.
#[delegatable]
pub trait HasAnimationState {
    fn frame(&self) -> u32;
    fn set_frame(&mut self, frame: u32);
    fn hue_offset(&self) -> u8;
    fn set_hue_offset(&mut self, hue: u8);
    fn brightness(&self) -> u8;
    fn set_brightness(&mut self, brightness: u8);
    fn color_buf(&self) -> &[RGB8];
    fn color_buf_mut(&mut self) -> &mut [RGB8];
}

/// Stores the current pending timer ID.
#[delegatable]
pub trait HasCurrentTimer {
    fn current_timer(&self) -> Option<TimerId>;
    fn set_current_timer(&mut self, timer: Option<TimerId>);
}

// ── Entry/exit action functions ───────────────────────────────────────────────

/// Reset the frame counter to 0 and hue offset to current value.
pub fn reset_frame<C: HasAnimationState>(ctx: &mut C) {
    ctx.set_frame(0);
}

/// Schedule a one-shot tick timer that sends `LedMsg::Tick` to self.
pub fn schedule_tick<R, C>(ctx: &mut C)
where
    R: BloxRuntime,
    C: HasSelfRef<R> + HasTimerRef<R> + HasSelfId + HasCurrentTimer,
{
    let id = set_timer::<R, C, LedMsg>(ctx, TICK_MS, ctx.self_ref(), LedMsg::Tick(Tick));
    ctx.set_current_timer(Some(id));
}

/// Cancel the current pending timer (if any) and clear the stored ID.
pub fn cancel_current_timer<R, C>(ctx: &mut C)
where
    R: BloxRuntime,
    C: HasSelfId + HasTimerRef<R> + HasCurrentTimer,
{
    if let Some(id) = ctx.current_timer() {
        cancel_timer::<R, C>(ctx, id);
        ctx.set_current_timer(None);
    }
}

// ── Animation computation functions ───────────────────────────────────────────

/// Compute a rainbow pattern: each LED offset by hue, cycling over time.
pub fn compute_rainbow<C: HasAnimationState + WritesLeds>(ctx: &mut C) {
    let n = ctx.num_leds();
    let hue_base = ctx.hue_offset();
    let buf = ctx.color_buf_mut();
    for i in 0..n {
        let hue = hue_base.wrapping_add((i as u8).wrapping_mul(255 / n.max(1) as u8));
        buf[i] = hsv_to_rgb(hue, 255, 200);
    }
}

/// Compute a breathing pulse: all LEDs same color, brightness oscillates.
pub fn compute_pulse<C: HasAnimationState + WritesLeds>(ctx: &mut C) {
    let frame = ctx.frame();
    let n = ctx.num_leds();
    let hue = ctx.hue_offset();
    // Triangle wave for brightness: 0→255→0 over ~170 frames
    let phase = (frame % 170) as u16;
    let val = if phase < 85 {
        (phase * 3) as u8
    } else {
        (255 - (phase - 85) * 3) as u8
    };
    let color = hsv_to_rgb(hue, 255, val);
    let buf = ctx.color_buf_mut();
    for i in 0..n {
        buf[i] = color;
    }
}

/// Compute a chase pattern: a bright pixel runs along the strip with a fading trail.
pub fn compute_chase<C: HasAnimationState + WritesLeds>(ctx: &mut C) {
    let frame = ctx.frame();
    let n = ctx.num_leds();
    let hue = ctx.hue_offset();
    let head = (frame as usize) % n;
    let buf = ctx.color_buf_mut();
    for i in 0..n {
        let dist = if i <= head {
            head - i
        } else {
            n - i + head
        };
        let val = if dist == 0 {
            255u8
        } else if dist < 4 {
            (200u16.saturating_sub(dist as u16 * 60)) as u8
        } else {
            0u8
        };
        buf[i] = hsv_to_rgb(hue, 255, val);
    }
}

// ── Transition action functions ───────────────────────────────────────────────

/// Advance the frame counter, re-arm the tick timer, and write the current buffer.
pub fn tick_and_write<R, C>(ctx: &mut C, _ev: &LedMsg) -> ActionResult
where
    R: BloxRuntime,
    C: HasSelfId
        + HasSelfRef<R>
        + HasTimerRef<R>
        + HasCurrentTimer
        + HasAnimationState
        + WritesLeds,
{
    let frame = ctx.frame().wrapping_add(1);
    ctx.set_frame(frame);

    let hue = ctx.hue_offset().wrapping_add(1);
    ctx.set_hue_offset(hue);

    let buf = ctx.color_buf();
    let n = buf.len();
    let mut tmp = [RGB8::default(); 64];
    let slice = &mut tmp[..n];
    slice.copy_from_slice(buf);
    ctx.write_colors(slice);

    schedule_tick::<R, C>(ctx);
    ActionResult::Ok
}

/// Rainbow-specific tick: compute rainbow, then tick_and_write.
pub fn rainbow_tick<R, C>(ctx: &mut C, ev: &LedMsg) -> ActionResult
where
    R: BloxRuntime,
    C: HasSelfId
        + HasSelfRef<R>
        + HasTimerRef<R>
        + HasCurrentTimer
        + HasAnimationState
        + WritesLeds,
{
    compute_rainbow(ctx);
    tick_and_write::<R, C>(ctx, ev)
}

/// Pulse-specific tick: compute pulse, then tick_and_write.
pub fn pulse_tick<R, C>(ctx: &mut C, ev: &LedMsg) -> ActionResult
where
    R: BloxRuntime,
    C: HasSelfId
        + HasSelfRef<R>
        + HasTimerRef<R>
        + HasCurrentTimer
        + HasAnimationState
        + WritesLeds,
{
    compute_pulse(ctx);
    tick_and_write::<R, C>(ctx, ev)
}

/// Chase-specific tick: compute chase, then tick_and_write.
pub fn chase_tick<R, C>(ctx: &mut C, ev: &LedMsg) -> ActionResult
where
    R: BloxRuntime,
    C: HasSelfId
        + HasSelfRef<R>
        + HasTimerRef<R>
        + HasCurrentTimer
        + HasAnimationState
        + WritesLeds,
{
    compute_chase(ctx);
    tick_and_write::<R, C>(ctx, ev)
}

// ── HSV helper ────────────────────────────────────────────────────────────────

/// Fast integer HSV-to-RGB conversion (no floating point).
pub fn hsv_to_rgb(h: u8, s: u8, v: u8) -> RGB8 {
    if s == 0 {
        return RGB8 { r: v, g: v, b: v };
    }

    let region = h / 43;
    let remainder = (h as u16 - region as u16 * 43) * 6;

    let p = ((v as u16 * (255 - s as u16)) >> 8) as u8;
    let q = ((v as u16 * (255 - ((s as u16 * remainder) >> 8))) >> 8) as u8;
    let t = ((v as u16 * (255 - ((s as u16 * (255 - remainder)) >> 8))) >> 8) as u8;

    match region {
        0 => RGB8 { r: v, g: t, b: p },
        1 => RGB8 { r: q, g: v, b: p },
        2 => RGB8 { r: p, g: v, b: t },
        3 => RGB8 { r: p, g: q, b: v },
        4 => RGB8 { r: t, g: p, b: v },
        _ => RGB8 { r: v, g: p, b: q },
    }
}
