use crate::{logique, rencontre};
use aes_gcm::aead::OsRng;
use aes_gcm::aead::rand_core::RngCore;
use mod_api::{
    IPayloadContext, IPayloadHandler, LevelRef, PayloadBytes, PayloadHandleError, PayloadId,
    ServerHost,
};
use std::collections::HashMap;
use std::net::{SocketAddr, UdpSocket};
use std::sync::{Arc, LazyLock, Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant};
use voice_chat::buf::{Reader, Writer};
use voice_chat::crypt::Crypt;

const CANAUX: [&str; 15] = [
    "voicechat:request_secret",
    "voicechat:secret",
    "voicechat:state",
    "voicechat:states",
    "voicechat:remove_state",
    "voicechat:update_state",
    "voicechat:client_state",
    "voicechat:add_group",
    "voicechat:remove_group",
    "voicechat:set_group",
    "voicechat:joined_group",
    "voicechat:leave_group",
    "voicechat:create_group",
    "voicechat:add_category",
    "voicechat:remove_category",
];


















#[derive(mod_api::Wire, Clone)]
pub struct VoixVersServeur {
    pub canal: String,
    pub donnees: Vec<u8>,
}

pub static VERS_SERVEUR: OnceLock<mod_api::ToServer<VoixVersServeur>> = OnceLock::new();

fn envoyer(host: &mut dyn mod_api::ClientHost, canal: &str, donnees: Vec<u8>) -> bool {
    VERS_SERVEUR.get().is_some_and(|jeton| {
        jeton
            .send(
                host,
                &VoixVersServeur {
                    canal: canal.to_string(),
                    donnees,
                },
            )
            .is_ok()
    })
}


pub fn recevoir_relais(_: VoixVersServeur, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}

struct DemandeSecret;

impl IPayloadHandler for DemandeSecret {
    fn handle(
        &self,
        _: PayloadBytes,
        _: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        Ok(())
    }
}

pub fn enregistrer(vue: &mut mod_api::PayloadRegistrar<'_>) {
    let jeton = vue.play_to_server_typed::<VoixVersServeur>(
        PayloadId("hystoria:voix".into()),
        recevoir_relais,
    );
    let _ = VERS_SERVEUR.set(jeton);
    let _ = voice_chat::ENVOI.set(envoyer);
    for canal in CANAUX {
        let gestion: Option<Arc<dyn IPayloadHandler>> = (canal == "voicechat:request_secret")
            .then(|| Arc::new(DemandeSecret) as Arc<dyn IPayloadHandler>);
        vue.play_raw(PayloadId(canal.into()), gestion);
    }
}
