use std::process::exit;

#[derive(Clone)]
pub struct Reporter;

impl Reporter {
    pub fn new() -> Self {
        Self
    }

    pub fn info(&self, message: impl AsRef<str>) {
        eprintln!("info: {}", message.as_ref());
    }

    pub fn warn(&self, message: impl AsRef<str>) {
        eprintln!("warning: {}", message.as_ref());
    }

    pub fn error(&self, message: impl AsRef<str>) {
        eprintln!("error: {}", message.as_ref());
    }

    pub fn fatal(&self, message: impl AsRef<str>) -> ! {
        eprintln!("fatal: {}", message.as_ref());
        exit(1);
    }
}
