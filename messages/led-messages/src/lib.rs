#![no_std]

/// Animation frame tick — delivered by the timer service to drive animation.
#[derive(Debug, Clone, Copy)]
pub struct Tick;

/// Advance to the next animation mode.
#[derive(Debug, Clone, Copy)]
pub struct NextMode;

/// Domain message type for the LED controller blox.
#[derive(Debug, Clone)]
pub enum LedMsg {
    Tick(Tick),
    NextMode(NextMode),
}
