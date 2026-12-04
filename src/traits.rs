use std::future::Future;

use laravel::db::Builder;
use laravel::model::Model;

use crate::notification::{Notification, key_of};
use crate::send::SendApprovableNotification;

/// A model that receives approvable notifications.
pub trait HasApprovableNotifications: Model<Key = i64> {
    /// The model's notifications, newest first.
    fn approvable_notifications(&self) -> Builder<Notification> {
        Notification::query()
            .filter(Notification::received_by(self))
            .latest(Notification::created_at)
            .order_by(Notification::id.desc())
    }

    /// The model's unread notifications, newest first.
    fn unread_approvable_notifications(&self) -> Builder<Notification> {
        self.approvable_notifications()
            .filter(Notification::where_unread())
    }

    /// The model's read notifications, newest first.
    fn read_approvable_notifications(&self) -> Builder<Notification> {
        self.approvable_notifications()
            .filter(Notification::where_read())
    }

    /// The model's pending notifications, newest first.
    fn pending_approvable_notifications(&self) -> Builder<Notification> {
        self.approvable_notifications()
            .filter(Notification::where_pending())
    }

    /// The model's approved notifications, newest first.
    fn approved_approvable_notifications(&self) -> Builder<Notification> {
        self.approvable_notifications()
            .filter(Notification::where_approved())
    }

    /// The model's rejected notifications, newest first.
    fn rejected_approvable_notifications(&self) -> Builder<Notification> {
        self.approvable_notifications()
            .filter(Notification::where_rejected())
    }

    /// A notification the model sent.
    fn approvable_notifier(
        &self,
    ) -> impl Future<Output = laravel::Result<Option<Notification>>> + Send {
        Notification::query()
            .filter(Notification::sent_by(self))
            .first()
    }

    /// A notification that references the model as its actionable.
    fn approvable_notification_actionable(
        &self,
    ) -> impl Future<Output = laravel::Result<Option<Notification>>> + Send {
        Notification::query()
            .filter(Notification::acting_on(self))
            .first()
    }

    /// Runs after one of the model's notifications is approved.
    fn approved_notification_callback(
        &self,
        _notification: &Notification,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        async { Ok(()) }
    }

    /// Runs after one of the model's notifications is rejected.
    fn rejected_notification_callback(
        &self,
        _notification: &Notification,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        async { Ok(()) }
    }
}

/// A model that sends approvable notifications.
pub trait SendsApprovableNotifications: Model<Key = i64> {
    /// Starts a notification from this model to `recipient`. Await it to store it.
    fn send_approvable_notification<R: HasApprovableNotifications>(
        &self,
        recipient: &R,
        title: impl Into<String>,
        message: impl Into<String>,
    ) -> SendApprovableNotification {
        SendApprovableNotification::new(
            (Self::META.morph, key_of(self)),
            (R::META.morph, key_of(recipient)),
            title.into(),
            message.into(),
        )
    }

    /// The notifications the model sent, newest first.
    fn approvable_sent_notifications(&self) -> Builder<Notification> {
        Notification::query()
            .filter(Notification::sent_by(self))
            .latest(Notification::created_at)
            .order_by(Notification::id.desc())
    }

    /// Runs after the model sends a notification.
    fn new_notification_callback(
        &self,
        _notification: &Notification,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        async { Ok(()) }
    }
}

/// A model that both sends and receives approvable notifications.
pub trait ApprovableNotifiable: HasApprovableNotifications + SendsApprovableNotifications {}

impl<M: HasApprovableNotifications + SendsApprovableNotifications> ApprovableNotifiable for M {}
