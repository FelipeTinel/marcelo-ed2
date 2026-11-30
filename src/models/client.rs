use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Client {
    pub id: u64,
    #[serde(alias = "nome")]
    pub name: String,
    pub email: String,
    pub esim: String,
    pub pacote: u32,
    #[serde(default = "default_status")]
    pub status: String,
}

fn default_status() -> String {
    "ativo".to_string()
}

impl Client {
    pub fn new(
        id: u64,
        name: String,
        email: String,
        esim: String,
        pacote: u32,
        status: String,
    ) -> Self {
        Self {
            id,
            name,
            email,
            esim,
            pacote,
            status,
        }
    }
}
