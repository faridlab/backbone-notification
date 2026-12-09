// This directory's extension (hand-written; ADR-0031). The generated mod.rs (lib.rs for
// src/) pulls it in with include!, so its lines resolve against this directory.

// The hand-written repositories (declared `user_owned`): the generated index declares nothing
// for a hand-owned file, so their declarations live here.
mod notification_repository;
mod notification_template_repository;
pub use notification_repository::NotificationRepository;
pub use notification_template_repository::NotificationTemplateRepository;

// The hand-written notification SQL's parameter/projection types (see both repositories, declared
// `user_owned` in metaphor.codegen.yaml).
pub use notification_repository::{DeliveredRow, NewNotificationRow, PendingNotificationRow};
pub use notification_template_repository::{ActiveTemplateRow, NewTemplateRow};
