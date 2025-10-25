use sea_orm::entity::prelude::*;

use crate::entity::{comment, user};

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "posts")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,

    #[sea_orm(has_one)]
    pub user: HasOne<user::Entity>,

    pub title: String,

    pub contents: String,

    #[sea_orm(has_many)]
    pub comments: HasMany<comment::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
