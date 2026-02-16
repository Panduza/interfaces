use crate::hello::HelloPayload;
use crate::payloads::InterfaceStatus;
use panduza_helpers::PzaMqttClient;
use std::{fmt::Debug, sync::Arc};
use tokio::sync::broadcast;
use tokio::sync::broadcast::Receiver as BroadcastReceiver;
use tokio::sync::broadcast::Sender as BroadcastSender;
use tokio::sync::Mutex;

#[derive(Debug, Clone)]
pub enum HeartbeatEvent {
    InstanceDied,
    InstanceStatusUpdated(HelloPayload),
}

pub struct HeartbeatClient {
    mqtt_client: PzaMqttClient,
    receiver_2: BroadcastReceiver<Arc<HelloPayload>>,
    event_channel: BroadcastSender<HeartbeatEvent>,
    /// Thread-safe storage of the last heartbeat event sent
    last_event: Arc<Mutex<Option<HeartbeatEvent>>>,
}

impl Clone for HeartbeatClient {
    fn clone(&self) -> Self {
        Self {
            mqtt_client: self.mqtt_client.clone(),
            receiver_2: self.receiver_2.resubscribe(),
            event_channel: self.event_channel.clone(),
            last_event: self.last_event.clone(),
        }
    }
}

impl HeartbeatClient {
    /// Creates a new HeartbeatClient instance.
    pub fn new(
        mqtt_client: PzaMqttClient,
        receiver_2: BroadcastReceiver<Arc<HelloPayload>>,
    ) -> Self {
        let (tx, _rx) = broadcast::channel(16);
        let last_event = Arc::new(Mutex::new(None));

        tokio::spawn({
            let main_receiver = receiver_2.resubscribe();
            let tx = tx.clone();
            let last_event = last_event.clone();
            async move {
                let mut main_receiver = main_receiver;
                let mut previous_status: Option<InterfaceStatus> = None;
                let mut heartbeat_timeout =
                    tokio::time::interval(tokio::time::Duration::from_secs(5));
                let mut message_received = false;

                loop {
                    tokio::select! {
                        // Check for timeout - if no message received in 5 seconds, instance is dead
                        _ = heartbeat_timeout.tick() => {
                            if !message_received {
                                let event = HeartbeatEvent::InstanceDied;
                                let _ = tx.send(event.clone());
                                *last_event.lock().await = Some(event);
                                previous_status = None;
                            }
                            message_received = false;
                        }

                        // Receive messages from the instance
                        result = main_receiver.recv() => {
                            match result {
                                Ok(payload) => {
                                    message_received = true;

                                    // Only send event if status has changed
                                    if previous_status.as_ref() != Some(&payload.status) {
                                        let event = match payload.status {
                                            InterfaceStatus::Panicking => {
                                                HeartbeatEvent::InstanceDied
                                            }
                                            _ => {
                                                HeartbeatEvent::InstanceStatusUpdated(
                                                    (*payload).clone(),
                                                )
                                            }
                                        };
                                        let _ = tx.send(event.clone());
                                        *last_event.lock().await = Some(event);
                                        previous_status = Some(payload.status.clone());
                                    }
                                }
                                Err(_) => {
                                    // Receiver channel closed, exit the loop
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        });

        Self {
            mqtt_client,
            receiver_2,
            event_channel: tx,
            last_event,
        }
    }

    pub fn subscribe_full_stream(&mut self) -> BroadcastReceiver<Arc<HelloPayload>> {
        self.receiver_2.resubscribe()
    }

    pub fn subscribe_events(&self) -> BroadcastReceiver<HeartbeatEvent> {
        self.event_channel.subscribe()
    }

    /// Get a copy of the last heartbeat event that was sent.
    /// Returns `None` if no event has been sent yet.
    pub async fn last_event(&self) -> Option<HeartbeatEvent> {
        self.last_event.lock().await.clone()
    }
}
