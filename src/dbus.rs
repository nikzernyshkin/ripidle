use ordered_stream::OrderedStreamExt;
use zbus::{Connection, Proxy, block_on};

use crate::commands::launch;
use crate::config::General;

pub fn watch_sleep(general: General) -> zbus::Result<()> {
    block_on(async {
        let conn = Connection::system().await?;
        let proxy = Proxy::new(
            &conn,
            "org.freedesktop.login1",
            "/org/freedesktop/login1",
            "org.freedesktop.login1.Manager",
        )
        .await?;

        let mut stream = proxy.receive_signal("PrepareForSleep").await?;
        while let Some(msg) = stream.next().await {
            let sleeping: bool = msg.body().deserialize()?;
            if sleeping {
                let mut has_sleep_inhibitor = false;
                if !general.ignore_dbus_inhibit {
                    has_sleep_inhibitor = proxy
                        .call::<_, _, Vec<(String, String, String, String, u32, u32)>>(
                            "ListInhibitors",
                            &(),
                        )
                        .await?
                        .iter()
                        .any(|(arg, _, _, _, _, _)| arg.contains("sleep"));
                }
                if let Some(cmd) = &general.before_sleep
                    && !has_sleep_inhibitor
                    && let Err(e) = launch(cmd.clone())
                {
                    eprintln!("{e}");
                }
            } else if let Some(cmd) = &general.after_sleep
                && let Err(e) = launch(cmd.clone())
            {
                eprintln!("{e}");
            }
        }

        Ok(())
    })
}
