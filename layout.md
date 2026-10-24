## Hardware:
- USB-C:
    - single port hub:
        - hdmi
        - 1tb external usb drive
        - keyboard/mouse input spoofer
    - charger
- Power:
    - Servo actuated power button presser
    - Durable Conductive tip that can be enrolled as a fingerprint in macos


## Functions:
- macos SSH control:
    - ssh_exec(command: str, timeout: int) -> {stdout, stderr, exit_code}
    - ssh_screenshot() -> image
        - claude wants to have a `screencapture` wrapper
    - ssh_get_file(remote_path, local_path)
    - ssh_put_file(remote_path, local_path)
- m1n1 serial control:
    - serial_send(data: str) -> None
    - serial_read(timout: int) -> str
    - m1n1_proxy_cmd(cmd: str) -> str
        - if we can get m1n1 proxy mode working only
- Power control:
    - power_button_press(duration: int) -> None
    - finger_actuate(dwell_duration: int, pressure: str) -> None
- Capture control:
    - hdmi_capture_frame() -> image
    - hdmi_capture_wait_for_change(timeout: int) -> image
- Logging/session state
    - log_event(tag: str, data: dict) -> None
    - get_session_log(since: timestamp) -> list
- USB Control:
    - hid_key_press(keycode: str, modifiers: list[str], hold_ms: int)
    - hid_type_text(text: str, delay_ms: int) -> None
    - hid_mouse_click(button: str, x: int, y: int)
    - hid_mouse_drag(x1: int, y1: int, x2: int, y2: int, duration: int) -> None
- Misc:
    - is_macos() -> bool
        - work out os simply

