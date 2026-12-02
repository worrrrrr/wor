//! In-process event fan-out for interface subscriptions.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, PoisonError};

use wor_models::AppEvent;

/// Broadcasts application events to every subscribed interface.
#[derive(Default)]
pub(crate) struct EventBus {
    senders: Mutex<Vec<Sender<AppEvent>>>,
}

impl EventBus {
    /// Subscribe to future events. The returned receiver sees events published
    /// after this call.
    pub(crate) fn subscribe(&self) -> Receiver<AppEvent> {
        let (sender, receiver) = channel();
        self.lock().push(sender);
        receiver
    }

    /// Publish one event, dropping subscribers whose receiver is gone.
    pub(crate) fn publish(&self, event: AppEvent) {
        let mut senders = self.lock();
        senders.retain(|sender| sender.send(event.clone()).is_ok());
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<Sender<AppEvent>>> {
        self.senders.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
