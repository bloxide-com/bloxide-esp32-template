use crate::{LedCtx, LedEvent};
use bloxide_core::{
    capability::BloxRuntime,
    spec::{MachineSpec, StateFns},
    transitions, HasSelfId,
};
use bloxide_macros::StateTopology;
use led_actions::{
    cancel_current_timer, reset_frame, schedule_tick, HasAnimationState, HasCurrentTimer,
    WritesLeds, MODE_CHANGE_FRAMES,
};
use led_messages::LedMsg;

/// State topology:
/// ```text
/// [VirtualRoot — engine implicit]
/// ├── Animating (composite)
/// │   ├── Rainbow (leaf)
/// │   ├── Pulse   (leaf)
/// │   └── Chase   (leaf)
/// └── Error     (leaf, error)
/// ```
#[derive(StateTopology, Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)]
#[handler_fns(ANIMATING_FNS, RAINBOW_FNS, PULSE_FNS, CHASE_FNS, ERROR_FNS)]
pub enum LedState {
    #[composite]
    Animating,
    #[parent(Animating)]
    Rainbow,
    #[parent(Animating)]
    Pulse,
    #[parent(Animating)]
    Chase,
    Error,
}

pub struct LedSpec<R, B>(core::marker::PhantomData<(R, B)>)
where
    R: BloxRuntime,
    B: WritesLeds + HasAnimationState + HasCurrentTimer + 'static;

impl<R, B> LedSpec<R, B>
where
    R: BloxRuntime,
    B: WritesLeds + HasAnimationState + HasCurrentTimer + Default + 'static,
{
    fn start_animation(ctx: &mut LedCtx<R, B>) {
        reset_frame(ctx);
        schedule_tick::<R, LedCtx<R, B>>(ctx);
    }

    fn stop_animation(ctx: &mut LedCtx<R, B>) {
        cancel_current_timer::<R, LedCtx<R, B>>(ctx);
    }

    fn rainbow_tick_action(
        ctx: &mut LedCtx<R, B>,
        ev: &LedEvent,
    ) -> bloxide_core::transition::ActionResult {
        if let Some(msg) = ev.msg_payload() {
            led_actions::rainbow_tick::<R, LedCtx<R, B>>(ctx, msg)
        } else {
            bloxide_core::transition::ActionResult::Ok
        }
    }

    fn pulse_tick_action(
        ctx: &mut LedCtx<R, B>,
        ev: &LedEvent,
    ) -> bloxide_core::transition::ActionResult {
        if let Some(msg) = ev.msg_payload() {
            led_actions::pulse_tick::<R, LedCtx<R, B>>(ctx, msg)
        } else {
            bloxide_core::transition::ActionResult::Ok
        }
    }

    fn chase_tick_action(
        ctx: &mut LedCtx<R, B>,
        ev: &LedEvent,
    ) -> bloxide_core::transition::ActionResult {
        if let Some(msg) = ev.msg_payload() {
            led_actions::chase_tick::<R, LedCtx<R, B>>(ctx, msg)
        } else {
            bloxide_core::transition::ActionResult::Ok
        }
    }

    const ANIMATING_FNS: StateFns<Self> = StateFns {
        on_entry: &[],
        on_exit: &[],
        transitions: transitions![
            LedMsg::Tick(_) => stay,
        ],
    };

    const RAINBOW_FNS: StateFns<Self> = StateFns {
        on_entry: &[Self::start_animation],
        on_exit: &[Self::stop_animation],
        transitions: transitions![
            LedMsg::Tick(_) => {
                actions [Self::rainbow_tick_action]
                guard(ctx, _results) {
                    ctx.frame() >= MODE_CHANGE_FRAMES => LedState::Pulse,
                    _                                 => stay,
                }
            },
        ],
    };

    const PULSE_FNS: StateFns<Self> = StateFns {
        on_entry: &[Self::start_animation],
        on_exit: &[Self::stop_animation],
        transitions: transitions![
            LedMsg::Tick(_) => {
                actions [Self::pulse_tick_action]
                guard(ctx, _results) {
                    ctx.frame() >= MODE_CHANGE_FRAMES => LedState::Chase,
                    _                                 => stay,
                }
            },
        ],
    };

    const CHASE_FNS: StateFns<Self> = StateFns {
        on_entry: &[Self::start_animation],
        on_exit: &[Self::stop_animation],
        transitions: transitions![
            LedMsg::Tick(_) => {
                actions [Self::chase_tick_action]
                guard(ctx, _results) {
                    ctx.frame() >= MODE_CHANGE_FRAMES => LedState::Rainbow,
                    _                                 => stay,
                }
            },
        ],
    };

    fn log_error(ctx: &mut LedCtx<R, B>) {
        bloxide_log::blox_log_info!(ctx.self_id(), "entered error state");
    }

    const ERROR_FNS: StateFns<Self> = StateFns {
        on_entry: &[Self::log_error],
        on_exit: &[],
        transitions: &[],
    };
}

impl<R, B> MachineSpec for LedSpec<R, B>
where
    R: BloxRuntime,
    B: WritesLeds + HasAnimationState + HasCurrentTimer + Default + 'static,
{
    type State = LedState;
    type Event = LedEvent;
    type Ctx = LedCtx<R, B>;
    type Mailboxes<Rt: BloxRuntime> = (Rt::Stream<LedMsg>,);

    const HANDLER_TABLE: &'static [&'static StateFns<Self>] = led_state_handler_table!(Self);

    fn initial_state() -> LedState {
        LedState::Rainbow
    }

    fn is_terminal(_state: &LedState) -> bool {
        false
    }

    fn is_error(state: &LedState) -> bool {
        matches!(state, LedState::Error)
    }

    fn on_init_entry(ctx: &mut LedCtx<R, B>) {
        ctx.behavior = B::default();
        bloxide_log::blox_log_info!(ctx.self_id(), "reset — behavior cleared");
    }
}
