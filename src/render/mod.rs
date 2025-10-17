use crate::prelude::*;

#[derive(GlobalEvent)]
pub struct Draw<'e, 'buf: 'e> {
    pub framebuffer: &'e mut ugli::Framebuffer<'buf>,
}

/// Initialize all systems related to rendering.
pub fn init(world: &mut World) {
    world.add_handler(draw_handler);
}

fn draw_handler(recv: Receiver<Draw>) {
    log::debug!("Draw");
}
