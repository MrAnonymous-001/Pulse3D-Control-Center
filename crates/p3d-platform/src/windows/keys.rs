//! Synthetic key presses for button actions.
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VIRTUAL_KEY,
};

fn event(code: u16, up: bool) -> INPUT {
    let flags = if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(code),
                dwFlags: flags,
                ..Default::default()
            },
        },
    }
}

/// Press in order, release in reverse.
pub fn tap(codes: &[u16]) {
    let send =
        |list: Vec<INPUT>| unsafe { SendInput(&list, std::mem::size_of::<INPUT>() as i32) } as usize == list.len();
    let down = send(codes.iter().map(|c| event(*c, false)).collect());
    // Hold briefly: many games poll the keyboard once per frame.
    std::thread::sleep(std::time::Duration::from_millis(40));
    let up = send(codes.iter().rev().map(|c| event(*c, true)).collect());
    if !down || !up {
        log::warn!("Windows blocked the key press (is the target running as administrator?)");
    }
}
