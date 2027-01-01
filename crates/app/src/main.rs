#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod autostart;
mod desk;
mod link;
mod menu;
mod need;
mod news;
mod page;
mod platform;
mod pointer;
mod run;
mod settings;
mod stage;
#[cfg(any(windows, test))]
mod upgrade;
mod wheel;

use pitterpat_core::animals::Species;
use pitterpat_core::cursor::Cursor;
use pitterpat_core::link::FARTHEST_MM;
use pitterpat_core::look::Look;
use pitterpat_core::model::Model;
use pitterpat_core::wear::Accessory;
use settings::Settings;
use stage::Failure;
use std::process::ExitCode;

const HELP: &str = "\
Pitterpat, a tiny animal that follows your cursor

  pitterpat                     start (it lives in your tray)
  pitterpat settings            open the settings page in your browser
  pitterpat wear fox.arctic     change animal, coat, accessory, size and outline
  pitterpat wear cat.main-7ec8e8.bow.wear-ff8800
                                your own colours: main, pale, marks and detail
                                for the animal, wear and trim for the accessory
  pitterpat list                show every animal, coat and accessory
  pitterpat cursor dot.sky      a dot or chevron in coral, sun, leaf, sky, grape or pink
  pitterpat cursor off          your usual cursor
  pitterpat pause | resume      hide or bring back
  pitterpat sound on | off
  pitterpat steady on | off     ignore dragging and scrolling
  pitterpat distance 25         stay this many millimetres from the cursor, 0 to 200
  pitterpat scroll on | off     let it feel the mouse on KDE, COSMIC and others
                                (Wayland only, asks for your password once)
  pitterpat obs on | off        let OBS record it by itself (Windows)
  pitterpat autostart on | off  start with the computer
  pitterpat updates on | off    look for a new version every hour
  pitterpat stl fox.stl [look]  save a 3D-printable model
  pitterpat quit
  pitterpat --version
";

fn main() -> ExitCode {
    platform::prepare_console();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match command(&words) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pitterpat: {e}");
            ExitCode::FAILURE
        }
    }
}

fn command(words: &[&str]) -> Result<(), Failure> {
    let edit = |change: &dyn Fn(&mut Settings)| -> Result<(), Failure> {
        let mut s = Settings::load();
        change(&mut s);
        Ok(s.save()?)
    };
    match words {
        [] | ["run"] => start(),
        ["settings"] => ask_for_settings(),
        ["wear", code] => {
            let look = Look::parse(code)?;
            edit(&|s| s.look = look)?;
            println!("{}", look.code());
            Ok(())
        }
        ["list"] => {
            for s in Species::ALL {
                let coats: Vec<_> = s.blueprint().coats.iter().map(|c| c.name).collect();
                println!("{:9} {}", s.id(), coats.join(", "));
            }
            let wear: Vec<_> = Accessory::ALL.iter().map(|a| a.id()).collect();
            println!("\naccessories: {}", wear.join(", "));
            println!("example: pitterpat wear bunny.dutch.scarf.120");
            Ok(())
        }
        ["cursor", "off"] => {
            edit(&|s| s.cursor = None)?;
            Ok(pointer::forget()?)
        }
        ["cursor", ..] if !pointer::SUPPORTED => Err("macOS does not let apps change the cursor".into()),
        ["cursor", code] => {
            let cursor = Cursor::parse(code)?;
            edit(&|s| s.cursor = Some(cursor))?;
            println!("{}", cursor.code());
            Ok(())
        }
        ["pause"] => edit(&|s| s.paused = true),
        ["resume"] => edit(&|s| s.paused = false),
        ["sound", "on"] => edit(&|s| s.sound = true),
        ["sound", "off"] => edit(&|s| s.sound = false),
        ["steady", "on"] => edit(&|s| s.steady = true),
        ["steady", "off"] => edit(&|s| s.steady = false),
        ["distance", far] => {
            let far = far.parse::<f32>().ok().filter(|f| (0.0..=FARTHEST_MM).contains(f));
            let far = far.ok_or("the distance is a number of millimetres from 0 to 200")?;
            edit(&|s| s.distance = far)
        }
        ["scroll", "on" | "off"] if wheel::state().is_none() => {
            Err("this desktop needs no permission for that".into())
        }
        ["scroll", "on"] => Ok(wheel::set(true)?),
        ["scroll", "off"] => Ok(wheel::set(false)?),
        ["obs", "on" | "off"] if !stage::FILMS => Err("OBS mode only works on Windows".into()),
        ["obs", "on"] => edit(&|s| s.obs = true),
        ["obs", "off"] => edit(&|s| s.obs = false),
        ["updates", "on" | "off"] if news::from_store() => {
            Err("the Microsoft Store keeps this copy up to date".into())
        }
        ["updates", "on"] => edit(&|s| s.updates = true),
        ["updates", "off"] => edit(&|s| s.updates = false),
        ["autostart", "on"] => Ok(autostart::set(true)?),
        ["autostart", "off"] => Ok(autostart::set(false)?),
        ["stl", file, rest @ ..] => {
            let look = match rest {
                [code] => Look::parse(code)?,
                _ => Settings::load().look,
            };
            let model = Model::of(&look, 0.012);
            std::fs::write(file, model.stl(60.0))?;
            println!("saved {file}, 60 mm tall");
            Ok(())
        }
        ["quit"] => {
            std::fs::create_dir_all(settings::folder())?;
            Ok(std::fs::write(run::quit_file(), "")?)
        }
        ["--version" | "-V" | "version"] => {
            println!("pitterpat {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        ["--help" | "-h" | "help"] => {
            print!("{HELP}");
            Ok(())
        }
        _ => Err(format!("I don't know {:?}\n\n{HELP}", words.join(" ")).into()),
    }
}

fn claim() -> std::io::Result<Option<std::fs::File>> {
    std::fs::create_dir_all(settings::folder())?;
    let lock = std::fs::File::create(settings::folder().join("lock"))?;
    let taken = matches!(lock.try_lock(), Err(std::fs::TryLockError::WouldBlock));
    Ok((!taken).then_some(lock))
}

fn ask_for_settings() -> Result<(), Failure> {
    if claim()?.is_some() {
        return Err("Pitterpat isn't running, start it first".into());
    }
    Ok(std::fs::write(run::settings_file(), "")?)
}

fn start() -> Result<(), Failure> {
    let Some(lock) = claim()? else {
        let mut s = Settings::load();
        if s.paused {
            s.paused = false;
            s.save()?;
            println!("welcome back");
        } else {
            println!("already running, look in your tray");
        }
        return Ok(());
    };
    let mut s = Settings::load();
    if s.paused {
        s.paused = false;
        s.save()?;
    }
    #[cfg(windows)]
    news::sweep_up_after_an_update();
    let mut stage = platform::open().inspect_err(|e| {
        platform::tell(&format!("Pitterpat could not start: {e}"));
    })?;
    let ending = run::run(stage.as_mut())?;
    drop((stage, lock));
    if ending == run::Ending::Restart {
        std::process::Command::new(news::place()).spawn()?;
    }
    Ok(())
}
