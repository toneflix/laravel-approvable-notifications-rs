#![allow(dead_code)]

use std::sync::Mutex;

use approvable_notifications::{
    ApprovableNotificationsServiceProvider, HasApprovableNotifications, Notification,
    SendsApprovableNotifications,
};
use laravel::foundation::ApplicationBuilder;
use laravel::model::{create, model};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

/// The callbacks that ran, as the callback's name and the notification's title.
pub static CALLBACKS: Mutex<Vec<(&'static str, String)>> = Mutex::new(Vec::new());

#[model]
pub struct User {
    pub id: i64,
    pub name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl HasApprovableNotifications for User {
    async fn approved_notification_callback(
        &self,
        notification: &Notification,
    ) -> laravel::Result<()> {
        CALLBACKS
            .lock()
            .unwrap()
            .push(("approved", notification.title.clone().unwrap_or_default()));

        Ok(())
    }

    async fn rejected_notification_callback(
        &self,
        notification: &Notification,
    ) -> laravel::Result<()> {
        CALLBACKS
            .lock()
            .unwrap()
            .push(("rejected", notification.title.clone().unwrap_or_default()));

        Ok(())
    }
}

impl SendsApprovableNotifications for User {
    async fn new_notification_callback(&self, notification: &Notification) -> laravel::Result<()> {
        CALLBACKS
            .lock()
            .unwrap()
            .push(("created", notification.title.clone().unwrap_or_default()));

        Ok(())
    }
}

#[model]
pub struct School {
    pub id: i64,
    pub name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

laravel::db::migrations!(fn migrations = "tests/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", "sqlite::memory:")
        .with_providers(|providers| {
            providers.add(ApprovableNotificationsServiceProvider::new().notifiable::<User>());
        })
        .with_migrations(migrations())
        .refresh_database()
}

pub fn create() -> Application {
    configure().create()
}

pub async fn user(name: &str) -> laravel::Result<User> {
    create!(User { name }).await
}

pub fn ran(callback: &'static str, title: &str) -> bool {
    CALLBACKS
        .lock()
        .unwrap()
        .contains(&(callback, title.to_owned()))
}
