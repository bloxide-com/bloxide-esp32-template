extern crate alloc;
extern crate std;

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::mem;

use crate::{LedCtx, LedSpec, LedState};
use bloxide_core::messaging::ActorId;
use bloxide_core::test_utils::{TestReceiver, TestRuntime};
use bloxide_core::{spec::MachineSpec, DynamicChannelCap, Envelope, StateMachine};
use bloxide_timer::{TimerCommand, TimerId};
use led_actions::{HasAnimationState, MODE_CHANGE_FRAMES};
use led_messages::LedMsg;
use test_led_impl::MockLedBehavior;

// ── Inline timer simulation (mirrors the pattern from bloxide ping tests) ─

struct PendingTimer {
    id: TimerId,
    deadline_ms: u64,
    deliver: Box<dyn FnOnce() + Send>,
}

// ── Test harness ─────────────────────────────────────────────────────────

type TestLedSpec = LedSpec<TestRuntime, MockLedBehavior>;

struct LedHarness {
    machine: StateMachine<TestLedSpec>,
    led_id: ActorId,
    to_led_rx: TestReceiver<LedMsg>,
    timer_rx: TestReceiver<TimerCommand>,
    pending_timers: Vec<PendingTimer>,
    now_ms: u64,
}

impl LedHarness {
    fn new() -> Self {
        Self::with_leds(8)
    }

    fn with_leds(num_leds: usize) -> Self {
        let led_id = TestRuntime::alloc_actor_id();
        let (self_ref, to_led_rx) =
            <TestRuntime as DynamicChannelCap>::channel::<LedMsg>(led_id, 16);
        let timer_id = TestRuntime::alloc_actor_id();
        let (timer_ref, timer_rx) =
            <TestRuntime as DynamicChannelCap>::channel::<TimerCommand>(timer_id, 16);

        let ctx = LedCtx {
            self_id: led_id,
            self_ref,
            timer_ref,
            behavior: MockLedBehavior::new(num_leds),
        };
        let machine = StateMachine::<TestLedSpec>::new(ctx);

        LedHarness {
            machine,
            led_id,
            to_led_rx,
            timer_rx,
            pending_timers: Vec::new(),
            now_ms: 0,
        }
    }

    fn start(&mut self) {
        self.machine.start();
    }

    fn current_state(&self) -> Option<LedState> {
        self.machine.current_state()
    }

    fn ctx(&self) -> &LedCtx<TestRuntime, MockLedBehavior> {
        self.machine.ctx()
    }

    fn advance_time(&mut self, ms: u64) {
        for cmd in self.timer_rx.drain_payloads() {
            match cmd {
                TimerCommand::Set {
                    id,
                    after_ms,
                    deliver,
                } => {
                    self.pending_timers.push(PendingTimer {
                        id,
                        deadline_ms: self.now_ms + after_ms,
                        deliver,
                    });
                }
                TimerCommand::Cancel { id } => {
                    self.pending_timers.retain(|t| t.id != id);
                }
                TimerCommand::Shutdown => {}
            }
        }

        self.now_ms += ms;
        let now = self.now_ms;

        let all = mem::take(&mut self.pending_timers);
        let mut fired = Vec::new();
        let mut remaining = Vec::new();
        for t in all {
            if t.deadline_ms <= now {
                fired.push(t);
            } else {
                remaining.push(t);
            }
        }
        self.pending_timers = remaining;
        fired.sort_by_key(|t| t.deadline_ms);
        for t in fired {
            (t.deliver)();
        }
    }

    fn dispatch_pending(&mut self) {
        let msgs = self.to_led_rx.drain_payloads();
        let id = self.led_id;
        for msg in msgs {
            self.machine.dispatch(Envelope(id, msg).into());
        }
    }

    fn do_one_tick(&mut self) {
        self.advance_time(led_actions::TICK_MS + 1);
        self.dispatch_pending();
    }

    fn do_n_ticks(&mut self, n: u32) {
        for _ in 0..n {
            self.do_one_tick();
        }
    }

    fn write_count(&self) -> usize {
        self.ctx().behavior.write_count()
    }
}

// ── Tests ────────────────────────────────────────────────────────────────

#[test]
fn initial_state_is_rainbow() {
    let mut h = LedHarness::new();
    h.start();
    assert_eq!(h.current_state(), Some(LedState::Rainbow));
}

