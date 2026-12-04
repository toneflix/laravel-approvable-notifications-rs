use laravel::db::{self, Condition};
use laravel::model::{Model, ModelList, model, update};
use laravel::time::Timestamp;
use serde_json::Value;

/// The state of the action a notification asks its recipient to approve or reject.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Rejected = 0,
    Pending = 1,
    Approved = 2,
}

impl Status {
    /// The value the `status` column stores for this state.
    pub const fn value(self) -> i16 {
        self as i16
    }

    /// The state stored as `value`, treating unknown values as pending.
    pub const fn from_value(value: i16) -> Self {
        match value {
            0 => Self::Rejected,
            2 => Self::Approved,
            _ => Self::Pending,
        }
    }
}

/// A notification stored in the `approvable_notifications` table.
#[model(table = "approvable_notifications")]
pub struct Notification {
    pub id: i64,
    #[serde(skip)]
    pub notifier_type: Option<String>,
    #[serde(skip)]
    pub notifier_id: Option<i64>,
    #[serde(skip)]
    pub notifiable_type: Option<String>,
    #[serde(skip)]
    pub notifiable_id: Option<i64>,
    #[serde(skip)]
    pub actionable_type: Option<String>,
    #[serde(skip)]
    pub actionable_id: Option<i64>,
    pub title: Option<String>,
    pub message: Option<String>,
    pub data: Option<Value>,
    #[default]
    pub status: i16,
    pub read_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl Notification {
    /// Matches notifications received by `model`.
    pub fn received_by<M: Model<Key = i64>>(model: &M) -> Condition {
        Self::notifiable_type.eq(M::META.morph) & Self::notifiable_id.eq(key_of(model))
    }

    /// Matches notifications sent by `model`.
    pub fn sent_by<M: Model<Key = i64>>(model: &M) -> Condition {
        Self::notifier_type.eq(M::META.morph) & Self::notifier_id.eq(key_of(model))
    }

    /// Matches notifications that reference `model` as their actionable.
    pub fn acting_on<M: Model<Key = i64>>(model: &M) -> Condition {
        Self::actionable_type.eq(M::META.morph) & Self::actionable_id.eq(key_of(model))
    }

    /// Matches unread notifications.
    pub fn where_unread() -> Condition {
        Self::read_at.is_null()
    }

    /// Matches read notifications.
    pub fn where_read() -> Condition {
        Self::read_at.is_not_null()
    }

    /// Matches pending notifications.
    pub fn where_pending() -> Condition {
        Self::status.eq(Status::Pending.value())
    }

    /// Matches approved notifications.
    pub fn where_approved() -> Condition {
        Self::status.eq(Status::Approved.value())
    }

    /// Matches rejected notifications.
    pub fn where_rejected() -> Condition {
        Self::status.eq(Status::Rejected.value())
    }

    /// The notification's status.
    pub fn state(&self) -> Status {
        Status::from_value(self.status)
    }

    /// Whether the notification has been read.
    pub fn seen(&self) -> bool {
        self.read_at.is_some()
    }

    /// Whether the notification is still waiting for a decision.
    pub fn pending(&self) -> bool {
        self.state() == Status::Pending
    }

    /// Whether the notification has been approved.
    pub fn approved(&self) -> bool {
        self.state() == Status::Approved
    }

    /// Whether the notification has been rejected.
    pub fn rejected(&self) -> bool {
        self.state() == Status::Rejected
    }

    /// The model that sent the notification, when it is an `M`.
    pub async fn notifier<M: Model<Key = i64>>(&self) -> laravel::Result<Option<M>> {
        find_morphed(&self.notifier_type, self.notifier_id).await
    }

    /// The model that received the notification, when it is an `M`.
    pub async fn notifiable<M: Model<Key = i64>>(&self) -> laravel::Result<Option<M>> {
        find_morphed(&self.notifiable_type, self.notifiable_id).await
    }

    /// The model the notification references, when it is an `M`.
    pub async fn actionable<M: Model<Key = i64>>(&self) -> laravel::Result<Option<M>> {
        find_morphed(&self.actionable_type, self.actionable_id).await
    }

    /// Marks the notification as read.
    pub async fn mark_as_read(&mut self) -> laravel::Result<()> {
        update!(self {
            read_at: laravel::now()
        })
        .await
    }

    /// Marks the notification as unread.
    pub async fn mark_as_unread(&mut self) -> laravel::Result<()> {
        update!(self {
            read_at: None::<Timestamp>
        })
        .await
    }

    /// Approves the notification's associated action.
    pub async fn mark_as_approved(&mut self) -> laravel::Result<()> {
        self.mark_as(Status::Approved).await
    }

    /// Rejects the notification's associated action.
    pub async fn mark_as_rejected(&mut self) -> laravel::Result<()> {
        self.mark_as(Status::Rejected).await
    }

    /// Sets the notification's status.
    pub async fn mark_as(&mut self, status: Status) -> laravel::Result<()> {
        update!(self {
            status: status.value()
        })
        .await
    }
}

pub(crate) fn key_of<M: Model<Key = i64>>(model: &M) -> i64 {
    std::slice::from_ref(model).keys()[0]
}

async fn find_morphed<M: Model<Key = i64>>(
    morph: &Option<String>,
    id: Option<i64>,
) -> laravel::Result<Option<M>> {
    match (morph.as_deref(), id) {
        (Some(morph), Some(id)) if morph == M::META.morph => find::<M>(id).await,
        _ => Ok(None),
    }
}

pub(crate) async fn find<M: Model<Key = i64>>(id: i64) -> laravel::Result<Option<M>> {
    let mut query = db::table(M::META.table);

    if let Some(connection) = M::META.connection {
        query = query.connection(connection);
    }

    query.filter(M::META.key.eq(id)).first::<M>().await
}
