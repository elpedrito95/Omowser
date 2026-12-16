#![windows_subsystem = "windows"]

mod window;

use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
};

fn main() -> wry::Result<()> {
    let event_loop = EventLoop::new();
    let (window, webview) = window::create(&event_loop)?;

    event_loop.run(move |event, _, control_flow| {
        let _ = (&window, &webview);
        *control_flow = ControlFlow::Wait;

        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}
