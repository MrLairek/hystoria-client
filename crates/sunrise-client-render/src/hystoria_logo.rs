pub const SPRITE: &str = "hystoria:gui/logo";
const PNG: &[u8] =
    include_bytes!("../../sunrise-client/assets/sunrise/textures/gui/hystoria_logo.png");

pub fn image() -> std::iter::Once<(String, u32, u32, Vec<u8>)> {
    let (width, height, rgba) =
        crate::hud::decode_bytes(PNG).expect("le logo d'Hystoria est un PNG");
    std::iter::once((SPRITE.to_owned(), width, height, rgba))
}
