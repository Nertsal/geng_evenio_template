use crate::prelude::*;

/// Float representation of time.
pub type FTime = R32;

/// A tick called after every draw call.
#[derive(GlobalEvent)]
pub struct Update {
    pub delta_time: FTime,
}

/// A tick called at a constant interval.
#[derive(GlobalEvent)]
pub struct FixedUpdate {
    pub delta_time: FTime,
}

/// Initialize all systems related to core logic.
pub fn init(world: &mut World) {
    world.add_handler(update_handler);
    world.add_handler(fixed_update_handler);
}

fn update_handler(recv: Receiver<Update>) {
    log::debug!("Update: {:.3}ms", recv.event.delta_time.as_f32() * 1e3);
}

fn fixed_update_handler(recv: Receiver<FixedUpdate>) {
    log::debug!(
        "Fixed Update: {:.3}ms",
        recv.event.delta_time.as_f32() * 1e3
    );
}
