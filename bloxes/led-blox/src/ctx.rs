use bloxide_core::{capability::BloxRuntime, ActorId, ActorRef};
use bloxide_macros::BloxCtx;
use bloxide_timer::{HasTimerRef, TimerCommand, TimerId};
use led_actions::{
    HasAnimationState, HasCurrentTimer, HasSelfRef, WritesLeds, __delegate_HasAnimationState,
    __delegate_HasCurrentTimer, __delegate_WritesLeds,
};
use led_messages::LedMsg;
use smart_leds_trait::RGB8;

#[derive(BloxCtx)]
pub struct LedCtx<R: BloxRuntime, B: WritesLeds + HasAnimationState + HasCurrentTimer> {
    #[self_id]
    pub self_id: ActorId,
    #[provides(HasSelfRef<R>)]
    pub self_ref: ActorRef<LedMsg, R>,
    #[provides(HasTimerRef<R>)]
    pub timer_ref: ActorRef<TimerCommand, R>,
    #[delegates(WritesLeds, HasAnimationState, HasCurrentTimer)]
    pub behavior: B,
}
