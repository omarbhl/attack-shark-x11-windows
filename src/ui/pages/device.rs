use crate::ui::*;

impl Ui {
    pub(in crate::ui) fn device_page(&self, cx: &Context<Self>) -> AnyElement {
        let mut p = panel()
            .child(text("Connection").text_size(px(18.)))
            .child(text(
                self.model
                    .status
                    .connected
                    .as_ref()
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| "No mouse connected".into()),
            ))
            .child(
                row()
                    .justify_start()
                    .child(
                        crate::ui::battery::BatteryVisual::from_status(&self.model.status)
                            .render(28.),
                    )
                    .child(text(self.model.battery_label()).text_color(rgb(self.battery_color()))),
            )
            .child(
                Button::new("read-settings")
                    .label("Read current mouse settings")
                    .disabled(self.model.status.connected.is_none())
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.model.request_read();
                        cx.notify();
                    })),
            )
            .child(
                text("USB is preferred automatically when both cable and receiver are connected.")
                    .text_color(rgb(MUTED)),
            )
            .child(
                Button::new("auto-device")
                    .label("Automatic selection / reconnect")
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.model.device.select(None);
                        s.model.confirmed = None;
                        cx.notify();
                    })),
            );
        for d in &self.model.status.devices {
            let path = d.path.clone();
            p = p.child(
                Button::new(SharedString::from(path.clone()))
                    .label(d.name.clone())
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.model.device.select(Some(path.clone()));
                        s.model.confirmed = None;
                        cx.notify();
                    })),
            );
        }
        let mut log = panel().child(text("Device diagnostics").text_size(px(18.)));
        let stats = &self.model.status.recovery;
        log = log
            .child(text(self.model.message.clone()).text_size(px(12.)))
            .child(
                text(format!(
                    "Session · {} ACK timeouts  ·  {} verified by readback  ·  {} retries",
                    stats.timeouts, stats.verified, stats.retries
                ))
                .text_size(px(12.)),
            )
            .child(
                text(format!(
                    "{} HID reopens  ·  {} unexpected events  ·  {} unconfirmed settings writes",
                    stats.reopens, stats.unexpected, stats.unresolved
                ))
                .text_size(px(12.)),
            );
        log = log.child(
            row()
                .child(
                    Button::new("device-open-logs")
                        .label("Open logs folder")
                        .on_click(|_, _, cx| cx.dispatch_action(&crate::tray::OpenLogs)),
                )
                .child(
                    Button::new("device-test-marker")
                        .label("Mark test step")
                        .on_click(cx.listener(|s, _, _, cx| s.mark_test(cx))),
                ),
        );
        for (i, entry) in self.model.status.log.iter().rev().take(12).enumerate() {
            log = log.child(
                text(entry.clone())
                    .id(SharedString::from(format!("log-{i}")))
                    .text_size(px(12.))
                    .text_color(rgb(MUTED)),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(p)
            .child(log)
            .into_any_element()
    }
}
