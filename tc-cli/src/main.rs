#[cfg(not(debug_assertions))]
use std::{backtrace::Backtrace, fs::OpenOptions, io::Write, time::SystemTime};
use std::{io::stdout, panic, path::PathBuf, process};

use clap::Parser;
use ratatui::crossterm::{event::DisableMouseCapture, execute};
use tc_tui::TuiRenderer;

/// A simple but fancy looking customizable terminal clock
#[derive(Parser)]
#[command(name = "Tc", version, long_about = None)]
#[command(about=concat!(
    "\n\n",
    "████████╗ ██████╗\n",
    "╚══██╔══╝██╔════╝\n",
    "   ██║   ██║\n",
    "   ██║   ██║\n",
    "   ██║   ╚██████╗\n",
    "   ╚═╝    ╚═════╝ v",
    env!("CARGO_PKG_VERSION"),
    "\n\n",
    "A simple but fancy looking customizable terminal clock",
))]
struct Args {
    /// The refresh rate in milliseconds
    #[arg(short, long, default_value_t = 500)]
    refresh_rate: u16,

    /// Path to the config folder (defaults to ~/.config/terminal_clock on Unix,
    /// %LOCALAPPDATA%\terminal_clock on Windows)
    #[arg(short, long)]
    config: Option<PathBuf>,
}

pub fn setup_panic_hook() {
    let default_hook = panic::take_hook();

    panic::set_hook(Box::new(move |info| {
        if let Err(err) = execute!(stdout(), DisableMouseCapture) {
            eprintln!("Failed to disable mouse capture: {err}");
        }

        ratatui::restore();

        #[cfg(debug_assertions)]
        default_hook(info);

        #[cfg(not(debug_assertions))]
        {
            let Ok(mut file) = OpenOptions::new()
                .create(true)
                .append(true)
                .open("crash.log")
            else {
                eprintln!("Panic occurred, but crash.log could not be opened.");
                return;
            };

            let backtrace = Backtrace::force_capture();

            let write_result = (|| -> std::io::Result<()> {
                writeln!(file, "\n========== APPLICATION CRASH ==========")?;
                writeln!(file, "Time: {:?}", SystemTime::now())?;
                writeln!(file, "Panic: {info}")?;

                if let Some(location) = info.location() {
                    writeln!(
                        file,
                        "Location: {}:{}:{}",
                        location.file(),
                        location.line(),
                        location.column()
                    )?;
                }

                writeln!(file, "\nBacktrace:\n{backtrace}")?;
                writeln!(file, "=======================================\n")?;

                file.flush()
            })();

            if let Err(err) = write_result {
                eprintln!("Failed to write crash log: {err}");
            }

            eprintln!("A crash occurred. See crash.log for details.");
        }
    }));
}

#[tokio::main]
async fn main() {
    setup_panic_hook();

    let args = Args::parse();
    if let Err(e) = TuiRenderer::execute_renderer(args.config, args.refresh_rate).await {
        eprintln!("{e}");
        process::exit(1);
    }
}
