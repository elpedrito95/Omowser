use tao::{
    dpi::{PhysicalPosition, PhysicalSize},
    event_loop::EventLoop,
    window::{Window, WindowBuilder},
};

/// Crea la ventana nativa centrada y al 80 % del monitor primario.
/// Queda oculta hasta que la primera pestaña esté lista (`Browser::show`).
pub fn create<T: 'static>(event_loop: &EventLoop<T>) -> Window {
    let monitor = event_loop
        .primary_monitor()
        .expect("No se encontró un monitor primario");
    let screen = monitor.size();
    let origin = monitor.position();

    // Objetivo: tamaño exterior = 80 % del monitor primario.
    let target_width = (f64::from(screen.width) * 0.8).round() as u32;
    let target_height = (f64::from(screen.height) * 0.8).round() as u32;

    let window = WindowBuilder::new()
        .with_title("Omowser")
        .with_inner_size(PhysicalSize::new(target_width, target_height))
        .with_visible(false)
        .build(event_loop)
        .expect("No se pudo crear la ventana nativa");

    // Descontar bordes y barra de título para que el tamaño exterior
    // sea exactamente el 80 % de la pantalla.
    let outer = window.outer_size();
    let inner = window.inner_size();
    let frame_width = outer.width.saturating_sub(inner.width);
    let frame_height = outer.height.saturating_sub(inner.height);

    window.set_inner_size(PhysicalSize::new(
        target_width.saturating_sub(frame_width),
        target_height.saturating_sub(frame_height),
    ));

    // Centrar la ventana en el monitor primario.
    let outer = window.outer_size();
    let x = origin.x + ((screen.width.saturating_sub(outer.width)) / 2) as i32;
    let y = origin.y + ((screen.height.saturating_sub(outer.height)) / 2) as i32;
    window.set_outer_position(PhysicalPosition::new(x, y));

    window
}
