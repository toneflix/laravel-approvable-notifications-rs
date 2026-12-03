# Laravel Approvable Notifications for Rust

A [Laravel Rust](https://laravel.com/rust) package for database notifications that users interact with: friend requests, access requests, and anything else a third party approves or rejects. It's the Rust port of [toneflix/approvable-notifications](https://github.com/toneflix/laravel-approvable-notifications), with the same table, statuses, events and callbacks.

## Requirements

- Rust 1.99 or newer
- `laravel-rust` 0.1 with a database driver feature, such as `database-postgres`, `database-mysql` or `database-sqlite`

## Installation

```shell
cargo add laravel-approvable-notifications
```

Register the provider in `src/app.rs`, naming each model whose callbacks should run:

```rust
use approvable_notifications::ApprovableNotificationsServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(ApprovableNotificationsServiceProvider::new().notifiable::<User>());
    })
```

The provider registers the `approvable_notifications` migration, so `migrate` creates the table with your own migrations.

## Usage

### Sending and receiving

Implement `SendsApprovableNotifications` on models that send notifications and `HasApprovableNotifications` on models that receive them. A model with both gets `ApprovableNotifiable` for free. Models need an `i64` key.

```rust
use approvable_notifications::{HasApprovableNotifications, SendsApprovableNotifications};

impl HasApprovableNotifications for User {}
impl SendsApprovableNotifications for User {}
```

Send a notification from the sender to the recipient, with optional data and an optional actionable model:

```rust
use serde_json::json;

let notification = sender
    .send_approvable_notification(&user, "Friend request", "Taylor wants to be your friend")
    .data(json!({ "icon": "fas fa-info" }))
    .actionable(&school)
    .await?;
```

### Reading notifications

Each relationship is a query, newest first, so you can paginate it, count it or fetch it:

```rust
let notifications = user.approvable_notifications().paginate(15).await?;
let unread = user.unread_approvable_notifications().get().await?;
let approved = user.approved_approvable_notifications().count().await?;
let sent = sender.approvable_sent_notifications().get().await?;
```

The read, pending and rejected queries work the same way. Load the models a notification points to by type:

```rust
let sender = notification.notifier::<User>().await?;
let recipient = notification.notifiable::<User>().await?;
let school = notification.actionable::<School>().await?;
```

Each returns `None` when the notification points to another model type.

### Marking notifications

```rust
notification.mark_as_read().await?;
notification.mark_as_unread().await?;
notification.mark_as_approved().await?;
notification.mark_as_rejected().await?;
```

`seen()`, `pending()`, `approved()` and `rejected()` report the current state. Import `ApprovableNotificationCollection` to mark a loaded list at once:

```rust
use approvable_notifications::ApprovableNotificationCollection;

user.unread_approvable_notifications().get().await?.mark_as_read().await?;
```

To mark every matching row in one query, update the query instead. That skips the events and callbacks:

```rust
use laravel::model::update;

update!(user.unread_approvable_notifications() { read_at: laravel::now() }).await?;
```

### Events and callbacks

Creating a notification dispatches `ApprovableNotificationCreated`, and changing its status dispatches `ApprovableNotificationUpdated`. Both carry the `notification`, and both wait for any open transaction to commit.

The traits also have callbacks you can override. They run for models you named on the provider with `sender::<M>()`, `recipient::<M>()` or `notifiable::<M>()`:

```rust
impl SendsApprovableNotifications for User {
    async fn new_notification_callback(&self, notification: &Notification) -> laravel::Result<()> {
        Ok(())
    }
}

impl HasApprovableNotifications for User {
    async fn approved_notification_callback(&self, notification: &Notification) -> laravel::Result<()> {
        Ok(())
    }

    async fn rejected_notification_callback(&self, notification: &Notification) -> laravel::Result<()> {
        Ok(())
    }
}
```

## Mapping from PHP

| PHP | Rust |
| --- | --- |
| `SendsApprovableNotifications`, `HasApprovableNotifications`, `ApprovableNotifiable` traits | traits of the same names |
| `sendApprovableNotification(recipient:, title:, message:, data:, actionable:)` | `send_approvable_notification(&recipient, title, message).data(..).actionable(&model)` |
| `$user->approvableNotifications` and the unread, read, pending, approved and rejected relations | `approvable_notifications()` and friends, returning queries |
| `$notification->notifier`, `notifiable`, `actionable` | `notifier::<M>()`, `notifiable::<M>()`, `actionable::<M>()` |
| `markAsRead`, `markAsUnread`, `markAsApproved`, `markAsRejected` | `mark_as_read` and friends, on a notification or a loaded list |
| `seen`, `pending`, `approved`, `rejected` attributes | methods of the same names, plus `state()` |
| `unread()`, `read()`, `pending()`, `approved()`, `rejected()` scopes | `Notification::where_unread()` and friends |
| `ApprovableNotificationCreated`, `ApprovableNotificationUpdated` | events of the same names |

### Differences from the PHP package

- Sending to a model that doesn't implement `HasApprovableNotifications` fails to compile, so there's no `InvalidRecipientExeption`.
- The table is always `approvable_notifications`, because a Rust model's table is fixed at compile time. There's no `approvable-notifications.table_name` config and nothing to publish.
- `status` is a `smallint` rather than a `tinyint`, so it reads the same on every database, and it's included when a notification is serialized. The `seen`, `pending`, `approved` and `rejected` flags are methods rather than serialized attributes.
- Callbacks run only for model types registered on the provider, because the package has to know the Rust type to load a model from its morph name.
- The morph type columns store each model's morph name (`user` for `User`, or `#[model(morph = "..")]`) rather than a PHP class name.
- The empty `ApprovableNotifications` facade has no counterpart.

The crate's `mysql`, `postgres` and `sqlite` features turn on the matching `laravel-rust` driver. You don't need them when your application already enables a driver.

## Testing

```shell
cargo test
```

## Releasing

Bump `version` in `Cargo.toml`, then push a matching tag, such as `v0.1.0`, or publish a GitHub release for it. The release workflow checks the tag against `Cargo.toml`, runs the tests and publishes the crate to crates.io with the `CARGO_REGISTRY_TOKEN` repository secret.

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
