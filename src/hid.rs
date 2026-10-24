use std::thread::sleep;
use std::time::Duration;

#[derive(Clone, Copy)]
enum MouseButton {
    Left,
    Right
}

//Collection of HID control components
fn press_key(keycode: &str, modifiers: Vec<&str>, duration_ms: i32) {
    //TODO: Implement
}

fn encode_char(character: &char) -> &str {
    //TODO Implement
    return "";
}

fn type_text(text: Vec<&char>, modifiers: Vec<&str>, hold_ms: i32) {
    for c in text {
        press_key(encode_char(c), modifiers.clone(), hold_ms);
    }
}


fn mouse_move(x: i32, y: i32) {
    //TODO Implement
}

fn mouse_move_timed(x1: i32, y1: i32, x2: i32, y2: i32, duration_ms: i32) {
    let mut reg_x = x1;
    let mut reg_y = y1;
    mouse_move(x1, y1);
    for _i in 0..duration_ms {
        reg_x+=(x2-x1)/duration_ms;
        reg_y+=(y2-y1)/duration_ms;
        mouse_move(reg_x, reg_y);
        sleep(Duration::from_millis(1));
    }
    mouse_move(x2, y2);
}

fn mouse_button(button: MouseButton, state: bool) {
    //TODO Implement
    //Set specified button to that state
}

fn mouse_click(button: MouseButton, x: i32, y: i32) {
    //1. move to specified position
    mouse_move(x, y);
    //2. Click mouse
    mouse_button(button, true);
    //3. Delay a fixed time
    sleep(Duration::from_millis(10));
    //4. Release Mouse
    mouse_button(button, false);
}

fn mouse_drag(x1: i32, y1: i32, x2: i32, y2: i32, duration_ms: i32) {
    mouse_button(MouseButton::Left, true);
    mouse_move_timed(x1, y1, x2, y2, duration_ms);
    mouse_button(MouseButton::Left, false);
}
