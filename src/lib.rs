//! A Laravel Rust package for database notifications that users approve or reject, such as
//! friend or access requests.
//!
//! This is the Rust port of [`toneflix/approvable-notifications`](https://github.com/toneflix/laravel-approvable-notifications).
//! Register [`ApprovableNotificationsServiceProvider`], implement [`SendsApprovableNotifications`]
//! and [`HasApprovableNotifications`] on your models, then send notifications:
//!
//! ```ignore
//! use approvable_notifications::SendsApprovableNotifications;
//! use serde_json::json;
//!
//! let notification = sender
//!     .send_approvable_notification(&recipient, "Friend request", "Taylor wants to be your friend")
//!     .data(json!({ "icon": "fas fa-info" }))
//!     .await?;
//! ```

mod collection;
mod events;
mod notification;
mod provider;
mod send;
mod traits;

pub use collection::ApprovableNotificationCollection;
pub use events::{ApprovableNotificationCreated, ApprovableNotificationUpdated};
pub use notification::{Notification, Status};
pub use provider::ApprovableNotificationsServiceProvider;
pub use send::SendApprovableNotification;
pub use traits::{ApprovableNotifiable, HasApprovableNotifications, SendsApprovableNotifications};
