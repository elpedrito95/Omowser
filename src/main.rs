#![windows_subsystem = "windows"]

mod blocker;
mod config;
mod home;
mod storage;
mod tabs;
mod window;

use tao::{
    event::{Event, StartCause, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
};

fn main() -> wry::Result<()> {
    // AUMID explícito para agrupar la ventana en la barra de tareas con el
    // icono y el nombre del acceso directo. Un error de Windows no impide iniciar.
    unsafe {
        let _ = windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(
            &windows::core::HSTRING::from(window::APP_USER_MODEL_ID),
        );
    }

    let event_loop = EventLoopBuilder::<tabs::Event>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = window::create(&event_loop);
    let mut browser = tabs::Browser::new(window, proxy);
    browser.show();

    event_loop.run(move |event, _, control_flow| {
        match event {
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) => {
                browser.hibernate_expired();
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
                return;
            }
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
                    return;
                }
            }
            _ => {}
        }

        // Despertar en el próximo vencimiento para hibernar pestañas inactivas.
        *control_flow = match browser.next_hibernation() {
            Some(deadline) => ControlFlow::WaitUntil(deadline),
            None => ControlFlow::Wait,
        };
    });
}
