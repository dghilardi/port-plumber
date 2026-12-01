use http_body_util::BodyExt;
use hyper::Uri;
use hyper::body::Body;
use hyper_util::client::legacy::{Client, connect::Connect};
use std::error::Error as StdError;
use anyhow::bail;
use serde::de::DeserializeOwned;

pub struct SimpleRest<C, B> {
    client: Client<C, B>,
}

impl<C, B> From<Client<C, B>> for SimpleRest<C, B> {
    fn from(value: Client<C, B>) -> Self {
        Self {
            client: value,
        }
    }
}

impl <C, B> SimpleRest<C, B>
    where
        C: Connect + Clone + Send + Sync + 'static,
        B: Body + Send + Unpin + 'static,
        B::Data: Send,
        B::Error: Into<Box<dyn StdError + Send + Sync>>,
{
    pub async fn get<U, Res>(&self, url: U) -> anyhow::Result<Res>
    where
        B: Default,
        U: Into<Uri>,
        Res: DeserializeOwned,
    {
        let res = self.client.get(url.into()).await?;
        if !res.status().is_success() {
            bail!("Response error")
        }
        let res_body = res.into_body().collect().await?.to_bytes();
        let parsed_res = serde_json::from_slice(&res_body)?;
        Ok(parsed_res)
    }
}
