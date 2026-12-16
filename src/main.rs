#![windows_subsystem = "windows"]

mod tabs;
mod window;

use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
};

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<tabs::Event>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = window::create(&event_loop);
    let mut browser = tabs::Browser::new(window, proxy);
    browser.show();

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => browser.resize(),
            Event::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            } => browser.focus_active(),
            Event::UserEvent(event) => {
                if !browser.handle(event) {
                    *control_flow = ControlFlow::Exit;
                }
            }
            _ => {}
        }
    });
}
