

slint::include_modules!();

pub fn start_app() -> Result<(), slint::PlatformError>{
    let main_window = MainWindow::new()?;
    main_window.run()
}