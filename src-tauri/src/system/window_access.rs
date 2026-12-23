use tauri::ipc::Invoke;
use tauri::Wry;

const MAIN_WINDOW: &str = "main";
const QUICK_NOTE_WINDOW: &str = "capture";
const QUICK_NOTE_COMMANDS: [&str; 3] = ["cloud_saved_accounts", "cloud_create_document", "save_quick_note"];

fn is_allowed(window: &str, command: &str) -> bool {
    match window {
        MAIN_WINDOW => true,
        QUICK_NOTE_WINDOW => QUICK_NOTE_COMMANDS.contains(&command),
        _ => false,
    }
}

pub fn limited(handler: impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static) -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static {
    move |invoke| {
        if is_allowed(invoke.message.webview_ref().label(), invoke.message.command()) {
            return handler(invoke);
        }
        invoke.resolver.reject("This window cannot do that");
        true
    }
}

#[cfg(test)]
mod tests {
    use super::is_allowed;

    #[test]
    fn small_windows_can_only_use_their_own_commands() {
        assert!(is_allowed("main", "get_settings"));
        assert!(is_allowed("capture", "save_quick_note"));
        for window in ["capture", "preview", "audience"] {
            assert!(!is_allowed(window, "get_settings"), "{window}");
            assert!(!is_allowed(window, "delete_entry"), "{window}");
        }
    }
}
