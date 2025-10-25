use sea_orm::entity::prelude::*;

use crate::entity::{comment, post};

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "user")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,

    #[sea_orm(unique)]
    pub name: String,

    #[sea_orm(has_many)]
    pub posts: HasMany<post::Entity>,

    #[sea_orm(has_many)]
    pub comments: HasMany<comment::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
