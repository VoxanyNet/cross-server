use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub enum NetworkPacket {
    Disconnect
}

