use bloxide_core::messaging::Envelope;
use bloxide_macros::blox_event;
use led_messages::LedMsg;

#[blox_event]
#[derive(Debug)]
pub enum LedEvent {
    Msg(Envelope<LedMsg>),
}
