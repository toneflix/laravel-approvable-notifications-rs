use std::future::Future;

use crate::{Notification, Status};

/// Marks every notification in a loaded list.
pub trait ApprovableNotificationCollection {
    /// Marks every notification as read.
    fn mark_as_read(&mut self) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Marks every notification as unread.
    fn mark_as_unread(&mut self) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Approves every notification.
    fn mark_as_approved(&mut self) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Rejects every notification.
    fn mark_as_rejected(&mut self) -> impl Future<Output = laravel::Result<()>> + Send;
}

impl ApprovableNotificationCollection for [Notification] {
    async fn mark_as_read(&mut self) -> laravel::Result<()> {
        for notification in self {
            notification.mark_as_read().await?;
        }

        Ok(())
    }

    async fn mark_as_unread(&mut self) -> laravel::Result<()> {
        for notification in self {
            notification.mark_as_unread().await?;
        }

        Ok(())
    }

    async fn mark_as_approved(&mut self) -> laravel::Result<()> {
        for notification in self {
            notification.mark_as(Status::Approved).await?;
        }

        Ok(())
    }

    async fn mark_as_rejected(&mut self) -> laravel::Result<()> {
        for notification in self {
            notification.mark_as(Status::Rejected).await?;
        }

        Ok(())
    }
}
