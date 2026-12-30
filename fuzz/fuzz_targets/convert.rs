#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|input: &[u8]| {
    let _ = laravel_rust_html_to_text_core::Options::default().convert(input);
});
