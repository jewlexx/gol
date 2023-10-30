use std::time::Duration;

use winit::{
    event::{Event, WindowEvent},
    event_loop::ControlFlow,
};

use gol::*;

use window::Window;
use world::World;

fn main() {
    let (window, mut pixels) = Window::new();

    let mut world = World::new();
    world.some_alive();

    let mut tick_timer = Timer::new(Duration::from_secs(5));

    window.event_loop.run(move |event, target, control_flow| {
        if let Event::RedrawRequested(_) = event {
            world.draw(pixels.frame_mut());
            if pixels.render().is_err() {
                *control_flow = ControlFlow::Exit;
                return;
            }
        }

        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
            return;
        }

        if tick_timer.tick() {
            world.tick();
            window.window.request_redraw();
        }

        // Handle input events
        // if input.update(&event) {
        //     // Close events
        //     if input.key_pressed(VirtualKeyCode::Escape) || input.close_requested() {
        //         *control_flow = ControlFlow::Exit;
        //         return;
        //     }

        //     // Resize the window
        //     if let Some(size) = input.window_resized() {
        //         if let Err(err) = pixels.resize_surface(size.width, size.height) {
        //             log_error("pixels.resize_surface", err);
        //             *control_flow = ControlFlow::Exit;
        //             return;
        //         }
        //     }

        //     // Update internal state and request a redraw
        //     world.update();
        //     window.request_redraw();
        // }
    });
}
