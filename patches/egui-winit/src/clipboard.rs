use raw_window_handle::RawDisplayHandle;

/// Handles interfacing with the OS clipboard.
///
/// On Linux, use arboard's X11 backend instead of creating a second Wayland
/// data device. The second device created by smithay-clipboard can receive
/// GNOME drag-and-drop events without forwarding them to winit.
///
/// If arboard cannot connect to the OS clipboard, a fallback clipboard that
/// just works within the same app is used instead.
pub struct Clipboard {
    #[cfg(all(feature = "arboard", not(target_os = "android")))]
    arboard: Option<arboard::Clipboard>,

    /// Fallback manual clipboard.
    clipboard: String,
}

impl Clipboard {
    /// Construct a new instance.
    pub fn new(_raw_display_handle: Option<RawDisplayHandle>) -> Self {
        Self {
            #[cfg(all(feature = "arboard", not(target_os = "android")))]
            arboard: init_arboard(),

            clipboard: Default::default(),
        }
    }

    pub fn get(&mut self) -> Option<String> {
        #[cfg(all(feature = "arboard", not(target_os = "android")))]
        {
            // The desktop clipboard may be unavailable briefly at startup or
            // become stale after the clipboard owner changes. Reconnect rather
            // than silently swallowing the user's paste shortcut.
            if self.arboard.is_none() {
                self.arboard = init_arboard();
            }

            let result = self
                .arboard
                .as_mut()
                .map(|clipboard| clipboard.get_text());

            if let Some(result) = result {
                match result {
                    Ok(text) => return Some(text),
                    Err(error) => {
                        log::warn!("arboard paste error: {error}; reconnecting");
                        self.arboard = init_arboard();
                        if let Some(clipboard) = self.arboard.as_mut() {
                            match clipboard.get_text() {
                                Ok(text) => return Some(text),
                                Err(retry_error) => {
                                    log::error!("arboard paste retry failed: {retry_error}");
                                }
                            }
                        }
                    }
                }
            }
        }

        Some(self.clipboard.clone())
    }

    pub fn set(&mut self, text: String) {
        // Keep the in-app copy available even if the system clipboard briefly
        // disconnects or cannot be reached.
        self.clipboard = text.clone();

        #[cfg(all(feature = "arboard", not(target_os = "android")))]
        {
            if self.arboard.is_none() {
                self.arboard = init_arboard();
            }

            let result = self
                .arboard
                .as_mut()
                .map(|clipboard| clipboard.set_text(text.clone()));

            if let Some(Err(error)) = result {
                log::warn!("arboard copy/cut error: {error}; reconnecting");
                self.arboard = init_arboard();
                if let Some(clipboard) = self.arboard.as_mut() {
                    if let Err(retry_error) = clipboard.set_text(text) {
                        log::error!("arboard copy/cut retry failed: {retry_error}");
                    }
                }
            }
        }
    }
}

#[cfg(all(feature = "arboard", not(target_os = "android")))]
fn init_arboard() -> Option<arboard::Clipboard> {
    crate::profile_function!();

    log::trace!("Initializing arboard clipboard…");
    match arboard::Clipboard::new() {
        Ok(clipboard) => Some(clipboard),
        Err(err) => {
            log::warn!("Failed to initialize arboard clipboard: {err}");
            None
        }
    }
}
