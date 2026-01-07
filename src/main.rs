use winit::{
    event::{Event, WindowEvent, DeviceEvent, ElementState, MouseButton},
    event_loop::{EventLoop, ControlFlow},
    window::CursorGrabMode,
    keyboard::KeyCode,
};

use rsgo::{GraphicsEngine, InputManager, TimeManager, World};

fn main() {
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Info)
        .filter_module("wgpu_core", log::LevelFilter::Warn)
        .filter_module("wgpu_hal", log::LevelFilter::Warn)
        .init();
    pollster::block_on(run());
}

#[allow(clippy::too_many_lines)]
async fn run() {
    let event_loop = EventLoop::new().unwrap();
    let window = winit::window::WindowAttributes::default()
        .with_title("Rust FPS")
        .with_inner_size(winit::dpi::LogicalSize::new(1280, 720));
    #[allow(deprecated)]
    let window = event_loop.create_window(window).unwrap();

    window.focus_window();

    match window.set_cursor_grab(CursorGrabMode::Locked) {
        Ok(()) => {
            log::info!("Mouse cursor locked successfully");
            window.set_cursor_visible(false);
        }
        Err(e) => {
            log::warn!("Failed to lock cursor: {e:?}, trying confined mode");
            match window.set_cursor_grab(CursorGrabMode::Confined) {
                Ok(()) => {
                    log::info!("Mouse cursor confined successfully");
                    window.set_cursor_visible(false);
                }
                Err(e2) => {
                    log::error!("Failed to confine cursor: {e2:?}");
                }
            }
        }
    }

    let mut graphics = GraphicsEngine::new(&window).await;
    let mut input = InputManager::new();
    let mut time = TimeManager::new();
    let mut world = World::new(1280.0 / 720.0);

    #[allow(deprecated)]
    event_loop.run(move |event, elwt| {
        match event {
            Event::WindowEvent {
                ref event,
                window_id,
            } if window_id == window.id() => match event {
                WindowEvent::CloseRequested => elwt.exit(),
                WindowEvent::Focused(focused) => {
                    if *focused {
                        log::info!("Window focused, ensuring cursor is grabbed");
                        match window.set_cursor_grab(CursorGrabMode::Locked) {
                            Ok(()) => {
                                window.set_cursor_visible(false);
                                log::info!("Cursor re-grabbed on focus");
                            }
                            Err(_) => {
                                if window.set_cursor_grab(CursorGrabMode::Confined).is_ok() {
                                    window.set_cursor_visible(false);
                                    log::info!("Cursor confined on focus");
                                }
                            }
                        }
                    } else {
                        log::info!("Window lost focus");
                    }
                }
                WindowEvent::Resized(physical_size) => {
                    graphics.resize(*physical_size);
                    world.resize(physical_size.width, physical_size.height);
                }
                WindowEvent::KeyboardInput { event, .. } => {
                    match event.state {
                        ElementState::Pressed => {
                            log::info!("Key pressed: {:?}", event.physical_key);
                            input.key_pressed(event.physical_key);
                            if event.physical_key == winit::keyboard::PhysicalKey::Code(KeyCode::KeyQ) {
                                elwt.exit();
                            }
                            if event.physical_key == winit::keyboard::PhysicalKey::Code(KeyCode::Escape) {
                                log::info!("ESC pressed - releasing cursor for debugging");
                                if window.set_cursor_grab(CursorGrabMode::None).is_ok() {
                                    window.set_cursor_visible(true);
                                }
                            }
                        }
                        ElementState::Released => {
                            log::info!("Key released: {:?}", event.physical_key);
                            input.key_released(event.physical_key);
                        }
                    }
                }
                WindowEvent::MouseInput { 
                    state: ElementState::Pressed, 
                    button: MouseButton::Left, 
                    .. 
                } => {
                    log::info!("Left mouse click - shooting!");
                    world.shoot();
                }
                WindowEvent::RedrawRequested => {
                    time.update();
                    
                    world.player_mut().process_input(
                        input.is_key_pressed(KeyCode::KeyW),
                        input.is_key_pressed(KeyCode::KeyS),
                        input.is_key_pressed(KeyCode::KeyA),
                        input.is_key_pressed(KeyCode::KeyD),
                    );

                    world.player_mut().process_mouse(input.mouse_delta());
                    input.reset_mouse_delta();

                    world.update(time.delta_time_f32());

                    let camera_matrix = world.camera().build_view_projection_matrix();
                    #[allow(clippy::items_after_statements)]
                    static mut FRAME_COUNT: u32 = 0;
                    unsafe {
                        FRAME_COUNT += 1;
                        if FRAME_COUNT.is_multiple_of(60) {
                            log::info!("Camera pos: ({:.2}, {:.2}, {:.2}) target: ({:.2}, {:.2}, {:.2})", 
                                world.camera().position().x, world.camera().position().y, world.camera().position().z,
                                world.camera().target().x, world.camera().target().y, world.camera().target().z);
                        }
                    }
                    match graphics.render(&camera_matrix, &world) {
                        Ok(()) => {}
                        Err(wgpu::SurfaceError::Lost) => graphics.resize(window.inner_size()),
                        Err(wgpu::SurfaceError::OutOfMemory) => elwt.exit(),
                        Err(e) => eprintln!("{e:?}"),
                    }
                }
                _ => {}
            },
            Event::DeviceEvent {
                event: DeviceEvent::MouseMotion { delta },
                ..
            } => {
                #[allow(clippy::cast_possible_truncation)]
                {
                    let delta_f32 = (delta.0 as f32, delta.1 as f32);
                    if delta_f32.0.abs() > 0.001 || delta_f32.1.abs() > 0.001 {
                        log::info!("Mouse delta: ({:.2}, {:.2})", delta_f32.0, delta_f32.1);
                    }
                    input.update_mouse_delta(delta_f32);
                }
            }
            Event::AboutToWait => {
                window.request_redraw();
            }
            _ => {}
        }
        
        elwt.set_control_flow(ControlFlow::Poll);
    }).unwrap();
}
