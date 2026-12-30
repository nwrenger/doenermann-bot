use chrono::{DateTime, NaiveDate, Utc};
use light_magic::{
    atomic::DataStore,
    table::{PrimaryKey, Table},
};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::api::{RadomCharacterResponse, IMAGE_BASE, IMAGE_EXTENSION};

#[derive(Default, Debug, Serialize, Deserialize)]
pub struct Database {
    pub birthdays: Table<Birthday>,
    pub citations: Table<Message>,
    pub collections: Table<Collection>,
    pub roll_count: u64,
}

impl DataStore for Database {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Birthday {
    pub user_id: u64,
    pub date: NaiveDate,
}

impl PrimaryKey for Birthday {
    type PrimaryKeyType = u64;

    fn primary_key(&self) -> &Self::PrimaryKeyType {
        &self.user_id
    }
}

impl Birthday {
    pub fn new(user_id: u64, date: NaiveDate) -> Self {
        Self { user_id, date }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: u64,
    pub user_id: u64,
    pub content: String,
    pub utc_timestamp: DateTime<Utc>,
}

impl PrimaryKey for Message {
    type PrimaryKeyType = u64;

    fn primary_key(&self) -> &Self::PrimaryKeyType {
        &self.id
    }
}

impl Message {
    pub fn new(id: u64, user_id: u64, content: String, utc_timestamp: DateTime<Utc>) -> Self {
        Self {
            id,
            user_id,
            content,
            utc_timestamp,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Collection {
    pub user_id: u64,
    pub characters: Vec<Character>,
}

impl PrimaryKey for Collection {
    type PrimaryKeyType = u64;

    fn primary_key(&self) -> &Self::PrimaryKeyType {
        &self.user_id
    }
}

impl Collection {
    pub fn new(user_id: u64) -> Self {
        Self {
            user_id,
            characters: vec![],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Character {
    pub mal_id: u32,
    pub name: String,
    pub goon_credits: u32,
    pub image_key: Option<String>,
}

impl PrimaryKey for Character {
    type PrimaryKeyType = u32;

    fn primary_key(&self) -> &Self::PrimaryKeyType {
        &self.mal_id
    }
}

impl From<RadomCharacterResponse> for Character {
    fn from(r: RadomCharacterResponse) -> Self {
        Self {
            mal_id: r.data.mal_id,
            name: r.data.name,
            goon_credits: r.data.favorites.unwrap_or_default(),
            image_key: r
                .data
                .images
                .webp
                .image_url
                .as_ref()
                .and_then(Self::image_key_from_url),
        }
    }
}

impl Character {
    pub fn image_url(&self) -> Option<String> {
        self.image_key
            .as_ref()
            .filter(|key| !key.is_empty())
            .map(|key| format!("{IMAGE_BASE}/{key}.{IMAGE_EXTENSION}"))
    }

    pub fn image_key_from_url(url: &Url) -> Option<String> {
        url.path()
            .strip_prefix("/images/characters/")?
            .rsplit_once('.')
            .map(|(key, _)| key.to_owned())
    }

    pub fn from_payload(payload: &str) -> Option<Self> {
        let (mal_id, payload) = payload.split_once(',')?;
        let (payload, image_key) = payload.rsplit_once(',')?;
        let (name, goon_credits) = payload.rsplit_once(',')?;

        Some(Self {
            mal_id: mal_id.parse().ok()?,
            name: name.to_string(),
            goon_credits: goon_credits.parse().ok()?,
            image_key: (!image_key.is_empty()).then(|| image_key.to_owned()),
        })
    }
}
