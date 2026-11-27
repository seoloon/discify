// SPDX-License-Identifier: GPL-3.0-only
fn main() {
    slint_build::compile("ui/widget.slint").unwrap();
    // Exe icon (Explorer, Task Manager).
    embed_resource::compile("assets/discify.rc", embed_resource::NONE).manifest_optional().unwrap();
}
