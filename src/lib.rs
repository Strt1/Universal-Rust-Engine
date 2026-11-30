slint::include_modules!();

use std::fs::File;
use std::io::Read;

pub fn app_main() -> Result<(), slint::PlatformError> {
    let app = MainWindow::new()?;
    app.on_trigger_path({
        let app = app.as_weak();
        move || {
            let Some(app) = app.upgrade() else {
                return;
            };

            let path = app.get_file_path();
            let result = if path.trim().is_empty() {
                "Please enter a path first.".to_owned()
            } else {
                match File::open(&path) {
                    Ok(mut file) => {
                        let mut buffer = Vec::new();
                        match file.read_to_end(&mut buffer) {
                            Ok(_) => format!("SUCCESS: Path [{path}] triggered and read."),
                            Err(error) => format!("READ ERROR: {error} on [{path}]"),
                        }
                    }
                    Err(error)
                        if error.kind() == std::io::ErrorKind::PermissionDenied =>
                    {
                        #[cfg(target_os = "android")]
                        {
                            format!(
                                "PERMISSION DENIED on [{path}]. Enable All files access for \
                                 Universal Rust Engine in Android Settings, then try again. \
                                 Android does not allow access to other apps' private files."
                            )
                        }
                        #[cfg(not(target_os = "android"))]
                        {
                            format!("ACCESS ERROR: {error} on [{path}]")
                        }
                    }
                    Err(error) => format!("ACCESS ERROR: {error} on [{path}]"),
                }
            };

            app.set_output(result.into());
        }
    });

    app.run()
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: slint::android::AndroidApp) -> Result<(), slint::PlatformError> {
    slint::android::init(app).map_err(|error| error.to_string())?;
    app_main()
}
