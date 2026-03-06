#![no_std]
#![no_main]

extern crate alloc;

use bloxide_core::StateMachine;
use bloxide_embassy::prelude::*;
use bloxide_supervisor::registry::{ChildPolicy, GroupShutdown};
use bloxide_supervisor::supervisor::{SupervisorCtx, SupervisorSpec};
use embassy_executor::Spawner;
use esp_alloc as _;
use esp_backtrace as _;
use esp_hal::rmt::Rmt;
use esp_hal::time::Rate;
use esp_hal_smartled::{buffer_size, color_order, RmtSmartLeds, Ws2812Timing};
use led_blox::{LedCtx, LedSpec};
use led_messages::LedMsg;
use smart_leds_trait::RGB8;

esp_bootloader_esp_idf::esp_app_desc!();

/// Number of WS2812 LEDs on the strip.
const NUM_LEDS: usize = 8;

// ── Task wrappers ─────────────────────────────────────────────────────────

type DemoBehavior = esp32c3_led_impl::LedBehavior<'static>;
type DemoLedSpec = LedSpec<EmbassyRuntime, DemoBehavior>;
type DemoSupervisorSpec = SupervisorSpec<EmbassyRuntime>;

bloxide_embassy::timer_task!(timer_task);
bloxide_embassy::root_task!(supervisor_task, DemoSupervisorSpec);
bloxide_embassy::actor_task_supervised!(led_task, DemoLedSpec);

// ── Heap ──────────────────────────────────────────────────────────────────

fn init_heap() {
    const HEAP_SIZE: usize = 32 * 1024;
    static mut HEAP: core::mem::MaybeUninit<[u8; HEAP_SIZE]> = core::mem::MaybeUninit::uninit();

    unsafe {
        let heap_ptr = core::ptr::addr_of_mut!(HEAP) as *mut u8;
        esp_alloc::HEAP.add_region(esp_alloc::HeapRegion::new(
            heap_ptr,
            HEAP_SIZE,
            esp_alloc::MemoryCapability::Internal.into(),
        ));
    }
}

// ── Main ──────────────────────────────────────────────────────────────────

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    init_heap();

    // Initialize embassy timer driver
    let timg0 = esp_hal::timer::timg::TimerGroup::new(peripherals.TIMG0);
    let sw_int =
        esp_hal::interrupt::software::SoftwareInterruptControl::new(peripherals.SW_INTERRUPT);
    esp_rtos::start(timg0.timer0, sw_int.software_interrupt0);

    log::info!("bloxide ESP32-C3 LED demo starting");

    // ── RMT + LED strip ───────────────────────────────────────────────────
    let rmt = Rmt::new(peripherals.RMT, Rate::from_mhz(80)).expect("RMT init failed");

    let led = RmtSmartLeds::<
        { buffer_size::<RGB8>(esp32c3_led_impl::MAX_LEDS) },
        _,
        RGB8,
        color_order::Grb,
        Ws2812Timing,
    >::new(rmt.channel0, peripherals.GPIO7)
    .expect("SmartLeds init failed");

    let behavior = esp32c3_led_impl::LedBehavior::new(led, NUM_LEDS);

    // ── Bloxide wiring ────────────────────────────────────────────────────

    // Timer service
    let timer_ref = bloxide_embassy::spawn_timer!(spawner, timer_task, 8);

    // LED actor channels
    let ((led_ref,), led_mbox) = bloxide_embassy::channels! { LedMsg(16) };
    let led_id = bloxide_embassy::next_actor_id!();

    // Build LED blox context and state machine
    let led_ctx = LedCtx::new(led_id, led_ref, timer_ref, behavior);
    let led_machine = StateMachine::new(led_ctx);

    // ── Supervision ───────────────────────────────────────────────────────

    let mut group = ChildGroupBuilder::new(GroupShutdown::WhenAnyDone);
    bloxide_embassy::spawn_child!(
        spawner,
        group,
        led_task(led_machine, led_mbox, led_id),
        ChildPolicy::Restart { max: 3 }
    );

    let (children, sup_notify_rx) = group.finish();
    let sup_id = bloxide_embassy::next_actor_id!();
    let sup_ctx = SupervisorCtx::new(sup_id, children);
    let mut sup_machine = StateMachine::<DemoSupervisorSpec>::new(sup_ctx);
    sup_machine.start();

    log::info!("supervisor started — LED animation running");
    spawner.must_spawn(supervisor_task(sup_machine, (sup_notify_rx,)));

    loop {
        embassy_time::Timer::after_secs(3600).await;
    }
}
