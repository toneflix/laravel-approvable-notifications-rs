use laravel::event::Event;

use crate::Notification;

/// Dispatched after a notification is created.
#[derive(Clone, Debug, Event)]
pub struct ApprovableNotificationCreated {
    pub notification: Notification,
}

/// Dispatched after a notification's status changes.
#[derive(Clone, Debug, Event)]
pub struct ApprovableNotificationUpdated {
    pub notification: Notification,
}
