mod common;

use approvable_notifications::{
    ApprovableNotificationCollection, ApprovableNotificationCreated, ApprovableNotificationUpdated,
    HasApprovableNotifications, Notification, SendsApprovableNotifications, Status,
};
use common::{School, User, ran, user};
use laravel::event;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test(app = common::create)]
async fn can_send_notifications(_app: Application) -> laravel::Result<()> {
    let recipient = user("Recipient").await?;
    let sender = user("Sender").await?;

    let notification = sender
        .send_approvable_notification(&recipient, "Friend request", "Sender wants to be friends")
        .data(json!({ "icon": "fas fa-info" }))
        .await?;

    assert_eq!(notification.data.as_ref().unwrap()["icon"], "fas fa-info");
    assert_eq!(notification.title.as_deref(), Some("Friend request"));
    assert!(notification.pending());
    assert!(!notification.seen());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn data_defaults_to_an_empty_object(_app: Application) -> laravel::Result<()> {
    let recipient = user("Recipient").await?;
    let sender = user("Sender").await?;

    let notification = sender
        .send_approvable_notification(&recipient, "Title", "Message")
        .await?;

    assert_eq!(notification.data, Some(json!({})));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn can_send_notifications_with_actionables(_app: Application) -> laravel::Result<()> {
    let recipient = user("Recipient").await?;
    let sender = user("Sender").await?;
    let actionable = create!(School {
        name: "Toneflix Academy"
    })
    .await?;

    let notification = sender
        .send_approvable_notification(&recipient, "Access request", "Approve access")
        .actionable(&actionable)
        .await?;

    let school = notification.actionable::<School>().await?.unwrap();

    assert_eq!(school.id, actionable.id);
    assert!(notification.actionable::<User>().await?.is_none());
    assert_eq!(
        notification.notifier::<User>().await?.unwrap().id,
        sender.id
    );
    assert_eq!(
        notification.notifiable::<User>().await?.unwrap().id,
        recipient.id
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn can_approve_reject_and_read_notifications(_app: Application) -> laravel::Result<()> {
    let recipient = user("Recipient").await?;
    let sender = user("Sender").await?;

    let mut notification = sender
        .send_approvable_notification(&recipient, "Title", "Message")
        .await?;

    notification.mark_as_rejected().await?;
    assert!(notification.rejected());

    notification.mark_as_approved().await?;
    assert!(notification.approved());
    assert_eq!(notification.state(), Status::Approved);

    notification.mark_as_read().await?;
    assert!(notification.seen());

    notification.mark_as_unread().await?;
    assert!(!notification.seen());

    let stored = Notification::find_or_fail(notification.id).await?;

    assert!(stored.approved());
    assert!(!stored.seen());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn can_batch_mark_notifications(_app: Application) -> laravel::Result<()> {
    let recipient = user("Recipient").await?;
    let sender = user("Sender").await?;

    for _ in 0..5 {
        sender
            .send_approvable_notification(&recipient, "Title", "Message")
            .await?;
    }

    let mut notifications = recipient.approvable_notifications().get().await?;

    notifications.mark_as_approved().await?;
    assert_eq!(
        recipient
            .approved_approvable_notifications()
            .count()
            .await?,
        5
    );

    notifications.mark_as_rejected().await?;
    assert_eq!(
        recipient
            .rejected_approvable_notifications()
            .count()
            .await?,
        5
    );

    notifications.mark_as_read().await?;
    assert_eq!(recipient.read_approvable_notifications().count().await?, 5);

    notifications.mark_as_unread().await?;
    assert_eq!(
        recipient.unread_approvable_notifications().count().await?,
        5
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn can_access_notifications_by_state(_app: Application) -> laravel::Result<()> {
    let recipient = user("Recipient").await?;
    let sender = user("Sender").await?;
    let other = user("Other").await?;

    for status in [
        Status::Pending,
        Status::Approved,
        Status::Approved,
        Status::Rejected,
    ] {
        let mut notification = sender
            .send_approvable_notification(&recipient, "Title", "Message")
            .await?;

        notification.mark_as(status).await?;
    }

    sender
        .send_approvable_notification(&other, "Title", "Message")
        .await?;

    assert_eq!(recipient.approvable_notifications().count().await?, 4);
    assert_eq!(
        recipient.unread_approvable_notifications().count().await?,
        4
    );
    assert_eq!(recipient.read_approvable_notifications().count().await?, 0);
    assert_eq!(
        recipient.pending_approvable_notifications().count().await?,
        1
    );
    assert_eq!(
        recipient
            .approved_approvable_notifications()
            .count()
            .await?,
        2
    );
    assert_eq!(
        recipient
            .rejected_approvable_notifications()
            .count()
            .await?,
        1
    );

    assert!(
        recipient
            .approved_approvable_notifications()
            .get()
            .await?
            .iter()
            .all(Notification::approved)
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn notifications_are_listed_newest_first(_app: Application) -> laravel::Result<()> {
    let recipient = user("Recipient").await?;
    let sender = user("Sender").await?;

    let first = sender
        .send_approvable_notification(&recipient, "First", "Message")
        .await?;
    let second = sender
        .send_approvable_notification(&recipient, "Second", "Message")
        .await?;

    let keys: Vec<i64> = recipient
        .approvable_notifications()
        .pluck(Notification::id)
        .await?;

    assert_eq!(keys, vec![second.id, first.id]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_updated_event_is_dispatched(_app: Application) -> laravel::Result<()> {
    let events = event::fake().only::<ApprovableNotificationUpdated>();
    let recipient = user("Recipient").await?;
    let sender = user("Sender").await?;

    let mut notification = sender
        .send_approvable_notification(&recipient, "Title", "Message")
        .await?;

    notification.mark_as_read().await?;
    events.assert_not_dispatched::<ApprovableNotificationUpdated>();

    notification.mark_as_approved().await?;
    events.assert_dispatched_where::<ApprovableNotificationUpdated>(|event| {
        event.notification.approved()
    });

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_created_event_is_dispatched(_app: Application) -> laravel::Result<()> {
    let events = event::fake().only::<ApprovableNotificationCreated>();
    let recipient = user("Recipient").await?;
    let sender = user("Sender").await?;

    sender
        .send_approvable_notification(&recipient, "Title", "Message")
        .await?;

    events.assert_dispatched_where::<ApprovableNotificationCreated>(|event| {
        !event.notification.seen()
    });

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_model_callbacks_run(_app: Application) -> laravel::Result<()> {
    let recipient = user("Recipient").await?;
    let sender = user("Sender").await?;

    let mut approved = sender
        .send_approvable_notification(&recipient, "Callback approved", "Message")
        .await?;
    let mut rejected = sender
        .send_approvable_notification(&recipient, "Callback rejected", "Message")
        .await?;

    approved.mark_as_approved().await?;
    rejected.mark_as_rejected().await?;

    assert!(ran("created", "Callback approved"));
    assert!(ran("created", "Callback rejected"));
    assert!(ran("approved", "Callback approved"));
    assert!(ran("rejected", "Callback rejected"));
    assert!(!ran("rejected", "Callback approved"));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn can_read_notification_relations_from_the_sender_and_the_actionable(
    _app: Application,
) -> laravel::Result<()> {
    let recipient = user("Recipient").await?;
    let sender = user("Sender").await?;
    let actionable = user("Actionable").await?;

    let notification = sender
        .send_approvable_notification(&recipient, "Title", "Message")
        .actionable(&actionable)
        .await?;

    let sent = sender
        .approvable_sent_notifications()
        .first()
        .await?
        .unwrap();

    assert_eq!(sent.id, notification.id);
    assert_eq!(
        sender.approvable_notifier().await?.unwrap().id,
        notification.id
    );
    assert_eq!(
        actionable
            .approvable_notification_actionable()
            .await?
            .unwrap()
            .id,
        notification.id
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn serialization_hides_the_morph_columns(_app: Application) -> laravel::Result<()> {
    let recipient = user("Recipient").await?;
    let sender = user("Sender").await?;

    let notification = sender
        .send_approvable_notification(&recipient, "Title", "Message")
        .await?;
    let json = serde_json::to_value(&notification)?;

    assert_eq!(json["title"], "Title");
    assert!(json.get("notifier_id").is_none());
    assert!(json.get("notifiable_type").is_none());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_relation_query_marks_every_row_at_once(_app: Application) -> laravel::Result<()> {
    let recipient = user("Recipient").await?;
    let sender = user("Sender").await?;

    for _ in 0..3 {
        sender
            .send_approvable_notification(&recipient, "Title", "Message")
            .await?;
    }

    let marked =
        update!(recipient.unread_approvable_notifications() { read_at: laravel::now() }).await?;

    assert_eq!(marked, 3);
    assert_eq!(
        recipient.unread_approvable_notifications().count().await?,
        0
    );

    Ok(())
}
