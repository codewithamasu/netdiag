mod app;
mod cli;
mod error;
mod output;

pub fn run() -> std::process::ExitCode {
    app::run()
}
