use winit::{event::Event, event_loop::ControlFlow};

use gol::*;

use window::Window;
use world::World;

fn main() {
    let (window, mut pixels) = Window::new();

    let mut world = World::new();
    world.some_alive();

    window.event_loop.run(move |event, _, control_flow| {
        if let Event::RedrawRequested(_) = event {
            if let Err(err) = pixels.render() {
                *control_flow = ControlFlow::Exit;
                return;
            }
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