#[test]
fn start_schedules_first_tick() {
    let mut h = LedHarness::new();
    h.start();

    let cmds = h.timer_rx.drain_payloads();
    assert_eq!(cmds.len(), 1, "on_entry should schedule exactly one tick timer");
    assert!(
        matches!(cmds[0], TimerCommand::Set { .. }),
        "timer command should be Set"
    );
}

#[test]
fn tick_writes_leds_and_reschedules() {
    let mut h = LedHarness::new();
    h.start();

    let writes_before = h.write_count();
    h.do_one_tick();

    assert_eq!(
        h.write_count(),
        writes_before + 1,
        "one tick should produce one LED write"
    );
    assert_eq!(h.ctx().behavior.frame(), 1, "frame should advance to 1");
}

#[test]
fn tick_records_correct_number_of_leds() {
    let mut h = LedHarness::with_leds(4);
    h.start();
    h.do_one_tick();

    let last = h.ctx().behavior.last_write().expect("should have a write");
    assert_eq!(last.colors.len(), 4, "write should contain exactly num_leds colors");
}

#[test]
fn rainbow_to_pulse_after_mode_change_frames() {
    let mut h = LedHarness::new();
    h.start();
    assert_eq!(h.current_state(), Some(LedState::Rainbow));

    h.do_n_ticks(MODE_CHANGE_FRAMES);

    assert_eq!(
        h.current_state(),
        Some(LedState::Pulse),
        "should transition to Pulse after {MODE_CHANGE_FRAMES} ticks in Rainbow"
    );
}

#[test]
fn pulse_to_chase_after_mode_change_frames() {
    let mut h = LedHarness::new();
    h.start();

    h.do_n_ticks(MODE_CHANGE_FRAMES); // Rainbow → Pulse
    assert_eq!(h.current_state(), Some(LedState::Pulse));

    h.do_n_ticks(MODE_CHANGE_FRAMES); // Pulse → Chase

    assert_eq!(h.current_state(), Some(LedState::Chase));
}

#[test]
fn chase_to_rainbow_completes_full_cycle() {
    let mut h = LedHarness::new();
    h.start();

    h.do_n_ticks(MODE_CHANGE_FRAMES); // Rainbow → Pulse
    h.do_n_ticks(MODE_CHANGE_FRAMES); // Pulse → Chase
    h.do_n_ticks(MODE_CHANGE_FRAMES); // Chase → Rainbow

    assert_eq!(
        h.current_state(),
        Some(LedState::Rainbow),
        "should cycle back to Rainbow after three full mode changes"
    );
}

#[test]
fn frame_resets_on_mode_transition() {
    let mut h = LedHarness::new();
    h.start();

    h.do_n_ticks(MODE_CHANGE_FRAMES); // Rainbow → Pulse
    assert_eq!(h.ctx().behavior.frame(), 0, "frame should reset to 0 on mode entry");
}

#[test]
fn continuous_writes_throughout_animation() {
    let mut h = LedHarness::new();
    h.start();

    let total_ticks = MODE_CHANGE_FRAMES * 3;
    h.do_n_ticks(total_ticks);

    assert_eq!(
        h.write_count() as u32,
        total_ticks,
        "every tick should produce an LED write across all modes"
    );
}

#[test]
fn error_state_classification() {
    assert!(
        TestLedSpec::is_error(&LedState::Error),
        "Error should be classified as error"
    );
    assert!(
        !TestLedSpec::is_error(&LedState::Rainbow),
        "Rainbow should not be classified as error"
    );
    assert!(
        !TestLedSpec::is_error(&LedState::Animating),
        "Animating should not be classified as error"
    );
}

#[test]
fn no_state_is_terminal() {
    for state in [
        LedState::Animating,
        LedState::Rainbow,
        LedState::Pulse,
        LedState::Chase,
        LedState::Error,
    ] {
        assert!(
            !TestLedSpec::is_terminal(&state),
            "{state:?} should not be terminal — LED controller runs forever"
        );
    }
}

#[test]
fn mock_write_log_captures_color_data() {
    let mut h = LedHarness::with_leds(4);
    h.start();
    h.do_one_tick();

    let record = h.ctx().behavior.last_write().expect("should have recorded a write");
    assert_eq!(record.colors.len(), 4);

    let any_nonblack = record.colors.iter().any(|c| c.r > 0 || c.g > 0 || c.b > 0);
    assert!(any_nonblack, "rainbow animation should produce visible colors");
}
