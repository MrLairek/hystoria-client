use crate::engine as vc;
use mod_api::{ClientHost, Flow, Hooks, KeyRegistration, ModKeyMappingRef, Registrar, RegistrationContext};

#[allow(dead_code)]
#[derive(Default)]
pub struct VoiceChat;

#[mod_api::sunrise_mod]
impl Hooks for VoiceChat {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for (name, what, default) in vc::HOTKEYS {
            r.register_key_mapping(KeyRegistration::new(name, default).label(what));
        }
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut mod_api::ClientTickPreEvent) {
        config::ensure_loaded(&*host);
        if let Some(language) = host.client_session().client_language() {
            vc::set_language(&language);
        }
        let Some(address) = host
            .client_session()
            .client_server()
            .filter(|_| host.on(vc::ID))
            .map(|s| s.address.unwrap_or_default().to_owned())
        else {
            vc::tick(None, &|_| None);
            config::save(host);
            return;
        };

        vc::key(vc::Key::PushToTalk, down(&*host, vc::KEY_PTT));
        vc::key(vc::Key::Whisper, down(&*host, vc::KEY_WHISPER));
        vc::key(vc::Key::Shout, down(&*host, vc::KEY_SHOUT));
        if click(host, vc::KEY_MUTE) {
            vc::key(vc::Key::Mute, true);
        }
        if click(host, vc::KEY_DISABLE) {
            vc::key(vc::Key::Disable, true);
        }
        if click(host, vc::KEY_MENU) {
            let key = key_of(&*host, vc::KEY_MENU)
                .unwrap_or_else(|| vc::DEFAULT_MENU.to_owned());
            vc::menu_open(vc::key_char(&key));
            if !host.mod_screen_open(vc::ID) {
                vc::menu_sync(false);
            }
        }
        if vc::menu_take_close() {
            host.mod_screen_close(vc::ID);
        }
        vc::menu_sync(host.mod_screen() == Some(vc::ID));
        if vc::take_ui_click() {
            host.play_local_sound(&mod_api::SoundPlay::ui("minecraft:ui.button.click"), 0);
        }
        #[cfg(not(target_arch = "wasm32"))]
        crate::world::tick(host, &address);
        #[cfg(target_arch = "wasm32")]
        let _ = address;
        config::save(host);
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut mod_api::RenderGuiPostEvent<'_>) {
        if host.on(vc::ID) {
            overlay::hud(event.draw);
        }
    }

    fn render_player_post(&self, host: &dyn ClientHost, event: &mut mod_api::RenderPlayerPostEvent<'_>) {
        if !host.on(vc::ID) || event.who.local {
            return;
        }
        let mut uuid = None;
        if let Ok(Some(list)) = host.client_session().client_tab_list() {
            let _ = list.visit_entries(&mut |entry| {
                if entry.name() == event.who.name {
                    uuid = Some(entry.uuid());
                    return std::ops::ControlFlow::Break(());
                }
                std::ops::ControlFlow::Continue(())
            });
        }
        if let Some(uuid) = uuid {
            overlay::above_head(event.draw, uuid, event.player.body_yaw);
        }
    }

    fn client_player_logging_out(
        &self,
        host: &mut dyn ClientHost,
        _: &mut mod_api::ClientPlayerLoggingOutEvent,
    ) {
        vc::tick(None, &|_| None);
        config::save(host);
    }

    fn client_stopping(&self, host: &mut dyn ClientHost, _: &mut mod_api::ClientStoppingEvent) {
        vc::tick(None, &|_| None);
        config::save(host);
    }

    fn client_packet(&self, _: &mut dyn ClientHost, event: &mut mod_api::ClientPacketEvent<'_>) {
        if let Some(payload) = &event.packet.custom_payload {
            vc::payload(&payload.channel, &payload.data);
        }
    }

    fn screen_render_post(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenRenderPostEvent<'_>,
    ) {
        if host.mod_screen() != Some(vc::ID) {
            return;
        }
        let hotkeys = vc::HOTKEYS
            .iter()
            .map(|(name, what, default)| {
                let key = key_of(&*host, name)
                    .unwrap_or_else(|| default.to_string());
                (what.to_string(), vc::key_label(&key))
            })
            .collect();
        let size = event.draw.size();
        let mouse = event.screen.mouse;
        let commands = {
            let measure = |text: &str| event.draw.text_width(text);
            vc::menu_draw(size, mouse, &measure, hotkeys)
        };
        for command in commands {
            match command {
                vc::ui::Draw::Fill(rect, argb) => event.draw.fill(rect, argb),
                vc::ui::Draw::Text(text, at, rgb, shadow) => {
                    event.draw.text(&text, at, rgb | 0xFF00_0000, shadow);
                }
                vc::ui::Draw::Sprite { name, src, dst } => {
                    event.draw.sprite(name, src, dst, None);
                }
            }
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(vc::ID) {
            return Flow::Continue;
        }
        if event.button == 0 {
            vc::menu_click(event.screen.mouse);
            config::save(host);
        }
        Flow::Cancel
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(vc::ID) {
            return Flow::Continue;
        }
        if event.button == 0 {
            vc::menu_release();
            config::save(host);
        }
        Flow::Cancel
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(vc::ID) {
            return Flow::Continue;
        }
        if event.button == 0 {
            vc::menu_drag(event.screen.mouse);
        }
        Flow::Cancel
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(vc::ID) {
            return Flow::Continue;
        }
        vc::menu_scroll(event.scroll[1]);
        Flow::Cancel
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(vc::ID) {
            return Flow::Continue;
        }
        let menu = key_of(&*host, vc::KEY_MENU)
            .unwrap_or_else(|| vc::DEFAULT_MENU.to_owned());
        vc::menu_key(event.key, event.modifiers & 1 != 0, &menu);
        config::save(host);
        Flow::Cancel
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(vc::ID) {
            return Flow::Continue;
        }
        vc::menu_char(event.c);
        Flow::Cancel
    }
}

fn mapping(host: &dyn ClientHost, name: &str) -> Option<ModKeyMappingRef> {
    host.mod_key_mapping(vc::ID, name).ok()
}

fn down(host: &dyn ClientHost, name: &str) -> bool {
    mapping(host, name).is_some_and(|m| m.is_down(host) == Ok(true))
}

fn click(host: &mut dyn ClientHost, name: &str) -> bool {
    mapping(&*host, name).is_some_and(|m| m.consume_click(host) == Ok(true))
}

fn key_of(host: &dyn ClientHost, name: &str) -> Option<String> {
    let (key, _) = mapping(host, name)?.binding(host).ok()?;
    Some(key.to_owned())
}
