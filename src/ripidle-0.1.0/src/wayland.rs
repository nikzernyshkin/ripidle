use wayland_client::{
    Connection, Dispatch, QueueHandle,
    protocol::{wl_registry, wl_seat},
};
use wayland_protocols::ext::idle_notify::v1::client::{
    ext_idle_notification_v1::{
        self,
        Event::{Idled, Resumed},
        ExtIdleNotificationV1,
    },
    ext_idle_notifier_v1::{self, ExtIdleNotifierV1},
};

use crate::commands::launch;

pub struct AppData {
    pub seat_name: Option<u32>,
    pub idle_notifier_name: Option<u32>,
    pub seat_version: Option<u32>,
    pub idle_notifier_version: Option<u32>,
}

#[derive(Clone)]
pub struct NotifiData {
    pub on_timeout: String,
    pub on_resume: Option<String>,
    pub name: String,
}

impl Dispatch<wl_registry::WlRegistry, ()> for AppData {
    fn event(
        state: &mut Self,
        _registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        _qh: &QueueHandle<AppData>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            match interface.as_str() {
                "wl_seat" => {
                    state.seat_name = Some(name);
                    state.seat_version = Some(version);
                }
                "ext_idle_notifier_v1" => {
                    state.idle_notifier_name = Some(name);
                    state.idle_notifier_version = Some(version);
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for AppData {
    fn event(
        _state: &mut Self,
        _seat: &wl_seat::WlSeat,
        _event: wl_seat::Event,
        _: &(),
        _: &Connection,
        _qh: &QueueHandle<AppData>,
    ) {
    }
}

impl Dispatch<ExtIdleNotifierV1, ()> for AppData {
    fn event(
        _state: &mut Self,
        _notifier: &ExtIdleNotifierV1,
        _event: ext_idle_notifier_v1::Event,
        _: &(),
        _: &Connection,
        _qh: &QueueHandle<AppData>,
    ) {
    }
}

impl Dispatch<ExtIdleNotificationV1, NotifiData> for AppData {
    fn event(
        _state: &mut Self,
        _notification: &ExtIdleNotificationV1,
        event: ext_idle_notification_v1::Event,
        udata: &NotifiData,
        _: &Connection,
        _qh: &QueueHandle<AppData>,
    ) {
        match event {
            Idled => {
                println!("launch rule (on_timeout) {}", udata.name);
                if let Err(e) = launch(udata.on_timeout.clone()) {
                    eprintln!("{e}");
                }
            }
            Resumed => {
                println!("launch rule (on_resumed) {}", udata.name);
                if let Some(cmd) = udata.on_resume.clone()
                    && let Err(e) = launch(cmd)
                {
                    eprintln!("{e}");
                }
            }
            _ => (),
        }
    }
}
