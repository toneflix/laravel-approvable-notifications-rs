use std::future::{Future, IntoFuture};
use std::pin::Pin;

use laravel::model::{Model, create};
use serde_json::{Value, json};

use crate::notification::{Notification, key_of};

type Morph = (&'static str, i64);

/// A notification being sent. Await it to store it.
#[must_use = "a notification is only sent when awaited"]
pub struct SendApprovableNotification {
    notifier: Morph,
    notifiable: Morph,
    title: String,
    message: String,
    data: Value,
    actionable: Option<Morph>,
}

impl SendApprovableNotification {
    pub(crate) fn new(notifier: Morph, notifiable: Morph, title: String, message: String) -> Self {
        Self {
            notifier,
            notifiable,
            title,
            message,
            data: json!({}),
            actionable: None,
        }
    }

    /// Extra data to store with the notification.
    pub fn data(mut self, data: impl Into<Value>) -> Self {
        self.data = data.into();
        self
    }

    /// A model to reference from the notification.
    pub fn actionable<M: Model<Key = i64>>(mut self, actionable: &M) -> Self {
        self.actionable = Some((M::META.morph, key_of(actionable)));
        self
    }

    async fn send(self) -> laravel::Result<Notification> {
        let (actionable_type, actionable_id) = self.actionable.unzip();

        create!(Notification {
            notifier_type: self.notifier.0,
            notifier_id: self.notifier.1,
            notifiable_type: self.notifiable.0,
            notifiable_id: self.notifiable.1,
            actionable_type: actionable_type.map(str::to_owned),
            actionable_id,
            title: self.title,
            message: self.message,
            data: self.data,
        })
        .await
    }
}

impl IntoFuture for SendApprovableNotification {
    type Output = laravel::Result<Notification>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}
