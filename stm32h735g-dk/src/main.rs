#![cfg_attr(target_os = "none", no_std, no_main)]

#[cfg(target_os = "none")]
mod board;

slint::include_modules!();

fn create_app() -> Result<AppWindow, slint::PlatformError> {
    let ui = AppWindow::new()?;

    ui.on_request_increase_value({
        let ui_handle = ui.as_weak();
        move || {
            let ui = ui_handle.unwrap();
            ui.set_counter(ui.get_counter() + 1);
        }
    });

    Ok(ui)
}

#[cfg(not(target_os = "none"))]
fn main() -> Result<(), slint::PlatformError> {
    create_app()?.run()
}

#[cfg(target_os = "none")]
#[board::entry]
fn main() -> ! {
    board::init();
    create_app().unwrap().run().unwrap();
    unreachable!("The event loop runs forever");
}
