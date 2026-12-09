use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Clipboard {
    pub content: String,
    pub timestamp: Option<u64>,
}

impl Clipboard {
    pub async fn received_packet(
        &self,
        device: &crate::device::Device,
        event: mpsc::UnboundedSender<crate::event::ConnectionEvent>,
    ) {
        let _ = event.send(crate::event::ConnectionEvent::ClipboardReceived((
            device.device_id.clone(),
            self.content.clone(),
        )));
    }

    pub async fn received_connect_packet(
        &self,
        device: &crate::device::Device,
        event: mpsc::UnboundedSender<crate::event::ConnectionEvent>,
    ) {
        let _ = event.send(crate::event::ConnectionEvent::ClipboardConnectReceived {
            device_id: device.device_id.clone(),
            content: self.content.clone(),
            timestamp: self.timestamp,
        });
    }
}
