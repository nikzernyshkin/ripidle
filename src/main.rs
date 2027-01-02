mod commands;
mod config;
mod dbus;
mod runtime;
mod wayland;

use std::{
    io::{self, Read, Write},
    os::{fd::AsFd, unix::net::UnixStream},
    path::{Path, PathBuf},
    sync::mpsc,
};

use crate::{
    commands::CliArgs,
    config::{Config, load},
    runtime::{DaemonCommand, get_socket_path, spawn_listener_with_wake},
    wayland::{AppData, NotifiData},
};
use commands::{parse_args, resolve};
use config::check;
use rustix::{
    event::{PollFd, PollFlags, poll},
    path::Arg,
};
use wayland_client::{Connection, protocol::wl_seat};
use wayland_protocols::ext::idle_notify::v1::client::ext_idle_notifier_v1::ExtIdleNotifierV1;

fn get_config(args: &CliArgs) -> io::Result<(PathBuf, Config)> {
    let config_path = match &args.config {
        Some(path) => shellexpand::full(&path.to_string_lossy())
            .map(|expanded| PathBuf::from(expanded.into_owned()))
            .map_err(|e| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("e: {}: {}", e.var_name, e.cause),
                )
            })?,
        None => check()?,
    };

    let config = load(&config_path).map_err(io::Error::other)?;
    Ok((config_path, config))
}

fn main() {
    let (tx, rx) = mpsc::channel();
    let args = match parse_args() {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return;
        }
    };

    if let Some(msg) = args.message {
        if msg == "reload" {
            if let Err(e) = runtime::runtime_reload() {
                eprintln!("e: {e}");
                return;
            };
        } else if msg == "stop" {
            if let Err(e) = runtime::runtime_stop() {
                eprintln!("e: {e}");
                return;
            }
        } else if msg == "status" {
            match runtime::runtime_status() {
                Ok(value) => {
                    println!("{value}");
                    return;
                }
                Err(_) => {
                    eprintln!("ripidle is not running");
                    return;
                }
            };
        } else if msg.to_string_lossy().starts_with("load") {
            if let Err(e) =
                runtime::runtime_load(match msg.to_string_lossy().strip_prefix("load ") {
                    Some(cfg) => cfg.to_string(),
                    _ => {
                        eprintln!("config error: command requires an argument");
                        return;
                    }
                })
            {
                eprintln!("e: {e}");
                return;
            };
        } else {
            eprintln!("unresolved reference");
            return;
        }
        return;
    };

    if args.help {
        print!(include_str!("../doc/help.txt"));
        return;
    };

    if args.version {
        print!(include_str!("../doc/version.txt"));
        return;
    }

    if UnixStream::connect(get_socket_path()).is_ok() {
        eprintln!("e: process is now running");
        std::process::exit(1);
    }

    let (mut config_path, mut config) = match get_config(&args) {
        Ok(res) => res,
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

    let general_cfg = config.general.clone();
    std::thread::spawn(move || {
        if let Err(e) = crate::dbus::watch_sleep(general_cfg) {
            eprintln!("dbus error: {e}");
        }
    });

    let mut wake_rx = match spawn_listener_with_wake(get_socket_path(), tx) {
        Ok(wake_rx) => wake_rx,
        Err(e) => {
            eprintln!("{e}");
            return;
        }
    };

    if let Err(e) = wake_rx.set_nonblocking(true) {
        eprintln!("{e}");
        return;
    };

    let mut notifications = Vec::new();

    'reload: loop {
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

            notifications.push(idle_notifier.get_idle_notification(timeout, &seat, &qh, udata));
        }

        if let Err(e) = conn.flush() {
            eprintln!("{e}");
            return;
        }

        loop {
            let mut buf = [0u8; 64];
            match wake_rx.read(&mut buf) {
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                Err(e) => eprintln!("{e}"),
            };

            while let Ok(cmd) = rx.try_recv() {
                match cmd {
                    DaemonCommand::Reload(mut stream) => match load(&config_path) {
                        Ok(new_cfg) => {
                            config = new_cfg;
                            for notification in notifications.drain(..) {
                                notification.destroy();
                            }
                            continue 'reload;
                        }
                        Err(e) => {
                            let _ = writeln!(stream, "{e}");
                        }
                    },
                    DaemonCommand::Load(new_path, mut stream) => {
                        let path = match resolve(&new_path.to_string_lossy()) {
                            Ok(cfg) => cfg,
                            Err(e) => {
                                let _ = writeln!(stream, "{e}");
                                continue 'reload;
                            }
                        };
                        match load(Path::new(&path)) {
                            Ok(cfg) => {
                                config = cfg;
                                config_path = PathBuf::from(&path);
                                for notification in notifications.drain(..) {
                                    notification.destroy();
                                }
                                continue 'reload;
                            }
                            Err(e) => {
                                let _ = writeln!(stream, "{e}");
                                continue 'reload;
                            }
                        }
                    }
                    DaemonCommand::Stop() => {
                        for notification in notifications.drain(..) {
                            notification.destroy();
                        }
                        break 'reload;
                    }
                    DaemonCommand::Status(mut stream) => {
                        let pid = std::process::id();
                        let _ = writeln!(
                            stream,
                            "  Status: running\n  PID:    {pid}\n  Config: {}",
                            config_path.display()
                        );
                    }
                }
            }

            if let Some(guard) = event_queue.prepare_read() {
                let conn_fd = conn.as_fd();
                let wake_rx_fd = wake_rx.as_fd();
                let mut fds = [
                    PollFd::new(&conn_fd, PollFlags::IN),
                    PollFd::new(&wake_rx_fd, PollFlags::IN),
                ];

                if let Err(e) = poll(&mut fds[..], None) {
                    eprintln!("{e}");
                    return;
                }

                if fds[0].revents().contains(PollFlags::IN) {
                    if let Err(e) = guard.read() {
                        eprintln!("{e}");
                        return;
                    }
                } else {
                    drop(guard);
                }
            }

            if let Err(e) = event_queue.dispatch_pending(&mut app_data) {
                eprintln!("{e}");
                return;
            }
        }
    }
}
