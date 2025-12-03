// Hide console on release builds
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::Duration;

use quork::prelude::*;
use winit::{
    event::{Event, VirtualKeyCode, WindowEvent},
    event_loop::ControlFlow,
};

use gol::{gui::Gui, rendering::Render, vector::Vec2, world::cells::CELL_FACTOR, *};

use window::Window;
use winit_input_helper::WinitInputHelper;
use world::World;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum MouseState {
    TogglingOn(Vec2),
    TogglingOff(Vec2),
    Released,
}

// fn hide_console_window() {
//     use std::ptr;
//     use winapi::um::wincon::GetConsoleWindow;
//     use winapi::um::winuser::{ShowWindow, SW_HIDE};

//     let window = unsafe {GetConsoleWindow()};
//     // https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-showwindow
//     if window != ptr::null_mut() {
//         unsafe {
//             ShowWindow(window, SW_HIDE);
//         }
//     }
// }

fn main() {
    let (window_wrapper, mut pixels) = Window::new();
    let window = window_wrapper.window;

    let mut input = WinitInputHelper::new();

    let mut world = World::new();
    world.some_alive();

    let mut tick_timer = Timer::new(Duration::from_secs(1));
    let mut mouse_state: MouseState = MouseState::Released;
    let mut gui = Gui::new(&window, &pixels);
    let mut gui_shown = false;

    let mut config = Config::default();

    window_wrapper
        .event_loop
        .run(move |event, _, control_flow| {
            // TODO: Improve cursor toggling cells so as to not redraw the whole world every frame

            if let Event::RedrawRequested(_) = event {
                world.draw(pixels.frame_mut());

                // Prepare imgui
                gui.prepare(&window).expect("prepared imgui");

                let render_result = pixels.render_with(|encoder, render_target, context| {
                    context.scaling_renderer.render(encoder, render_target);
                    if gui_shown {
                        gui.render(&window, encoder, render_target, context, &mut config)?;
                    }

                    Ok(())
                });

                if render_result.is_err() {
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
                if !config.game_paused {
                    world.tick();
                }

                window.request_redraw();
            }

            // Handle imgui input
            if gui_shown {
                gui.handle_event(&window, &event);

                if config.should_update {
                    tick_timer.set_interval(config.tick_interval);
                    config.should_update = false;
                }
            }

            // Handle input events
            if input.update(&event) {
                // Close events
                if input.key_pressed(VirtualKeyCode::Escape) {
                    *control_flow = ControlFlow::Exit;
                    return;
                }

                if input.key_released(VirtualKeyCode::Grave) {
                    gui_shown.flip();
                }

                if input.key_released(VirtualKeyCode::Space) {
                    config.game_paused.flip();
                }

                // TODO: Figure out window resizing?
                // TODO: Could ensure that the top-left offset always remains the same, and adjust/crop from there
                // Resize the window
                // if let Some(size) = input.window_resized() {
                //     if let Err(err) = pixels.resize_surface(size.width, size.height) {
                //         *control_flow = ControlFlow::Exit;
                //         return;
                //     }
                // }

                // Ignore mouse input if gui is shown
                if input.mouse_held(0) && !gui_shown {
                    // TODO: When mouse moves quickly, calculate all the points in between and fill those in
                    if let Some((x, y)) = input.mouse() {
                        let pos = Vec2::new(x as usize, y as usize);
                        let cell_index = pos / (CELL_FACTOR * 2) as usize;

                        world.toggle(cell_index);

                        if let Some(state) = world.cells().get(cell_index).map(|cell| cell.state())
                        {
                            match mouse_state {
                                MouseState::TogglingOn(ref mut mouse_pos) if state.alive() => {
                                    world.toggle(cell_index);
                                    *mouse_pos = pos;
                                }
                                MouseState::TogglingOff(ref mut mouse_pos) if state.dead() => {
                                    world.toggle(cell_index);
                                    *mouse_pos = pos;
                                }
                                MouseState::Released => match world.toggle(cell_index) {
                                    Some(world::cells::CellState::Alive) => {
                                        mouse_state = MouseState::TogglingOn(pos)
                                    }
                                    Some(world::cells::CellState::Dead) => {
                                        mouse_state = MouseState::TogglingOff(pos)
                                    }
                                    _ => {}
                                },
                                _ => {}
                            }
                        }
                    };
                } else if mouse_state != MouseState::Released {
                    mouse_state = MouseState::Released;
                }

                // Update internal state and request a redraw
                window.request_redraw();
            }
        });
}
