// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    voxxa_lib::transcription::gpu::answer_check();
    voxxa_lib::run()
}
