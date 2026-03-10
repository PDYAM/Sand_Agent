//! Redis连接管理

use anyhow::Result;
use redis::Client;

pub struct RedisManager {
    client: Client,
}

impl RedisManager {
    pub fn new(url: &str) -> Result<Self> {
        let client = Client::open(url)?;
        Ok(Self { client })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }
}
