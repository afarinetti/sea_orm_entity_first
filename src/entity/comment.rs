use sea_orm::entity::prelude::*;

use crate::entity::{post, user};

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "comments")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,

    #[sea_orm(has_one)]
    pub user: HasOne<user::Entity>,

    #[sea_orm(has_one)]
    pub post: HasOne<post::Entity>,

    pub contents: String,
}

impl ActiveModelBehavior for ActiveModel {}
