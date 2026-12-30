#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|input: &[u8]| {
    if let Some((&flags, data)) = input.split_first() {
        let mut options = laravel_rust_html_to_text_core::Options::from(flags & 1 != 0);
        options.drop_links = flags & 2 != 0;
        options.char_set = ["UTF-8", "windows-1252", "UTF-8,windows-1252", "auto"][usize::from(flags >> 6)].into();
        let _ = options.convert(data);
    }
});
