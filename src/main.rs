mod commands;
mod config;
mod dbus;
mod wayland;

use std::{io, path::PathBuf};

use crate::{
    config::load,
    wayland::{AppData, NotifiData},
};
use commands::{parse_args, resolve};
use config::check;
use wayland_client::{Connection, protocol::wl_seat};
use wayland_protocols::ext::idle_notify::v1::client::ext_idle_notifier_v1::ExtIdleNotifierV1;

fn main() {
    let args = match parse_args() {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return;
        }
    };
    if args.help {
        print!(include_str!("../doc/help.txt"));
        return;
    };
    if args.version {
        print!(include_str!("../doc/version.txt"));
        return;
    }
    let config_path_raw = match args.config {
        Some(path) => shellexpand::full(&path.to_string_lossy())
            .map(|expanded| PathBuf::from(expanded.into_owned()))
            .map_err(|e| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("e: {}: {}", e.var_name, e.cause),
                )
            }),
        None => check(),
    };
    let config_path = match config_path_raw {
        Ok(path) => path,
        Err(e) => {
            eprintln!("{e}");
            return;
        }
    };
    let config = match load(&config_path) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("{e}");
            return;
        }
    };
    let conn = Connection::connect_to_env().expect("e: could not connect to wayland");
    let mut event_queue = conn.new_event_queue();
    let qh = event_queue.handle();
    let display = conn.display();
    let registry = display.get_registry(&qh, ());
    let mut app_data = AppData {
        seat_name: None,
        idle_notifier_name: None,
        seat_version: None,
        idle_notifier_version: None,
    };
    event_queue
        .roundtrip(&mut app_data)
        .expect("Ошибка синхронизации");
    let (seat_name, seat_version) = match (app_data.seat_name, app_data.seat_version) {
        (Some(name), Some(version)) => (name, version),
        _ => {
            eprintln!("e: seat not found");
            return;
        }
    };
    let (idle_notifier_name, idle_notifier_version) =
        match (app_data.idle_notifier_name, app_data.idle_notifier_version) {
            (Some(name), Some(version)) => (name, version),
            _ => {
                eprintln!("e: notifier not found");
                return;
            }
        };
    let seat = registry.bind::<wl_seat::WlSeat, (), AppData>(seat_name, seat_version, &qh, ());
    let idle_notifier = registry.bind::<ExtIdleNotifierV1, (), AppData>(
        idle_notifier_name,
        idle_notifier_version,
        &qh,
        (),
    );
    std::thread::spawn(move || {
        if let Err(e) = crate::dbus::watch_sleep(config.general.clone()) {
            eprintln!("dbus error: {e}");
        }
    });
    for rule in &config.rule {
        let udata = NotifiData {
            on_timeout: match resolve(&rule.on_timeout) {
                Ok(value) => value,
                Err(e) => {
                    eprintln!("{e}");
                    return;
                }
            },
            on_resume: match rule.on_resume.as_deref() {
                Some(value) => match resolve(value) {
                    Ok(value) => Some(value),
                    Err(e) => {
                        eprintln!("{e}");
                        return;
                    }
                },
                None => None,
            },
            name: match rule.name.clone() {
                Some(val) => val,
                None => "[name is not set]".to_string(),
            },
        };
        let timeout = match rule.timeout.saturating_mul(1000).try_into() {
            Ok(timeout) => timeout,
            Err(e) => {
                eprintln!("{e}");
                return;
            }
        };
        idle_notifier.get_idle_notification(timeout, &seat, &qh, udata);
    }
    loop {
        if let Err(e) = { event_queue.blocking_dispatch(&mut app_data) } {
            eprintln!("{e}");
            break;
        };
    }
}
