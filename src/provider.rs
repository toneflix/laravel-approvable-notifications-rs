use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use laravel::container::Registrar;
use laravel::event::Event;
use laravel::foundation::ServiceProvider;
use laravel::model::{Created, Updated};

use crate::events::{ApprovableNotificationCreated, ApprovableNotificationUpdated};
use crate::{HasApprovableNotifications, Notification, SendsApprovableNotifications, Status};

laravel::db::migrations!(fn migrations = "database/migrations");

type Callback = Arc<
    dyn Fn(Notification) -> Pin<Box<dyn Future<Output = laravel::Result<()>> + Send>> + Send + Sync,
>;

/// The callbacks to run for each model type, keyed by morph name.
#[derive(Clone, Default)]
struct Callbacks {
    created: HashMap<&'static str, Callback>,
    approved: HashMap<&'static str, Callback>,
    rejected: HashMap<&'static str, Callback>,
}

impl Callbacks {
    async fn run(
        callbacks: &HashMap<&'static str, Callback>,
        morph: Option<&str>,
        notification: &Notification,
    ) -> laravel::Result<()> {
        match morph.and_then(|morph| callbacks.get(morph)) {
            Some(callback) => callback(notification.clone()).await,
            None => Ok(()),
        }
    }

    async fn created(&self, notification: &Notification) -> laravel::Result<()> {
        ApprovableNotificationCreated {
            notification: notification.clone(),
        }
        .dispatch()
        .await?;

        Self::run(
            &self.created,
            notification.notifier_type.as_deref(),
            notification,
        )
        .await
    }

    async fn updated(&self, notification: &Notification) -> laravel::Result<()> {
        ApprovableNotificationUpdated {
            notification: notification.clone(),
        }
        .dispatch()
        .await?;

        let callbacks = match notification.state() {
            Status::Approved => &self.approved,
            Status::Rejected => &self.rejected,
            Status::Pending => return Ok(()),
        };

        Self::run(
            callbacks,
            notification.notifiable_type.as_deref(),
            notification,
        )
        .await
    }
}

/// Registers the notifications migration and the listeners that dispatch the package events
/// and run the model callbacks.
///
/// Name each model whose callbacks should run with [`sender`](Self::sender) and
/// [`recipient`](Self::recipient).
#[derive(Clone, Default)]
pub struct ApprovableNotificationsServiceProvider {
    callbacks: Callbacks,
}

impl ApprovableNotificationsServiceProvider {
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs `M::new_notification_callback` when an `M` sends a notification.
    #[must_use]
    pub fn sender<M: SendsApprovableNotifications>(mut self) -> Self {
        let callback: Callback = Arc::new(|notification: Notification| {
            Box::pin(async move {
                match notification.notifier::<M>().await? {
                    Some(sender) => sender.new_notification_callback(&notification).await,
                    None => Ok(()),
                }
            })
        });

        self.callbacks.created.insert(M::META.morph, callback);
        self
    }

    /// Runs `M::approved_notification_callback` and `M::rejected_notification_callback` when an
    /// `M`'s notification is approved or rejected.
    #[must_use]
    pub fn recipient<M: HasApprovableNotifications>(mut self) -> Self {
        let approved: Callback = Arc::new(|notification: Notification| {
            Box::pin(async move {
                match notification.notifiable::<M>().await? {
                    Some(recipient) => {
                        recipient
                            .approved_notification_callback(&notification)
                            .await
                    }
                    None => Ok(()),
                }
            })
        });

        let rejected: Callback = Arc::new(|notification: Notification| {
            Box::pin(async move {
                match notification.notifiable::<M>().await? {
                    Some(recipient) => {
                        recipient
                            .rejected_notification_callback(&notification)
                            .await
                    }
                    None => Ok(()),
                }
            })
        });

        self.callbacks.approved.insert(M::META.morph, approved);
        self.callbacks.rejected.insert(M::META.morph, rejected);
        self
    }

    /// Does both [`sender`](Self::sender) and [`recipient`](Self::recipient) for `M`.
    #[must_use]
    pub fn notifiable<M: HasApprovableNotifications + SendsApprovableNotifications>(self) -> Self {
        self.sender::<M>().recipient::<M>()
    }
}

impl ServiceProvider for ApprovableNotificationsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());

        let created = Arc::new(self.callbacks.clone());
        let updated = created.clone();

        app.events()
            .listen(move |event: Event<Created<Notification>>| {
                let callbacks = created.clone();

                async move { callbacks.created(&event.model).await }
            })
            .listen(move |event: Event<Updated<Notification>>| {
                let callbacks = updated.clone();

                async move {
                    if !event.changes.has(Notification::status) {
                        return Ok(());
                    }

                    callbacks.updated(&event.model).await
                }
            });
    }
}
